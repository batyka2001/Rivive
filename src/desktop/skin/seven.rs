use super::*;
use crate::wardrobe;
use anyhow::{Context, bail};
use rivive::Skin7;
use winit::keyboard::KeyCode;

fn current(cfg: &Config, dummy: bool) -> Skin7 {
    if dummy {
        cfg.dummy_skin7
            .clone()
            .unwrap_or_else(|| Skin7::from_legacy(&cfg.dummy_skin, cfg.dummy_colors))
    } else {
        cfg.skin7
            .clone()
            .unwrap_or_else(|| Skin7::from_legacy(&cfg.skin, cfg.colors))
    }
}
fn choices(app: &App, index: usize) -> impl Iterator<Item = &str> {
    matches!(index, 1 | 2)
        .then_some("")
        .into_iter()
        .chain(
            Skin7::TEXTURES[index]
                .iter()
                .copied()
                .filter(|s| !s.starts_with("x_")),
        )
        .chain(app.local_parts7[index].iter().map(String::as_str))
}

impl App {
    fn apply_skin7(&mut self, dummy: bool, skin: Option<Skin7>) -> Result<()> {
        let mut next = self.config.clone();
        if dummy {
            next.dummy_skin7 = skin;
        } else {
            next.skin7 = skin;
        }
        if let Some(main) = &mut self.client {
            main.update_profile(&next)?;
        }
        if let Some(other) = &mut self.dummy {
            other.client.update_profile(&next)?;
        }
        self.config = next;
        self.settings.values = serde_json::Value::Null;
        Ok(())
    }
    pub(in crate::desktop) fn skin7_command(&mut self, key: &str, arg: &str) -> Result<String> {
        let (profile, field) = key.split_once('_').context("missing skin option")?;
        let dummy = profile == "dummy7";
        let mut skin = current(&self.config, dummy);
        let val = binds::unquote(arg);
        let set = !arg.is_empty();
        let result = if field == "skin" {
            if set {
                if val == "auto" {
                    self.apply_skin7(dummy, None)?;
                    return Ok("auto".to_string());
                }
                skin = wardrobe::named(val)?;
            } else if (if dummy {
                &self.config.dummy_skin7
            } else {
                &self.config.skin7
            })
            .is_none()
            {
                return Ok("auto".into());
            }
            skin.preset_name()
                .map(str::to_owned)
                .or_else(|| {
                    wardrobe::list()
                        .into_iter()
                        .find(|(_, s)| s == &skin)
                        .map(|(n, _)| n)
                })
                .unwrap_or_else(|| "custom".to_owned())
        } else {
            let (option, part) = field.rsplit_once('_').context("missing skin part")?;
            let index = Skin7::NAMES
                .iter()
                .position(|&k| k == part)
                .context("unknown skin part")?;
            match option {
                "skin" => {
                    if set {
                        ensure!(
                            choices(self, index).any(|name| name == val),
                            "unknown 0.7 {part} texture"
                        );
                        skin.parts[index] = val.to_string();
                    }
                    skin.parts[index].clone()
                }
                "use_custom_color" => {
                    if set {
                        skin.custom[index] = match val {
                            "0" => false,
                            "1" => true,
                            _ => bail!("expected 0 or 1"),
                        };
                    }
                    u8::from(skin.custom[index]).to_string()
                }
                "color" => {
                    if set {
                        let value = if let Some(hex) =
                            val.strip_prefix("0x").or_else(|| val.strip_prefix("0X"))
                        {
                            u32::from_str_radix(hex, 16)?
                        } else if val.starts_with('-') && index == 1 {
                            val.parse::<i32>()? as u32
                        } else {
                            val.parse::<u32>()?
                        };
                        ensure!(
                            index == 1 || value <= 0xffffff,
                            "only markings support alpha"
                        );
                        skin.colors[index] = value as i32;
                    }
                    (skin.colors[index] as u32).to_string()
                }
                _ => bail!("unknown skin option"),
            }
        };
        if set {
            self.apply_skin7(dummy, Some(skin))?;
        }
        Ok(result)
    }
}

#[derive(Default)]
pub(super) struct Editor {
    drafts: [Option<Skin7>; 2],
    dialog: Option<Dialog>,
    personal: Option<Vec<(String, Skin7)>>,
    chosen: [Option<String>; 2],
    filter: String,
    filter_selected: bool,
    part: usize,
    edit: bool,
    page: usize,
    profile: Option<bool>,
    drag: Option<usize>,
}

struct Dialog {
    name: String,
    skin: Skin7,
    deleting: bool,
    selected: bool,
    error: String,
}

impl Editor {
    pub(super) fn modal(&mut self, r: &Renderer, app: &App, m: Vec2) -> bool {
        let Some(dialog) = &mut self.dialog else {
            return false;
        };
        let tr = language(app.ru);
        let c = &r.canvas;
        let k = &app.keys;
        let deleting = dialog.deleting;
        let title = if deleting {
            tr("Delete this preset?", "Удалить набор?")
        } else {
            tr("Save as a new preset", "Сохранить новый набор")
        };
        center(c, title, 512., 177., 28, WHITE);
        let pos = vec2(512., 273.);
        r.preview7(&dialog.skin, pos, 2.45, (m - pos).to_angle(), 0);
        if !deleting {
            k.edit(&mut dialog.name, 24, &mut dialog.selected);
        }
        c.rounded(
            Rect::new(269., 363., 486., 48.),
            8.,
            if dialog.selected {
                MINT.with_alpha(0.22)
            } else {
                BLACK.with_alpha(0.3)
            },
        );
        center(c, &fit(c, &dialog.name, 450., 22), 512., 394., 22, WHITE);
        let hint = if deleting {
            tr(
                "The active profile will keep its appearance.",
                "Внешность в профиле сохранится.",
            )
        } else {
            tr("Enter a unique name", "Введите свободное имя набора")
        };
        center(
            c,
            if dialog.error.is_empty() {
                hint
            } else {
                &dialog.error
            },
            512.,
            450.,
            17,
            MUTED,
        );
        if k.pressed(KeyCode::Escape)
            || button(
                k,
                c,
                Rect::new(269., 494., 235., 49.),
                tr("Cancel   Esc", "Отмена   Esc"),
                m,
                false,
            )
        {
            self.dialog = None;
            return true;
        }
        let label = if deleting {
            tr("Delete   Enter", "Удалить   Enter")
        } else {
            tr("Save   Enter", "Сохранить   Enter")
        };
        if k.pressed(KeyCode::Enter)
            || button(k, c, Rect::new(520., 494., 235., 49.), label, m, true)
        {
            let action = if deleting {
                wardrobe::remove
            } else {
                wardrobe::save
            };
            if let Err(err) = action(&dialog.name, &dialog.skin) {
                dialog.error = match err.to_string().as_str() {
                    "Invalid skin name" => tr("Invalid name", "Недопустимое имя"),
                    "Reserved skin name" => tr("Reserved name", "Это имя зарезервировано"),
                    _ if deleting => tr(
                        "Unable to delete. Reopen the picker.",
                        "Не удалось удалить. Откройте список заново.",
                    ),
                    _ => tr(
                        "Cannot save. Check the name and permissions.",
                        "Проверьте имя набора и права на запись.",
                    ),
                }
                .into();
                dialog.selected = !deleting;
            } else {
                self.filter = if deleting {
                    String::new()
                } else {
                    dialog.name.clone()
                };
                self.filter_selected = true;
                self.chosen[usize::from(app.edit_dummy)] = (!deleting).then(|| dialog.name.clone());
                self.personal = None;
                self.dialog = None;
                self.edit = false;
                self.page = 0;
            }
        }
        true
    }
}

impl Editor {
    pub(super) fn refresh(&mut self) {
        self.personal = None;
        self.profile = None;
    }
    pub(super) fn randomize(&mut self, app: &App) {
        let mut skin = current(&app.config, app.edit_dummy);
        let seed = *uuid::Uuid::new_v4().as_bytes();
        for i in 0..6 {
            let n = choices(app, i).count();
            skin.parts[i] = choices(app, i).nth(seed[i] as usize % n).unwrap().into();
            skin.custom[i] = true;
            skin.colors[i] = i32::from_be_bytes([
                if i == 1 { seed[15] } else { 0 },
                seed[i + 6],
                seed[i + 7],
                seed[i + 8],
            ]);
        }
        self.drafts[usize::from(app.edit_dummy)] = Some(skin);
        self.edit = true;
    }
    pub(super) fn show(&mut self, r: &Renderer, app: &mut App, m: Vec2) -> bool {
        let c = &r.canvas;
        let tr = language(app.ru);
        let keys = &app.keys;
        let press = |x, y, w, h, label: &str, active| {
            button(keys, c, Rect::new(x, y, w, h), label, m, active)
        };
        let dummy = app.edit_dummy;
        let slot = usize::from(dummy);
        let local = self.personal.get_or_insert_with(wardrobe::list);
        let draft =
            self.drafts[usize::from(dummy)].get_or_insert_with(|| current(&app.config, dummy));
        if press(361., 126., 155., 40., tr("Presets", "Наборы"), !self.edit) {
            self.edit = false;
        }
        if press(523., 126., 154., 40., tr("Edit parts", "Детали"), self.edit) {
            self.edit = true;
        }
        if keys.pressed(KeyCode::Tab) {
            self.edit = !self.edit;
        }
        if self.profile != Some(dummy) {
            self.profile = Some(dummy);
            self.drag = None;
            self.filter.clear();
            if self.chosen[slot].is_none() {
                self.chosen[slot] = local
                    .iter()
                    .find(|(_, skin)| skin == draft)
                    .map(|(name, _)| name.clone());
            }
            self.page = local
                .iter()
                .position(|(n, skin)| Some(n) == self.chosen[slot].as_ref() && skin == draft)
                .map(|pos| {
                    pos + Skin7::presets()
                        .iter()
                        .filter(|(n, _)| !n.starts_with("x_"))
                        .count()
                })
                .unwrap_or_else(|| {
                    Skin7::presets()
                        .iter()
                        .position(|(_, s)| s == draft)
                        .unwrap_or(0)
                })
                / 12;
        }
        if !keys.left_down() {
            self.drag = None;
        }
        if self.edit {
            if press(
                684.,
                126.,
                256.,
                40.,
                tr("Save as…   Ctrl+S", "Сохранить…   Ctrl+S"),
                false,
            ) || keys.ctrl_pressed(KeyCode::KeyS)
            {
                self.dialog = Some(Dialog {
                    name: String::new(),
                    skin: draft.clone(),
                    deleting: false,
                    selected: true,
                    error: String::new(),
                });
                return true;
            }
            let labels = [
                tr("Body", "Тело"),
                tr("Marking", "Рисунок"),
                tr("Decoration", "Украшение"),
                tr("Hands", "Руки"),
                tr("Feet", "Ноги"),
                tr("Eyes", "Глаза"),
            ];
            for (i, label) in labels.iter().enumerate() {
                let y = 179. + i as f32 * 39.;
                if press(361., y, 138., 34., label, self.part == i) {
                    self.part = i;
                }
                let prev = press(506., y, 38., 34., "‹", false);
                let next = press(769., y, 38., 34., "›", false);
                if prev || next {
                    let values = choices(app, i).collect::<Vec<_>>();
                    let n = values.len();
                    let pos = values
                        .iter()
                        .position(|&s| s == draft.parts[i])
                        .unwrap_or(0);
                    draft.parts[i] = values[(pos + if next { 1 } else { n - 1 }) % n].into();
                    self.part = i;
                }
                let name = if draft.parts[i].is_empty() {
                    tr("None", "Нет")
                } else {
                    &draft.parts[i]
                };
                if press(549., y, 215., 34., &fit(c, name, 201., 16), self.part == i) {
                    self.part = i;
                }
                if press(
                    814.,
                    y,
                    126.,
                    34.,
                    if draft.custom[i] {
                        tr("Custom", "Свой цвет")
                    } else {
                        tr("Original", "Исходный")
                    },
                    draft.custom[i],
                ) {
                    draft.custom[i] = !draft.custom[i];
                    self.part = i;
                }
            }
            let idx = self.part;
            let color = &mut draft.colors[idx];
            let label = [
                tr("Hue", "Тон"),
                tr("Saturation", "Насыщ."),
                tr("Lightness", "Светлота"),
                tr("Opacity", "Непрозр."),
            ];
            for (row, &shift) in [16, 8, 0, 24].iter().enumerate() {
                if row == 3 && idx != 1 {
                    break;
                }
                let y = 435. + row as f32 * 34.;
                let bar = Rect::new(488., y - 10., 391., 20.);
                if keys.clicked() && bar.contains(m) {
                    self.drag = Some(row);
                }
                if self.drag == Some(row) {
                    let value = (((m.x - bar.x) / bar.w).clamp(0., 1.) * 255.).round() as i32;
                    *color = (*color & !(255 << shift)) | (value << shift);
                    draft.custom[idx] = true;
                }
                let byte = (*color >> shift) & 255;
                text(c, label[row], 365., y + 6., 16, WHITE);
                for i in 0..64 {
                    let sample = (*color & !(255 << shift)) | ((i * 255 / 63) << shift);
                    let chan = |offset: u32| ((sample >> offset) & 255) as f32 / 255.;
                    let tint = skin::hsl(chan(16), chan(8), (61. + 194. * chan(0)) / 255.);
                    c.draw_rectangle(
                        bar.x + bar.w * i as f32 / 64.,
                        bar.y,
                        bar.w / 64.,
                        bar.h,
                        tint.with_alpha(if row == 3 { chan(24) } else { 1. }),
                    );
                }
                let x = bar.x + bar.w * byte as f32 / 255.;
                c.rounded(Rect::new(x - 4., y - 13., 8., 26.), 3., BLACK);
                c.rounded(Rect::new(x - 2., y - 11., 4., 22.), 2., WHITE);
                center(c, &byte.to_string(), 910., y + 6., 16, WHITE);
            }
        } else {
            let field = Rect::new(684., 126., 211., 40.);
            if keys.clicked() && field.contains(m) {
                self.filter_selected = true;
            }
            let old = self.filter.clone();
            keys.edit(&mut self.filter, 24, &mut self.filter_selected);
            if press(900., 126., 40., 40., "×", false) {
                self.filter.clear();
            }
            if old != self.filter {
                self.page = 0;
            }
            c.rounded(field, 7., BLACK.with_alpha(0.37));
            let search = if self.filter.is_empty() {
                tr("Type to search", "Поиск по имени")
            } else {
                &self.filter
            };
            text(
                c,
                &fit(c, search, 188., 16),
                696.,
                152.,
                16,
                if self.filter.is_empty() { MUTED } else { WHITE },
            );
            let query = self.filter.to_lowercase();
            let presets = Skin7::presets()
                .iter()
                .filter(|(name, _)| !name.starts_with("x_"))
                .map(|(n, s)| (*n, s, false))
                .chain(local.iter().map(|(n, s)| (n.as_str(), s, true)))
                .filter(|(n, _, _)| query.is_empty() || n.to_lowercase().contains(&query))
                .collect::<Vec<_>>();
            if presets.is_empty() {
                center(
                    c,
                    tr("No matching skins", "Ничего не найдено"),
                    650.,
                    339.,
                    23,
                    MUTED,
                );
            }
            let pages = presets.len().div_ceil(12).max(1);
            let back = press(361., 526., 66., 39., "‹", false)
                || keys.pressed(KeyCode::PageUp)
                || keys.wheel > 0.;
            let next = press(874., 526., 66., 39., "›", false)
                || keys.pressed(KeyCode::PageDown)
                || keys.wheel < 0.;
            if back || next {
                self.page = (self.page + if back { pages - 1 } else { 1 }) % pages;
            }
            self.page = self.page.min(pages - 1);
            center(
                c,
                &format!("{} / {pages}", self.page + 1),
                650.,
                552.,
                18,
                WHITE,
            );
            for (i, (name, skin, personal)) in presets
                .into_iter()
                .skip(self.page * 12)
                .take(12)
                .enumerate()
            {
                let rect = Rect::new(
                    361. + (i % 4) as f32 * 146.,
                    179. + (i / 4) as f32 * 115.,
                    140.,
                    108.,
                );
                let hot = rect.contains(m);
                if hot && keys.clicked() {
                    draft.clone_from(skin);
                    self.chosen[slot] = personal.then(|| name.to_owned());
                }
                c.rounded(
                    rect,
                    8.,
                    if skin == draft && self.chosen[slot].as_deref() == personal.then_some(name) {
                        MINT.with_alpha(0.38)
                    } else if hot {
                        WHITE.with_alpha(0.23)
                    } else {
                        BLACK.with_alpha(0.25)
                    },
                );
                let p = vec2(rect.x + 70., rect.y + 43.);
                r.preview7(skin, p, 1.28, (m - p).to_angle(), 0);
                center(
                    c,
                    &fit(c, name, 133., 16),
                    p.x,
                    rect.y + 94.,
                    16,
                    if personal { MINT } else { WHITE },
                );
            }
        }
        c.rounded(
            Rect::new(83., 126., 260., 439.),
            11.,
            BLACK.with_alpha(0.30),
        );
        let chosen = self.chosen[slot]
            .as_deref()
            .filter(|&n| local.iter().any(|(name, s)| name == n && s == draft));
        if chosen.is_none() {
            self.chosen[slot] = None;
        }
        let chosen = self.chosen[slot].as_deref();
        let label = chosen
            .or_else(|| draft.preset_name())
            .unwrap_or_else(|| tr("Custom", "Свой набор"));
        center(c, &fit(c, label, 244., 24), 213., 167., 24, WHITE);
        let p = vec2(213., 293.);
        let emote = app.config.join.eyes[usize::from(dummy)];
        r.preview7(draft, p, 3.6, (m - p).to_angle(), emote.into());
        for eye in 0..8 {
            let pos = vec2(120. + 62. * (eye % 4) as f32, 433. + 76. * (eye / 4) as f32);
            if eye < 6 {
                r.preview7(draft, pos, 1.08, (m - pos).to_angle(), eye);
            } else {
                r.team_preview7(draft, pos, 1.08, eye - 6);
            }
        }
        let auto = press(
            83.,
            592.,
            260.,
            51.,
            tr("Use 0.6 profile", "Взять скин 0.6"),
            false,
        );
        if !self.edit
            && let Some(name) = chosen
        {
            if press(
                361.,
                592.,
                276.,
                51.,
                tr("Delete preset", "Удалить набор"),
                false,
            ) || keys.pressed(KeyCode::Delete)
            {
                self.dialog = Some(Dialog {
                    name: name.into(),
                    skin: draft.clone(),
                    deleting: true,
                    selected: false,
                    error: String::new(),
                });
                return true;
            }
        } else {
            center(
                c,
                tr("Switch view   Tab", "Сменить вид   Tab"),
                498.,
                624.,
                16,
                MUTED,
            );
        }
        if auto
            || press(
                654.,
                592.,
                286.,
                51.,
                tr("Apply   Enter", "Применить   Enter"),
                true,
            )
            || keys.pressed(KeyCode::Enter)
        {
            let selected = (!auto).then(|| draft.clone());
            return match app.apply_skin7(dummy, selected) {
                Ok(()) => false,
                Err(err) => {
                    app.console.error(err.to_string());
                    true
                }
            };
        }
        true
    }
}
