//! Shared settings menu for the start screen and a live connection.
//! The order of the tabs is part of the persisted ui_settings_page interface.
use super::{
    ui::{MINT, MUTED, button, center, checkbox, fit, text},
    *,
};
mod background;
mod display;
pub(super) use background::Background;
mod files;
pub(super) use display::Display;
pub(super) use files::directory as open_directory;
mod options;
mod packs;
mod rows;
mod themes;
pub(super) use options::{NAMES, Options, color};
pub(super) use packs::{ASSETS, Packs};
use rows::{Row, rows};
use serde_json::Value;
pub(super) use themes::{MenuCamera, Theme};

#[derive(Default)]
pub(super) struct Panel {
    page: usize,
    sub: usize,
    drag: Option<(&'static str, usize)>,
    field: Option<usize>,
    number: Option<(&'static str, i32, i32)>,
    hook_pressed: bool,
    draft: String,
    pub(super) error: String,
    pub(super) values: Value,
}
const TABS: [(&str, &str); 11] = [
    ("Language", "Язык"),
    ("General", "Общие"),
    ("Player", "Игрок"),
    ("Tee", "Персонаж"),
    ("Appearance", "Внешний вид"),
    ("Controls", "Управление"),
    ("Graphics", "Графика"),
    ("Sound", "Звук"),
    ("DDNet", "DDNet"),
    ("Assets", "Ресурсы"),
    ("Credits", "Авторы"),
];

fn paginate(c: &Canvas, k: &Keys, m: Vec2, page: &mut usize, pages: usize, x: f32, y: f32) {
    if pages <= 1 {
        *page = 0;
        return;
    }
    let back = button(k, c, Rect::new(x, y, 45., 39.), "‹", m, false)
        || k.pressed(KeyCode::PageUp)
        || k.wheel > 0.;
    let next = button(k, c, Rect::new(x + 142., y, 45., 39.), "›", m, false)
        || k.pressed(KeyCode::PageDown)
        || k.wheel < 0.;
    *page = page
        .saturating_add_signed(isize::from(next) - isize::from(back))
        .min(pages - 1);
    center(
        c,
        &format!("{} / {pages}", *page + 1),
        x + 94.,
        y + 26.,
        17,
        WHITE,
    );
}

impl App {
    pub(super) fn open_settings(&mut self) {
        self.start_settings = true;
        self.settings = Panel::default();
        self.selected = false;
        self.keys.reset();
    }
    fn edit_profile(&mut self, values: &[(&'static str, String, usize)], i: usize) {
        self.settings.field = Some(i);
        self.settings.draft.clone_from(&values[i].1);
        self.selected = true;
    }
    fn commit_profile(&mut self) -> bool {
        if let Some(i) = self.settings.field {
            let key = match (i, self.edit_dummy) {
                (0, false) => "player_name",
                (0, true) => "dummy_name",
                (1, false) => "player_clan",
                (1, true) => "dummy_clan",
                _ => "cl_run_on_join",
            };
            if let Err(e) = self.command(&format!("{key} \"{}\"", self.settings.draft)) {
                self.settings.error = e.to_string();
                return false;
            }
            self.settings.field = None;
            self.selected = false;
            self.settings.error.clear();
        }
        true
    }
    fn set_row(&mut self, key: &str, v: i32) {
        self.settings.error.clear();
        if key == "snd_enable_music" && v == 1 && self.levels.music == 0 {
            self.levels.music = 15;
        }
        if matches!(key, "cl_hook_coll_tip_color" | "cl_chat_background_color") {
            if let Err(e) = self.command(&format!("{key} {}", v as u32)) {
                self.settings.error = e.to_string();
            }
        } else if let Err(e) = self.command(&format!("{key} {v}")) {
            self.settings.error = e.to_string();
        }
        self.settings.values = Value::Null;
    }
    fn finish_number(&mut self) -> bool {
        let Some((key, min, max)) = self.settings.number else {
            return true;
        };
        let Ok(value) = self.settings.draft.trim().parse::<i32>() else {
            self.settings.error = format!("{key}   {min} … {max}");
            return false;
        };
        if !(min..=max).contains(&value) {
            self.settings.error = format!("{key}   {min} … {max}");
            return false;
        }
        self.set_row(key, value);
        if !self.settings.error.is_empty() {
            return false;
        }
        self.settings.number = None;
        self.selected = false;
        true
    }
    pub(super) fn settings_menu(&mut self, r: &Renderer, m: Vec2) {
        let c = &r.canvas;
        let tr = language(self.ru);
        let tab = self.options.ui_settings_page as usize;
        c.rounded(Rect::new(27., 35., 772., 649.), 15., BLACK.with_alpha(0.74));
        c.rounded(
            Rect::new(804., 35., 193., 649.),
            15.,
            BLACK.with_alpha(0.45),
        );
        text(c, tr("Settings", "Настройки"), 53., 83., 29, WHITE);
        let (en, ru) = TABS[tab];
        text(c, tr(en, ru), 295., 82., 24, MINT);
        c.draw_rectangle(54., 99., 722., 1., WHITE.with_alpha(0.2));
        if self.keys.pressed(KeyCode::Escape)
            && (self.settings.field.is_some() || self.settings.number.is_some())
        {
            self.settings.number = None;
            self.settings.field = None;
            self.settings.error.clear();
            self.selected = false;
            return;
        }
        if self.settings.number.is_some() {
            self.keys
                .edit(&mut self.settings.draft, 11, &mut self.selected);
            if (self.keys.enter()
                || self.keys.clicked()
                || self.keys.wheel != 0.
                || self.keys.pressed(KeyCode::PageUp)
                || self.keys.pressed(KeyCode::PageDown))
                && !self.finish_number()
            {
                self.selected = true;
                self.keys.reset();
            }
        }
        if button(
            &self.keys,
            c,
            Rect::new(816., 622., 169., 47.),
            tr("Back   Esc", "Назад   Esc"),
            m,
            false,
        ) || self.keys.pressed(KeyCode::Escape)
        {
            if self.commit_profile() {
                self.start_settings = false;
                self.keys.reset();
            }
            return;
        }
        for (i, &(en, ru)) in TABS.iter().enumerate() {
            let rect = Rect::new(816., 50. + i as f32 * 50.5, 169., 45.);
            if i == tab {
                c.rounded(rect, 6., WHITE.with_alpha(0.08));
                c.draw_rectangle(816., rect.y + 6., 3., 33., MINT);
            }
            if button(&self.keys, c, rect, tr(en, ru), m, i == tab) && self.commit_profile() {
                self.options.ui_settings_page = i as i32;
                self.settings = Panel::default();
                self.selected = false;
                return;
            }
        }
        if !self.keys.left_down() {
            self.settings.drag = None;
        }
        match tab {
            0 => {
                for (i, (label, code)) in
                    [("English", 826), ("Русский", 643)].into_iter().enumerate()
                {
                    let rect = Rect::new(54., 119. + i as f32 * 66., 722., 60.);
                    let hot = rect.contains(m);
                    if hot && self.keys.clicked() {
                        self.ru = i == 1;
                    }
                    let active = usize::from(self.ru) == i;
                    c.rounded(
                        rect,
                        7.,
                        WHITE.with_alpha(if active {
                            0.25
                        } else if hot {
                            0.15
                        } else {
                            0.065
                        }),
                    );
                    r.flags.draw(c, code, vec2(105., rect.y + 30.), 77.);
                    text(c, label, 162., rect.y + 37., 22, WHITE);
                    if active {
                        checkbox(c, vec2(743., rect.y + 30.), 11., true);
                    }
                }
            }
            2 => self.profile_page(r, m),
            9 => r.assets_page(self, m),
            10 => credits(c, &self.keys, m, &mut self.settings),
            _ => self.option_page(r, m, tab as i32),
        }
        if !self.settings.error.is_empty() {
            text(
                c,
                &fit(c, &self.settings.error, 718., 15),
                54.,
                670.,
                15,
                Color::from_hex(0xffb3a5),
            );
        }
    }

    fn profile_page(&mut self, r: &Renderer, m: Vec2) {
        let c = &r.canvas;
        let tr = language(self.ru);
        let d = self.edit_dummy;
        let cfg = &self.config;
        let (name, clan, code, skin, colors) = if d {
            (
                &cfg.dummy_name,
                cfg.dummy_clan.as_ref().unwrap_or(&cfg.clan),
                cfg.dummy_country.unwrap_or(cfg.country),
                &cfg.dummy_skin,
                cfg.dummy_colors,
            )
        } else {
            (&cfg.name, &cfg.clan, cfg.country, &cfg.skin, cfg.colors)
        };
        let values = [
            (tr("Name", "Имя"), name.clone(), 15),
            (tr("Clan", "Клан"), clan.clone(), 11),
            (
                tr("Chat command on join", "Команда чата при входе"),
                cfg.join.run_on_join.clone(),
                99,
            ),
        ];
        let pos = vec2(634., 283.);
        let eye = i32::from(cfg.join.eyes[usize::from(d)]);
        let label = if self.use_skin7() {
            let native = if d { &cfg.dummy_skin7 } else { &cfg.skin7 };
            let style = native
                .clone()
                .unwrap_or_else(|| rivive::Skin7::from_legacy(skin, colors));
            r.preview7(&style, pos, 3.8, (m - pos).to_angle(), eye);
            style
                .preset_name()
                .unwrap_or(tr("Custom 0.7", "Свой набор 0.7"))
        } else {
            r.tee(
                (skin, colors.packed(), 1.),
                pos,
                3.8,
                (m - pos).to_angle(),
                Default::default(),
                eye,
            );
            skin.as_str()
        };
        center(c, &fit(c, label, 242., 19), 634., 382., 19, WHITE);
        if self.profile_switch(c, m) {
            return;
        }
        for (i, (label, value, max)) in values.iter().enumerate() {
            let rect = Rect::new(
                54.,
                223. + i as f32 * 92.,
                if i == 2 { 722. } else { 420. },
                44.,
            );
            text(c, label, 55., rect.y - 10., 17, WHITE);
            if rect.contains(m)
                && self.keys.clicked()
                && self.settings.field != Some(i)
                && self.commit_profile()
            {
                self.edit_profile(&values, i);
            }
            let active = self.settings.field == Some(i);
            c.rounded(rect, 7., WHITE.with_alpha(if active { 0.21 } else { 0.11 }));
            let line = if active {
                self.keys
                    .edit(&mut self.settings.draft, *max, &mut self.selected);
                c.draw_rectangle(rect.x + 4., rect.y + 42., rect.w - 8., 2., MINT);
                &self.settings.draft
            } else {
                value
            };
            let mut shown = line.as_str();
            while !shown.is_empty() && c.width(shown, 19) > rect.w - 38. {
                shown = &shown[shown.ceil_char_boundary(1)..];
            }
            if active {
                let w = c.width(shown, 19);
                if self.selected {
                    c.draw_rectangle(68., rect.y + 9., w, 26., BLUE);
                } else {
                    c.draw_rectangle(69. + w, rect.y + 11., 1.5, 22., WHITE);
                }
            }
            text(c, shown, 68., rect.y + 29., 19, WHITE);
        }
        let next = self.settings.field.map_or(0, |v| (v + 1) % 3);
        if self.keys.pressed(KeyCode::Tab) && self.commit_profile() {
            self.edit_profile(&values, next);
        }
        let flag = Rect::new(54., 486., 722., 70.);
        if button(
            &self.keys,
            c,
            flag,
            tr("Choose country", "Выбрать страну"),
            m,
            false,
        ) && self.commit_profile()
        {
            self.flag_picker = Some(country::Picker::new(self, &r.flags, d));
        }
        r.flags.draw(c, code, vec2(120., 521.), 95.);
        text(c, &code.to_string(), 191., 527., 18, MUTED);
        if button(
            &self.keys,
            c,
            Rect::new(549., 593., 227., 46.),
            tr("Apply    Enter", "Применить    Enter"),
            m,
            self.settings.field.is_some(),
        ) || self.keys.enter()
        {
            self.commit_profile();
        }
    }
    fn profile_switch(&mut self, c: &Canvas, m: Vec2) -> bool {
        let tr = language(self.ru);
        for (i, label) in [tr("Main player", "Основной игрок"), "Dummy"]
            .into_iter()
            .enumerate()
        {
            if (button(
                &self.keys,
                c,
                Rect::new(54. + i as f32 * 218., 115., 210., 43.),
                label,
                m,
                self.edit_dummy == (i == 1),
            ) || (self.keys.pressed(KeyCode::F7) && self.edit_dummy != (i == 1)))
                && self.commit_profile()
            {
                self.edit_dummy = i == 1;
                self.settings = Panel::default();
                return true;
            }
        }
        false
    }

    // CSkins::RandomizeSkin pairs complementary, triadic or analogous hues.
    fn random_skin(&mut self, seed: [u8; 16]) -> Result<()> {
        let eligible: Vec<_> = self
            .skin_names
            .iter()
            .filter(|s| {
                !s.starts_with("x_") && skin::online::valid(s) && self.skin_settings.allows(s)
            })
            .collect();
        let index = u16::from_be_bytes([seed[0], seed[1]]) as usize % eligible.len().max(1);
        let mut cfg = self.config.clone();
        let (name, colors) = if self.edit_dummy {
            (&mut cfg.dummy_skin, &mut cfg.dummy_colors)
        } else {
            (&mut cfg.skin, &mut cfg.colors)
        };
        *name = eligible
            .get(index)
            .map_or_else(|| "default".into(), |s| (*s).clone());
        if colors.enabled {
            let unit = |i: usize| seed[i] as f32 / 255.;
            let sat = (0.3 + 0.7 * unit(2)).powi(2);
            let pack = |h: f32, l: f32| {
                let byte = |v: f32| (v.clamp(0., 1.) * 255.).round() as i32;
                (byte(h.rem_euclid(1.)) << 16) | (byte(sat / (1. - l)) << 8) | byte(l)
            };
            let delta = [0.5, 1. / 3., -1. / 3., 1. / 12., -1. / 12.][seed[5] as usize % 5];
            colors.body = pack(unit(3), unit(4) * (1. - sat));
            colors.feet = pack(unit(3) + delta, unit(7));
        }
        if let Some(main) = &mut self.client {
            main.update_profile(&cfg)?;
        }
        if let Some(d) = &mut self.dummy {
            d.client.update_profile(&cfg)?;
        }
        self.config = cfg;
        self.settings.values = Value::Null;
        Ok(())
    }

    fn option_page(&mut self, r: &Renderer, m: Vec2, tab: i32) {
        let c = &r.canvas;
        let tr = language(self.ru);
        let mut y = 114.;
        if tab == 1 {
            self.theme_buttons(c, m);
            y = 169.;
        } else if tab == 3 {
            if self.profile_switch(c, m) {
                return;
            }
            if button(
                &self.keys,
                c,
                Rect::new(514., 115., 262., 43.),
                tr("Choose skin   F6", "Выбрать скин   F6"),
                m,
                false,
            ) || self.keys.pressed(KeyCode::F6)
            {
                self.skin_picker = Some(skin::Picker::default());
                return;
            }
            let cfg = &self.config;
            let (skin, colors) = if self.edit_dummy {
                (&cfg.dummy_skin, cfg.dummy_colors)
            } else {
                (&cfg.skin, cfg.colors)
            };
            let pos = vec2(678., 65.);
            let eye = i32::from(cfg.join.eyes[usize::from(self.edit_dummy)]);
            if self.use_skin7() {
                let native = if self.edit_dummy {
                    &cfg.dummy_skin7
                } else {
                    &cfg.skin7
                };
                let style = native
                    .clone()
                    .unwrap_or_else(|| rivive::Skin7::from_legacy(skin, colors));
                r.preview7(&style, pos, 1.3, (m - pos).to_angle(), eye);
            } else {
                r.tee(
                    (skin, colors.packed(), 1.),
                    pos,
                    1.3,
                    (m - pos).to_angle(),
                    Default::default(),
                    eye,
                );
            }
            y = 172.;
        } else if tab == 4 {
            for (i, label) in [
                "HUD",
                tr("Chat", "Чат"),
                tr("Name plates", "Имена"),
                tr("Hook", "Хук"),
                tr("Messages", "События"),
                tr("Laser", "Лазер"),
            ]
            .into_iter()
            .enumerate()
            {
                if button(
                    &self.keys,
                    c,
                    Rect::new(54. + i as f32 * 121., 114., 116., 42.),
                    label,
                    m,
                    self.settings.sub == i,
                ) {
                    self.settings.sub = i;
                    self.settings.page = 0;
                }
            }
            y = 169.;
        } else if tab == 5 {
            if button(
                &self.keys,
                c,
                Rect::new(54., 114., 722., 46.),
                tr(
                    "Keyboard and mouse bindings   Ctrl+F1",
                    "Назначение клавиш и кнопок мыши   Ctrl+F1",
                ),
                m,
                true,
            ) {
                if self.keys.game_menu {
                    self.keys.game_menu = false;
                    self.pause.child = true;
                }
                self.open_controls();
                return;
            }
            y = 173.;
        } else if tab == 6 {
            text(
                c,
                &format!(
                    "Vulkan     ·     {} × {}     ·     {} FPS     ·     {}",
                    self.keys.size.x as i32,
                    self.keys.size.y as i32,
                    c.fps,
                    if c.gpu.samples > 1 {
                        format!("MSAA ×{}", c.gpu.samples)
                    } else {
                        tr("MSAA off", "MSAA выкл.").into()
                    }
                ),
                55.,
                142.,
                19,
                MUTED,
            );
            self.display_rows(c, m);
            y = 166.;
        } else if tab == 8 {
            self.background_buttons(c, m);
            y = 169.;
        }
        let items = rows(self, tab, self.settings.sub);
        let per_page = match tab {
            6 => 8,
            7 => 14,
            _ => 10,
        };
        let step = if tab == 6 {
            36.
        } else if tab == 7 {
            35.
        } else if y > 155. {
            42.
        } else {
            47.
        };
        let pages = items.len().div_ceil(per_page).max(1);
        paginate(c, &self.keys, m, &mut self.settings.page, pages, 54., 607.);
        if self.keys.pressed(KeyCode::F11) || self.settings.values.is_null() {
            self.settings.values = prefs::Preferences::panel(self);
        }
        let mut hint = "";
        let mut change = None;
        for row in items
            .iter()
            .skip(self.settings.page * per_page)
            .take(per_page)
        {
            let bounds = Rect::new(54., y, 722., step - 3.);
            if bounds.contains(m) {
                hint = row.key;
            }
            if let Some(v) = self.setting_row(c, m, row, bounds) {
                change = Some((row.key, v));
            }
            y += step;
        }
        if let Some((key, value)) = change {
            self.set_row(key, value);
        }
        if matches!(tab, 1 | 3) {
            self.file_buttons(c, m, tab == 3);
        }
        let preview = tab == 4 && matches!(self.settings.sub, 3 | 5);
        if preview {
            self.preview_lines(c, m, &items);
        }
        if self.settings.error.is_empty() {
            text(
                c,
                hint,
                270.,
                if matches!(tab, 1 | 3 | 7) || preview {
                    665.
                } else {
                    635.
                },
                15,
                MUTED,
            );
        }
    }

    fn set_lasers(&mut self, items: &[Row], copy_rifle: bool) {
        for row in items.iter().filter(|row| row.key.starts_with("cl_laser_")) {
            let value = if !copy_rifle {
                default_color(row.key)
            } else if row.key.ends_with("_inner_color") {
                self.options.cl_laser_rifle_inner_color
            } else {
                self.options.cl_laser_rifle_outline_color
            };
            self.set_row(row.key, value);
        }
    }

    fn preview_lines(&mut self, c: &Canvas, m: Vec2, items: &[Row]) {
        let tr = language(self.ru);
        let y = 620.;
        if self.settings.sub == 5 {
            for i in 0..5 {
                let x = 62. + i as f32 * 67.;
                let (outer, inner) = self.options.laser(i, 0);
                c.draw_line(x, y, x + 47., y, 13., outer);
                c.draw_line(x, y, x + 47., y, 6., inner);
                c.draw_circle(x + 47., y, 10., outer);
                c.draw_circle(x + 47., y, 6., inner);
            }
            if button(
                &self.keys,
                c,
                Rect::new(401., 599., 177., 42.),
                tr("Set all to Rifle", "Все как у лазера"),
                m,
                false,
            ) {
                self.set_lasers(items, true);
            }
            if button(
                &self.keys,
                c,
                Rect::new(584., 599., 192., 42.),
                tr("Reset to defaults", "По умолчанию"),
                m,
                false,
            ) {
                self.set_lasers(items, false);
            }
        } else {
            if button(
                &self.keys,
                c,
                Rect::new(490., 599., 286., 42.),
                tr("Preview +hookcoll pressed", "Показать нажатие +hookcoll"),
                m,
                self.settings.hook_pressed,
            ) {
                self.settings.hook_pressed = !self.settings.hook_pressed;
            }
            let p = &self.hud.plates;
            let alpha = p.cl_hook_coll_alpha as f32 / 100.;
            for (i, &packed) in self.hud.packed_colors[..4].iter().enumerate() {
                let x = 61. + i as f32 * 106.;
                let mut col = color(packed as i32);
                if self.settings.hook_pressed && i != 3 {
                    for channel in &mut col.0[..3] {
                        *channel = 1. - *channel;
                    }
                }
                let width = if i == 2 {
                    p.cl_hook_coll_size_other
                } else {
                    p.cl_hook_coll_size
                };
                let opacity = if i == 3 {
                    (packed >> 24) as f32 / 255.
                } else {
                    1.
                };
                c.draw_line(
                    x,
                    y,
                    x + 86.,
                    y,
                    1. + width as f32 * 0.5,
                    col.with_alpha(alpha * opacity),
                );
            }
        }
    }

    fn setting_row(&mut self, c: &Canvas, m: Vec2, row: &Row, r: Rect) -> Option<i32> {
        let k = &self.keys;
        let hot = r.contains(m);
        let data = &self.settings.values[row.key];
        let value = data
            .as_i64()
            .map(|n| n as i32)
            .or_else(|| data.as_bool().map(i32::from))?;
        let y = r.y + r.h * 0.5;
        c.rounded(r, 6., WHITE.with_alpha(if hot { 0.16 } else { 0.065 }));
        text(
            c,
            &fit(
                c,
                row.label,
                if row.max >= 0xffffff { 240. } else { 346. },
                17,
            ),
            r.x + 14.,
            y + 6.,
            17,
            WHITE,
        );
        if row.key == "gfx_fsaa_samples" {
            let label = if value <= 1 {
                language(self.ru)("Off", "Выкл.").to_owned()
            } else {
                format!("×{value}")
            };
            center(c, &label, 592., y + 6., 17, MINT);
            return (hot && k.clicked())
                .then_some([2, 4, 8, 16].into_iter().find(|&n| n > value).unwrap_or(0));
        }
        if row.key == "gfx_fullscreen" {
            let tr = language(self.ru);
            let mode = [
                tr("Windowed", "Оконный"),
                tr("Exclusive", "Эксклюзивный"),
                tr("Desktop fullscreen", "Полный экран рабочего стола"),
                tr("Borderless maximized", "Развёрнутое окно без рамки"),
            ][value as usize];
            center(c, mode, 592., y + 6., 17, MINT);
            return (hot && k.clicked()).then_some((value + 1) % 4);
        }
        if row.max == 1 && row.min == 0 {
            checkbox(c, vec2(748., y), 11., value != 0);
            return (hot && k.clicked()).then_some(1 - value);
        }
        let tip = matches!(
            row.key,
            "cl_hook_coll_tip_color" | "cl_chat_background_color"
        );
        if row.max == 0xffffff || tip {
            let tr = language(self.ru);
            if button(
                k,
                c,
                Rect::new(315., y - 15., 82., 30.),
                tr("Reset", "Сброс"),
                m,
                false,
            ) {
                return Some(default_color(row.key));
            }
            let tint = if row.key.ends_with("_body") || row.key.ends_with("_feet") {
                skin::tint(value)
            } else {
                color(value)
            };
            c.rounded(Rect::new(408., y - 15., 42., 30.), 5., tint);
            let width = if tip { 64. } else { 87. };
            for i in 0..if tip { 4 } else { 3 } {
                let shift = [16, 8, 0, 24][i];
                let x = 466. + i as f32 * if tip { 76. } else { 102. };
                let track = Rect::new(x, y - 13., width + 4., 26.);
                let n = ((value >> shift) & 255) as f32;
                for j in 0..22 {
                    let part = (j * 255 / 21) << shift;
                    let col = if i == 3 {
                        WHITE.with_alpha(j as f32 / 21.)
                    } else {
                        color((value & !(255 << shift)) | part)
                    };
                    c.draw_rectangle(
                        x + j as f32 * width / 22.,
                        y - 6.,
                        width / 22. + 0.1,
                        12.,
                        col,
                    );
                }
                c.draw_rectangle(x + width * n / 255., y - 10., 2., 20., WHITE);
                if track.contains(m) && k.clicked() {
                    self.settings.drag = Some((row.key, i));
                }
                if self.settings.drag == Some((row.key, i)) {
                    let next = (value & !(255 << shift))
                        | ((((m.x - x) / width).clamp(0., 1.) * 255.).round() as i32) << shift;
                    if next != value {
                        return Some(next);
                    }
                }
            }
            return None;
        }
        let dec = button(
            k,
            c,
            Rect::new(423., r.y + 2., 38., r.h - 4.),
            "−",
            m,
            false,
        );
        let inc = button(
            k,
            c,
            Rect::new(732., r.y + 2., 38., r.h - 4.),
            "+",
            m,
            false,
        );
        let track = Rect::new(474., r.y + 2., 164., r.h - 4.);
        let frac = row.fraction(value);
        c.rounded(
            Rect::new(track.x, y - 3., track.w, 6.),
            3.,
            BLACK.with_alpha(0.6),
        );
        c.draw_rectangle(track.x, y - 2., track.w * frac, 4., MINT);
        c.draw_circle(track.x + track.w * frac, y, 7., WHITE);
        let edit = Rect::new(644., r.y + 2., 82., r.h - 4.);
        if edit.contains(m) && k.clicked() {
            self.settings.number = Some((row.key, row.min, row.max));
            self.settings.draft = value.to_string();
            self.selected = true;
        }
        let editing = self
            .settings
            .number
            .is_some_and(|(key, _, _)| key == row.key);
        if editing || edit.contains(m) {
            c.rounded(
                edit,
                4.,
                if editing && self.selected {
                    BLUE
                } else {
                    WHITE.with_alpha(0.14)
                },
            );
        }
        let label = if editing {
            fit(c, &self.settings.draft, 78., 16)
        } else {
            value.to_string()
        };
        center(
            c,
            &label,
            685.,
            y + 6.,
            16,
            if editing { MINT } else { WHITE },
        );
        if track.contains(m) && k.clicked() {
            self.settings.drag = Some((row.key, 0));
        }
        let next = if self.settings.drag == Some((row.key, 0)) {
            row.absolute((m.x - track.x) / track.w)
        } else {
            (value + i32::from(inc) - i32::from(dec)).clamp(row.min, row.max)
        };
        (next != value).then_some(next)
    }
}

fn default_color(key: &str) -> i32 {
    if let Some(i) = hud::PACKED_COLORS.iter().position(|k| *k == key) {
        hud::Settings::default().packed_colors[i] as i32
    } else {
        Options::default_value(key).unwrap_or(65408)
    }
}

fn credits(c: &Canvas, k: &Keys, m: Vec2, p: &mut Panel) {
    let lines = include_str!("../../assets/credits.txt")
        .lines()
        .flat_map(|line| chat::wrap(line, 706., |s| c.width(s, 16)))
        .collect::<Vec<_>>();
    paginate(c, k, m, &mut p.page, lines.len().div_ceil(17), 54., 609.);
    for (i, line) in lines.into_iter().skip(17 * p.page).take(17).enumerate() {
        text(c, line, 58., 202. + i as f32 * 23., 16, WHITE);
    }
    for (i, (label, url)) in [
        ("DDNet staff", "https://ddnet.org/staff"),
        ("DDNet maps", "https://ddnet.org/releases/"),
        ("Teeworlds", "https://teeworlds.com/"),
    ]
    .into_iter()
    .enumerate()
    {
        if button(
            k,
            c,
            Rect::new(54. + i as f32 * 244., 114., 234., 45.),
            label,
            m,
            false,
        ) {
            p.error = files::open(url)
                .err()
                .map(|e| e.to_string())
                .unwrap_or_default();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn app() -> App {
        App::new(vec2(1024., 720.), Config::default(), None, false)
    }
    #[test]
    fn random_skin_respects_selected_profile() -> Result<()> {
        let mut a = app();
        a.skin_names = vec!["x_ninja".into(), "bluekitty".into()];
        a.config.dummy_colors.enabled = true;
        a.edit_dummy = true;
        let old = a.config.clone();
        a.random_skin([255; 16])?;
        assert_eq!(a.config.dummy_skin, "bluekitty");
        assert_ne!(a.config.dummy_colors.body, old.dummy_colors.body);
        assert_eq!(a.config.skin, old.skin);
        assert_eq!(a.config.colors, old.colors);
        Ok(())
    }
    #[test]
    fn overlay_slider_binds_and_text_bounds() -> Result<()> {
        let mut a = app();
        a.command("cl_overlay_entities 45")?;
        assert_eq!(a.options.cl_overlay_entities, 45);
        a.command("toggle cl_overlay_entities 45 75")?;
        assert_eq!(a.options.cl_overlay_entities, 75);
        assert!(a.command("cl_overlay_entities 101").is_err());
        assert!(a.command("cl_text_entities_size 19").is_err());
        a.command("cl_text_entities_size 20")?;
        assert_eq!(prefs::Preferences::panel(&a)["cl_text_entities_size"], 20);
        Ok(())
    }
    #[test]
    fn exact_numbers_and_laser_buttons() {
        let mut a = app();
        a.settings.number = Some(("inp_mousesens", 1, input::MOUSE_SENS_MAX));
        a.settings.draft = "0".into();
        assert!(!a.finish_number());
        assert!(a.settings.number.is_some());
        a.settings.draft = "3".into();
        assert!(a.finish_number());
        assert_eq!(a.keys.sensitivity, 0.03);
        assert!(a.settings.error.is_empty());
        let items = rows(&mut a, 4, 5);
        a.set_row("cl_laser_rifle_inner_color", 0x456789);
        a.set_lasers(&items, true);
        assert_eq!(a.options.cl_laser_dragger_inner_color, 0x456789);
        assert_eq!(
            a.options.cl_laser_sg_outline_color,
            a.options.cl_laser_rifle_outline_color
        );
        a.set_lasers(&items, false);
        for row in items {
            assert_eq!(
                prefs::Preferences::panel(&a)[row.key],
                default_color(row.key)
            );
        }
        a.set_row("cl_hook_coll_tip_color", 0xfe11aa77u32 as i32);
        assert_eq!(a.hud.packed_colors[3], 0xfe11aa77);
    }
    #[test]
    fn settings_widgets_have_readers_and_writers() -> Result<()> {
        let mut a = app();
        let mut keys = std::collections::BTreeSet::new();
        for (tab, sub) in [
            (1, 0),
            (3, 0),
            (4, 0),
            (4, 1),
            (4, 2),
            (4, 3),
            (4, 4),
            (4, 5),
            (5, 0),
            (6, 0),
            (7, 0),
            (8, 0),
            (3, 1),
        ] {
            a.edit_dummy = tab == 3 && sub == 1;
            let fields = rows(&mut a, tab, sub);
            assert!(!fields.is_empty());
            for row in fields {
                let key = row.key;
                if !keys.insert(key) {
                    continue;
                }
                let read = |a: &App| {
                    let v = &prefs::Preferences::panel(a)[key];
                    v.as_i64()
                        .map(|n| n as i32)
                        .or_else(|| v.as_bool().map(i32::from))
                        .unwrap_or_else(|| panic!("missing {key}"))
                };
                let original = read(&a);
                assert!((row.min..=row.max).contains(&original), "{key} {original}");
                let after = if original == row.min {
                    row.max
                } else {
                    row.min
                };
                a.set_row(key, after);
                assert_eq!(a.settings.error, "", "{key}");
                assert_eq!(read(&a), after, "{key}");
                a.set_row(key, original);
                assert_eq!(read(&a), original, "{key}");
            }
        }
        println!(
            "{} distinct numeric and color settings exercised through panel",
            keys.len()
        );
        assert!(keys.len() > 125);
        Ok(())
    }
    #[test]
    fn sound_switches_and_frame_limits() -> Result<()> {
        let mut a = app();
        a.command("snd_gun 0")?;
        assert!(!a.options.sound(0) && a.options.sound(12));
        a.command("snd_long_pain 0")?;
        assert!(!a.options.sound(12) && a.options.sound(3));
        a.command("snd_game 0")?;
        assert!(!a.options.sound(3) && a.options.sound(33));
        a.command("cl_refresh_rate 180")?;
        a.command("cl_refresh_rate_inactive 25")?;
        assert_eq!(a.options.rate(false, true, 0), 25);
        assert_eq!(a.options.rate(true, true, 0), 180);
        assert_eq!(a.options.rate(true, true, 120), 120);
        let mut saved = Value::Null;
        a.options.save(&mut saved);
        let mut restored = Options::default();
        restored.load(&saved);
        assert_eq!(restored.snd_gun, 0);
        assert_eq!(restored.cl_refresh_rate, 180);
        assert!(a.command("ui_settings_page 11").is_err());
        assert!(a.command("cl_laser_sg_inner_color 16777216").is_err());
        a.command("cl_laser_sg_inner_color 0x0000ff")?;
        assert_eq!(a.options.laser(1, 0).1.0, WHITE.0);
        assert_eq!(a.options.laser(6, 2).0.0, a.options.laser(3, 0).0.0);
        Ok(())
    }
}
