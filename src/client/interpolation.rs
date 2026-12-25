//! Draw fractional ticks without feeding interpolated poses back into simulation.
use super::*;
use crate::snapshot::CHARACTER;
use std::f32::consts::{PI, TAU};

#[derive(Debug, Clone, Copy)]
pub struct RenderPose {
    pub position: [f32; 2],
    pub hook: Option<[f32; 2]>,
    pub angle: f32,
}
impl RenderPose {
    fn new(pose: Pose, angle: i32) -> Self {
        Self {
            position: pose.position.map(|x| x as f32),
            hook: pose.hook,
            angle: angle as f32 / 256.,
        }
    }
    fn between(self, next: Self, t: f32) -> Self {
        let [dx, dy] = [
            next.position[0] - self.position[0],
            next.position[1] - self.position[1],
        ];
        // Do not fly across the map on teleports or large corrections.
        if dx * dx + dy * dy > 128. * 128. {
            return self;
        }
        let mix = |a: [f32; 2], b: [f32; 2]| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
        Self {
            position: mix(self.position, next.position),
            hook: match (self.hook, next.hook) {
                (Some(a), Some(b)) if (a[0] - b[0]).hypot(a[1] - b[1]) <= 192. => Some(mix(a, b)),
                _ => self.hook,
            },
            angle: self.angle + ((next.angle - self.angle + PI).rem_euclid(TAU) - PI) * t,
        }
    }
}
// Compare two solutions for the *same* input tick. Comparing consecutive
// frames instead would subtract real movement on every incoming snapshot.
#[derive(Clone, Copy)]
struct Segment {
    tick: i32,
    start: [f32; 2],
    end: [f32; 2],
    fraction: f32,
}
impl Segment {
    fn change(self, old: Self) -> Option<[f32; 2]> {
        match self.tick.checked_sub(old.tick)? {
            0 => Some(std::array::from_fn(|i| {
                (old.start[i] - self.start[i]) * (1. - self.fraction)
                    + (old.end[i] - self.end[i]) * self.fraction
            })),
            1 => Some(std::array::from_fn(|i| old.end[i] - self.start[i])),
            _ => None,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Correction {
    tick: i32,
    at: Instant,
    shown: [f32; 2],
    error: [f32; 2],
    since: Instant,
    span: f32,
    segment: Segment,
    linked: Option<Instant>,
}
impl Correction {
    fn remaining(&self, now: Instant) -> [f32; 2] {
        let t = (now.saturating_duration_since(self.since).as_secs_f32() / self.span).clamp(0., 1.);
        self.error.map(|x| x * (1. - t) * (1. - t) * (1. + 2. * t))
    }
    fn sample(
        previous: Option<Self>,
        raw: [f32; 2],
        tick: i32,
        now: Instant,
        segment: Segment,
        linked: bool,
        smooth: bool,
    ) -> Self {
        let mut next = Self {
            tick,
            at: now,
            shown: raw,
            error: [0.; 2],
            since: now,
            span: 0.08,
            segment,
            linked: linked.then_some(now),
        };
        let Some(old) = previous else {
            return next;
        };
        if !(0..=8).contains(&tick.saturating_sub(old.tick))
            || now < old.at
            || now.duration_since(old.at) > Duration::from_millis(60)
        {
            return next;
        }
        let Some(delta) = segment.change(old.segment) else {
            return next;
        };
        let distance = delta[0].hypot(delta[1]);
        if distance > 128. {
            return next;
        }
        // Keep the pair together through the short release between rehooks.
        next.linked = next.linked.or_else(|| {
            old.linked
                .filter(|at| now.saturating_duration_since(*at) < Duration::from_millis(160))
        });
        if (smooth || next.linked.is_some()) && distance > 1. {
            let residual = old.remaining(now);
            next.error = std::array::from_fn(|i| residual[i] + delta[i]);
            next.span = (next.error[0].hypot(next.error[1]) / 750.).clamp(0.045, 0.14);
        } else {
            next.error = old.error;
            next.since = old.since;
            next.span = old.span;
        }
        let offset = next.remaining(now);
        next.shown = std::array::from_fn(|i| raw[i] + offset[i]);
        next
    }
}

fn flag_carrier(s: &Snapshot, team: i32) -> Option<i32> {
    let column = match team {
        0 => 2,
        1 => 3,
        _ => return None,
    };
    s.objects(7).next().map(|(_, data)| data[column])
}
fn flag_between(id: i32, team: i32, from: &Snapshot, to: &Snapshot, t: f32) -> Option<[f32; 2]> {
    let a = from.get(5, id)?;
    let b = to.get(5, id)?;
    if a[2] != team
        || b[2] != team
        || !(1..=5).contains(&(to.tick - from.tick))
        || flag_carrier(from, team) != flag_carrier(to, team)
    {
        return None;
    }
    Some(std::array::from_fn(|i| {
        a[i] as f32 + (b[i] as f32 - a[i] as f32) * t.clamp(0., 1.)
    }))
}
impl Client {
    pub fn super_mode(&self) -> bool {
        self.snapshot().is_some_and(|s| {
            s.local_id()
                .and_then(|id| s.extended_get(crate::snapshot::DDNET_CHARACTER, id))
                .and_then(|ext| ext.first())
                .is_some_and(|flags| flags & (1 << 5) != 0)
        })
    }
    /// CTF snapshots do not interpolate across a capture or a change of carrier.
    pub fn flag_position(&self, id: i32, now: Instant) -> Option<[f32; 2]> {
        let s = self.snapshot()?;
        let flag = s.get(5, id)?;
        let team = flag[2];
        let carrier = flag_carrier(s, team);
        let pos = [flag[0] as f32, flag[1] as f32];
        if self
            .history
            .previous()
            .is_some_and(|p| p.get(5, id).is_some() && flag_carrier(p, team) != carrier)
        {
            return Some(pos);
        }
        if let Some(player @ 0..=127) = carrier
            && let Some(pose) = self.render_pose(player, now)
        {
            return Some(pose.position);
        }
        if s.get(6, 0).is_some_and(|g| g[1] & 5 != 0) {
            return Some(pos);
        }
        let sample = if let Some(p) = &self.playback {
            p.ahead.as_ref().and_then(|next| {
                let t =
                    (p.clock - f64::from(s.tick)) / f64::from((next.snapshot.tick - s.tick).max(1));
                flag_between(id, team, s, &next.snapshot, t as f32)
            })
        } else {
            self.history.previous().and_then(|prev| {
                let t = now.saturating_duration_since(self.received).as_secs_f32() * 50.
                    / (s.tick - prev.tick).max(1) as f32;
                flag_between(id, team, prev, s, t)
            })
        };
        Some(sample.unwrap_or(pos))
    }

    /// Horizontal and vertical speed in tiles per second, from the authoritative core.
    pub fn hud_speed(&self, id: i32) -> Option<[f32; 2]> {
        let ch = self.snapshot()?.get(CHARACTER, id)?;
        Some(self.tuning.hud_speed(ch[3] as f32, ch[4] as f32))
    }
    /// Blend the two raw velocities before applying the dead zones and
    /// horizontal velocity ramp. Playback samples the next recorded tick.
    pub fn hud_speed_at(&self, id: i32, now: Instant) -> Option<[f32; 2]> {
        let s = self.snapshot()?;
        let ch = s.get(CHARACTER, id)?;
        let sample = || {
            if s.get(6, 0).is_some_and(|g| g[1] & 5 != 0) {
                return None;
            }
            let (from, to, elapsed) = if let Some(p) = &self.playback {
                (
                    s,
                    &p.ahead.as_ref()?.snapshot,
                    (p.clock - f64::from(s.tick)) as f32,
                )
            } else {
                (
                    self.history.previous()?,
                    s,
                    now.saturating_duration_since(self.received).as_secs_f32() * 50.,
                )
            };
            let gap = to.tick.saturating_sub(from.tick);
            if !(1..=5).contains(&gap) || !from.same_name(to, id) {
                return None;
            }
            let a = from.get(CHARACTER, id)?;
            let b = to.get(CHARACTER, id)?;
            if (a[1] as f32 - b[1] as f32).hypot(a[2] as f32 - b[2] as f32) > 128. {
                return None;
            }
            let t = (elapsed / gap as f32).clamp(0., 1.);
            Some([3usize, 4].map(|i| a[i] as f32 + (b[i] as f32 - a[i] as f32) * t))
        };
        let [vx, vy] = sample().unwrap_or([ch[3] as f32, ch[4] as f32]);
        Some(self.tuning.hud_speed(vx, vy))
    }
    /// The slash follows the dash, even if the player has already turned.
    pub fn ninja_motion(&self, id: i32) -> Option<[f32; 2]> {
        let s = self.snapshot()?;
        let world = self.prediction()?;
        if self.playback.is_none()
            && s.local_id() == Some(id)
            && let (Some(a), Some(b)) = (world.previous(id), world.visual(id))
        {
            return Some(std::array::from_fn(|i| {
                b.position[i] as f32 - a.position[i] as f32
            }));
        }
        let prev = self.history.previous()?;
        if !(1..=5).contains(&(s.tick - prev.tick)) {
            return None;
        }
        let a = prev.get(CHARACTER, id)?;
        let b = s.get(CHARACTER, id)?;
        Some([b[1] as f32 - a[1] as f32, b[2] as f32 - a[2] as f32])
    }
    /// Interpolated server position before local input replay and smoothing.
    /// Reading the reference position must never change a live correction.
    pub fn server_position(&self, id: i32, now: Instant) -> Option<[f32; 2]> {
        if self.playback.is_some() {
            return self.render_pose(id, now).map(|p| p.position);
        }
        let angle = self.snapshot()?.get(CHARACTER, id)?[5];
        let current = RenderPose::new(self.prediction()?.authoritative(id)?, angle);
        Some(
            self.interpolate_server(id, now, current)
                .unwrap_or(current)
                .position,
        )
    }

    pub fn render_pose(&self, id: i32, now: Instant) -> Option<RenderPose> {
        let mut attached = None;
        let mut pose = self.render_body(id, now, &mut attached)?;
        // The network hook point is sampled before movement. Draw to the
        // actual interpolated tee instead, also for mutual hooks and demos.
        if pose.hook.is_some()
            && let Some(target) = attached
            && target != id
            && let Some(other) = self.render_body(target, now, &mut None)
        {
            pose.hook = Some(other.position);
        }
        Some(pose)
    }
    fn render_body(&self, id: i32, now: Instant, attached: &mut Option<i32>) -> Option<RenderPose> {
        let s = self.snapshot()?;
        let ch = s.get(CHARACTER, id)?;
        let angle = ch[5];
        *attached = (ch[9] == 5 && ch[8] >= 0).then_some(ch[8]);
        let prediction = self.prediction()?;
        let options = self.config.prediction_options;
        if self.playback.is_none() {
            let forecast = options.enabled()
                && !s.spectating()
                && s.spectator_view().is_none()
                && s.local_id()
                    .is_some_and(|local| s.get(CHARACTER, local).is_some())
                && (s.local_id() == Some(id)
                    || (!self.other_team(id)
                        && (options.players() == 1
                            || options.players() >= 2 && prediction.interacts(id))));
            if !forecast {
                if let Some(slot) = self.corrections.get(id as usize) {
                    slot.set(None);
                }
                let current = RenderPose::new(prediction.authoritative(id)?, angle);
                return Some(self.interpolate_server(id, now, current).unwrap_or(current));
            }
            *attached = prediction.hooked_player(id);
        }
        let pose = RenderPose::new(prediction.visual(id)?, angle);
        let reconcile = |mut out: RenderPose, start: [f32; 2], fraction: f32| {
            if self.playback.is_none()
                && options.players() != 0
                && let Some(tick) = self.last_input_tick()
                && let Some(slot) = self.corrections.get(id as usize)
            {
                let prev = slot.get().filter(|old| {
                    old.tick == s.tick
                        || self.history.previous().is_some_and(|p| {
                            p.get(CHARACTER, id).is_some()
                                && p.get(crate::snapshot::CLIENT_INFO, id)
                                    == s.get(crate::snapshot::CLIENT_INFO, id)
                        })
                });
                let segment = Segment {
                    tick,
                    start,
                    end: pose.position,
                    fraction,
                };
                let corrected = Correction::sample(
                    prev,
                    out.position,
                    s.tick,
                    now,
                    segment,
                    prediction.linked_to_local(id),
                    options.smooth() && s.local_id() != Some(id),
                );
                slot.set(Some(corrected));
                out.position = corrected.shown;
            }
            out
        };
        if let Some(p) = &self.playback {
            let Some(frame) = &p.ahead else {
                return Some(pose);
            };
            let next = &frame.snapshot;
            let gap = next.tick - s.tick;
            if !(1..=5).contains(&gap) {
                return Some(pose);
            }
            let Some(ch) = next.get(CHARACTER, id) else {
                return Some(pose);
            };
            let t = ((p.clock - f64::from(s.tick)) / f64::from(gap)).clamp(0., 1.) as f32;
            if t == 0. {
                return Some(pose);
            }
            let map = self.map.as_ref()?;
            let future = p.prediction.get_or_init(|| {
                Prediction::new(
                    map,
                    &self.tuning,
                    next,
                    &self.teams,
                    &Default::default(),
                    &Default::default(),
                    Default::default(),
                )
            });
            if let Some(to) = future.pose(id) {
                return Some(pose.between(RenderPose::new(to, ch[5]), t));
            }
        } else if let Some(fraction) = self.input_fraction(now)
            && let Some(prev) = prediction.previous(id)
        {
            let t = fraction as f32;
            if t < 1.
                && (pose.position[0] - prev.position[0] as f32)
                    .hypot(pose.position[1] - prev.position[1] as f32)
                    <= 64.
            {
                let mut out = RenderPose::new(prev, angle).between(pose, t);
                if pose.hook.is_none() || prev.hook.is_none() {
                    out.hook = pose.hook;
                }
                return Some(reconcile(out, prev.position.map(|x| x as f32), t));
            }
        }
        Some(reconcile(pose, pose.position, 1.))
    }
    fn interpolate_server(&self, id: i32, now: Instant, current: RenderPose) -> Option<RenderPose> {
        let s = self.snapshot()?;
        let prev = self.history.previous()?;
        let gap = s.tick - prev.tick;
        if !(1..=5).contains(&gap)
            || s.get(6, 0).is_some_and(|g| g[1] & 5 != 0)
            || !s.same_name(prev, id)
        {
            return None;
        }
        let t = now.saturating_duration_since(self.received).as_secs_f32() * 50. / gap as f32;
        if t >= 1. {
            return None;
        }
        let angle = prev.get(CHARACTER, id)?[5];
        let map = self.map.as_ref()?;
        let previous = self.previous_world.get_or_init(|| {
            Prediction::new(
                map,
                &self.tuning,
                prev,
                &self.teams,
                &Default::default(),
                &Default::default(),
                Default::default(),
            )
        });
        let start = RenderPose::new(previous.pose(id)?, angle);
        if (start.position[0] - current.position[0]).hypot(start.position[1] - current.position[1])
            > 128.
        {
            return None;
        }
        Some(start.between(current, t))
    }
    /// Camera input is separate from the angle quantized in CharacterCore.
    /// A paused demo uses the precise position within its current tick pair.
    pub fn cursor_target(&self, id: i32) -> Option<[f32; 2]> {
        let aim = |s: &Snapshot| {
            let ext = s.extended_get(crate::snapshot::DDNET_CHARACTER, id)?;
            Some([*ext.get(8)? as f32, *ext.get(9)? as f32])
        };
        let s = self.snapshot()?;
        let a = aim(s)?;
        if let Some(p) = self.playback.as_ref().filter(|p| p.paused)
            && let Some(next) = p.ahead.as_ref().map(|frame| &frame.snapshot)
            && (1..=5).contains(&(next.tick - s.tick))
            && let Some(b) = aim(next)
        {
            let t = ((p.clock - f64::from(s.tick)) / f64::from(next.tick - s.tick)).clamp(0., 1.)
                as f32;
            return Some(std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t));
        }
        Some(a)
    }
    pub fn render_tick(&self, now: Instant) -> f64 {
        if let Some(p) = &self.playback {
            return p.clock;
        }
        let Some(s) = self.snapshot() else { return 0. };
        let paused = s.get(6, 0).is_some_and(|g| g[1] & 4 != 0);
        f64::from(s.tick)
            + if paused {
                0.
            } else {
                (now.saturating_duration_since(self.received).as_secs_f64() * 50.).min(2.)
            }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flag_drop_and_return_do_not_cross_the_map() {
        let snap = |tick, x, team, carrier| {
            let raw = [0, 2, 0, 5, 7, x, 100, team, 7, 0, 0, 0, carrier, -2]
                .into_iter()
                .fold(Message::default(), Message::int);
            Snapshot::default().delta(tick, &raw.0, None).unwrap()
        };
        let a = snap(10, 120, 0, -1);
        let b = snap(12, 150, 0, -1);
        assert_eq!(flag_between(7, 0, &a, &b, 0.5), Some([135., 100.]));
        for next in [
            snap(12, 3500, 0, -2),
            snap(12, 150, 0, 1),
            snap(12, 150, 1, -1),
            snap(60, 150, 0, -1),
        ] {
            assert_eq!(flag_between(7, 0, &a, &next, 0.5), None);
        }
    }
    #[test]
    fn smooth_reconciliation_respects_teleports_and_gaps() {
        let t = Instant::now();
        let sample = |old, raw, tick, now| {
            Correction::sample(
                old,
                raw,
                tick,
                now,
                Segment {
                    tick: 10,
                    start: raw,
                    end: raw,
                    fraction: 0.,
                },
                false,
                true,
            )
        };
        let a = sample(None, [10., 15.], 2, t);
        let b = sample(Some(a), [16., 15.], 4, t);
        assert_eq!(b.shown, a.shown);
        let c = sample(Some(b), [16., 15.], 4, t + Duration::from_millis(22));
        assert!((12.8..13.2).contains(&c.shown[0]));
        assert_eq!(
            sample(Some(c), [16., 15.], 4, t + Duration::from_millis(80)).shown,
            [16., 15.]
        );
        assert_eq!(sample(Some(b), [640., 15.], 5, t).shown, [640., 15.]);
        assert_eq!(sample(Some(b), [12., 15.], 14, t).shown, [12., 15.]);
    }
    #[test]
    fn flight_only_corrects_new_information() {
        let t = Instant::now();
        let mut prev = None;
        for ms in 0..100 {
            let tick = ms / 20;
            let y = 500. - ms as f32 * 0.5;
            let start = 500. - tick as f32 * 10.;
            let segment = Segment {
                tick,
                start: [10., start],
                end: [10., start - 10.],
                fraction: (ms % 20) as f32 / 20.,
            };
            let next = Correction::sample(
                prev,
                [10., y],
                tick,
                t + Duration::from_millis(ms as u64),
                segment,
                true,
                false,
            );
            assert_eq!(next.shown, [10., y]);
            prev = Some(next);
        }
        let before = prev.unwrap();
        let mut late = before.segment;
        late.start[1] -= 80.;
        late.end[1] -= 80.;
        let raw = [10., before.shown[1] - 80.];
        let after = Correction::sample(prev, raw, before.tick, before.at, late, true, false);
        assert_eq!(after.shown, before.shown);
        let repeated =
            Correction::sample(Some(after), raw, before.tick, before.at, late, true, false);
        assert_eq!(repeated.shown, after.shown);
        assert_eq!(
            repeated.remaining(before.at + Duration::from_millis(140)),
            [0.; 2]
        );
    }
    #[test]
    fn short_angle_arc_and_warp() {
        let a = RenderPose {
            position: [0., 0.],
            hook: Some([10., 70.]),
            angle: PI - 0.1,
        };
        let mut b = RenderPose {
            position: [20., -3.],
            hook: Some([30., 80.]),
            angle: -PI + 0.1,
        };
        let mid = a.between(b, 0.5);
        assert_eq!(mid.position, [10., -1.5]);
        assert_eq!(mid.hook, Some([20., 75.]));
        assert!((mid.angle - PI).abs() < 0.0001);
        b.position[0] = 300.;
        assert_eq!(a.between(b, 0.9).position, a.position);
    }
}
