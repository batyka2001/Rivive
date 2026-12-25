//! A turret, a plasma bullet and an idle dragger all have zero-length
//! segments on the wire. Draw their heads even when there is no beam.
use super::*;

pub(super) fn blinking(tick: i32, kind: i32) -> bool {
    let tick = tick.rem_euclid(50);
    if kind == 3 {
        tick % 6 < 2
    } else {
        tick % 22 < 4
    }
}
impl Renderer {
    fn laser_head(&self, to: Vec2, z: f32, (outer, inner): (Color, Color), tick: f64) {
        let u = self.particles.width() / 8.;
        let src = Rect::new((2. + (tick as i32).rem_euclid(3) as f32) * u, 0., u, u);
        for (size, color) in [(24., outer), (20., inner)] {
            self.canvas.sprite(
                &self.particles,
                src,
                to,
                Vec2::splat(z * size),
                (tick.floor() % std::f64::consts::TAU) as f32,
                false,
                color,
            );
        }
    }
    fn laser_body(
        &self,
        [from, to]: [Vec2; 2],
        (outer, inner): (Color, Color),
        width: f32,
        z: f32,
        door: bool,
    ) {
        if width <= 0. || from == to {
            return;
        }
        let dir = (to - from).normalize_or_zero() * z;
        self.canvas
            .draw_line(from.x, from.y, to.x, to.y, 14. * width * z, outer);
        let a = if door { from } else { from + dir };
        let b = to - dir;
        if (b - a).dot(dir) > 0. {
            self.canvas
                .draw_line(a.x, a.y, b.x, b.y, 10. * width * z, inner);
        }
    }
    pub(super) fn rifle(
        &self,
        view: View,
        segment: [Vec2; 2],
        colors: (Color, Color),
        width: f32,
        tick: f64,
    ) {
        let [from, to] = segment.map(|p| view.screen(p));
        let margin = Vec2::splat(32. * view.scale);
        if colors.0.0[3] <= 0.
            || from.min(to).cmpgt(view.half * 2. + margin).any()
            || from.max(to).cmplt(-margin).any()
        {
            return;
        }
        self.laser_body([from, to], colors, width, view.scale, false);
        self.laser_head(to, view.scale, colors, tick);
    }

    pub(super) fn map_laser(
        &self,
        app: &App,
        view: View,
        id: i32,
        l: &[i32],
        now: Instant,
    ) -> bool {
        let Some(&kind @ 2..=6) = l.get(6) else {
            return false;
        };
        let c = app.active_client();
        let owner = l[5];
        let tick = c.render_tick(now);
        let subtype = l.get(8).copied().unwrap_or(0).max(0);
        let other = owner >= 0 && c.other_team(owner);
        let alpha = if other {
            app.keys.camera.cl_show_others_alpha as f32 / 100.
        } else {
            1.
        };
        let super_mode = c.super_mode();
        let predict = l.get(9).is_none_or(|flags| flags & 1 == 0);
        let inactive =
            predict && !super_mode && l.get(7).is_some_and(|&n| n > 0 && !c.switch_active(n));
        if alpha == 0. || inactive && blinking(tick as i32, kind) {
            return true;
        }
        let (outer, inner) = app.options.laser(kind, subtype);
        let outer = outer.with_alpha(alpha);
        let inner = inner.with_alpha(alpha);
        let z = view.scale;
        let mut from = view.screen(vec2(l[2] as f32, l[3] as f32));
        let mut to = view.screen(vec2(l[0] as f32, l[1] as f32));
        if kind == 2 && predict && (inactive || super_mode) {
            from = to;
        }
        if kind == 3
            && predict
            && let Some([pivot, tip]) = c.render_freeze_laser(id, now)
        {
            to = view.screen(pivot.into());
            from = if !inactive {
                view.screen(tip.into())
            } else {
                to
            };
        }
        if kind == 4
            && predict
            && owner >= 0
            && let Some(pose) = c.render_pose(owner, now)
        {
            to = view.screen(pose.position.into());
        }
        if kind == 6 && !other && predict {
            let Some(pos) = c.render_plasma(id, [l[0] as f32, l[1] as f32], now) else {
                return true;
            };
            to = view.screen(pos.into());
        }
        let margin = Vec2::splat(z * 32.);
        if from.min(to).cmpgt(view.half * 2. + margin).any() || from.max(to).cmplt(-margin).any() {
            return true;
        }
        let len = (to - from).length() / z;
        if matches!(kind, 2..=4) && len > 0. {
            let fade = if kind == 4 {
                1. - (len.sqrt() / 5.).clamp(1., 5.) / 7.5
            } else if kind == 2 {
                1. - 1. / 7.5
            } else {
                1.
            };
            self.laser_body([from, to], (outer, inner), fade, z, kind == 2);
        }
        let spin = (tick % std::f64::consts::TAU) as f32;
        match kind {
            2 => {
                for (radius, color) in [(8., outer), (6., inner)] {
                    let r = radius * z;
                    self.canvas
                        .draw_rectangle(to.x - r, to.y - r, 2. * r, 2. * r, color);
                }
            }
            4 => {
                let speed = 1. + 4. * ((subtype >> 1) % 3) as f32;
                let angle = spin * speed * if subtype & 1 == 0 { 1. } else { -1. };
                let pulley = |pos, scale, rotation, color| {
                    self.canvas.sprite(
                        &self.extras,
                        game_rect(4, 0, 1, 1),
                        pos,
                        Vec2::splat(14.142 * z * scale),
                        rotation,
                        false,
                        color,
                    )
                };
                let orbs = [0., 1., 2.].map(|i| {
                    let a = angle + i * std::f32::consts::TAU / 3.;
                    (from + Vec2::from_angle(a) * 10. * z, a)
                });
                for (scale, color) in [(1., outer), (0.8, inner)] {
                    if len > 0. {
                        pulley(from, scale, 0., color);
                    }
                    for (pos, a) in orbs {
                        pulley(pos, scale - 0.25, a, color);
                    }
                }
            }
            3 => {
                let pulse = 1.2 + 0.1 * ((tick * 0.5).sin() as f32);
                for (x, scale, tint) in [(6, 1.2, outer), (0, 1., WHITE.with_alpha(alpha))] {
                    self.canvas.sprite(
                        &self.extras,
                        game_rect(x, 0, 2, 2),
                        to,
                        Vec2::splat(24. * pulse * scale * z),
                        (to - from).to_angle(),
                        false,
                        tint,
                    );
                }
            }
            _ => self.laser_head(to, z, (outer, inner), tick),
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn switch_blink_matches_game_tick_phase() {
        for kind in [0, 2, 4, 5] {
            for tick in 0..150 {
                assert_eq!(blinking(tick, kind), tick % 50 % 22 < 4);
            }
        }
        for tick in 0..150 {
            assert_eq!(blinking(tick, 3), tick % 50 % 6 < 2);
        }
    }
}
