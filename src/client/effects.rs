//! Convert one-shot snapshot events while the previous snapshot is still
//! available. Keep the original objects intact for demo recording and deltas.
use super::*;
use crate::snapshot::{BIRTHDAY, CHARACTER, DDNET_CHARACTER, FINISH};

#[derive(Clone, Copy, Debug)]
pub struct Effect {
    pub kind: i32,
    pub position: [f32; 2],
    pub start: Instant,
    pub serial: u64,
    pub player: Option<i32>,
    pub value: i32,
}
impl Effect {
    // Vanilla snapshot types 14..17, 20 retain their wire numbers.
    pub const FINISH: i32 = 21;
    pub const BIRTHDAY: i32 = 22;
    pub const AIR_JUMP: i32 = 23;
    pub const FREEZE_STARS: i32 = 24;
    pub(super) fn new(kind: i32, position: [f32; 2], start: Instant) -> Self {
        Self {
            kind,
            position,
            start,
            serial: 0,
            player: None,
            value: 0,
        }
    }
}

#[derive(Default)]
pub(super) struct VisualState {
    pub serial: u64,
    pub epoch: Option<Instant>,
    skid: Option<i32>,
}

impl VisualState {
    pub(super) fn push(&mut self, queue: &mut VecDeque<Effect>, mut event: Effect) {
        self.serial = self.serial.wrapping_add(1);
        event.serial = self.serial;
        if queue.len() >= 128 {
            queue.pop_front();
        }
        queue.push_back(event);
    }
}
fn freeze_seconds(s: &Snapshot, id: i32) -> Option<i32> {
    let end = *s.extended_get(DDNET_CHARACTER, id)?.get(1)?;
    Some(end.saturating_sub(s.tick).saturating_add(1).max(0) / 50)
}

fn collect(s: &Snapshot, prev: Option<&Snapshot>, now: Instant, map: Option<&Map>) -> Vec<Effect> {
    let mut out = Vec::new();
    for kind in [14, 15, 16, 17, 20, Effect::FINISH, Effect::BIRTHDAY] {
        let mut add = |v: &[i32]| {
            let &[x, y, ..] = v else { return };
            if out.len() >= 128 {
                return;
            }
            let mut event = Effect::new(kind, [x as f32, y as f32], now);
            if kind == 17 {
                event.player = v.get(2).copied().filter(|n| (0..128).contains(n));
            }
            if kind == 20 {
                event.value = v.get(2).copied().unwrap_or_default();
            }
            out.push(event);
        };
        if matches!(kind, Effect::FINISH | Effect::BIRTHDAY) {
            let uuid = if kind == Effect::FINISH {
                FINISH
            } else {
                BIRTHDAY
            };
            for (_, v) in s.extended(uuid) {
                add(v);
            }
        } else {
            for (_, v) in s.objects(kind) {
                add(v);
            }
        }
    }
    let Some(prev) = prev.filter(|p| (1..=10).contains(&s.tick.saturating_sub(p.tick))) else {
        return out;
    };
    for (id, ch) in s.objects(CHARACTER) {
        if out.len() >= 128 {
            break;
        }
        if !(0..128).contains(&id) {
            continue;
        }
        let Some(old) = prev.get(CHARACTER, id) else {
            continue;
        };
        let pos = [ch[1] as f32, ch[2] as f32];
        if old[7] & 2 == 0 && ch[7] & 2 != 0 && !grounded(map, [old[1] as f32, old[2] as f32]) {
            let mut event = Effect::new(Effect::AIR_JUMP, pos, now);
            event.player = Some(id);
            out.push(event);
        }
        if let (Some(was), Some(left)) = (freeze_seconds(prev, id), freeze_seconds(s, id))
            && (left < was || was == 0 && left > 0)
        {
            let mut event = Effect::new(Effect::FREEZE_STARS, pos, now);
            event.value = left.min(15) + 1;
            event.player = Some(id);
            out.push(event);
        }
    }
    out
}
impl Client {
    pub fn effect_epoch(&self) -> Instant {
        self.visual_state.epoch.unwrap_or(self.entered)
    }
    pub(super) fn clear_effects(&mut self) {
        self.effects.clear();
        self.stop_map_sounds();
        self.visual_state = VisualState {
            epoch: Some(Instant::now()),
            ..Default::default()
        };
    }
    pub(super) fn snapshot_effects(&mut self, sounds: &[SoundEvent]) {
        let Some(s) = self.snapshot() else { return };
        let tick = s.tick;
        let local = s.local_id();
        let effects = collect(
            s,
            self.history.previous(),
            self.event_time(),
            self.map.as_deref(),
        );
        let skid = if self
            .visual_state
            .skid
            .is_none_or(|t| tick.saturating_sub(t) >= 5)
        {
            s.objects(CHARACTER).find_map(|(_, ch)| {
                let p = [ch[1], ch[2]];
                self.skidding(p.map(|v| v as f32), ch).then_some(p)
            })
        } else {
            None
        };
        if let Some(pos) = skid {
            self.visual_state.skid = Some(tick);
            self.sound(SoundEvent {
                id: 18,
                position: Some(pos),
            });
        }
        for e in effects {
            if e.kind == Effect::AIR_JUMP
                && e.player == local
                && self.weapon_feedback.confirm_air_jump(tick)
            {
                continue;
            }
            if matches!(e.kind, 14 | 16)
                && self
                    .weapon_feedback
                    .confirmed(tick, e.position, None, Some(e.kind))
            {
                continue;
            }
            let sound = match e.kind {
                15 => Some(17),
                16 => Some(4),
                Effect::AIR_JUMP => Some(14),
                _ => None,
            };
            if let Some(id) = sound {
                let position = Some(e.position.map(|v| v as i32));
                if !sounds.iter().any(|s| s.id == id && s.position == position) {
                    self.sound(SoundEvent { id, position });
                }
            }
            self.visual_state.push(&mut self.effects, e);
        }
    }
    pub fn skidding(&self, pos: [f32; 2], ch: &[i32]) -> bool {
        let &[_, _, _, vx, vy, _, dir, ..] = ch else {
            return false;
        };
        if dir == 0
            || vx == 0
            || dir.signum() == vx.signum()
            || (vx as f32).hypot(vy as f32) <= 2560.
        {
            return false;
        }
        grounded(self.map.as_deref(), pos)
    }
}
fn grounded(map: Option<&Map>, pos: [f32; 2]) -> bool {
    map.is_some_and(|map| {
        [-14., 14.].iter().any(|dx| {
            matches!(
                map.tile(
                    ((pos[0] + dx).round() as i32) / 32,
                    ((pos[1] + 19.).round() as i32) / 32
                ),
                1 | 3
            )
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codec::Message;
    fn snapshot(tick: i32, left: i32, jumped: i32) -> Snapshot {
        let mut data = vec![0, 6, 0];
        for (kind, uuid) in [(0x4001, DDNET_CHARACTER), (0x4002, BIRTHDAY)] {
            data.extend([0, kind, 4]);
            data.extend(
                uuid.as_bytes()
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|v| i32::from_be_bytes(*v)),
            );
        }
        data.extend([
            0x4001,
            3,
            2,
            0,
            tick + left,
            0x4002,
            1,
            2,
            10,
            20,
            CHARACTER,
            3,
        ]);
        let mut ch = [0; 22];
        ch[7] = jumped;
        data.extend(ch);
        data.extend([20, 7, 30, 50, -200]);
        Snapshot::default()
            .delta(
                tick,
                &data.into_iter().fold(Message::default(), Message::int).0,
                None,
            )
            .unwrap()
    }
    #[test]
    fn freeze_seconds_jump_edges_damage_and_birthday() {
        let a = snapshot(80, 150, 0);
        let b = snapshot(82, 148, 3);
        let c = snapshot(84, 146, 3);
        let now = Instant::now();
        let effects = collect(&b, Some(&a), now, None);
        let find = |kind| effects.iter().find(|e| e.kind == kind).unwrap();
        assert_eq!(find(Effect::FREEZE_STARS).value, 3);
        assert_eq!(find(Effect::AIR_JUMP).player, Some(3));
        assert_eq!(find(Effect::BIRTHDAY).position, [10., 20.]);
        assert_eq!(find(20).value, -200);
        for old in [None, Some(&b)] {
            assert!(
                !collect(&c, old, now, None)
                    .iter()
                    .any(|e| matches!(e.kind, Effect::AIR_JUMP | Effect::FREEZE_STARS))
            );
        }
    }
}
