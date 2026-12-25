//! Country codes are DDNet's numeric identifiers, including subdivisions.
//! Use one atlas so drawing a grid of flags never loads textures per frame.
use super::{
    ui::{button, center, text},
    *,
};
use anyhow::ensure;
use std::collections::BTreeMap;

const COLUMNS: usize = 10;
const PAGE: usize = COLUMNS * 6;
const TILE_W: usize = 128;
const TILE_H: usize = 64;

struct Index {
    names: BTreeMap<&'static str, i32>,
    slots: BTreeMap<i32, usize>,
}
impl Index {
    fn load() -> Result<Self> {
        let mut names = BTreeMap::new();
        let mut slots = BTreeMap::new();
        let mut lines = include_str!("../../assets/countryflags/index.txt")
            .lines()
            .filter(|s| !s.is_empty() && !s.starts_with('#'));
        while let Some(name) = lines.next() {
            let code = lines
                .next()
                .and_then(|s| s.strip_prefix("== "))
                .context("missing country code")?
                .parse::<i32>()?;
            let slot = assets::COUNTRYFLAGS
                .binary_search_by_key(&name, |a| a.0)
                .map_err(|_| anyhow::anyhow!("missing flag {name}"))?;
            ensure!(
                (-1..=999).contains(&code) && (code == -1) == (name == "default"),
                "invalid country {name}"
            );
            ensure!(
                names.insert(name, code).is_none() && slots.insert(code, slot).is_none(),
                "duplicate flag {name}"
            );
        }
        ensure!(
            slots.contains_key(&-1) && slots.len() == assets::COUNTRYFLAGS.len(),
            "incomplete flag index"
        );
        Ok(Self { names, slots })
    }
    fn slot(&self, code: i32) -> usize {
        self.slots.get(&code).copied().unwrap_or(self.slots[&-1])
    }
}
pub(super) struct Flags {
    index: Index,
    atlas: Texture,
}
impl Flags {
    pub(super) fn load(c: &Canvas) -> Result<Self> {
        let index = Index::load()?;
        let width = (TILE_W * 16) as u32;
        let height = (TILE_H * assets::COUNTRYFLAGS.len().div_ceil(16)) as u32;
        let mut atlas = image::RgbaImage::new(width, height);
        for (i, (_, bytes)) in assets::COUNTRYFLAGS.iter().enumerate() {
            let pixels =
                image::load_from_memory_with_format(bytes, image::ImageFormat::Png)?.into_rgba8();
            ensure!(
                pixels.dimensions() == (TILE_W as u32, TILE_H as u32),
                "unexpected flag size"
            );
            image::imageops::replace(
                &mut atlas,
                &pixels,
                ((i % 16) * TILE_W) as i64,
                ((i / 16) * TILE_H) as i64,
            );
        }
        Ok(Self {
            index,
            atlas: c.gpu.texture(width, height, Some(&atlas), false),
        })
    }
    pub(super) fn code(&self, name: &str) -> Option<i32> {
        self.index.names.get(name).copied()
    }
    pub(super) fn draw(&self, c: &Canvas, code: i32, center: Vec2, width: f32) {
        let i = self.index.slot(code);
        let src = Rect::new(
            ((i % 16) * TILE_W) as f32 + 0.5,
            ((i / 16) * TILE_H) as f32 + 0.5,
            TILE_W as f32 - 1.,
            TILE_H as f32 - 1.,
        );
        c.sprite(
            &self.atlas,
            src,
            center,
            vec2(width, width * 0.5),
            0.,
            false,
            WHITE,
        );
    }
    pub(super) fn button(&self, c: &Canvas, app: &App, dummy: bool, r: Rect, mouse: Vec2) -> bool {
        let code = if dummy {
            app.config.dummy_country.unwrap_or(app.config.country)
        } else {
            app.config.country
        };
        let hot = r.contains(mouse);
        c.rounded(r, 6., WHITE.with_alpha(if hot { 0.35 } else { 0.12 }));
        self.draw(c, code, vec2(r.x + r.w * 0.5, r.y + r.h * 0.5), r.w - 6.);
        hot && app.keys.clicked()
    }
}

enum Target {
    Player,
    Dummy,
    Browser,
}

pub(super) struct Picker {
    target: Target,
    query: String,
    selection: usize,
    matches: Vec<(&'static str, i32)>,
    error: String,
}
impl Picker {
    pub(super) fn new(app: &App, flags: &Flags, dummy: bool) -> Self {
        let code = if dummy {
            app.config.dummy_country.unwrap_or(app.config.country)
        } else {
            app.config.country
        };
        Self::open(
            flags,
            if dummy { Target::Dummy } else { Target::Player },
            code,
        )
    }
    pub(super) fn browser(flags: &Flags, code: i32) -> Self {
        Self::open(flags, Target::Browser, code)
    }
    fn open(flags: &Flags, target: Target, code: i32) -> Self {
        let matches = Self::search(&flags.index, "");
        let selection = matches
            .iter()
            .position(|&(_, id)| id == code)
            .unwrap_or_default();
        Self {
            target,
            query: String::new(),
            selection,
            matches,
            error: String::new(),
        }
    }
    fn search(index: &Index, query: &str) -> Vec<(&'static str, i32)> {
        let query = query.trim().to_ascii_uppercase();
        let number = query.parse::<i32>().ok();
        let mut items: Vec<_> = index
            .names
            .iter()
            .filter(|(name, code)| {
                name.to_ascii_uppercase().contains(&query) || Some(**code) == number
            })
            .map(|(&name, &code)| (name, code))
            .collect();
        if items.last().is_some_and(|&(_, id)| id == -1) {
            items.rotate_right(1);
        }
        items
    }
    pub(super) fn show(&mut self, app: &mut App, renderer: &Renderer, m: Vec2) -> bool {
        let flags = &renderer.flags;
        let c = &renderer.canvas;
        let tr = language(app.ru);
        c.rounded(Rect::new(54., 46., 916., 628.), 16., BLACK.with_alpha(0.76));
        text(
            c,
            match self.target {
                Target::Player => tr("Player country", "Страна игрока"),
                Target::Dummy => tr("Dummy country", "Страна Dummy"),
                Target::Browser => tr("Filter by player country", "Поиск по стране игрока"),
            },
            82.,
            97.,
            27,
            WHITE,
        );
        if app.keys.pressed(KeyCode::Escape)
            || button(
                &app.keys,
                c,
                Rect::new(770., 65., 171., 43.),
                tr("Back   Esc", "Назад   Esc"),
                m,
                false,
            )
        {
            return false;
        }
        let old = self.query.clone();
        app.keys.edit(&mut self.query, 10, &mut app.selected);
        if self.query != old {
            self.selection = 0;
            self.matches = Self::search(&flags.index, &self.query);
        }
        c.rounded(Rect::new(83., 120., 858., 40.), 6., WHITE.with_alpha(0.14));
        let placeholder = tr(
            "Search by country code or number, e.g. RU or 643",
            "Поиск по коду или номеру страны, например RU или 643",
        );
        if self.query.is_empty() {
            text(c, placeholder, 98., 147., 17, WHITE.with_alpha(0.72));
        } else {
            text(c, &format!("{}│", self.query), 98., 147., 18, WHITE);
        }
        let matches = &self.matches;
        let pages = matches.len().div_ceil(PAGE).max(1);
        let next = button(&app.keys, c, Rect::new(238., 609., 48., 40.), "›", m, false)
            || app.keys.pressed(KeyCode::PageDown)
            || app.keys.wheel < 0.;
        let prev = button(&app.keys, c, Rect::new(83., 609., 48., 40.), "‹", m, false)
            || app.keys.pressed(KeyCode::PageUp)
            || app.keys.wheel > 0.;
        let key = |key| isize::from(app.keys.pressed(key));
        let delta = key(KeyCode::ArrowRight) - key(KeyCode::ArrowLeft)
            + (key(KeyCode::ArrowDown) - key(KeyCode::ArrowUp)) * COLUMNS as isize
            + (isize::from(next) - isize::from(prev)) * PAGE as isize;
        self.selection = self
            .selection
            .saturating_add_signed(delta)
            .min(matches.len().saturating_sub(1));
        let page = self.selection / PAGE;
        center(c, &format!("{} / {pages}", page + 1), 184., 636., 17, WHITE);
        let mut choose = app.keys.enter();
        for (i, &(name, code)) in matches.iter().skip(page * PAGE).take(PAGE).enumerate() {
            let x = 83. + (i % COLUMNS) as f32 * 86.;
            let y = 174. + (i / COLUMNS) as f32 * 70.;
            let rect = Rect::new(x, y, 82., 66.);
            let index = page * PAGE + i;
            let hot = rect.contains(m);
            if hot && app.keys.clicked() {
                self.selection = index;
                choose = true;
            }
            c.rounded(
                rect,
                6.,
                WHITE.with_alpha(if index == self.selection {
                    0.34
                } else if hot {
                    0.22
                } else {
                    0.075
                }),
            );
            flags.draw(c, code, vec2(x + 41., y + 23.), 70.);
            center(c, name, x + 41., y + 58., 14, WHITE);
        }
        if let Some((name, code)) = matches.get(self.selection) {
            center(c, &format!("{name}    {code}"), 515., 636., 18, WHITE);
            if button(
                &app.keys,
                c,
                Rect::new(698., 609., 243., 40.),
                tr("Select    Enter", "Выбрать    Enter"),
                m,
                true,
            ) || choose
            {
                let key = match self.target {
                    Target::Browser => {
                        app.browser.filters.br_filter_country_index = *code;
                        app.browser.filters.br_filter_country = true;
                        app.browser.search();
                        return false;
                    }
                    Target::Player => "player_country",
                    Target::Dummy => "dummy_country",
                };
                match app.command(&format!("{key} {code}")) {
                    Ok(()) => return false,
                    Err(e) => self.error = e.to_string(),
                }
            }
        } else {
            center(
                c,
                tr("No matches", "Ничего не найдено"),
                512.,
                348.,
                23,
                WHITE,
            );
        }
        if !self.error.is_empty() {
            center(c, &ui::fit(c, &self.error, 815., 14), 512., 666., 14, PINK);
        }
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_flag_index_and_search() -> Result<()> {
        let index = Index::load()?;
        assert_eq!(index.slots.len(), 251);
        for (code, name) in [
            (-1, "default"),
            (643, "RU"),
            (804, "UA"),
            (901, "GB-ENG"),
            (905, "EU"),
            (999, "default"),
        ] {
            assert_eq!(assets::COUNTRYFLAGS[index.slot(code)].0, name);
        }
        assert_eq!(Picker::search(&index, "643"), [("RU", 643)]);
        assert_eq!(Picker::search(&index, "gb-").len(), 4);
        assert_eq!(Picker::search(&index, "")[0], ("default", -1));
        assert!(Picker::search(&index, "zzzzz").is_empty());
        Ok(())
    }
}
