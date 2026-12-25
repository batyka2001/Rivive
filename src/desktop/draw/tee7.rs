//! Sprite layout from datasrc/seven/content.py, draw order from RenderTee7.
use super::*;
use chrono::Datelike;
use rivive::Skin7;
use std::{cell::OnceCell, f32::consts::TAU};

mod local;
enum Source {
    Builtin(&'static [u8]),
    Local(image::RgbaImage),
}
struct Part {
    source: Source,
    texture: [OnceCell<Option<Texture>>; 2],
    blood: OnceCell<Color>,
}
impl Part {
    fn new(source: Source) -> Self {
        Self {
            source,
            texture: Default::default(),
            blood: Default::default(),
        }
    }
}
pub(super) struct Textures {
    parts: [HashMap<String, Part>; 6],
    hat: Option<Texture>,
    bot: Texture,
}
impl Textures {
    fn bundled() -> [HashMap<String, Part>; 6] {
        let mut parts: [HashMap<_, _>; 6] = Default::default();
        for &(category, name, png) in assets::SKINS7 {
            let index = Skin7::NAMES.iter().position(|&p| p == category).unwrap();
            parts[index].insert(name.to_owned(), Part::new(Source::Builtin(png)));
        }
        parts
    }
    pub(super) fn new(canvas: &Canvas) -> Result<Self> {
        let parts = Self::bundled();
        let now = chrono::Local::now();
        let hat = if now.month() == 12 && (24..=26).contains(&now.day()) {
            Some(canvas.png(include_bytes!("../../../assets/skins7/xmas_hat.png"))?)
        } else {
            None
        };
        Ok(Self {
            parts,
            hat,
            bot: canvas.png(include_bytes!("../../../assets/skins7/bot.png"))?,
        })
    }
    // Never use a remote filename as a path. Decode each used part and
    // color mode once, independently of how many players share it.
    fn part(&self, canvas: &Canvas, look: &Native<'_>, index: usize) -> Option<(&Texture, Color)> {
        let skin = look.skin;
        let name = skin.parts[index].as_str();
        let allowed = !(name.starts_with("x_") && !look.special
            || index == 5 && look.team.is_some() && matches!(name, "negative" | "colorable"));
        let set = &self.parts[index];
        let part = set
            .get(if allowed { name } else { "" })
            .or_else(|| set.get(Skin7::DEFAULTS[index]))?;
        let recolor = skin.custom[index] || look.team.is_some();
        let texture = part.texture[usize::from(recolor)]
            .get_or_init(|| {
                let mut pixels = match &part.source {
                    Source::Builtin(png) => {
                        image::load_from_memory_with_format(png, image::ImageFormat::Png)
                            .ok()?
                            .into_rgba8()
                    }
                    Source::Local(pixels) => pixels.clone(),
                };
                if index == 0 {
                    part.blood.get_or_init(|| blood_color(&pixels));
                }
                if recolor {
                    for p in pixels.pixels_mut() {
                        let l = (0.2126 * p[0] as f32 + 0.7152 * p[1] as f32 + 0.0722 * p[2] as f32)
                            as u8;
                        p.0[..3].fill(l);
                    }
                }
                Some(
                    canvas
                        .gpu
                        .texture(pixels.width(), pixels.height(), Some(&pixels), false),
                )
            })
            .as_ref()?;
        Some((texture, part_color(skin, index, look.team, look.alpha)))
    }
}

// CSkins7::DetermineBloodColor uses the filled body in the top right cell.
fn blood_color(pixels: &image::RgbaImage) -> Color {
    let mut sum = [0u64; 3];
    for y in 0..pixels.height() / 2 {
        for x in pixels.width() / 2..pixels.width() {
            let p = pixels.get_pixel(x, y);
            if p[3] > 128 {
                for i in 0..3 {
                    sum[i] += u64::from(p[i]);
                }
            }
        }
    }
    let [r, g, b] = sum.map(|v| v as f32);
    let len = (r * r + g * g + b * b).sqrt();
    if len == 0. {
        WHITE
    } else {
        Color([r / len, g / len, b / len, 1.])
    }
}

fn part_color(skin: &Skin7, index: usize, team: Option<i32>, alpha: f32) -> Color {
    let packed = skin.colors[index];
    let component = |shift: u32| (packed >> shift) & 255;
    let (h, s, l) = if let Some(team) = team {
        let (h, s, l) = match team {
            0 => (0, 255, 107),
            1 => (155, 255, 107),
            _ => (196, 195, 78),
        };
        let mix = |v: i32, shift: u32| -> i32 {
            (4 * v
                + if skin.custom[index] {
                    component(shift)
                } else {
                    255
                })
                / 5
        };
        (h, mix(s, 8).clamp(160, 255), mix(l, 0).clamp(0, 200))
    } else if !skin.custom[index] {
        return WHITE.with_alpha(alpha);
    } else {
        (component(16), component(8), component(0))
    };
    let mut tint = skin::hsl(
        h as f32 / 255.,
        s as f32 / 255.,
        (61. + 194. * l as f32 / 255.) / 255.,
    );
    // CSkins7::GetTeamColor builds a 24-bit color even for markings.
    let opacity = if index == 1 && team.is_some() {
        0.
    } else if index == 1 && skin.custom[index] {
        component(24) as f32 / 255.
    } else {
        1.
    };
    for channel in &mut tint.0[..3] {
        *channel *= opacity;
    }
    tint.with_alpha(alpha * opacity)
}

#[derive(Clone, Copy)]
pub(super) struct Native<'a> {
    skin: &'a Skin7,
    team: Option<i32>,
    bot: Option<Color>,
    hat: Option<usize>,
    special: bool,
    alpha: f32,
}
pub(super) enum Appearance<'a> {
    Legacy(String, Option<[i32; 2]>, f32),
    Seven(Native<'a>),
}
impl<'a> Appearance<'a> {
    pub(super) fn player(s: &'a Snapshot, id: i32, alpha: f32, ninja: bool) -> Self {
        let Some((skin, flags)) = s.appearance7(id) else {
            return if ninja {
                Self::Legacy("x_ninja".into(), None, alpha)
            } else {
                Self::Legacy(s.skin(id), s.colors(id), alpha)
            };
        };
        const BOT: [u32; 12] = [
            0xff0000, 0xff6600, 0x4d9f45, 0xd59e29, 0x9fd3a9, 0xbdd85e, 0xc07f94, 0xc3a267,
            0xf8a83b, 0xcce2bf, 0xe6b498, 0x74c7a3,
        ];
        let skin = if ninja {
            Skin7::preset("x_ninja").unwrap_or(skin)
        } else {
            skin
        };
        let team = s
            .get(6, 0)
            .filter(|v| v[0] & 1 != 0)
            .and_then(|_| s.get(PLAYER_INFO, id))
            .map(|p| p[2]);
        let side = skin.parts[0] != "standard" || skin.parts[2] == "twinbopp";
        Self::Seven(Native {
            skin,
            team,
            alpha,
            special: ninja,
            bot: (flags & 64 != 0)
                .then(|| Color::from_hex(BOT[id as usize % BOT.len()]).with_alpha(alpha)),
            hat: Some(usize::from(side) * 2 + (id as usize & 1)),
        })
    }
}

fn cell(sheet: &Texture, grid: [usize; 2], index: usize) -> Rect {
    let size = sheet.size / vec2(grid[0] as f32, grid[1] as f32);
    Rect::new(
        (index % grid[0]) as f32 * size.x,
        (index / grid[0]) as f32 * size.y,
        size.x,
        size.y,
    )
}

impl Renderer {
    pub(super) fn blood7(&self, s: &Snapshot, id: i32) -> Option<Color> {
        s.appearance7(id)?;
        let Appearance::Seven(look) = Appearance::player(s, id, 1., false) else {
            return None;
        };
        if look.skin.custom[0] {
            return Some(part_color(look.skin, 0, look.team, 1.));
        }
        let bodies = &self.parts.parts[0];
        let part = bodies
            .get(look.skin.parts[0].as_str())
            .or_else(|| bodies.get("standard"))?;
        if part.blood.get().is_none() {
            self.parts.part(&self.canvas, &look, 0)?;
        }
        part.blood.get().copied()
    }
    pub(in crate::desktop) fn team_preview7(&self, skin: &Skin7, pos: Vec2, z: f32, team: i32) {
        self.native_tee(
            &Native {
                skin,
                alpha: 1.,
                special: false,
                team: Some(team),
                bot: None,
                hat: None,
            },
            pos,
            z,
            if team == 0 { 0. } else { TAU / 2. },
            Stance::default(),
            0,
        );
    }

    pub(in crate::desktop) fn player_tee(
        &self,
        (s, id, alpha): (&Snapshot, i32, f32),
        pos: Vec2,
        z: f32,
        angle: f32,
        stance: Stance,
        emote: i32,
    ) {
        self.draw_player(
            &Appearance::player(s, id, alpha, false),
            pos,
            z,
            angle,
            stance,
            emote,
        );
    }
    pub(in crate::desktop) fn preview7(
        &self,
        skin: &Skin7,
        pos: Vec2,
        z: f32,
        angle: f32,
        emote: i32,
    ) {
        self.native_tee(
            &Native {
                skin,
                alpha: 1.,
                special: false,
                team: None,
                bot: None,
                hat: None,
            },
            pos,
            z,
            angle,
            Stance::default(),
            emote,
        );
    }
    pub(super) fn draw_player(
        &self,
        style: &Appearance<'_>,
        p: Vec2,
        z: f32,
        angle: f32,
        stance: Stance,
        emote: i32,
    ) {
        match style {
            Appearance::Legacy(s, c, a) => self.tee((s, *c, *a), p, z, angle, stance, emote),
            Appearance::Seven(look) => self.native_tee(look, p, z, angle, stance, emote),
        }
    }
    pub(super) fn hand7(&self, style: &Appearance<'_>, pos: Vec2, z: f32, angle: f32) {
        if let Appearance::Seven(look) = style
            && let Some((sheet, color)) = self.parts.part(&self.canvas, look, 3)
        {
            for index in [1, 0] {
                self.canvas.sprite(
                    sheet,
                    cell(sheet, [2, 1], index),
                    pos,
                    Vec2::splat(30. * z),
                    angle,
                    false,
                    color,
                );
            }
        }
    }
    fn native_tee(
        &self,
        look: &Native<'_>,
        p: Vec2,
        z: f32,
        angle: f32,
        stance: Stance,
        emote: i32,
    ) {
        let c = &self.canvas;
        let part = |i| self.parts.part(c, look, i);
        let Some((body, tint)) = part(0) else { return };
        let feet = part(4);
        let decor = part(2);
        let pos = p + stance.body * z;
        let base = 64. * z;
        let size = Vec2::splat(base);
        let white = WHITE.with_alpha(look.alpha);
        for outline in [true, false] {
            let foot = |[x, y, turns]: [f32; 3]| {
                if let Some((sheet, mut color)) = feet {
                    if outline {
                        color = white;
                    } else if stance.dark {
                        for v in &mut color.0[..3] {
                            *v *= 0.5;
                        }
                    }
                    c.sprite(
                        sheet,
                        cell(sheet, [2, 1], usize::from(outline)),
                        p + vec2(x, y) * z,
                        Vec2::splat(base / 2.1),
                        turns * TAU,
                        false,
                        color,
                    );
                }
            };
            foot(stance.feet[0]);
            if !outline && let Some(color) = look.bot {
                for (i, tint) in [(2, white), (1, white), (0, color)] {
                    c.sprite(
                        &self.parts.bot,
                        Rect::new(i as f32 * 128., 0., 128., 128.),
                        pos + vec2(2. / 3., -16. + 2. / 3.) * z,
                        size,
                        0.,
                        false,
                        tint,
                    );
                }
            }
            if let Some((sheet, color)) = decor {
                c.sprite(
                    sheet,
                    cell(sheet, [2, 1], usize::from(outline)),
                    pos,
                    size,
                    0.,
                    false,
                    color,
                );
            }
            c.sprite(
                body,
                cell(body, [2, 2], usize::from(!outline)),
                pos,
                size,
                0.,
                false,
                if outline { white } else { tint },
            );
            if !outline {
                if let Some((mark, color)) = part(1) {
                    c.sprite(mark, cell(mark, [1, 1], 0), pos, size, 0., false, color);
                }
                for index in [2, 3] {
                    c.sprite(body, cell(body, [2, 2], index), pos, size, 0., false, white);
                }
                let dir = Vec2::from_angle(angle);
                if let Some((eyes, color)) = part(5) {
                    let emote = if look.bot.is_some() { 3 } else { emote };
                    let idx = match emote {
                        1 => 2,
                        2 => 3,
                        3 => 4,
                        4 => 1,
                        _ => 0,
                    };
                    let offset = vec2(dir.x * 0.125, -0.05 + dir.y * 0.1);
                    c.sprite(
                        eyes,
                        cell(eyes, [2, 4], idx),
                        pos + offset * base,
                        vec2(0.60, if emote == 5 { 0.075 } else { 0.30 }) * base,
                        0.,
                        false,
                        look.bot.unwrap_or(color),
                    );
                }
                if let (Some(hat), Some(i)) = (&self.parts.hat, look.hat) {
                    c.sprite(
                        hat,
                        cell(hat, [1, 4], i),
                        pos,
                        vec2(if dir.x < 0. { -base } else { base }, base),
                        0.,
                        false,
                        white,
                    );
                }
            }
            foot(stance.feet[1]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blood_uses_only_opaque_body_pixels() {
        let mut pixels = image::RgbaImage::from_pixel(4, 4, image::Rgba([0, 255, 0, 255]));
        for (i, p) in [
            [30, 0, 0, 129],
            [0, 255, 0, 128],
            [0, 0, 40, 255],
            [0, 255, 0, 0],
        ]
        .into_iter()
        .enumerate()
        {
            pixels.put_pixel(2 + i as u32 % 2, i as u32 / 2, image::Rgba(p));
        }
        assert_eq!(blood_color(&pixels).0, [0.6, 0., 0.8, 1.]);
    }
    #[test]
    fn team_skin_forces_team_hue_and_hides_marking() {
        let mut s = Skin7::preset("fox").unwrap().clone();
        s.custom[1] = true;
        s.colors[1] = 0x7f123456;
        assert_eq!(part_color(&s, 1, None, 1.).0[3], 127. / 255.);
        for team in [0, 1] {
            assert_eq!(part_color(&s, 1, Some(team), 1.).0, [0.; 4]);
            let [r, _, b, a] = part_color(&s, 0, Some(team), 0.7).0;
            assert_eq!(r > b, team == 0);
            assert_eq!(a, 0.7);
        }
    }
}
