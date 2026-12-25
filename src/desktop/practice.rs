use super::{
    ui::{MINT, MUTED, button, center, fit, text},
    *,
};
use anyhow::ensure;
use rivive::map::Document;
use std::{fs, path::PathBuf, thread::JoinHandle};
const ROWS: usize = 11;
struct Entry {
    path: Option<PathBuf>,
    name: String,
    edited: bool,
    backup: Option<(String, bool)>,
    search: String,
}
struct Preview {
    doc: Document,
    image: Texture,
    digest: Option<[u8; 32]>,
}
struct Thumbnail {
    doc: Document,
    digest: Option<[u8; 32]>,
    size: [u32; 2],
    pixels: Vec<u8>,
}
fn load(path: Option<PathBuf>, name: &str) -> Result<Thumbnail> {
    let (doc, digest) = match path {
        Some(path) => {
            let bytes = editor::read(&path)?;
            let hash = editor::digest(&bytes);
            (Document::open(bytes)?, Some(hash))
        }
        None => (Document::course(name)?, None),
    };
    let map = doc.map();
    let step = map.width.div_ceil(820).max(map.height.div_ceil(460)).max(1);
    let (w, h) = (map.width.div_ceil(step), map.height.div_ceil(step));
    let mut pixels = [15, 29, 49, 255].repeat(w * h);
    for (i, tile) in map.tiles.iter().enumerate() {
        let color = match tile {
            1 => [115, 151, 179, 255],
            2 => [243, 89, 101, 255],
            3 => [213, 223, 236, 255],
            9 | 12 | 203..=212 => [58, 132, 211, 255],
            220..=225 | 233..=238 | 240 => [255, 103, 152, 255],
            195..=202 | 226..=229 => [255, 195, 77, 255],
            33 | 192..=194 => [113, 237, 204, 255],
            34 => [255, 195, 77, 255],
            _ if map.tele.get(i).is_some_and(|t| t[1] > 0) => [204, 133, 237, 255],
            _ => continue,
        };
        let idx = 4 * ((i / map.width / step) * w + (i % map.width) / step);
        pixels[idx..idx + 4].copy_from_slice(&color);
    }
    Ok(Thumbnail {
        doc,
        digest,
        size: [w as u32, h as u32],
        pixels,
    })
}

#[derive(Default)]
pub(super) struct Practice {
    entries: Vec<Entry>,
    indices: Vec<usize>,
    query: String,
    selected: bool,
    row: usize,
    offset: usize,
    requested: Option<usize>,
    loading: Option<(usize, JoinHandle<Result<Thumbnail>>)>,
    preview: Option<Preview>,
    error: String,
    options: local::Options,
    backups: bool,
    confirm: Option<usize>,
}
impl Practice {
    pub fn new(app: &App) -> Self {
        let mut p = Self::default();
        for (dir, edited) in [
            (editor::directory().ok(), true),
            (app.config.maps.clone(), false),
        ] {
            let Some(dir) = dir else { continue };
            let Ok(entries) = fs::read_dir(dir) else {
                continue;
            };
            for item in entries.flatten().take(10000) {
                let path = item.path();
                if !item.file_type().is_ok_and(|t| t.is_file())
                    || !path.extension().is_some_and(|s| s == "map")
                {
                    continue;
                }
                let Some(name) = path.file_stem().and_then(|s| s.to_str()).map(str::to_owned)
                else {
                    continue;
                };
                p.entries.push(Entry {
                    path: Some(path),
                    search: name.to_lowercase(),
                    name,
                    edited,
                    backup: None,
                });
            }
        }
        p.entries.extend(Document::COURSES.map(|name| Entry {
            path: None,
            name: name.into(),
            search: name.to_lowercase(),
            edited: false,
            backup: None,
        }));
        p.entries.sort_by_key(|e| {
            (
                e.name != "Tutorial",
                e.path.is_some(),
                !e.edited,
                e.search.clone(),
            )
        });
        if let Ok(copies) = editor::backups::copies() {
            for item in copies {
                let date = item
                    .date
                    .and_utc()
                    .with_timezone(&chrono::Local)
                    .format("%Y-%m-%d %H:%M:%S")
                    .to_string();
                p.entries.push(Entry {
                    search: format!("{} {date}", item.map.to_lowercase()),
                    name: item.map,
                    path: Some(item.path),
                    edited: false,
                    backup: Some((date, item.automatic)),
                });
            }
        }
        p.filter();
        p
    }
    fn filter(&mut self) {
        let q = self.query.to_lowercase();
        self.indices = self
            .entries
            .iter()
            .enumerate()
            .filter(|(_, e)| e.backup.is_some() == self.backups && e.search.contains(&q))
            .map(|(i, _)| i)
            .collect();
        self.row = 0;
        self.offset = 0;
        self.confirm = None;
    }
    fn update(&mut self, c: &Canvas) {
        let index = self.indices.get(self.row).copied();
        if self
            .loading
            .as_ref()
            .is_some_and(|(_, job)| job.is_finished())
        {
            let (id, job) = self.loading.take().unwrap();
            if Some(id) == index {
                match job
                    .join()
                    .unwrap_or_else(|_| Err(anyhow::anyhow!("map reader stopped")))
                {
                    Ok(view) => {
                        self.preview = Some(Preview {
                            image: c.gpu.texture(
                                view.size[0],
                                view.size[1],
                                Some(&view.pixels),
                                false,
                            ),
                            doc: view.doc,
                            digest: view.digest,
                        })
                    }
                    Err(e) => self.error = e.to_string(),
                }
            }
        }
        if self.requested != index {
            self.confirm = None;
            self.preview = None;
            self.error.clear();
            if self.loading.is_none() {
                self.requested = index;
                if let Some(id) = index {
                    let path = self.entries[id].path.clone();
                    let name = self.entries[id].name.clone();
                    self.loading = Some((id, std::thread::spawn(move || load(path, &name))));
                }
            }
        }
    }
    fn start(&self) -> Result<local::Local> {
        let doc = &self.preview.as_ref().context("missing map")?.doc;
        ensure!(
            doc.map().tiles.iter().any(|v| matches!(v, 192..=194)),
            "no spawn tile"
        );
        let name = &self.entries[self.indices[self.row]].name;
        let label = if name.len() <= 60
            && name
                .chars()
                .all(|c| c.is_alphanumeric() || " _-".contains(c))
        {
            name.as_str()
        } else {
            "RiviveLocal"
        };
        local::Local::launch(&doc.playtest()?, label, self.options)
    }
    pub fn show(&mut self, c: &Canvas, app: &mut App, mouse: Vec2) -> bool {
        let tr = language(app.ru);
        let k = &app.keys;
        c.rounded(Rect::new(56., 46., 912., 626.), 14., BLACK.with_alpha(0.73));
        let picking = app.editor.is_some();
        text(
            c,
            if picking {
                tr("Open map", "Открыть карту")
            } else {
                tr("Local game", "Своя игра")
            },
            83.,
            99.,
            30,
            WHITE,
        );
        if button(
            k,
            c,
            Rect::new(789., 66., 151., 42.),
            tr("Back   Esc", "Назад   Esc"),
            mouse,
            false,
        ) || k.pressed(KeyCode::Escape)
        {
            app.local = None;
            app.error.clear();
            return false;
        }
        if app.local.is_some() {
            center(
                c,
                tr("Starting local server…", "Запуск локального сервера…"),
                512.,
                355.,
                24,
                MINT,
            );
            return true;
        }
        let maps = button(
            k,
            c,
            Rect::new(410., 66., 150., 42.),
            tr("Maps", "Карты"),
            mouse,
            !self.backups,
        );
        let copies = button(
            k,
            c,
            Rect::new(570., 66., 202., 42.),
            tr("Backups   Tab", "Копии   Tab"),
            mouse,
            self.backups,
        );
        if k.pressed(KeyCode::Tab) || maps && self.backups || copies && !self.backups {
            self.backups = !self.backups;
            self.query.clear();
            self.filter();
            app.error.clear();
        }
        let old = self.query.clone();
        k.edit(&mut self.query, 80, &mut self.selected);
        if self.query != old {
            self.filter();
            app.error.clear();
        }
        c.draw_rectangle(83., 132., 394., 42., WHITE.with_alpha(0.12));
        let query = if self.query.is_empty() {
            tr("Search maps", "Поиск по картам")
        } else {
            &self.query
        };
        text(
            c,
            &fit(c, query, 360., 19),
            98.,
            160.,
            19,
            if self.query.is_empty() { MUTED } else { WHITE },
        );
        let count = self.indices.len();
        let delta = i32::from(k.pressed(KeyCode::ArrowDown))
            - i32::from(k.pressed(KeyCode::ArrowUp))
            + (i32::from(k.pressed(KeyCode::PageDown)) - i32::from(k.pressed(KeyCode::PageUp)))
                * ROWS as i32
            - k.wheel.signum() as i32 * i32::from(k.wheel != 0.);
        self.row = self
            .row
            .saturating_add_signed(delta as isize)
            .min(count.saturating_sub(1));
        self.offset = self
            .offset
            .clamp((self.row + 1).saturating_sub(ROWS), self.row);
        for (i, &id) in self.indices.iter().skip(self.offset).take(ROWS).enumerate() {
            let row = i + self.offset;
            let y = 184. + i as f32 * 36.;
            let e = &self.entries[id];
            let rect = Rect::new(83., y, 394., 35.);
            let hover = rect.contains(mouse);
            if hover && k.clicked() {
                self.row = row;
                app.error.clear();
            }
            let color = if self.row == row {
                WHITE.with_alpha(0.2)
            } else {
                WHITE.with_alpha(if hover { 0.12 } else { 0.04 })
            };
            c.draw_rectangle(rect.x, y, rect.w, rect.h, color);
            let label = if let Some((date, _)) = &e.backup {
                format!("{}   {}", &date[5..16], e.name)
            } else {
                e.name.clone()
            };
            text(
                c,
                &fit(c, &label, 290., 17),
                96.,
                y + 24.,
                17,
                if self.row == row { MINT } else { WHITE },
            );
            if let Some((_, auto)) = e.backup.as_ref() {
                text(
                    c,
                    if *auto {
                        tr("Auto", "Авто")
                    } else {
                        tr("Manual", "Вручную")
                    },
                    393.,
                    y + 23.,
                    15,
                    MINT,
                );
            } else if e.path.is_none() {
                text(c, tr("Built-in", "В клиенте"), 393., y + 23., 15, MINT);
            } else if e.edited {
                text(c, tr("Saved", "Своя"), 403., y + 23., 15, MINT);
            }
        }
        self.update(c);
        let ready = self.preview.is_some();
        if let Some(view) = &self.preview {
            let map = view.doc.map();
            let scale = (423. / view.image.size.x).min(221. / view.image.size.y);
            let size = view.image.size;
            c.draw_rectangle(503., 132., 437., 238., Color::from_hex(0x0f1d31));
            c.sprite(
                &view.image,
                Rect::new(0., 0., size.x, size.y),
                vec2(721., 251.),
                size * scale,
                0.,
                false,
                WHITE,
            );
            let entry = &self.entries[self.indices[self.row]];
            if let Some((date, _)) = &entry.backup {
                c.draw_rectangle(503., 132., 193., 26., BLACK.with_alpha(0.86));
                text(c, date, 511., 151., 16, MINT);
            }
            text(c, &fit(c, &entry.name, 290., 21), 503., 401., 21, WHITE);
            text(
                c,
                &format!("{} × {}", map.width, map.height),
                804.,
                401.,
                17,
                MUTED,
            );
        } else if self.loading.is_some() {
            center(c, tr("Loading…", "Загрузка…"), 721., 251., 20, MUTED);
        } else if count == 0 {
            center(
                c,
                tr("No maps found", "Карты не найдены"),
                721.,
                251.,
                20,
                MUTED,
            );
        }
        if picking {
            let info = if self.backups {
                tr("Restore as a new copy", "Восстановить в отдельную карту")
            } else {
                tr("Open in the map editor", "Открыть в редакторе карт")
            };
            center(c, info, 721., 457., 20, MINT);
            if app.editor.as_ref().is_some_and(|e| e.unsaved()) {
                center(
                    c,
                    tr(
                        "Current map has unsaved changes",
                        "На текущей карте есть изменения",
                    ),
                    721.,
                    510.,
                    18,
                    PINK,
                );
            }
        } else {
            for (y, option, label) in [
                (415., &mut self.options.solo, tr("Solo mode", "Режим соло")),
                (
                    460.,
                    &mut self.options.endless,
                    tr("Endless hook", "Бесконечный крюк"),
                ),
                (
                    505.,
                    &mut self.options.practice,
                    tr("Practice · no rank", "Тренировка · без зачёта"),
                ),
            ] {
                let status = if *option {
                    tr("On", "Вкл")
                } else {
                    tr("Off", "Выкл")
                };
                text(c, label, 503., y + 27., 19, WHITE);
                if button(k, c, Rect::new(822., y, 118., 40.), status, mouse, *option) {
                    *option = !*option;
                }
            }
        }
        let edit = if self.confirm.is_some() {
            tr("Discard and open", "Сбросить и открыть")
        } else if self.backups {
            tr("Restore", "Восстановить")
        } else {
            tr("Edit", "В редактор")
        };
        let edit_rect = if picking {
            Rect::new(503., 557., 437., 48.)
        } else {
            Rect::new(503., 557., 205., 48.)
        };
        if ready
            && (button(
                k,
                c,
                edit_rect,
                &format!("{edit}  {}", if picking { "Enter" } else { "F4" }),
                mouse,
                picking,
            ) || k.pressed(KeyCode::F4)
                || picking && k.enter())
        {
            let id = self.indices[self.row];
            if self.confirm != Some(id) && app.editor.as_ref().is_some_and(|e| e.unsaved()) {
                self.confirm = Some(id);
            } else {
                let preview = self.preview.take().unwrap();
                let entry = &self.entries[id];
                let result = if self.backups {
                    editor::backups::recover_document(preview.doc, entry.name.clone())
                } else {
                    editor::Editor::from_preview(
                        preview.doc,
                        &entry.name,
                        preview.digest.filter(|_| entry.edited),
                    )
                };
                match result {
                    Ok(editor) => {
                        app.editor = Some(editor);
                        app.keys.reset();
                        app.browsing = false;
                        app.error.clear();
                        return false;
                    }
                    Err(e) => {
                        app.error = e.to_string();
                        self.requested = None;
                        return true;
                    }
                }
            }
        } else if ready
            && !picking
            && (button(
                k,
                c,
                Rect::new(718., 557., 222., 48.),
                tr("Start game   Enter", "Начать игру   Enter"),
                mouse,
                true,
            ) || k.enter())
        {
            match self.start() {
                Ok(local) => {
                    app.local = Some(local);
                    app.error.clear();
                }
                Err(e) => app.error = e.to_string(),
            }
        }
        let count = format!("{} / {}", (self.row + 1).min(count), count);
        text(c, &count, 86., 606., 17, MUTED);
        let builtin = self
            .indices
            .get(self.row)
            .map(|&id| &self.entries[id])
            .filter(|e| e.path.is_none())
            .map(|e| e.name.as_str());
        let hint = if picking {
            tr(
                "↑ ↓  Select map     Tab  Maps / backups     Esc  Cancel",
                "↑ ↓  Выбор карты     Tab  Карты / копии     Esc  Отмена",
            )
        } else {
            match builtin {
                Some(Document::FROST_SPRINT) => tr(
                    "Jump over the laser. Watch the rotating arm. Clear both low walls in one jump.",
                    "Перепрыгни лазер. Следи за вращением луча. Перелети обе стенки за один прыжок.",
                ),
                Some(Document::PORTAL_RUN) => tr(
                    "Pass Start and the gun tile. Shoot right, then left with the pistol. Run right to finish.",
                    "Пройди старт и тайл пистолета. Стреляй вправо, затем влево. Беги вправо до финиша.",
                ),
                _ => tr(
                    "↑ ↓  Select map     PgUp / PgDn  Page     Esc  Stop local game",
                    "↑ ↓  Выбор карты     PgUp / PgDn  Страница     Esc  Остановить игру",
                ),
            }
        };
        let error = if app.error.is_empty() {
            &self.error
        } else {
            &app.error
        };
        let (hint, color) = if error.is_empty() {
            (hint, MUTED)
        } else {
            (error.as_str(), Color::from_hex(0xffad97))
        };
        text(c, &fit(c, hint, 850., 17), 86., 643., 17, color);
        true
    }
}
