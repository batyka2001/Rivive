use super::*;
use anyhow::{bail, ensure};
use chrono::{Datelike, Timelike};
use std::path::PathBuf;

// Order follows CMenuBackground::POS_* and time checkpoint tiles 35..57.
const CENTERS: [[f32; 2]; 23] = [
    [500., 500.],
    [900., 100.],
    [500., 750.],
    [500., 1200.],
    [500., 1000.],
    [600., 1000.],
    [700., 1000.],
    [200., 1000.],
    [800., 1000.],
    [900., 1000.],
    [1000., 1000.],
    [1200., 200.],
    [500., 500.],
    [1100., 1000.],
    [0., 0.],
    [1000., 1000.],
    [1100., 1000.],
    [1250., 500.],
    [500., 650.],
    [575., 575.],
    [650., 500.],
    [725., 425.],
    [800., 350.],
];

pub(in crate::desktop) struct MenuCamera {
    positions: [Vec2; 23],
    pub(in crate::desktop) center: Vec2,
    orbit: Option<(usize, i32)>,
    from: Vec2,
    direction: Vec2,
    progress: f32,
}

impl Default for MenuCamera {
    fn default() -> Self {
        Self {
            positions: CENTERS.map(Vec2::from),
            center: CENTERS[0].into(),
            orbit: None,
            from: Vec2::ZERO,
            direction: Vec2::X,
            progress: 1.,
        }
    }
}
impl MenuCamera {
    fn load(&mut self, data: &[u8]) {
        *self = Self::default();
        if let Ok(map) = rivive::map::Map::read(data) {
            for (i, &id) in map.tiles.iter().enumerate() {
                if let Some(point) = self.positions.get_mut(id.wrapping_sub(35) as usize) {
                    *point = vec2((i % map.width) as f32, (i / map.width) as f32) * 32.
                        + Vec2::splat(16.);
                }
            }
        }
    }
    pub(in crate::desktop) fn advance(&mut self, app: &App) {
        let b = &app.browser;
        let page = if app.start_settings {
            3 + app.options.ui_settings_page as usize
        } else if app.library.is_some() {
            1
        } else if app.practice.is_some() {
            16
        } else if !app.browsing {
            0
        } else if b.lan {
            16
        } else if b.favorites_only {
            17
        } else if let Some(id) = &b.groups.active {
            18 + b
                .groups
                .favorites
                .iter()
                .position(|name| name == id)
                .unwrap_or_default()
                .min(4)
        } else {
            15
        };
        let o = &app.options;
        let destination = self.positions[page];
        let orbit = (page, o.cl_rotation_radius);
        if self.orbit != Some(orbit) {
            self.from = self.center;
            self.direction = (self.from - destination).try_normalize().unwrap_or(Vec2::X);
            self.progress = if self.orbit.is_none() { 1. } else { 0. };
            self.orbit = Some(orbit);
        }
        let dt = app.keys.dt.clamp(0., 0.1);
        if self.progress < 1. {
            self.progress = (self.progress + dt * o.cl_camera_speed as f32 / 10.).min(1.);
        } else {
            let angle = std::f32::consts::TAU * dt / o.cl_rotation_speed as f32;
            self.direction = Vec2::from_angle(angle)
                .rotate(self.direction)
                .normalize_or_zero();
        }
        let target = destination + self.direction * o.cl_rotation_radius as f32;
        self.center = target.lerp(self.from, (1. - self.progress).powi(7));
    }
}

fn directory() -> Result<PathBuf> {
    Ok(demos::directory()?.with_file_name("themes"))
}
fn valid(key: &str) -> bool {
    key.len() < 100
        && !matches!(key, "." | "..")
        && !key.contains(['/', '\\'])
        && !key.chars().any(char::is_control)
}
fn season(month: u32, day: u32) -> &'static str {
    match (month, day) {
        (12, 31) | (1, 1) => "newyear",
        (3..=5, _) => "heavens",
        (6..=8, _) => "jungle",
        (9..=11, _) => "autumn",
        _ => "winter",
    }
}
fn variants(base: &str, hour: u32) -> [String; 3] {
    let (a, b) = if (6..18).contains(&hour) {
        ("day", "night")
    } else {
        ("night", "day")
    };
    [format!("{base}_{a}"), base.into(), format!("{base}_{b}")]
}
fn list() -> Vec<String> {
    let mut keys = vec!["auto".into(), "rand".into(), String::new()];
    let mut add = |name: &str| {
        let key = name
            .strip_suffix("_day")
            .or_else(|| name.strip_suffix("_night"))
            .unwrap_or(name);
        if valid(key) && !keys.iter().any(|s| s == key) {
            keys.push(key.into());
        }
    };
    for (name, _) in assets::THEMES {
        add(name);
    }
    if let Ok(dir) = directory()
        && let Ok(entries) = std::fs::read_dir(dir)
    {
        for entry in entries.flatten().take(512) {
            let path = entry.path();
            if path.extension().is_some_and(|ext| ext == "map")
                && let Some(s) = path.file_stem().and_then(|s| s.to_str())
            {
                add(s);
            }
        }
    }
    keys[3..].sort();
    keys
}
pub(in crate::desktop) struct Theme {
    pub(in crate::desktop) name: String,
    choices: Vec<String>,
    dirty: bool,
}
impl Default for Theme {
    fn default() -> Self {
        Self {
            name: "auto".into(),
            choices: Vec::new(),
            dirty: true,
        }
    }
}
impl Theme {
    pub(in crate::desktop) fn select(&mut self, name: &str) -> Result<()> {
        ensure!(valid(name), "Invalid theme name");
        self.name = name.to_owned();
        self.dirty = true;
        Ok(())
    }
    fn load(&self, c: &Canvas, camera: &mut MenuCamera) -> Result<Option<Scene>> {
        let now = chrono::Local::now();
        let base = match self.name.as_str() {
            "" => return Ok(None),
            "auto" => season(now.month(), now.day()),
            "rand" if self.choices.len() <= 3 => return Ok(None),
            "rand" => {
                &self.choices
                    [3 + (uuid::Uuid::new_v4().as_u128() as usize % (self.choices.len() - 3))]
            }
            n => n,
        };
        for key in variants(base, now.hour()) {
            if let Ok(dir) = directory() {
                let path = dir.join(format!("{key}.map"));
                if path.exists() {
                    let bytes = editor::read(&path)?;
                    let scene = Scene::load(c, &bytes)?;
                    ensure!(scene.has_art(), "No visible map layers");
                    camera.load(&bytes);
                    return Ok(Some(scene));
                }
            }
            if let Some((_, data)) = assets::THEMES.iter().find(|(name, _)| *name == key) {
                let scene = Scene::load(c, data)?;
                camera.load(data);
                return Ok(Some(scene));
            }
        }
        bail!("Unknown menu theme '{base}'")
    }
    pub(in crate::desktop) fn update(&mut self, renderer: &mut Renderer) -> Result<()> {
        if self.dirty {
            self.dirty = false;
            if self.choices.is_empty() {
                self.choices = list();
            }
            renderer.theme = self.load(&renderer.canvas, &mut renderer.menu_camera)?;
        }
        Ok(())
    }
}
impl App {
    pub(super) fn theme_buttons(&mut self, c: &Canvas, m: Vec2) {
        let tr = language(self.ru);
        let theme = &mut self.menu_theme;
        if theme.choices.is_empty() {
            theme.choices = list();
        }
        let label = match theme.name.as_str() {
            "" => tr("None", "Нет"),
            "auto" => tr("Seasonal", "По сезону"),
            "rand" => tr("Random", "Случайная"),
            n => n,
        };
        text(c, tr("Menu theme", "Фон меню"), 55., 143., 18, WHITE);
        center(c, &fit(c, label, 181., 17), 315., 143., 17, MINT);
        for (x, step, caption) in [(176., -1, "‹"), (411., 1, "›")] {
            if button(
                &self.keys,
                c,
                Rect::new(x, 116., 40., 40.),
                caption,
                m,
                false,
            ) {
                let current = theme
                    .choices
                    .iter()
                    .position(|k| k == &theme.name)
                    .unwrap_or_default();
                let next =
                    (current as isize + step).rem_euclid(theme.choices.len() as isize) as usize;
                theme.name.clone_from(&theme.choices[next]);
                theme.dirty = true;
                self.settings.error.clear();
            }
        }
        if button(
            &self.keys,
            c,
            Rect::new(465., 116., 161., 40.),
            tr("Themes folder", "Папка тем"),
            m,
            false,
        ) {
            self.settings.error = directory()
                .and_then(files::directory)
                .err()
                .map(|e| e.to_string())
                .unwrap_or_default();
        }
        if button(
            &self.keys,
            c,
            Rect::new(633., 116., 143., 40.),
            tr("Refresh  F5", "Обновить  F5"),
            m,
            false,
        ) || self.keys.pressed(KeyCode::F5)
        {
            theme.choices = list();
            theme.dirty = true;
            self.settings.error.clear();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn theme_variants_and_paths() -> Result<()> {
        assert_eq!(season(1, 1), "newyear");
        assert_eq!(season(12, 30), "winter");
        assert_eq!(
            variants("autumn", 6),
            ["autumn_day", "autumn", "autumn_night"]
        );
        assert_eq!(variants("winter", 18)[0], "winter_night");
        let mut t = Theme::default();
        for name in ["../bad", "/tmp/map", "..", "x\\y", "a\nb"] {
            assert!(t.select(name).is_err());
        }
        for name in ["", "auto", "rand", "jungle", "heavens_night"] {
            t.select(name)?;
        }
        Ok(())
    }
    #[test]
    #[ignore = "requires Vulkan"]
    fn supplied_menu_themes() -> Result<()> {
        let canvas = Canvas::new(vulkan::Gpu::new(None)?, vec2(1280., 800.))?;
        for (name, data) in assets::THEMES {
            assert!(Scene::load(&canvas, data)?.has_art(), "{name}");
        }
        Ok(())
    }
}
