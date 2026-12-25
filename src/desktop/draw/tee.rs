//! 0.6 animation sequences from the provided DDNet datasrc/content.py.
//! Each sequence is sampled by distance, in fifths of a walk or run cycle.
use super::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};
type Frames = [[[f32; 3]; 6]; 3];
const WALK: Frames = [
    [
        [0.0, 0.0, 0.0],
        [0.0, -1.0, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, -1.0, 0.0],
        [0.0, 0.0, 0.0],
    ],
    [
        [8.0, 0.0, 0.0],
        [-8.0, 0.0, 0.0],
        [-10.0, -4.0, 0.2],
        [-8.0, -8.0, 0.3],
        [4.0, -4.0, -0.2],
        [8.0, 0.0, 0.0],
    ],
    [
        [-10.0, -4.0, 0.2],
        [-8.0, -8.0, 0.3],
        [4.0, -4.0, -0.2],
        [8.0, 0.0, 0.0],
        [8.0, 0.0, 0.0],
        [-10.0, -4.0, 0.2],
    ],
];
const RUN_RIGHT: Frames = [
    [
        [0.0, -1.0, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, -1.0, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, -1.0, 0.0],
    ],
    [
        [-18.0, -8.0, 0.27],
        [0.0, -8.0, 0.2],
        [13.0, -4.5, -0.05],
        [7.0, 0.0, 0.0],
        [-6.0, 0.0, 0.0],
        [-18.0, -8.0, 0.27],
    ],
    [
        [11.0, -2.5, -0.05],
        [-3.0, 0.0, 0.0],
        [-18.0, -8.0, 0.27],
        [-11.0, -8.0, 0.3],
        [14.0, -5.0, -0.1],
        [11.0, -2.5, -0.05],
    ],
];
const RUN_LEFT: Frames = [
    [
        [0.0, -1.0, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, -1.0, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, -1.0, 0.0],
    ],
    [
        [18.0, -8.0, -0.27],
        [6.0, 0.0, 0.0],
        [-7.0, 0.0, 0.0],
        [-13.0, -4.5, 0.05],
        [0.0, -8.0, -0.2],
        [18.0, -8.0, -0.27],
    ],
    [
        [-11.0, -2.5, 0.05],
        [-14.0, -5.0, 0.1],
        [11.0, -8.0, -0.3],
        [18.0, -8.0, -0.27],
        [3.0, 0.0, 0.0],
        [-11.0, -2.5, 0.05],
    ],
];
#[derive(Clone, Copy)]
pub(in crate::desktop) struct Stance {
    pub(super) body: Vec2,
    pub(super) feet: [[f32; 3]; 2],
    pub(super) dark: bool,
    fat: bool,
    sitting: bool,
}
impl Default for Stance {
    fn default() -> Self {
        Self {
            body: vec2(0., -4.),
            feet: [[-7., 10., 0.], [7., 10., 0.]],
            dark: false,
            fat: false,
            sitting: false,
        }
    }
}
impl Stance {
    pub(super) fn moving(x: f32, vx: i32, dir: i32, air: bool) -> Self {
        let mut out = Self::default();
        if air {
            out.feet = [[-3., 10., -0.1], [3., 10., -0.1]];
        } else if vx.unsigned_abs() > 1 && (dir == 0 || dir == vx.signum()) {
            let (seq, period) = if vx.unsigned_abs() < 5000 {
                (&WALK, 100.)
            } else if vx > 0 {
                (&RUN_RIGHT, 200.)
            } else {
                (&RUN_LEFT, 200.)
            };
            let t = x.rem_euclid(period) * 5. / period;
            let i = (t as usize).min(4);
            let f = t - i as f32;
            let sample = |part: usize| {
                let [a, b] = [seq[part][i], seq[part][i + 1]];
                std::array::from_fn::<_, 3, _>(|k| a[k] + (b[k] - a[k]) * f)
            };
            let [x, y, _] = sample(0);
            out.body += vec2(x, y);
            for (i, foot) in out.feet.iter_mut().enumerate() {
                *foot = sample(i + 1);
                foot[1] += 10.;
            }
        }
        out
    }
    pub(super) fn weapon_offset(self) -> Vec2 {
        if self.sitting {
            vec2(0., 3.)
        } else {
            Vec2::ZERO
        }
    }
    fn sit(&mut self, left: bool) {
        self.sitting = true;
        self.body.y += 3.;
        let side = if left { -1. } else { 1. };
        self.feet = [
            [12. * side, 10., -0.1 * side],
            [8. * side, 10., -0.1 * side],
        ];
    }
    pub(super) fn player(
        app: &App,
        c: &Client,
        pos: [f32; 2],
        ch: &[i32],
        inactive: bool,
        angle: f32,
    ) -> Self {
        let air = c.map.as_ref().is_some_and(|map| {
            let x = (pos[0].round() as i32 / 32).clamp(0, map.width as i32 - 1);
            let y = ((pos[1] + 16.).round() as i32 / 32).clamp(0, map.height as i32 - 1);
            !matches!(map.tile(x, y), 1 | 3)
        });
        let mut out = Self {
            dark: app.keys.camera.cl_airjumpindicator != 0 && ch[7] & 2 != 0,
            fat: app.keys.camera.cl_fat_skins != 0,
            ..Self::moving(pos[0], ch[3], ch[6], air)
        };
        if inactive && !air && ch[3].unsigned_abs() <= 1 {
            out.sit(angle.cos() < 0.);
        }
        out
    }
}
impl Renderer {
    pub(super) fn tee_sheet(&self, name: &str) -> &skin::Sheets {
        let name = if self.downloads.settings.allows(name) {
            name
        } else {
            "default"
        };
        let find = |key: &str| {
            self.local_skins
                .get(key)
                .or_else(|| self.skins.get(key))
                .or_else(|| self.downloads.lookup(key))
        };
        self.downloads
            .settings
            .prefixed(name)
            .as_deref()
            .and_then(find)
            .or_else(|| find(name))
            .unwrap_or_else(|| &self.skins["default"])
    }
    fn tee_material(
        &self,
        (name, colors, alpha): (&str, Option<[i32; 2]>, f32),
    ) -> (&Texture, Color, Color) {
        let sheet = self.tee_sheet(name);
        if let Some([body, feet]) = colors {
            (
                &sheet.custom,
                skin::tint(body).with_alpha(alpha),
                skin::tint(feet).with_alpha(alpha),
            )
        } else {
            (
                &sheet.original,
                WHITE.with_alpha(alpha),
                WHITE.with_alpha(alpha),
            )
        }
    }
    pub(in crate::desktop) fn tee(
        &self,
        style: (&str, Option<[i32; 2]>, f32),
        p: Vec2,
        z: f32,
        angle: f32,
        stance: Stance,
        emote: i32,
    ) {
        let (sheet, body_color, feet_color) = self.tee_material(style);
        let unit = sheet.width() / 8.;
        let src =
            |x: f32, y: f32, w: f32, h: f32| Rect::new(x * unit, y * unit, w * unit, h * unit);
        let direction = Vec2::from_angle(angle);
        let body = p + stance.body * z;
        for outline in [true, false] {
            let mut color = feet_color;
            if stance.dark && !outline {
                for c in &mut color.0[..3] {
                    *c *= 0.5;
                }
            }
            let foot = |[x, y, turns]: [f32; 3]| {
                self.canvas.sprite(
                    sheet,
                    src(6., if outline { 2. } else { 1. }, 2., 1.),
                    p + vec2(x, y) * z,
                    vec2(
                        if stance.sitting && direction.x < 0. {
                            -64.
                        } else {
                            64.
                        },
                        32.,
                    ) * z,
                    turns * TAU,
                    false,
                    color,
                )
            };
            foot(stance.feet[0]);
            self.canvas.sprite(
                sheet,
                src(if outline { 3. } else { 0. }, 0., 3., 3.),
                body,
                Vec2::splat(64. * z * if stance.fat { 1.3 } else { 1. }),
                0.,
                false,
                body_color,
            );
            if !outline {
                let eye = match emote {
                    1 => 4.,
                    2 => 5.,
                    3 => 7.,
                    4 => 3.,
                    _ => 2.,
                };
                let offset = vec2(direction.x * 0.125, -0.05 + direction.y * 0.1);
                for sign in [-1., 1.] {
                    let separation = sign * (0.075 - 0.01 * direction.x.abs());
                    let size = vec2(-sign * 0.4, if emote == 5 { 0.15 } else { 0.4 }) * 64. * z;
                    self.canvas.sprite(
                        sheet,
                        src(eye, 3., 1., 1.),
                        body + (offset + vec2(separation, 0.)) * 64. * z,
                        size,
                        0.,
                        false,
                        body_color,
                    );
                }
            }
            foot(stance.feet[1]);
        }
    }
    pub(super) fn hand(&self, style: &tee7::Appearance, p: Vec2, z: f32, dir: Vec2, weapon: i32) {
        let (x, y, rotation) = match weapon {
            -1 => (20., 0., -FRAC_PI_2),
            1 => (-15., 4., -3. * FRAC_PI_4),
            2 => (-5., 4., -FRAC_PI_2),
            3 => (-4., 7., -FRAC_PI_2),
            _ => return,
        };

        let side = if dir.x < 0. { -1. } else { 1. };
        let pos = p + (dir * (1. + x) + dir.perp() * (side * y)) * z;
        let rotation = dir.to_angle() + side * rotation;
        let tee7::Appearance::Legacy(name, colors, alpha) = style else {
            return self.hand7(style, pos, z, rotation);
        };
        let (sheet, tint, _) = self.tee_material((name, *colors, *alpha));
        let unit = sheet.width() / 8.;
        for index in [7., 6.] {
            self.canvas.sprite(
                sheet,
                Rect::new(index * unit, 0., unit, unit),
                pos,
                Vec2::splat(30. * z),
                rotation,
                false,
                tint,
            );
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_tee_keyframes_and_loop() {
        let a = Stance::moving(40., 100, 1, false);
        assert_eq!(a.feet, [[-10., 6., 0.2], [4., 6., -0.2]]);
        assert_eq!(Stance::moving(-60., 100, 1, false).feet, a.feet);
        assert_eq!(Stance::moving(0., 5000, 1, false).feet[0], [-18., 2., 0.27]);
        assert_eq!(
            Stance::moving(0., -5000, -1, false).feet[0],
            [18., 2., -0.27]
        );
        assert_eq!(Stance::moving(0., 100, -1, true).feet[1], [3., 10., -0.1]);
    }
}
