//! Gameplay-layer editor. A stroke is one undo operation, including lines
//! interpolated between successive pointer events.
use super::{
    ui::{INK, MINT, MUTED, button, center, fit, text},
    *,
};
use anyhow::{bail, ensure};
use rivive::map::{Cell, Document, PhysicsLayer};
mod art;
pub(super) mod backups;
mod files;
mod layers;
mod overview;
mod region;
use layers::Palette;
use std::{
    collections::{BTreeMap, VecDeque},
    fs,
    io::Write,
    path::PathBuf,
};
use winit::event::MouseButton;

const BRUSHES: &[(u8, &str, &str)] = &[
    (1, "Solid", "Стена"),
    (3, "No hook", "Без крюка"),
    (4, "No laser", "Нет луча"),
    (2, "Death", "Смерть"),
    (9, "Freeze", "Заморозка"),
    (11, "Unfreeze", "Разморозка"),
    (33, "Start", "Старт"),
    (34, "Finish", "Финиш"),
    (192, "Spawn", "Спавн"),
    (6, "Through", "Пропуск"),
    (16, "Wall jump", "Прыжок"),
    (32, "Refill", "Пополнение"),
    (0, "Erase", "Ластик"),
];
const LEFT: f32 = 174.;
const TOP: f32 = 64.;
const BOTTOM: f32 = 43.;
type Stroke = (PhysicsLayer, Vec<(usize, Cell)>);

pub(super) fn directory() -> Result<PathBuf> {
    Ok(super::demos::directory()?.with_file_name("maps"))
}
fn name(value: &str) -> Result<&str> {
    let s = value.strip_suffix(".map").unwrap_or(value);
    ensure!(
        !s.is_empty()
            && s.len() <= 60
            && !s.contains(['/', '\\', ':'])
            && !s.chars().any(char::is_control)
            && !matches!(s, "." | ".."),
        "invalid map name"
    );
    Ok(s)
}
fn path(s: &str) -> Result<PathBuf> {
    Ok(directory()?.join(format!("{}.map", name(s)?)))
}
pub(super) fn read(path: &PathBuf) -> Result<Vec<u8>> {
    let meta = fs::symlink_metadata(path)?;
    ensure!(
        meta.is_file() && meta.len() <= 128 * 1024 * 1024,
        "invalid map file"
    );
    Ok(fs::read(path)?)
}
pub(super) struct Editor {
    pub doc: Document,
    name: String,
    saved: Option<[u8; 32]>,
    dirty: bool,
    confirm: bool,
    layer: PhysicsLayer,
    palettes: [Cell; 6],
    page: Palette,
    pages: [[Cell; 4]; 2],
    style: layers::Style,
    overview: overview::Cache,
    brush: Cell,
    drag: Option<region::Drag>,
    stamp: Option<region::Stamp>,
    center: Vec2,
    scale: f32,
    zoom: camera::Zoom,
    zoom_goal: f32,
    zoom_anchor: Option<Vec2>,
    timer: backups::Timer,
    history_limit: usize,
    pan: Option<Vec2>,
    previous: Option<[i32; 2]>,
    stroke: BTreeMap<usize, Cell>,
    undo: VecDeque<Stroke>,
    redo: Vec<Stroke>,
    art_undo: VecDeque<rivive::MapArtSnapshot>,
    art_redo: Vec<rivive::MapArtSnapshot>,
    undo_kind: VecDeque<bool>,
    redo_kind: Vec<bool>,
    pub status: String,
    picker: Option<Box<practice::Practice>>,
    dialog: Option<files::Dialog>,
    selecting_layer: bool,
    last_pick: Option<usize>,
}
pub(super) fn digest(data: &[u8]) -> [u8; 32] {
    use sha2::Digest;
    sha2::Sha256::digest(data).into()
}
impl Editor {
    pub(super) fn from_preview(
        doc: Document,
        title: &str,
        saved: Option<[u8; 32]>,
    ) -> Result<Self> {
        let title = if saved.is_some() {
            name(title)?.to_owned()
        } else {
            let mut prefix = title.to_owned();
            while prefix.len() > 44 {
                prefix.pop();
            }
            let mut candidate = format!("{prefix}_edit");
            let mut n = 1;
            while path(&candidate)?.try_exists()? {
                candidate = format!("{prefix}_edit{n}");
                n += 1;
            }
            candidate
        };
        Ok(Self::new(doc, title, saved))
    }
    pub(super) fn unsaved(&self) -> bool {
        self.dirty
    }
    pub(super) fn confirm_close(&mut self) -> bool {
        if self.dirty && !self.confirm {
            self.confirm = true;
            return false;
        }
        true
    }
    fn new(doc: Document, name: String, saved: Option<[u8; 32]>) -> Self {
        let map = doc.map();
        let mid = vec2(map.width as f32, map.height as f32) * 16.;
        let scale = (810. / (2. * mid.x))
            .min(565. / (2. * mid.y))
            .clamp(0.35, 1.8);
        let center = if scale == 0.35
            && let Some(i) = map.tiles.iter().position(|&id| id == 192)
        {
            vec2((i % map.width) as f32, (i / map.width) as f32) * 32.
        } else {
            mid
        };
        let mut zoom = camera::Zoom::default();
        zoom.advance(scale.recip(), 0., 0);
        Self {
            doc,
            zoom,
            zoom_goal: scale.recip(),
            zoom_anchor: None,
            timer: Default::default(),
            history_limit: settings::Options::default().cl_editor_max_history as usize,
            name,
            saved,
            dirty: false,
            confirm: false,
            layer: PhysicsLayer::Game,
            page: Palette::Tiles,
            pages: std::array::from_fn(|i| [0, 206, 198, 233].map(|id| [id, i as u8, 0, 0, 0, 0])),
            style: layers::Style {
                labels: true,
                label_size: 10.,
                items: false,
            },
            overview: Default::default(),
            palettes: [
                [1, 0, 0, 0, 0, 0],
                [26, 1, 0, 0, 0, 0],
                [29, 5, 0, 0, 0, 0],
                [9, 0, 0, 0, 0, 0],
                [24, 1, 0, 3, 0, 0],
                [68, 1, 0, 0, 0, 0],
            ],
            drag: None,
            stamp: None,
            brush: [1, 0, 0, 0, 0, 0],
            center,
            scale,
            pan: None,
            previous: None,
            stroke: BTreeMap::new(),
            undo: VecDeque::new(),
            redo: vec![],
            art_undo: VecDeque::new(),
            art_redo: vec![],
            undo_kind: VecDeque::new(),
            redo_kind: vec![],
            status: String::new(),
            picker: None,
            dialog: None,
            selecting_layer: false,
            last_pick: None,
        }
    }
    fn save(&mut self, as_name: Option<&str>) -> Result<()> {
        self.write_map(as_name, false)
    }
    fn write_map(&mut self, as_name: Option<&str>, copy: bool) -> Result<()> {
        self.commit();
        let target = name(as_name.unwrap_or(&self.name))?.to_owned();
        ensure!(
            !copy || target != self.name,
            "choose a different name for the copy"
        );
        let output = path(&target)?;
        fs::create_dir_all(directory()?)?;
        let data = self.doc.encode()?;
        let temp = output.with_extension(format!("{}.part", uuid::Uuid::new_v4()));
        let mut f = fs::File::create_new(&temp)?;
        let result = (|| -> Result<()> {
            f.write_all(&data)?;
            f.sync_all()?;
            if self.name == target
                && let Some(expected) = self.saved
            {
                ensure!(
                    digest(&read(&output)?) == expected,
                    "map changed on disk, use editor_save_as"
                );
                fs::rename(&temp, &output)?;
            } else {
                fs::hard_link(&temp, &output)
                    .context("cannot save, try editor_save_as with a new name")?;
            }
            Ok(())
        })();
        let _ = fs::remove_file(temp);
        result?;
        if copy {
            self.status = output.display().to_string();
            return Ok(());
        }
        self.name = target;
        self.saved = Some(digest(&data));
        self.timer = Default::default();
        self.dirty = false;
        self.confirm = false;
        self.status = output.display().to_string();
        Ok(())
    }
    fn write_cell(&mut self, i: usize, brush: Cell) -> Result<()> {
        let old = self
            .doc
            .layer_cell(self.layer, i)
            .context("outside layer")?;
        if old != brush {
            self.doc.set_layer_cell(self.layer, i, brush)?;
            self.overview.invalidate(i, self.doc.map().width);
            self.stroke.entry(i).or_insert(old);
            self.dirty = true;
            self.status.clear();
            self.confirm = false;
        }
        Ok(())
    }
    fn paint(&mut self, cell: [i32; 2], brush: Cell) {
        let [x, y] = self.previous.unwrap_or(cell);
        let dx = cell[0] - x;
        let dy = cell[1] - y;
        let steps = dx.abs().max(dy.abs()).max(1);
        for n in 0..=steps {
            let at = |base: i32, d: i32| base + (d as f32 * n as f32 / steps as f32).round() as i32;
            if let Some(i) = self.doc.map().index(at(x, dx), at(y, dy))
                && let Err(err) = self.write_cell(i, brush)
            {
                self.status = err.to_string();
                break;
            }
        }
        self.previous = Some(cell);
    }
    fn commit(&mut self) {
        self.previous = None;
        if self.stroke.is_empty() {
            return;
        }
        if self.layer == PhysicsLayer::Tele {
            self.doc.refresh_exits();
        }
        self.undo.push_back((
            self.layer,
            std::mem::take(&mut self.stroke).into_iter().collect(),
        ));
        self.undo_kind.push_back(false);
        self.redo.clear();
        self.art_redo.clear();
        self.redo_kind.clear();
        self.timer.changed();
        self.trim_history();
    }
    fn trim_history(&mut self) {
        while self.undo_kind.len() > self.history_limit
            || (self.undo.len() > 1
                && self.undo.iter().map(|s| s.1.len()).sum::<usize>() > 1_000_000)
        {
            if self.undo_kind.len() > self.history_limit {
                if let Some(is_art) = self.undo_kind.pop_front() {
                    if is_art {
                        self.art_undo.pop_front();
                    } else {
                        self.undo.pop_front();
                    }
                }
            } else if let Some(pos) = self.undo_kind.iter().position(|&is_art| !is_art) {
                self.undo_kind.remove(pos);
                self.undo.pop_front();
            } else {
                break;
            }
        }
    }
    fn history(&mut self, redo: bool) {
        self.commit();
        let Some(is_art) = (if redo {
            self.redo_kind.pop()
        } else {
            self.undo_kind.pop_back()
        }) else {
            return;
        };
        if is_art {
            let Some(snap) = (if redo {
                self.art_redo.pop()
            } else {
                self.art_undo.pop_back()
            }) else {
                return;
            };
            let prev = self.doc.swap_art_snapshot(snap);
            if redo {
                self.art_undo.push_back(prev);
                self.undo_kind.push_back(true);
                self.trim_history();
            } else {
                self.art_redo.push(prev);
                self.redo_kind.push(true);
            }
        } else {
            let Some(mut action) = (if redo {
                self.redo.pop()
            } else {
                self.undo.pop_back()
            }) else {
                return;
            };
            self.select_layer(action.0);
            for (i, tile) in &mut action.1 {
                let prev = self.doc.layer_cell(self.layer, *i).unwrap();
                self.doc.set_layer_cell(self.layer, *i, *tile).unwrap();
                self.overview.invalidate(*i, self.doc.map().width);
                *tile = prev;
            }
            if self.layer == PhysicsLayer::Tele {
                self.doc.refresh_exits();
            }
            if redo {
                self.undo.push_back(action);
                self.undo_kind.push_back(false);
                self.trim_history();
            } else {
                self.redo.push(action);
                self.redo_kind.push(false);
            }
        }
        self.timer.changed();
        self.dirty = true;
        self.status.clear();
        self.confirm = false;
    }
    fn view(&self) -> View {
        View {
            half: vec2((1024. + LEFT) * 0.5, (720. + TOP - BOTTOM) * 0.5),
            scale: self.scale,
            center: self.center,
        }
    }
    fn world(&self, p: Vec2) -> Vec2 {
        self.center + (p - self.view().half) / self.scale
    }
    fn interact(&mut self, keys: &Keys, mouse: Vec2, opts: &settings::Options) {
        if self.history_limit != opts.cl_editor_max_history as usize {
            self.history_limit = opts.cl_editor_max_history as usize;
            self.trim_history();
            while self.redo_kind.len() > self.history_limit {
                if self.redo_kind.remove(0) {
                    self.art_redo.remove(0);
                } else {
                    self.redo.remove(0);
                }
            }
        }
        let area = Rect::new(LEFT, TOP, 1024. - LEFT, 720. - TOP - BOTTOM);
        if !keys.focused || keys.overlay_open() {
            self.commit();
            self.pan = None;
            self.drag = None;
            return;
        }
        self.layer_input(keys, mouse);
        let axis = |a, b| i32::from(keys.down(a)) - i32::from(keys.down(b));
        let shift = vec2(
            axis(KeyCode::ArrowRight, KeyCode::ArrowLeft) as f32,
            axis(KeyCode::ArrowDown, KeyCode::ArrowUp) as f32,
        );
        self.center += shift * keys.dt.min(0.1) * 460. / self.scale;
        let steps = if area.contains(mouse) { keys.wheel } else { 0. }
            + 3. * (i32::from(keys.pressed(KeyCode::NumpadAdd))
                - i32::from(keys.pressed(KeyCode::NumpadSubtract))) as f32;
        let reset = keys.pressed(KeyCode::NumpadMultiply);
        if steps != 0. || reset {
            self.zoom_anchor = (opts.ed_zoom_target != 0 && area.contains(mouse)).then_some(mouse);
            self.zoom_goal = if reset {
                1.
            } else {
                self.zoom_goal * 1.1f32.powf(-steps)
            };
        }
        let max = if opts.ed_limit_max_zoom_level != 0 {
            20.
        } else {
            2000.
        };
        self.zoom_goal = self.zoom_goal.clamp(0.1, max);
        let anchor = self.zoom_anchor.unwrap_or(self.view().half);
        let before = self.world(anchor);
        self.zoom
            .advance(self.zoom_goal, keys.dt, opts.ed_smooth_zoom_time);
        self.scale = self.zoom.value.unwrap_or(1.).clamp(0.1, max).recip();
        self.center += before - self.world(anchor);
        if keys.down(KeyCode::Space) && keys.left_down() && area.contains(mouse) {
            if let Some(old) = self.pan.replace(mouse) {
                self.center -= (mouse - old) / self.scale;
            }
        } else {
            self.pan = None;
        }
        let map = self.doc.map();
        self.center = self
            .center
            .clamp(Vec2::ZERO, vec2(map.width as f32, map.height as f32) * 32.);
        let cell = (self.world(mouse) / 32.).floor().as_ivec2();
        let inside = area.contains(mouse) && self.pan.is_none();
        let right = MouseButton::Right;
        if !keys.button_down(right) {
            self.selecting_layer = false;
        }
        if inside
            && opts.ed_layer_selector != 0
            && keys.button_pressed(right)
            && keys.ctrl_right_click
        {
            self.selecting_layer = true;
            self.commit();
            self.drag = None;
            if let Some(i) = self.doc.map().index(cell.x, cell.y) {
                let layers = PhysicsLayer::ALL;
                let start = if self.last_pick == Some(i) {
                    self.layer as usize + 1
                } else {
                    0
                };
                if let Some(layer) = layers
                    .into_iter()
                    .cycle()
                    .skip(start)
                    .take(layers.len())
                    .find(|&layer| self.doc.layer_cell(layer, i).is_some_and(|b| b[0] != 0))
                {
                    self.select_layer(layer);
                    self.last_pick = Some(i);
                }
            }
        }
        if self.selecting_layer {
            return;
        }
        if self.region_input(keys, cell, inside) {
            return;
        }
        if inside {
            if keys.button_pressed(MouseButton::Middle)
                && let Some(i) = self.doc.map().index(cell.x, cell.y)
            {
                self.stamp = None;
                let sample = self.doc.layer_cell(self.layer, i).unwrap();
                if sample[0] == 0 {
                    self.brush[0] = 0;
                } else {
                    self.set_page(Palette::for_id(sample[0]));
                    self.brush = sample;
                }
            }
            let erase =
                keys.button_down(MouseButton::Right) || keys.button_pressed(MouseButton::Right);
            if erase || keys.left_down() || keys.clicked() {
                self.paint(
                    cell.to_array(),
                    if erase || self.brush[0] == 0 {
                        [0; 6]
                    } else {
                        self.brush
                    },
                );
                return;
            }
        }
        self.commit();
    }
}

impl App {
    pub(super) fn editor_command(&mut self, cmd: &str, arg: &str) -> Result<()> {
        ensure!(
            self.client.is_none() && self.pending.is_none() && self.local.is_none(),
            "disconnect first"
        );
        if cmd == "editor_backups" {
            return backups::list(self, arg);
        }
        if cmd == "editor_backup" {
            let editor = self.editor.as_mut().context("open the editor first")?;
            let id = editor.backup(None)?;
            editor.status = format!("{}  {id}", language(self.ru)("Backup", "Копия"));
            self.console.print(editor.status.clone());
            return Ok(());
        }
        if matches!(cmd, "editor_save_as" | "editor_save_copy") {
            return self
                .editor
                .as_mut()
                .context("open the editor first")?
                .write_map(Some(arg), cmd == "editor_save_copy");
        }
        if cmd == "editor_test" {
            ensure!(
                !self
                    .editor
                    .as_ref()
                    .is_some_and(|e| e.picker.is_some() || e.dialog.is_some()),
                "close the map dialog first"
            );
            return self.test_map();
        }
        ensure!(self.editor.is_none(), "close the editor first");
        let editor = if cmd == "editor_recover" {
            backups::recover(arg)?
        } else if cmd == "editor_new" || arg.is_empty() {
            let mut args = arg.split_whitespace();
            let title = if let Some(value) = args.next() {
                name(value)?.to_owned()
            } else {
                let mut n = 1;
                while path(&format!("Race{n}"))?.try_exists()? {
                    n += 1;
                }
                format!("Race{n}")
            };
            let w = args.next().unwrap_or("36").parse()?;
            let h = args.next().unwrap_or("16").parse()?;
            ensure!(args.next().is_none(), "editor_new Name Width Height");
            ensure!(!path(&title)?.try_exists()?, "map exists, open with editor");
            Editor::new(Document::new(w, h)?, title, None)
        } else {
            let original = path(arg)?;
            let title = name(arg)?;
            let packaged = self
                .config
                .maps
                .as_ref()
                .map(|dir| dir.join(format!("{title}.map")));
            let (bytes, saved) = if original.is_file() {
                let bytes = read(&original)?;
                let sum = digest(&bytes);
                (bytes, Some(sum))
            } else {
                let bytes = if let Some(file) = packaged.filter(|p| p.is_file()) {
                    read(&file)?
                } else if Document::COURSES.contains(&title) {
                    Document::course(title)?.encode()?
                } else {
                    bail!("map not found")
                };
                (bytes, None)
            };
            Editor::from_preview(Document::open(bytes)?, title, saved)?
        };
        self.editor = Some(editor);
        self.browsing = false;
        self.keys.console_open = false;
        self.keys.reset();
        Ok(())
    }
}

impl Renderer {
    pub(super) fn edit_map(&self, app: &mut App) {
        let c = &self.canvas;
        if let Some(mut picker) = app.editor.as_mut().unwrap().picker.take() {
            let mouse = c.menu_layout(app.keys.cursor);
            c.clear_background(Color::from_hex(0x132940));
            if app.keys.overlay_open() || picker.show(c, app, mouse) {
                app.editor.as_mut().unwrap().picker = Some(picker);
            } else {
                app.keys.reset();
            }
            return;
        }
        let k = &app.keys;
        let mouse = c.menu_layout(k.cursor);
        let tr = language(app.ru);
        let e = app.editor.as_mut().unwrap();
        e.style = layers::Style {
            labels: app.options.cl_text_entities_editor != 0,
            label_size: app.options.gfx_text_overlay as f32,
            items: app.options.ed_show_ingame_entities != 0,
        };
        let enabled = !k.overlay_open() && app.local.is_none() && e.dialog.is_none();
        if enabled {
            e.interact(k, mouse, &app.options);
            e.autosave(&app.options, app.ru);
        } else {
            e.commit();
            e.drag = None;
            e.pan = None;
        }
        let v = e.view();
        let map = e.doc.map();
        let step = 32. * v.scale;
        let a = v.screen(Vec2::ZERO);
        let size = vec2(map.width as f32, map.height as f32) * step;
        c.draw_rectangle(0., 0., 1024., 720., Color::from_hex(0x0b1626));
        c.draw_rectangle(a.x, a.y, size.x, size.y, Color::from_hex(0x1d3249));
        let (cols, rows) = v.tiles();
        let cols = (*cols.start()).max(0)..=(*cols.end()).min(map.width as i32);
        let rows = (*rows.start()).max(0)..=(*rows.end()).min(map.height as i32);
        let overview = step < 10. && cols.clone().count() * rows.clone().count() > 8192;
        if overview {
            e.overview.draw(self, &e.doc, e.layer, v);
        }
        for x in cols.clone() {
            if step < 5. && x % 5 != 0 || step < 1. {
                continue;
            }
            let px = a.x + x as f32 * step;
            c.draw_line(
                px,
                a.y,
                px,
                a.y + size.y,
                1.,
                MUTED.with_alpha(if x % 5 == 0 { 0.25 } else { 0.1 }),
            );
        }
        for y in rows {
            let py = a.y + y as f32 * step;
            if step >= 5. || step >= 1. && y % 5 == 0 {
                c.draw_line(
                    a.x,
                    py,
                    a.x + size.x,
                    py,
                    1.,
                    MUTED.with_alpha(if y % 5 == 0 { 0.25 } else { 0.1 }),
                );
            }
            if overview {
                continue;
            }
            for x in cols.clone() {
                let Some(i) = map.index(x, y) else { continue };
                let pos = v.screen(vec2(x as f32 + 0.5, y as f32 + 0.5) * 32.);
                if e.layer != PhysicsLayer::Game {
                    self.layer_tile(
                        PhysicsLayer::Game,
                        [map.tiles[i], map.flags[i], 0, 0, 0, 0],
                        pos,
                        step,
                        0.38,
                        e.style,
                    );
                }
                self.layer_tile(
                    e.layer,
                    e.doc.layer_cell(e.layer, i).unwrap(),
                    pos,
                    step,
                    1.,
                    e.style,
                );
            }
        }
        let cell = (e.world(mouse) / 32.).floor().as_ivec2();
        if enabled
            && e.pan.is_none()
            && (e.drag.is_some()
                || Rect::new(LEFT, TOP, 1024. - LEFT, 720. - TOP - BOTTOM).contains(mouse))
        {
            e.preview(self, cell);
            if e.drag.is_none()
                && e.stamp.is_none()
                && let Some(i) = map.index(cell.x, cell.y)
                && let Some(hover) = e.doc.layer_cell(e.layer, i)
                && hover[0] != 0
            {
                let info = e.describe(hover, app.ru);
                let top = if mouse.y < TOP + 48. {
                    720. - BOTTOM - 36.
                } else {
                    TOP + 5.
                };
                c.draw_rectangle(
                    LEFT + 6.,
                    top,
                    c.width(&info, 15) + 24.,
                    30.,
                    INK.with_alpha(0.94),
                );
                text(c, &info, LEFT + 18., top + 20., 15, WHITE);
            }
        }
        c.draw_rectangle(0., 0., 1024., TOP, INK);
        c.draw_rectangle(0., TOP, LEFT, 720. - TOP, INK);
        c.draw_rectangle(0., 720. - BOTTOM, 1024., BOTTOM, INK);
        c.draw_rectangle(0., TOP - 2., 1024., 2., MINT.with_alpha(0.7));
        let label = format!(
            "{}{}   ·   {} × {}",
            e.name,
            if e.dirty { " *" } else { "" },
            map.width,
            map.height
        );
        text(c, &fit(c, &label, 190., 18), 14., 39., 18, WHITE);
        let open = button(
            k,
            c,
            Rect::new(207., 12., 110., 38.),
            tr("Open", "Открыть"),
            mouse,
            false,
        );
        button(
            k,
            c,
            Rect::new(8., 69., 158., 37.),
            layers::title(e.layer, app.ru),
            mouse,
            false,
        );
        if matches!(e.layer, PhysicsLayer::Game | PhysicsLayer::Switch) {
            for (i, (page, key, title)) in [
                (
                    Palette::Traps,
                    "H",
                    tr("Lasers and traps", "Лазеры и ловушки"),
                ),
                (
                    Palette::Items,
                    "J",
                    tr("Spawns and pickups", "Спавны и предметы"),
                ),
                (
                    Palette::Devices,
                    "K",
                    tr("Plasma, draggers, doors", "Плазма, тяга и двери"),
                ),
            ]
            .into_iter()
            .enumerate()
            {
                let r = layers::page_rect(i);
                button(k, c, r, key, mouse, e.page == page);
                if r.contains(mouse) {
                    let tip = if e.page == page {
                        tr("Back to tiles", "Вернуться к тайлам")
                    } else {
                        title
                    };
                    c.draw_rectangle(LEFT, 599., c.width(tip, 16) + 24., 36., INK);
                    text(c, tip, LEFT + 12., 623., 16, MINT);
                }
            }
        }
        let (palette, step) = e.palette();
        for (i, &(id, en, ru)) in palette.iter().enumerate() {
            let y = 111. + i as f32 * step;
            let r = Rect::new(9., y, LEFT - 18., step - 2.);
            let active = id == e.brush[0];
            if active || r.contains(mouse) {
                c.draw_rectangle(
                    r.x,
                    r.y,
                    r.w,
                    r.h,
                    if active {
                        MINT
                    } else {
                        Color::from_hex(0x304e6c)
                    },
                );
            }
            let mut preview = e.brush;
            preview[0] = id;
            self.layer_tile(
                e.layer,
                preview,
                vec2(31., y + r.h * 0.5),
                r.h.min(31.),
                1.,
                e.style,
            );
            text(
                c,
                tr(en, ru),
                53.,
                y + r.h * 0.5 + 5.,
                16,
                if active { INK } else { WHITE },
            );
            if enabled && k.clicked() && r.contains(mouse) {
                e.stamp = None;
                if e.layer == PhysicsLayer::Switch
                    && matches!(id, 98 | 99) != matches!(e.brush[0], 98 | 99)
                {
                    e.brush[3] = 0;
                }
                if e.page != Palette::Tiles && e.layer == PhysicsLayer::Switch {
                    e.brush[2] = 0;
                    e.brush[3] = 0;
                }
                e.brush[0] = id;
                if e.layer == PhysicsLayer::Game {
                    e.brush[1] = 0;
                }
            }
        }
        text(
            c,
            &format!("{}  {}  ·  {}%", cell.x, cell.y, (e.scale * 100.).round()),
            17.,
            657.,
            15,
            MUTED,
        );
        e.parameters(c, k, mouse, app.ru, enabled);
        if enabled && app.options.ed_showkeys != 0 {
            let pressed = k.pressed_names();
            if !pressed.is_empty() {
                let line = fit(c, &pressed.join(" + "), 780., 18);
                let x = 995. - c.width(&line, 18);
                c.draw_rectangle(x - 12., 632., 1008. - x + 12., 34., INK.with_alpha(0.9));
                text(c, &line, x, 655., 18, MINT);
            }
        }
        let mut action = None;
        for (i, (x, w, label)) in [
            (325., 105., tr("Undo", "Назад")),
            (438., 110., tr("Redo", "Вперёд")),
            (556., 128., tr("Save", "Сохранить")),
            (692., 175., tr("Playtest   F5", "Проверить   F5")),
            (875., 132., tr("Exit   Esc", "Выход   Esc")),
        ]
        .into_iter()
        .enumerate()
        {
            if button(k, c, Rect::new(x, 12., w, 38.), label, mouse, i == 3) {
                action = Some(i);
            }
        }
        let line = if app.local.is_some() {
            tr(
                "Starting local server…    Esc   Cancel",
                "Запуск локального сервера…    Esc   Отмена",
            )
        } else if e.confirm {
            tr(
                "Unsaved changes. Esc again to discard or Ctrl+S to save.",
                "Есть изменения. Ещё раз Esc для выхода без сохранения или Ctrl+S для сохранения.",
            )
        } else if e.stamp.is_some() && e.status.is_empty() {
            tr(
                "LMB  Paste     Shift + drag  Repeat     R / T  Rotate     N / M  Flip     Esc  Drop brush",
                "ЛКМ  Вставить     Shift + ЛКМ  Повторить     R / T  Поворот     N / M  Отразить     Esc  Снять кисть",
            )
        } else if !e.status.is_empty() {
            e.status.as_str()
        } else {
            tr(
                "Tab / 1–6  Layer     LMB  Paint     RMB  Erase     MMB  Pick     Shift + drag  Fill     Ctrl + drag  Copy",
                "Tab / 1–6  Слой     ЛКМ  Рисовать     ПКМ  Стереть     СКМ  Образец     Shift + ЛКМ  Залить     Ctrl + ЛКМ  Копировать",
            )
        };
        center(
            c,
            &fit(c, line, 992., 16),
            512.,
            705.,
            16,
            if e.confirm { PINK } else { MUTED },
        );
        if let Some(mut dialog) = e.dialog.take() {
            if k.overlay_open() || dialog.show(c, k, mouse, e, app.ru) {
                e.dialog = Some(dialog);
            } else {
                app.keys.reset();
            }
            return;
        }
        if !enabled {
            if !k.overlay_open() && k.pressed(KeyCode::Escape) {
                app.local = None;
            }
            return;
        }
        if open || k.ctrl_pressed(KeyCode::KeyO) || k.ctrl_pressed(KeyCode::KeyL) {
            e.commit();
            e.confirm = false;
            e.drag = None;
            e.pan = None;
            let picker = practice::Practice::new(app);
            app.editor.as_mut().unwrap().picker = Some(Box::new(picker));
            app.keys.reset();
            return;
        }
        let save_as = k.ctrl_pressed(KeyCode::KeyS) && k.shift_pressed(KeyCode::KeyS);
        if save_as || k.ctrl_pressed(KeyCode::KeyN) {
            e.commit();
            e.confirm = false;
            e.drag = None;
            e.pan = None;
            e.dialog = Some(files::Dialog::new(e, save_as, k.alt_pressed(KeyCode::KeyS)));
            app.keys.reset();
            return;
        }
        if k.ctrl_pressed(KeyCode::KeyZ) {
            action = Some(0);
        }
        if k.ctrl_pressed(KeyCode::KeyY) {
            action = Some(1);
        }
        if k.ctrl_pressed(KeyCode::KeyS) {
            action = Some(2);
        }
        if k.ctrl_pressed(KeyCode::KeyB) {
            action = Some(5);
        }
        if k.pressed(KeyCode::F5) {
            action = Some(3);
        }
        if k.pressed(KeyCode::Escape) {
            action = Some(4);
        }
        match action {
            Some(5) => {
                e.status = match e.backup(None) {
                    Ok(id) => format!("{}  {id}", tr("Backup", "Копия")),
                    Err(err) => format!("{err:#}"),
                };
            }
            Some(0 | 1) => e.history(action == Some(1)),
            Some(2) => {
                if let Err(err) = e.save(None) {
                    e.status = format!("{err:#}");
                }
            }
            Some(3) => {
                if let Err(err) = app.test_map() {
                    app.editor.as_mut().unwrap().status = format!("{err:#}");
                }
            }
            Some(4) if e.drag.take().is_some() || e.stamp.take().is_some() => {
                e.status.clear();
            }
            Some(4) if e.dirty && !e.confirm => e.confirm = true,
            Some(4) => {
                app.editor = None;
                app.keys.reset();
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fast_strokes_undo_as_one_and_new_edits_clear_redo() -> Result<()> {
        let mut editor = Editor::new(Document::new(32, 16)?, "Test".into(), None);
        editor.paint([3, 5], [2, 0, 0, 0, 0, 0]);
        editor.paint([12, 5], [2, 0, 0, 0, 0, 0]);
        editor.commit();
        assert_eq!(editor.undo.len(), 1);
        for x in 3..=12 {
            assert_eq!(editor.doc.map().tile(x, 5), 2);
        }
        editor.history(false);
        for x in 3..=12 {
            assert_eq!(editor.doc.map().tile(x, 5), 0);
        }
        editor.history(true);
        assert_eq!(editor.doc.map().tile(8, 5), 2);
        editor.history(false);
        editor.paint([2, 4], [9, 0, 0, 0, 0, 0]);
        editor.commit();
        assert!(editor.redo.is_empty());
        assert!(name("../secret").is_err());
        Ok(())
    }
    use PhysicsLayer::*;

    #[test]
    fn trap_palettes_keep_channels_separate_and_fit() -> Result<()> {
        let mut editor = Editor::new(Document::new(32, 16)?, "Traps".into(), None);
        for layer in [Game, Switch] {
            editor.select_layer(layer);
            let before = editor.brush;
            for traps in [false, true] {
                if traps {
                    editor.toggle_traps();
                }
                let (items, step) = editor.palette();
                let fields = if layer == Game {
                    0
                } else if traps {
                    1
                } else {
                    2
                };
                assert!(114. + items.len() as f32 * step + 46. * fields as f32 <= 599.);
            }
            if layer == Switch {
                editor.brush[1] = 17;
            }
            for (i, id) in [206, 210, 216, 224, 225].into_iter().enumerate() {
                editor.brush[0] = id;
                editor.paint([i as i32 + 2, 7], editor.brush);
                editor.commit();
            }
            let saved = Document::open(editor.doc.encode()?)?;
            assert_eq!(saved.layer_cell(layer, 7 * 32 + 6), Some(editor.brush));
            editor.toggle_traps();
            assert_eq!(editor.brush, before);
            editor.toggle_traps();
            if layer == Switch {
                assert_eq!(editor.brush[1], 17);
            }
        }
        Ok(())
    }
    #[test]
    fn telegun_brushes_fit_and_survive_save() -> Result<()> {
        let mut editor = Editor::new(Document::new(32, 16)?, "Targets".into(), None);
        for (layer, fields) in [(Front, 1), (Switch, 2)] {
            let bottom = 114.
                + layers::brush_height(layer) * layers::brushes(layer).len() as f32
                + 46. * fields as f32;
            assert!(bottom <= 645.);
            editor.select_layer(layer);
            for (i, id) in [96, 97, 112, 113, 128, 129, 98, 99].into_iter().enumerate() {
                if layer == Switch && !matches!(id, 98 | 99) {
                    continue;
                }
                assert!(layers::brushes(layer).iter().any(|label| label.0 == id));
                let cell = if layer == Switch {
                    [id, 1, 0, 2, 0, 0]
                } else {
                    [id, 0, 0, 0, 0, 0]
                };
                editor.paint([i as i32 + 1, 5], cell);
                editor.commit();
                let loaded = Document::open(editor.doc.encode()?)?;
                assert_eq!(loaded.layer_cell(layer, 5 * 32 + i + 1), Some(cell));
            }
        }
        Ok(())
    }
    #[test]
    fn history_spans_layers_and_rebuilds_portal_lookup() -> Result<()> {
        let mut editor = Editor::new(Document::new(32, 16)?, "Portal".into(), None);
        let index = 5 * 32 + 3;
        editor.select_layer(Tele);
        editor.paint([3, 5], [27, 7, 0, 0, 0, 0]);
        editor.select_layer(Speedup);
        editor.paint([3, 5], [29, 5, 20, 0, 90, 0]);
        editor.commit();
        let data = editor.doc.encode()?;
        editor.history(false);
        assert_eq!(editor.layer, Speedup);
        assert_eq!(editor.doc.layer_cell(Speedup, index), Some([0; 6]));
        assert_eq!(editor.doc.map().exits[&(7, 27)], Some([112., 176.]));
        editor.history(false);
        assert_eq!(editor.layer, Tele);
        assert!(editor.doc.map().exits.is_empty());
        editor.history(true);
        assert_eq!(editor.doc.map().exits[&(7, 27)], Some([112., 176.]));
        editor.history(true);
        assert_eq!(editor.layer, Speedup);
        assert_eq!(digest(&editor.doc.encode()?), digest(&data));
        Ok(())
    }

    #[test]
    fn art_commands_undo_redo_interleaved_with_physics() -> Result<()> {
        let mut editor = Editor::new(Document::new(32, 16)?, "Art".into(), None);
        editor.paint([3, 5], [1, 0, 0, 0, 0, 0]);
        editor.commit();
        editor.art_command("editor_add_image", "grass_main")?;
        editor.art_command("editor_add_tile_layer", "Decor 32 16 bg")?;
        editor.art_command("editor_set_tile", "0 4 5 17 2")?;
        editor.art_command("editor_add_quad_layer", "Sky -1 bg")?;
        editor.art_command("editor_add_quad", "0 10 20 128 64")?;
        editor.art_command("editor_add_env", "Pulse 4")?;
        editor.art_command("editor_add_env_point", "0 0 1 1 1 1")?;
        editor.art_command("editor_add_env_point", "0 1000 0.5 0.5 0.5 1")?;
        editor.art_command("editor_add_sound", "Wind 1")?;
        editor.art_command("editor_add_sound_layer", "Ambience 0 bg")?;
        editor.art_command("editor_add_sound_source", "0 64 96 400")?;
        editor.art_command("editor_tune_zone", "2 gravity 0.25")?;
        assert_eq!(
            editor.art_command("editor_zone_list", "")?,
            "tune_zone 2 gravity 0.25"
        );
        assert!(
            editor
                .art_command("editor_tune_zone", "2 unknown_param 1")
                .is_err()
        );

        // Undo zone tuning, sound source, and check state
        editor.history(false);
        assert_eq!(
            editor.art_command("editor_zone_list", "")?,
            "no zone tunings"
        );
        editor.history(false);
        assert!(editor.doc.sound_layers()[0].sources.is_empty());

        // Redo both
        editor.history(true);
        assert_eq!(editor.doc.sound_layers()[0].sources.len(), 1);
        editor.history(true);
        assert_eq!(editor.doc.zone_tuning_value(2, "gravity"), Some(0.25));

        // Undo all 12 art steps + 1 physics stroke
        for _ in 0..12 {
            editor.history(false);
        }
        assert!(editor.doc.tile_layers().is_empty());
        assert!(editor.doc.quad_layers().is_empty());
        assert!(editor.doc.images().is_empty());
        assert!(editor.doc.envelopes().is_empty());
        assert!(editor.doc.sound_tracks().is_empty());
        assert!(editor.doc.sound_layers().is_empty());
        assert_eq!(editor.doc.map().tile(3, 5), 1);
        editor.history(false);
        assert_eq!(editor.doc.map().tile(3, 5), 0);

        // Redo physics + all art steps
        for _ in 0..13 {
            editor.history(true);
        }
        assert_eq!(editor.doc.map().tile(3, 5), 1);
        assert_eq!(editor.doc.tile_layer_tile(0, 4, 5), Some([17, 2]));
        assert_eq!(editor.doc.quad_layers()[0].quads.len(), 1);
        assert_eq!(editor.doc.envelopes()[0].points.len(), 2);
        assert_eq!(editor.doc.sound_layers()[0].sources.len(), 1);
        assert_eq!(editor.doc.zone_tuning_value(2, "gravity"), Some(0.25));
        Ok(())
    }
}
