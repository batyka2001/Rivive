//! A replay may evaluate the same shot many times before the server confirms
//! it. Emit local sound and particles once, then match the server echoes.
use super::*;
use crate::physics::WeaponCue;

#[derive(Default)]
pub(super) struct Feedback {
    pending: VecDeque<(WeaponCue, bool, bool)>,
}
impl Feedback {
    fn insert(&mut self, cue: WeaponCue) -> bool {
        if self.pending.iter().any(|(old, _, _)| {
            old.tick == cue.tick && old.sound == cue.sound && close(old.position, cue.position)
        }) {
            return false;
        }
        if self.pending.len() >= 64 {
            self.pending.pop_front();
        }
        self.pending.push_back((cue, false, false));
        true
    }
    pub fn confirm_air_jump(&mut self, tick: i32) -> bool {
        if let Some((_, _, visual)) = self.pending.iter_mut().find(|(cue, _, seen)| {
            !seen && cue.effect == Some(Effect::AIR_JUMP) && cue.tick.abs_diff(tick) <= 4
        }) {
            *visual = true;
            return true;
        }
        false
    }
    pub fn confirmed(
        &mut self,
        tick: i32,
        pos: [f32; 2],
        sound: Option<i32>,
        effect: Option<i32>,
    ) -> bool {
        for (cue, audio, particle) in &mut self.pending {
            if tick.abs_diff(cue.tick) > 4 || !close(cue.position, pos) {
                continue;
            }
            if !*audio && sound == Some(cue.sound) {
                *audio = true;
                return true;
            }
            if !*particle && effect.is_some() && effect == cue.effect {
                *particle = true;
                return true;
            }
        }
        false
    }
}
fn close(a: [f32; 2], b: [f32; 2]) -> bool {
    (a[0] - b[0]).hypot(a[1] - b[1]) <= 12.
}

impl Client {
    /// Called only on the actively rendered connection. Demo and snapshot
    /// history always contain the original server events.
    pub fn poll_weapon_feedback(&mut self, now: Instant) {
        if !self.config.visuals
            || self.playback.is_some()
            || !self.config.prediction_options.enabled()
        {
            return;
        }
        let Some(tick) = self.last_input_tick() else {
            return;
        };
        // Core jump and hook sounds remain local. The server deliberately
        // omits some of these events for the controlling connection.
        let weapons = self.config.prediction_options.events() && self.weapon_tick(now).is_some();
        self.prediction();
        let Some(prediction) = self.prediction.get() else {
            return;
        };
        let local = self.snapshot().and_then(Snapshot::local_id);
        let mut record = Vec::new();
        for &cue in prediction.weapon_cues() {
            if !weapons && !matches!(cue.sound, 14 | 15 | 21..=23) {
                continue;
            }
            if !(0..=3).contains(&tick.saturating_sub(cue.tick))
                || !self.weapon_feedback.insert(cue)
            {
                continue;
            }
            // The server excludes the owner from these three world sounds.
            // Record Sv_SoundGlobal locally like CSounds::PlayAndRecord.
            if matches!(cue.sound, 15 | 21 | 23) {
                record.push(cue.sound);
            }
            if self.sounds.len() < 64 {
                self.sounds.push_back(SoundEvent {
                    id: cue.sound,
                    position: Some(cue.position.map(|x| x.round() as i32)),
                });
            }
            if let Some(kind) = cue.effect {
                self.visual_state.push(
                    &mut self.effects,
                    Effect {
                        player: local,
                        ..Effect::new(kind, cue.position, now)
                    },
                );
            }
        }
        for sound in record {
            self.record_message(&Message::game(5).int(sound).0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn separate_sound_and_effect_confirmations() {
        let mut f = Feedback::default();
        let cue = WeaponCue {
            tick: 70,
            sound: 6,
            effect: Some(14),
            position: [30., 80.],
        };
        assert!(f.insert(cue));
        assert!(!f.insert(cue));
        assert!(!f.confirmed(71, [120., 80.], Some(6), None));
        assert!(!f.confirmed(80, cue.position, Some(6), None));
        assert!(f.confirmed(71, [31., 81.], None, Some(14)));
        assert!(f.confirmed(72, cue.position, Some(6), None));
        assert!(!f.confirmed(72, cue.position, Some(6), None));
        assert!(!f.confirmed(72, cue.position, None, Some(14)));
    }
}
