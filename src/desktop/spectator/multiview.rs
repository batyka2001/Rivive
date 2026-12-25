//! Shared camera for a manual group, a visible group or a DDRace team.
use super::*;
use rivive::snapshot::DDNET_CHARACTER;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug)]
pub(in crate::desktop) struct Frame {
    pub center: Vec2,
    pub zoom: f32,
}

#[derive(Default)]
pub(in crate::desktop) struct MultiView {
    pub(super) targets: Vec<Target>,
    pub frame: Option<Frame>,
    team: Option<i32>,
    visible: usize,
    solo: Option<i32>,
    freeze: BTreeMap<i32, DistantFreeze>,
    deaths: BTreeMap<i32, (u32, bool)>,
    last_tick: Option<i32>,
    anchor: Option<i32>,
    next_follow: Option<Instant>,
    missing: f32,
    distance: f32,
    teleported: bool,
    steps: f32,
    fast_zoom: f32,
}

#[derive(Default)]
struct DistantFreeze {
    since: Option<i32>,
    hidden: bool,
}
impl DistantFreeze {
    fn visible(&mut self, tick: i32, far: bool, frozen: bool) -> bool {
        if self.hidden {
            if frozen
                || self
                    .since
                    .is_some_and(|start| tick.saturating_sub(start) < 300)
            {
                return false;
            }
            *self = Self::default();
        } else if far && frozen {
            let start = *self.since.get_or_insert(tick);
            self.hidden = tick.saturating_sub(start) >= 150;
        } else {
            self.since = None;
        }
        !self.hidden
    }
}

fn bounds(
    poses: impl Iterator<Item = (Vec2, f32)>,
    ratio: f32,
    default_steps: i32,
) -> Option<Frame> {
    let mut min = Vec2::splat(f32::INFINITY);
    let mut max = -min;
    let mut sum = 0.;
    let mut count = 0;
    for (p, speed) in poses {
        min = min.min(p);
        max = max.max(p);
        sum += speed;
        count += 1;
    }
    if count == 0 {
        return None;
    }
    // CMultiView::CalculateZoom. The speed contribution is at most 10%.
    let span = max - min;
    let x = if ratio == 1. {
        0.
    } else {
        (0.001309 - 0.000328 * ratio) * span.x + (0.741413 - 0.032959 * ratio)
    };
    let y = 0.001309 * span.y + 0.741413;
    let speed = sum / count as f32;
    let factor = 1. + 0.1 * ((speed - 15.) / 55.).clamp(0., 1.);
    let zoom = (x.max(y) * factor)
        .clamp(1.1, 20.)
        .max(camera::STEP.powi(default_steps));
    Some(Frame {
        center: (min + max) * 0.5,
        zoom,
    })
}
impl MultiView {
    pub fn count(&self) -> usize {
        self.targets.len()
    }
    pub fn visible_count(&self) -> usize {
        self.visible
    }
    pub fn solo(&self) -> Option<i32> {
        self.solo
    }
    pub fn adjust(&mut self, name: &str, arg: &str) -> Result<f32> {
        let value = if arg.is_empty() {
            if name == "zoom" { 10. } else { 1. }
        } else {
            arg.parse::<f32>()?
        };
        ensure!(value.is_finite(), "Invalid zoom");
        let steps = match name {
            "zoom+" => self.steps + value,
            "zoom-" => self.steps - value,
            "zoom" => value - 10.,
            _ => anyhow::bail!("unknown zoom command"),
        }
        .clamp(-10., 6.);
        if steps != self.steps {
            self.steps = steps;
            self.fast_zoom = 0.05;
        }
        Ok(10. + steps)
    }
    fn smooth(&mut self, goal: Frame, dt: f32, settings: &camera::Settings) {
        let Some(old) = self.frame else {
            self.frame = Some(goal);
            return;
        };
        let distance = goal.center.distance(old.center);
        if distance <= 100. {
            self.teleported = false;
        }
        if self.distance > 0. && distance - self.distance > 100. {
            self.teleported = true;
        }
        self.distance = distance;
        let ceiling = if self.teleported { 0.1 } else { 1. };
        let speed = settings.cl_multiview_sensitivity as f32 / 150.;
        let weight = (0.007 + (distance - 20.) * (speed - 0.007) / 180.).clamp(0.007, ceiling);
        // Keep the 60 Hz response independent of presentation rate.
        let follow = 1. - (1. - weight).powf(60. * dt);
        let fast = dt.min(self.fast_zoom);
        self.fast_zoom -= fast;
        let zoom = 1.
            - (-4.
                * (fast / 0.05
                    + (dt - fast) * 1000. / settings.cl_multiview_zoom_smoothness as f32))
                .exp();
        self.frame = Some(Frame {
            center: old.center.lerp(goal.center, follow),
            zoom: old.zoom + (goal.zoom - old.zoom) * zoom,
        });
    }
    pub fn update(&mut self, c: &mut Client, k: &Keys, now: Instant) -> Result<()> {
        if self.targets.is_empty() {
            return Ok(());
        }
        let Some(s) = c.snapshot() else {
            *self = Self::default();
            return Ok(());
        };
        let demo = c.playback().is_some();
        if !demo && !s.spectating() && s.spectator_view().is_none() {
            *self = Self::default();
            return Ok(());
        }
        let dt = k.dt.clamp(0., 0.25);
        let previous = self.last_tick.replace(s.tick);
        if previous.is_some_and(|tick| tick > s.tick || s.tick.saturating_sub(tick) > 50) {
            self.freeze.clear();
            self.deaths.clear();
            self.frame = None;
            self.distance = 0.;
            self.teleported = false;
        }
        if previous != Some(s.tick) {
            // Identity and team membership only need checking once per snapshot.
            self.targets.retain(|t| {
                t.valid(s, demo) && self.team.is_none_or(|team| c.race_team(t.id) == Some(team))
            });
            if self.team == Some(0) && self.targets.len() > 1 && s.time_score() {
                // A death in a team-zero race sends that runner back to spawn.
                // Keep paused tees, solo runners, and explicit manual selections.
                self.targets.retain(|t| {
                    let Some(stats) = c.stats(t.id) else {
                        return true;
                    };
                    // The character itself may already be gone in the kill snapshot.
                    let protected = s.paused_position(t.id).is_some()
                        || s.extended_get(DDNET_CHARACTER, t.id)
                            .and_then(|v| v.first())
                            .is_some_and(|flags| flags & 1 != 0);
                    let old = self.deaths.insert(t.id, (stats.deaths, protected));
                    protected
                        || old.is_none_or(|(n, was_protected)| was_protected || n >= stats.deaths)
                });
            }
        }
        let mut nearest = None;
        let mut best = f32::INFINITY;
        let mut anchor_visible = false;
        let center = self.frame.map(|f| f.center);
        let mut visible = 0;
        let mut last_id = None;
        let poses = self.targets.iter().filter_map(|t| {
            let Some(p) = position(c, s, t.id, now) else {
                if self.freeze.get(&t.id).is_some_and(|state| !state.hidden) {
                    self.freeze.remove(&t.id);
                }
                return None;
            };
            let d = center.map_or(0., |v| v.distance_squared(p));
            let frozen = s
                .extended_get(DDNET_CHARACTER, t.id)
                .and_then(|v| v.get(1))
                .is_some_and(|&end| end != 0);
            if self.targets.len() > 1
                && !self
                    .freeze
                    .entry(t.id)
                    .or_default()
                    .visible(s.tick, d > 1100. * 1100., frozen)
            {
                return None;
            }
            visible += 1;
            last_id = Some(t.id);
            anchor_visible |= Some(t.id) == self.anchor;
            if d < best {
                best = d;
                nearest = Some(t.id);
            }
            let speed = s.get(CHARACTER, t.id).map_or(0., |ch| {
                vec2(ch[3] as f32, ch[4] as f32).length() * (50. / (256. * 32.))
            });
            Some((p, speed))
        });
        let goal = bounds(
            poses,
            k.size.x / k.size.y.max(1.),
            k.camera.cl_default_zoom - 10,
        );
        self.visible = visible;
        self.solo = last_id.filter(|_| visible == 1);
        if let Some(mut goal) = goal {
            goal.zoom = (goal.zoom * (1. - 0.1 * self.steps)).clamp(0.45, k.camera.max_zoom());
            self.missing = 0.;
            self.smooth(goal, dt, &k.camera);
            if self.team.is_some() && !demo {
                if !anchor_visible {
                    self.anchor = nearest;
                }
                if s.spectator_view().map(|v| v.0) != self.anchor
                    && self.next_follow.is_none_or(|deadline| now >= deadline)
                {
                    c.follow(self.anchor)?;
                    self.next_follow = Some(now + Duration::from_secs(1));
                }
            }
        } else {
            self.missing += dt;
            if self.targets.is_empty() || self.missing > 0.3 {
                *self = Self::default();
            }
        }
        Ok(())
    }
}

pub(super) fn toggle(list: &mut Vec<Target>, target: Target) {
    if target.id == -1 {
        list.clear();
    } else if let Some(i) = list.iter().position(|t| t.id == target.id) {
        list.remove(i);
    } else {
        list.push(target);
    }
}

impl Controls {
    pub(in crate::desktop) fn auto_multiview(&mut self, c: &mut Client, k: &Keys) -> Result<bool> {
        let s = c.snapshot().context("missing player state")?;
        let demo = c.playback().is_some();
        ensure!(
            demo || s.spectating() || s.spectator_view().is_some(),
            "Not spectating"
        );
        let now = Instant::now();
        let center = self.center(c, now);
        let zoom = self
            .multi
            .frame
            .map(|f| f.zoom)
            .or(self.zoom.value)
            .unwrap_or_else(|| camera::STEP.powi(k.camera.cl_default_zoom - 10));
        let view = View::new(center, zoom, k.size.max(Vec2::ONE));
        let current = self.current_id(c, s);
        let followed = c.race_team(current).filter(|n| (1..=128).contains(n));
        let mut group = roster(c, s);
        // A numbered team is selected in full when following a member.
        // In free view, first establish which teams are actually on screen.
        group.retain(|t| match followed {
            Some(team) => c.race_team(t.id) == Some(team),
            None => position(c, s, t.id, now)
                .is_some_and(|p| (p - center).abs().cmplt(view.half / view.scale).all()),
        });
        let Some(first) = group.first() else {
            return Ok(false);
        };
        let first_team = c.race_team(first.id).unwrap_or(0);
        let team = if group.iter().all(|t| c.race_team(t.id) == Some(first_team)) {
            first_team
        } else {
            0
        };
        group.retain(|t| c.race_team(t.id) == Some(team));
        let origin = position(c, s, current, now).unwrap_or(center);
        let anchor = group
            .iter()
            .filter_map(|t| {
                let p = position(c, s, t.id, now)?;
                Some((t.id, p.distance_squared(origin)))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)))
            .map(|v| v.0);
        let Some(id) = anchor else { return Ok(false) };
        if !demo && id != current {
            c.follow(Some(id))?;
        }
        self.spec_lock = false;
        self.demo_target = None;
        if demo {
            self.camera = None;
        }
        self.multi = MultiView {
            targets: group,
            team: Some(team),
            anchor,
            next_follow: Some(now + Duration::from_millis(350)),
            frame: Some(Frame { center, zoom }),
            ..Default::default()
        };
        Ok(true)
    }

    pub(in crate::desktop) fn toggle_multiview(&mut self, c: &mut Client, id: i32) -> Result<()> {
        let s = c.snapshot().context("missing player state")?;
        ensure!((-1..128).contains(&id), "Unknown player");
        let mut targets = self.multi.targets.clone();
        let t = Target {
            id,
            name: s.name(id),
        };
        ensure!(t.valid(s, c.playback().is_some()), "Unknown player");
        toggle(&mut targets, t);
        self.set_multiview(c, targets)
    }
    pub(super) fn set_multiview(&mut self, c: &mut Client, targets: Vec<Target>) -> Result<()> {
        let s = c.snapshot().context("missing player state")?;
        let demo = c.playback().is_some();
        ensure!(
            demo || s.spectating() || s.spectator_view().is_some(),
            "Not spectating"
        );
        ensure!(targets.iter().all(|t| t.valid(s, demo)), "Player has left");
        if !demo && self.current_id(c, s) != -1 {
            c.follow(None)?;
        }
        self.spec_lock = false;
        self.demo_target = None;
        if demo {
            self.camera = None;
        }
        if targets.is_empty() {
            self.multi = MultiView::default();
        } else {
            self.multi.team = None;
            self.multi.anchor = None;
            self.multi.deaths.clear();
            self.multi.last_tick = None;
            self.multi
                .freeze
                .retain(|id, _| targets.iter().any(|t| t.id == *id));
            self.multi.targets = targets;
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fit_position_velocity_and_bounds() {
        let fit = |v| {
            bounds(
                [(vec2(-20., 0.), v), (vec2(80., 1600.), v)].into_iter(),
                1.6,
                0,
            )
            .unwrap()
        };
        assert_eq!(fit(0.).center, vec2(30., 800.));
        assert!((fit(0.).zoom - (0.001309 * 1600. + 0.741413)).abs() < 0.00001);
        assert!((fit(70.).zoom / fit(0.).zoom - 1.1).abs() < 0.0001);
        assert_eq!(fit(1000.).zoom, fit(70.).zoom);
        assert!(bounds(std::iter::empty(), 1., 0).is_none());
        assert_eq!(
            bounds([(Vec2::ZERO, 0.)].into_iter(), 1.6, 0).unwrap().zoom,
            1.1
        );
    }
    #[test]
    fn group_selection_and_smooth_camera() {
        let mut v = MultiView::default();
        let t = |id| Target {
            id,
            name: format!("{id}"),
        };
        for id in [5, 2, 7, 5] {
            toggle(&mut v.targets, t(id));
        }
        assert_eq!(v.targets, [t(2), t(7)]);
        toggle(&mut v.targets, t(-1));
        assert!(v.targets.is_empty());
        let settings = camera::Settings::default();
        let f = |x, zoom| Frame {
            center: vec2(x, 0.),
            zoom,
        };
        v.smooth(f(0., 1.1), 1. / 60., &settings);
        v.smooth(f(50., 1.2), 1. / 60., &settings);
        let old = v.frame.unwrap();
        assert!((0.0..50.0).contains(&old.center.x));
        v.smooth(f(1050., 2.), 1. / 60., &settings);
        let new = v.frame.unwrap();
        assert!(new.center.x - old.center.x <= 105.01 && new.zoom > old.zoom && new.zoom < 2.);
    }
}
