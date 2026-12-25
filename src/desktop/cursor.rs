//! The world camera zooms, the local cursor is drawn on the unzoomed HUD.
//! The practice message must point at the same map pixel as the crosshair.
use super::*;
use anyhow::ensure;
use rivive::snapshot::{CHARACTER, DDNET_PLAYER, Snapshot};
use std::collections::VecDeque;

impl App {
    pub(super) fn cursor_screen(&self) -> Vec2 {
        let motion = &self.controls.motion;
        let delta = motion.goal - motion.offset;
        let offset = motion.offset + delta * (1. - 1. / self.view_zoom());
        self.keys
            .screen_pointer(View::new(Vec2::ZERO, 1., self.keys.size).scale, offset)
    }
    fn cursor_world(&self, now: Instant) -> Result<Vec2> {
        let tr = language(self.ru);
        ensure!(
            self.client.is_some(),
            "{}",
            tr("Not connected", "Нет подключения")
        );
        let c = self.active_client();
        ensure!(
            c.state() == State::Online && c.playback().is_none(),
            "{}",
            tr("Not online", "Нет подключения к игре")
        );
        let s = c.snapshot().context("Waiting for snapshot")?;
        let center = self.controls.center(c, now);
        if s.spectating() || s.spectator_view().is_some() {
            return Ok(center);
        }
        ensure!(
            s.local_id().and_then(|id| s.get(CHARACTER, id)).is_some(),
            "{}",
            tr("No active character", "Персонаж отсутствует")
        );
        let view = View::new(center, self.view_zoom(), self.keys.size);
        Ok(center + (self.cursor_screen() - view.half) / view.scale)
    }
    pub(super) fn teleport_to_cursor(&mut self, partner: bool) -> Result<()> {
        let tr = language(self.ru);
        let point = self.cursor_world(Instant::now())?;
        ensure!(point.is_finite(), "Invalid cursor position");
        let dummy_active = self.dummy.as_ref().is_some_and(|d| d.active);
        let sender = if dummy_active != partner {
            &mut self
                .dummy
                .as_mut()
                .context(tr("Dummy is not connected", "Dummy не подключён"))?
                .client
        } else {
            self.client.as_mut().context("Not connected")?
        };
        sender.practice_teleport(point.round().as_ivec2().to_array())
    }
}

// CGameClient::UpdateCursorInfo keeps eight distinct samples and evaluates
// the quadratic through two earlier samples and the next one.
#[derive(Default)]
pub(super) struct Samples {
    owner: Option<i32>,
    targets: VecDeque<(f64, Vec2)>,
}
impl Samples {
    fn sample(&mut self, owner: i32, tick: i32, time: f64, target: Vec2) -> Vec2 {
        const REST: f64 = 3.;
        let tick = f64::from(tick);
        if self.owner != Some(owner)
            || self
                .targets
                .back()
                .is_some_and(|&(t, _)| tick < t || tick - t > 25.)
        {
            self.targets.clear();
            self.owner = Some(owner);
        }
        if let Some((at, last)) = self.targets.back_mut()
            && *at == tick
        {
            *last = target;
        } else if self
            .targets
            .back()
            .is_none_or(|&(at, last)| last != target || at + REST < tick)
        {
            if self.targets.len() == 8 {
                self.targets.pop_front();
            }
            self.targets.push_back((tick, target));
        }
        if self.targets.len() == 1 {
            return target;
        }
        let display = time - 4.25;
        let next = self.targets.partition_point(|(at, _)| *at <= display) as i32;
        let last = self.targets.len() as i32 - 1;
        let window = [-2, -1, 0].map(|offset| {
            let i = next + offset;
            let (at, p) = self.targets[i.clamp(0, last) as usize];
            let padding = if i < 0 {
                offset
            } else if i > last {
                offset + 1
            } else {
                0
            };
            (at + REST * f64::from(padding), p)
        });
        let mut out = Vec2::ZERO;
        for (i, (at, mut p)) in window.into_iter().enumerate() {
            for (j, (other, _)) in window.into_iter().enumerate() {
                if i != j {
                    p *= ((display - other) / (at - other)) as f32;
                }
            }
            out += p;
        }
        out
    }

    pub fn follow(
        &mut self,
        app: &App,
        c: &Client,
        s: &Snapshot,
        view: View,
        now: Instant,
    ) -> Option<(i32, Vec2, f32)> {
        let controls = &app.controls;
        let demo = c.playback();
        let id = controls.current_id(c, s);
        let id = if demo.is_some()
            && id < 0
            && controls.camera.is_none()
            && controls.demo_target.is_none()
        {
            s.spectator_view()
                .map(|(i, _)| i)
                .or(s.local_id())
                .unwrap_or(-1)
        } else {
            id
        };
        let selection = || {
            if app.keys.camera.cl_spec_cursor == 0
                || !(0..128).contains(&id)
                || controls.multi.count() > 0
                || controls.spec_lock
                || s.extended_get(DDNET_PLAYER, id)
                    .and_then(|v| v.first())
                    .is_some_and(|f| f & 2 != 0)
            {
                return None;
            }
            Some((
                s.get(CHARACTER, id)?[19],
                c.cursor_target(id)?,
                c.render_pose(id, now)?.position,
            ))
        };
        let Some((weapon, aim, pos)) = selection() else {
            self.owner = None;
            return None;
        };
        let aim = if demo.is_some_and(|p| p.paused) {
            self.owner = None;
            Vec2::from(aim)
        } else {
            self.sample(id, s.tick, c.render_tick(now), Vec2::from(aim))
        };
        let camera = s.camera_info();
        let [zoom, dead, follow] = camera.unwrap_or([1000, 0, 0]);
        let offset = camera::follow_offset(aim, dead, follow);
        let zoom = if app.keys.camera.cl_spec_auto_sync != 0
            && !controls.manual_zoom
            && demo.is_none()
            && camera.is_some()
        {
            app.view_zoom()
        } else {
            zoom as f32 / 1000.
        };
        let target = Vec2::from(pos) + offset + (aim - offset) * zoom;
        let (screen, alpha) = project(view, target);
        Some((weapon, screen, alpha))
    }
}

fn project(view: View, target: Vec2) -> (Vec2, f32) {
    let v = view.screen(target) - view.half;
    let extent = (view.half - Vec2::splat(18.)).max(Vec2::ONE);
    let factor = (v.abs() / extent).max_element().max(1.);
    (view.half + v / factor, if factor > 1. { 0.5 } else { 1. })
}

#[cfg(test)]
mod tests;
