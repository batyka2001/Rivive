pub(super) mod online;
impl App {
    pub(super) fn use_skin7(&self) -> bool {
        if self.client.is_some() {
            self.config.sixup
        } else {
            self.address.trim().starts_with("tw-0.7+udp://")
        }
    }
}

mod seven;
use super::{
    assets::SKINS,
    ui::{MINT, MUTED, button, center, fit, text},
    *,
};
use anyhow::ensure;
use std::{fs, io::Cursor, path::Path};

const MAX_CUSTOM: usize = 64;
pub(super) fn names() -> Vec<String> {
    SKINS.iter().map(|(name, _)| name.to_string()).collect()
}
fn decode(data: &[u8]) -> Result<image::RgbaImage> {
    ensure!(data.len() <= 4 * 1024 * 1024, "skin file too large");
    let mut reader = image::io::Reader::with_format(Cursor::new(data), image::ImageFormat::Png);
    let mut limits = image::io::Limits::default();
    limits.max_image_width = Some(2048);
    limits.max_image_height = Some(1024);
    limits.max_alloc = Some(32 * 1024 * 1024);
    reader.limits(limits);
    let pixels = reader.decode()?.into_rgba8();
    let w = pixels.width();
    ensure!(
        w >= 8 && w.is_multiple_of(8) && w == 2 * pixels.height(),
        "expected a 2:1 tee skin with an 8 × 4 grid"
    );
    Ok(if w > 512 {
        image::imageops::resize(&pixels, 512, 256, image::imageops::FilterType::Triangle)
    } else {
        pixels
    })
}
fn custom(dir: &Path) -> Result<Vec<(String, image::RgbaImage)>> {
    if !dir.is_dir() {
        return Ok(vec![]);
    }
    let mut files = Vec::new();
    for file in fs::read_dir(dir)?.flatten().take(10000) {
        let path = file.path();
        if !path
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("png"))
            || !file.file_type().is_ok_and(|t| t.is_file())
            || !file.metadata().is_ok_and(|m| m.len() <= 4 * 1024 * 1024)
        {
            continue;
        }
        let Some(name) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        if name.trim().is_empty()
            || name.len() >= 24
            || name.contains(['/', '\\'])
            || name.chars().any(char::is_control)
        {
            continue;
        }
        files.push((name.to_owned(), path));
    }
    files.sort();
    let mut result = Vec::new();
    for (name, path) in files.into_iter().take(256) {
        if let Ok(bytes) = fs::read(path)
            && let Ok(pixels) = decode(&bytes)
        {
            result.push((name, pixels));
            if result.len() == MAX_CUSTOM {
                break;
            }
        }
    }
    Ok(result)
}
impl Renderer {
    pub fn load_custom(&mut self, app: &mut App) {
        app.reload_skins = false;
        self.reload_parts7(app);
        if let Some(picker) = &mut app.skin_picker {
            picker.native.refresh();
        }
        self.downloads.reset(&app.skin_settings);
        let result = demos::directory().and_then(|dir| custom(&dir.with_file_name("skins")));
        match result {
            Ok(files) => {
                self.local_skins.clear();
                app.skin_names = names();
                for (name, pixels) in files {
                    if !app.skin_names.contains(&name) {
                        app.skin_names.push(name.clone());
                    }
                    self.local_skins
                        .insert(name, Sheets::from_pixels(&self.canvas, pixels));
                }
                app.skin_names.sort_by_cached_key(|s| s.to_lowercase());
                if let Some(picker) = &mut app.skin_picker {
                    picker.reset = true;
                }
            }
            Err(e) => app.console.error(format!("Skins · {e}")),
        }
    }
}

/// DDNet 0.6 skin colors are packed HSL, with lightness remapped to [0.5, 1].
pub(super) fn tint(packed: i32) -> Color {
    let component = |shift: u32| ((packed >> shift) & 255) as f32 / 255.;
    hsl(component(16), component(8), 0.5 + component(0) * 0.5)
}
pub(super) fn hsl(hue: f32, s: f32, l: f32) -> Color {
    let h = hue * 6.;
    let c = (1. - (2. * l - 1.).abs()) * s;
    let x = c * (1. - (h % 2. - 1.).abs());
    let m = l - 0.5 * c;
    let [r, g, b] = match h as i32 {
        0 | 6 => [c, x, 0.],
        1 => [x, c, 0.],
        2 => [0., c, x],
        3 => [0., x, c],
        4 => [x, 0., c],
        _ => [c, 0., x],
    };
    Color([r + m, g + m, b + m, 1.])
}
fn grayscale(pixels: &mut image::RgbaImage) {
    let mut frequency = [0usize; 256];
    let size = pixels.width() * 3 / 8;
    for (x, y, p) in pixels.enumerate_pixels_mut() {
        let gray =
            (0.2126 * f32::from(p[0]) + 0.7152 * f32::from(p[1]) + 0.0722 * f32::from(p[2])) as u8;
        p.0[..3].fill(gray);
        if x < size && y < size && p[3] > 128 {
            frequency[gray as usize] += 1;
        }
    }
    // Normalize only the body. Feet, eyes and outlines keep their luminance.
    let mut peak = 1;
    for i in 2..256 {
        if frequency[i] > frequency[peak] {
            peak = i;
        }
    }
    let peak = peak as f32;
    for y in 0..size.min(pixels.height()) {
        for x in 0..size {
            let p = pixels.get_pixel_mut(x, y);
            let v = f32::from(p[0]);
            let level = if v <= peak {
                v / peak * 192.
            } else {
                192. + (v - peak) / (255. - peak) * 63.
            };
            p.0[..3].fill(level as u8);
        }
    }
}
fn blood_color(pixels: &image::RgbaImage) -> Color {
    let size = pixels.width() * 3 / 8;
    let mut rgb = [0f32; 3];
    for (x, y, p) in pixels.enumerate_pixels() {
        if x < size && y < size && p[3] > 128 {
            for i in 0..3 {
                rgb[i] += p[i] as f32;
            }
        }
    }
    let length = rgb[0].hypot(rgb[1]).hypot(rgb[2]);
    if length == 0. {
        return WHITE;
    }
    Color([rgb[0] / length, rgb[1] / length, rgb[2] / length, 1.])
}
pub(super) struct Sheets {
    pub blood: Color,
    pub original: Texture,
    pub custom: Texture,
}
impl Sheets {
    pub fn load(canvas: &Canvas, data: &[u8]) -> Result<Self> {
        let pixels =
            image::load_from_memory_with_format(data, image::ImageFormat::Png)?.into_rgba8();
        Ok(Self::from_pixels(canvas, pixels))
    }
    fn from_pixels(canvas: &Canvas, mut pixels: image::RgbaImage) -> Self {
        let original = Self::texture(canvas, &pixels);
        let blood = blood_color(&pixels);
        grayscale(&mut pixels);
        Self {
            original,
            blood,
            custom: Self::texture(canvas, &pixels),
        }
    }
    fn texture(canvas: &Canvas, pixels: &image::RgbaImage) -> Texture {
        canvas
            .gpu
            .texture(pixels.width(), pixels.height(), Some(pixels), false)
    }
}
#[derive(Default)]
pub(super) struct Picker {
    seven: Option<bool>,
    native: seven::Editor,
    query: String,
    selected: bool,
    favorites: bool,
    cursor: usize,
    reset: bool,
    initialized: bool,
}
impl Picker {
    pub fn show(&mut self, renderer: &Renderer, app: &mut App, mouse: Vec2) -> bool {
        const COLUMNS: usize = 6;
        const PAGE: usize = COLUMNS * 3;
        let c = &renderer.canvas;
        let tr = language(app.ru);
        let k = &app.keys;
        c.rounded(Rect::new(56., 46., 912., 626.), 14., BLACK.with_alpha(0.73));
        text(c, tr("Skins", "Скины"), 83., 99., 31, WHITE);
        if self.native.modal(renderer, app, mouse) {
            return true;
        }
        let native = self.seven.get_or_insert(app.use_skin7());
        if button(
            k,
            c,
            Rect::new(216., 66., 163., 42.),
            if *native {
                "0.7  ⇄  0.6   F4"
            } else {
                "0.6  ⇄  0.7   F4"
            },
            mouse,
            false,
        ) || k.pressed(KeyCode::F4)
        {
            *native = !*native;
            self.initialized = false;
        }
        if button(
            k,
            c,
            Rect::new(789., 66., 151., 42.),
            tr("Back   Esc", "Назад   Esc"),
            mouse,
            false,
        ) || k.pressed(KeyCode::Escape)
        {
            return false;
        }
        if button(
            k,
            c,
            Rect::new(621., 66., 158., 42.),
            if *native {
                tr("Random   F5", "Случайно   F5")
            } else {
                tr("Refresh   F5", "Обновить   F5")
            },
            mouse,
            false,
        ) || k.pressed(KeyCode::F5)
        {
            if *native {
                self.native.randomize(app);
            } else {
                app.reload_skins = true;
            }
        }
        if button(
            k,
            c,
            Rect::new(389., 66., 222., 42.),
            if app.edit_dummy {
                "Dummy   F7"
            } else {
                tr("Main player   F7", "Основной   F7")
            },
            mouse,
            false,
        ) || k.pressed(KeyCode::F7)
        {
            app.edit_dummy = !app.edit_dummy;
            self.initialized = false;
        }
        if *native {
            return self.native.show(renderer, app, mouse);
        }
        let (current, colors) = if app.edit_dummy {
            (&mut app.config.dummy_skin, app.config.dummy_colors)
        } else {
            (&mut app.config.skin, app.config.colors)
        };
        if !self.initialized {
            self.query.clone_from(&app.skin_filter);
            self.selected = !self.query.is_empty();
        }
        let old = self.query.clone();
        k.edit(&mut self.query, 24, &mut self.selected);
        if self.query != old {
            app.skin_filter.clone_from(&self.query);
        }
        if button(
            k,
            c,
            Rect::new(676., 126., 264., 42.),
            if self.favorites {
                tr("Favorites   Tab", "Избранные   Tab")
            } else {
                tr("All skins   Tab", "Все скины   Tab")
            },
            mouse,
            false,
        ) || k.pressed(KeyCode::Tab)
        {
            self.favorites = !self.favorites;
            self.reset = true;
        }
        let selected = &mut app.config.join.eyes[usize::from(app.edit_dummy)];
        let profile = *selected;
        c.draw_rectangle(83., 126., 279., 42., WHITE.with_alpha(0.12));
        for eye in 0..6u8 {
            let area = Rect::new(371. + 50. * f32::from(eye), 126., 46., 42.);
            let hover = area.contains(mouse);
            if hover && k.clicked() {
                *selected = eye;
            }
            let color = if eye == *selected {
                MINT
            } else if hover {
                Color::from_hex(0x304e6c)
            } else {
                WHITE.with_alpha(0.12)
            };
            c.draw_rectangle(area.x, area.y, area.w, area.h, color);
            renderer.tee(
                (current, colors.packed(), 1.),
                vec2(area.x + 23., area.y + 19.),
                0.69,
                0.,
                Default::default(),
                i32::from(eye),
            );
        }
        if *selected != profile
            && let Some(main) = &mut app.client
        {
            main.set_join_settings(&app.config.join);
            if let Some(dummy) = &mut app.dummy {
                dummy.client.set_join_settings(&app.config.join);
            }
        }
        let eye = i32::from(app.config.join.eyes[usize::from(app.edit_dummy)]);
        let (label, color) = if self.query.is_empty() {
            (tr("Start typing a name", "Введите название скина"), MUTED)
        } else {
            (self.query.as_str(), WHITE)
        };
        text(c, &fit(c, label, 249., 19), 98., 154., 19, color);
        let query = self.query.to_lowercase();
        let names: Vec<_> = app
            .skin_names
            .iter()
            .filter(|s| {
                app.skin_settings.allows(s)
                    && (!self.favorites || app.favorite_skins.contains(*s))
                    && s.to_lowercase().contains(&query)
            })
            .collect();
        if self.reset || old != self.query {
            self.cursor = 0;
            self.reset = false;
        }
        if !self.initialized {
            self.cursor = names
                .iter()
                .position(|s| s.as_str() == current)
                .unwrap_or_default();
            self.initialized = true;
        }
        let step = |plus, minus| isize::from(k.pressed(plus)) - isize::from(k.pressed(minus));
        let mut delta = step(KeyCode::ArrowRight, KeyCode::ArrowLeft)
            + step(KeyCode::ArrowDown, KeyCode::ArrowUp) * COLUMNS as isize;
        delta += (step(KeyCode::PageDown, KeyCode::PageUp) + isize::from(k.wheel < 0.)
            - isize::from(k.wheel > 0.))
            * PAGE as isize;
        let pages = names.len().div_ceil(PAGE).max(1);
        let last = names.len().saturating_sub(1);
        self.cursor = self.cursor.saturating_add_signed(delta).min(last);
        let mut page = self.cursor / PAGE;
        let back = button(k, c, Rect::new(83., 566., 53., 42.), "‹", mouse, false);
        let next = button(k, c, Rect::new(246., 566., 53., 42.), "›", mouse, false);
        if back || next {
            page = if back {
                (page + pages - 1) % pages
            } else {
                (page + 1) % pages
            };
            self.cursor = page * PAGE;
        }
        center(
            c,
            &format!("{} / {}", page + 1, pages),
            191.,
            593.,
            18,
            WHITE,
        );
        let mut accept = k.enter();
        for (slot, name) in names.iter().skip(page * PAGE).take(PAGE).enumerate() {
            let index = page * PAGE + slot;
            let x = 83. + (slot % COLUMNS) as f32 * 144.;
            let y = 183. + (slot / COLUMNS) as f32 * 122.;
            let rect = Rect::new(x, y, 137., 115.);
            let hover = rect.contains(mouse);
            if hover && k.clicked() {
                self.cursor = index;
                accept = true;
            }
            let active = index == self.cursor;
            c.draw_rectangle(
                x,
                y,
                137.,
                115.,
                if active {
                    WHITE.with_alpha(0.18)
                } else {
                    WHITE.with_alpha(if hover { 0.14 } else { 0.05 })
                },
            );
            if active {
                c.draw_rectangle(x, y + 112., 137., 3., MINT);
            }
            let pos = vec2(x + 68., y + 51.);
            renderer.tee(
                (name, colors.packed(), 1.),
                pos,
                1.3,
                (mouse - pos).to_angle(),
                Default::default(),
                eye,
            );
            let name = name.as_str();
            if app.favorite_skins.contains(name) {
                text(c, "★", x + 8., y + 20., 17, Color::from_hex(0xffcb70));
            }
            if renderer.local_skins.contains_key(name) {
                text(c, "PNG", x + 98., y + 17., 13, MUTED);
            }
            center(
                c,
                &fit(c, name, 126., 16),
                pos.x,
                y + 101.,
                16,
                if current == name { MINT } else { WHITE },
            );
        }
        if let Some(&name) = names.get(self.cursor) {
            let favorite = app.favorite_skins.contains(name);
            if button(
                k,
                c,
                Rect::new(330., 566., 330., 42.),
                if favorite {
                    tr("Remove favorite   Ctrl+D", "Убрать из избранного   Ctrl+D")
                } else {
                    tr("Add favorite   Ctrl+D", "В избранное   Ctrl+D")
                },
                mouse,
                false,
            ) || k.ctrl_pressed(KeyCode::KeyD)
            {
                if favorite {
                    app.favorite_skins.remove(name);
                } else {
                    app.favorite_skins.insert(name.clone());
                }
            }
            if accept
                || button(
                    k,
                    c,
                    Rect::new(674., 566., 266., 42.),
                    tr("Select   Enter", "Выбрать   Enter"),
                    mouse,
                    true,
                )
            {
                let key = if app.edit_dummy {
                    "dummy_skin"
                } else {
                    "player_skin"
                };
                let line = format!("{key} {name}");
                if let Err(e) = app.command(&line) {
                    app.console.error(e.to_string());
                } else {
                    return false;
                }
                return true;
            }
        } else {
            center(
                c,
                tr("No matching skins", "Подходящих скинов нет"),
                512.,
                361.,
                24,
                MUTED,
            );
        }
        let options = &mut app.skin_settings;
        for (i, (field, label)) in [
            (
                &mut options.enabled,
                tr("Download skins", "Загрузка скинов"),
            ),
            (
                &mut options.community,
                tr("Community skins", "Скины сообщества"),
            ),
            (
                &mut options.vanilla,
                tr("Vanilla only", "Только стандартные"),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let state = if *field {
                tr("On", "Вкл")
            } else {
                tr("Off", "Выкл")
            };
            if button(
                k,
                c,
                Rect::new(83. + i as f32 * 289., 622., 279., 36.),
                &format!("{label}  ·  {state}"),
                mouse,
                *field,
            ) {
                *field = !*field;
                self.reset = true;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn custom_pngs_are_bounded_and_checked() -> Result<()> {
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::create_dir(&dir)?;
        fs::write(dir.join("valid.png"), SKINS[0].1)?;
        fs::write(dir.join("broken.png"), b"bad data")?;
        fs::write(
            dir.join("not-a-tee.png"),
            include_bytes!("../../assets/particles.png"),
        )?;
        fs::write(dir.join("very-long-name-over-23-bytes.png"), SKINS[0].1)?;
        let found = custom(&dir)?;
        fs::remove_dir_all(dir)?;
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].0, "valid");
        Ok(())
    }
    #[test]
    fn packed_hsl_and_body_remapping() {
        assert_eq!(tint(0xff00).0, [1., 0., 0., 1.]);
        assert_eq!(tint(0x55ff00).0, [0., 1., 0., 1.]);
        assert_eq!(tint(0xaaff00).0, [0., 0., 1., 1.]);
        assert_eq!(tint(0xaa00ff).0, [1.; 4]);
        let mut pixels = image::RgbaImage::from_pixel(8, 4, image::Rgba([255, 0, 0, 255]));
        pixels.get_pixel_mut(0, 0)[3] = 40;
        grayscale(&mut pixels);
        assert_eq!(pixels.get_pixel(0, 0).0, [192, 192, 192, 40]);
        assert_eq!(pixels.get_pixel(7, 3).0, [54, 54, 54, 255]);
    }
}
