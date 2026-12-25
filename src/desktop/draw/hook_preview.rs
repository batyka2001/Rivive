//! Hook lines show the active aim, or the aim bit and angle received
//! for other players. Only the server determines the result of a real hook.
use super::*;

pub(super) struct Overlay<'a> {
    app: &'a App,
    client: &'a Client,
    view: View,
    local: Option<i32>,
    playback: bool,
}
fn unpack(n: u32, alpha: bool) -> Color {
    let byte = |shift: u32| ((n >> shift) & 255) as f32 / 255.;
    skin::hsl(byte(16), byte(8), byte(0)).with_alpha(if alpha { byte(24) } else { 1. })
}
fn visible(mode: i32, pressed: bool) -> bool {
    mode == 2 || mode == 1 && pressed
}
fn trim(start: Vec2, end: Vec2, radius: f32) -> Vec2 {
    let ray = end - start;
    end - ray.normalize_or_zero() * radius.min(ray.length())
}
impl<'a> Overlay<'a> {
    pub(super) fn new(app: &'a App, client: &'a Client, view: View) -> Option<Self> {
        let o = &app.hud.plates;
        if o.cl_hook_coll_alpha == 0
            || o.cl_show_hook_coll_own == 0 && o.cl_show_hook_coll_other == 0
            || !client.hook_preview_allowed()
        {
            return None;
        }
        Some(Self {
            app,
            client,
            view,
            local: client.snapshot()?.local_id(),
            playback: client.playback().is_some(),
        })
    }
    pub(super) fn draw(
        &self,
        canvas: &Canvas,
        id: i32,
        pose: rivive::RenderPose,
        flags: i32,
        alpha: f32,
        partner: bool,
    ) {
        let opt = &self.app.hud.plates;
        let mine = Some(id) == self.local;
        if self.app.exporting && !mine && opt.cl_video_show_hook_coll_other == 0 {
            return;
        }
        let (mode, width) = if mine {
            (opt.cl_show_hook_coll_own, opt.cl_hook_coll_size)
        } else {
            (opt.cl_show_hook_coll_other, opt.cl_hook_coll_size_other)
        };
        let input = if self.playback {
            None
        } else if mine {
            Some(&self.app.controls.input)
        } else if partner {
            self.app.dummy.as_ref().map(|d| &d.other.input)
        } else {
            None
        };
        let pressed = input.map_or(flags & 16 != 0, |i| i.show_hook);
        if !visible(mode, pressed) {
            return;
        }
        let target = input.map_or_else(
            || {
                (Vec2::from_angle(pose.angle) * 1_000_000.)
                    .round()
                    .as_ivec2()
                    .to_array()
            },
            |i| i.target,
        );
        let Some(path) =
            self.client
                .hook_path_for(id, pose.position.map(|x| x.round() as i32), target)
        else {
            return;
        };
        let colors = self.app.hud.packed_colors;
        let alpha = alpha * opt.cl_hook_coll_alpha as f32 / 100.;
        let index = if path.uncertain || path.player.is_some() {
            2
        } else {
            usize::from(path.attached)
        };
        let mut color = unpack(colors[index], false).with_alpha(alpha);
        if path.uncertain ^ (mode == 2 && pressed) {
            for c in &mut color.0[..3] {
                *c = 1. - *c;
            }
        }
        let thickness = if width == 0 {
            1.
        } else {
            let base = View::new(Vec2::ZERO, 1., self.view.half * 2.).scale;
            (1. + (width - 1) as f32 * 0.5) * base
        };
        let draw = |a: Vec2, b: Vec2, c| {
            let a = self.view.screen(a);
            let b = self.view.screen(b);
            canvas.draw_line(a.x, a.y, b.x, b.y, thickness, c);
        };
        let len = path.segments.len();
        for (i, [a, b]) in path.segments.into_iter().enumerate() {
            let a = Vec2::from(a);
            let mut b = Vec2::from(b);
            if i + 1 == len && path.player.is_some() {
                b = trim(a, b, 20.3);
            }
            draw(a, b, color);
        }
        if let Some([a, b]) = path.tip {
            let tip = unpack(colors[3], true);
            if tip.0[3] > 0. {
                draw(a.into(), b.into(), tip.with_alpha(alpha * tip.0[3]));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn line_modes_packed_colors_and_clipping() {
        for (i, pair) in [[false, false], [false, true], [true, true]]
            .into_iter()
            .enumerate()
        {
            assert_eq!([visible(i as i32, false), visible(i as i32, true)], pair);
        }
        assert_eq!(unpack(0x0000ff00, false).0, [0., 0., 0., 1.]);
        assert_eq!(unpack(0x0000ffff, true).0, [1., 1., 1., 0.]);
        assert_eq!(unpack(0x80000000, true).0[3], 128. / 255.);
        assert_eq!(trim(Vec2::ZERO, vec2(100., 0.), 20.), vec2(80., 0.));
        assert_eq!(trim(Vec2::ZERO, vec2(2., 0.), 20.), Vec2::ZERO);
    }
}
