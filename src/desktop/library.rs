mod details;
mod files;
mod order;
use super::{
    ui::{MINT, MUTED, button, center, fit, text},
    *,
};
pub(super) use order::Options;
use rivive::demo::DemoHeader;
use std::{
    fs,
    path::{Path, PathBuf},
    thread::JoinHandle,
};
const ROWS: usize = 10;

struct Info {
    header: DemoHeader,
    markers: u32,
    sha: Option<[u8; 32]>,
}
impl Info {
    fn read(path: &Path) -> Result<Self> {
        let mut file = std::io::BufReader::new(fs::File::open(path)?);
        let meta = rivive::demo::DemoMetadata::read(&mut file)?;
        Ok(Self {
            header: meta.header,
            markers: meta.markers.len() as u32,
            sha: meta.sha,
        })
    }
}
struct Entry {
    path: PathBuf,
    name: String,
    auto: bool,
    race: bool,
    filename: String,
    loaded: bool,
    info: Option<Info>,
    search: String,
    modified: std::time::SystemTime,
    date: String,
    size: u64,
}
fn list(root: &Path) -> Result<Vec<Entry>> {
    let mut list = Vec::new();
    for folder in ["", "auto", "auto/race"] {
        let auto = !folder.is_empty();
        let race = folder == "auto/race";
        let dir = root.join(folder);
        if !dir.is_dir() {
            continue;
        }
        for item in fs::read_dir(dir)?.flatten().take(10000) {
            let path = item.path();
            if !item.file_type().is_ok_and(|t| t.is_file())
                || !path
                    .extension()
                    .is_some_and(|s| s.eq_ignore_ascii_case("demo"))
            {
                continue;
            }
            let Ok(metadata) = item.metadata() else {
                continue;
            };
            let filename = item.file_name().to_string_lossy().into_owned();
            let name = path
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            let search = name.to_lowercase();
            let modified = metadata.modified().unwrap_or(std::time::UNIX_EPOCH);
            let date = chrono::DateTime::<chrono::Local>::from(modified)
                .format("%Y-%m-%d %H:%M:%S")
                .to_string();
            list.push(Entry {
                path,
                name,
                auto,
                race,
                filename,
                loaded: false,
                info: None,
                search,
                modified,
                date,
                size: metadata.len(),
            });
        }
    }
    list.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(list)
}

#[derive(Default)]
pub(super) struct Library {
    details: bool,
    action: Option<files::Dialog>,
    after_refresh: Option<PathBuf>,
    missing: usize,
    job: Option<JoinHandle<Result<Vec<Entry>>>>,
    reading: Option<std::sync::mpsc::Receiver<(usize, Option<Info>)>>,
    options: Options,
    entries: Vec<Entry>,
    indices: Vec<usize>,
    query: String,
    export: Option<export::Dialog>,
    selected: bool,
    auto_only: bool,
    row: usize,
    offset: usize,
    error: String,
    last_click: Option<(usize, Instant)>,
}
impl Library {
    pub(super) fn render_cut(app: &App, path: PathBuf) -> Self {
        let mut library = Self::open();
        library.after_refresh = Some(path.clone());
        library.export = Some(export::Dialog::new(app, path));
        library
    }
    pub fn open() -> Self {
        let mut library = Self::default();
        library.refresh();
        library
    }
    fn refresh(&mut self) {
        if self.job.is_none() {
            self.error.clear();
            self.reading = None;
            self.job = Some(std::thread::spawn(|| list(&demos::directory()?)));
        }
    }
    fn selected_path(&self) -> Option<PathBuf> {
        self.indices
            .get(self.row)
            .map(|&i| self.entries[i].path.clone())
    }
    fn filter(&mut self, keep: Option<&Path>) {
        let query = self.query.to_lowercase();
        self.indices = self
            .entries
            .iter()
            .enumerate()
            .filter(|(_, e)| (!self.auto_only || e.auto) && e.search.contains(&query))
            .map(|(i, _)| i)
            .collect();
        self.indices
            .sort_by(|&a, &b| self.options.compare(&self.entries[a], &self.entries[b]));
        self.row = keep
            .and_then(|path| {
                self.indices
                    .iter()
                    .position(|&i| self.entries[i].path == path)
            })
            .unwrap_or(0);
        self.offset = self
            .offset
            .clamp((self.row + 1).saturating_sub(ROWS), self.row);
        self.error.clear();
        self.last_click = None;
    }
    fn fetch(&mut self) {
        if self.job.is_some() || self.reading.is_some() || self.missing == 0 {
            return;
        }
        let mut paths = Vec::new();
        let selected = self.indices.get(self.row).copied();
        if let Some(i) = selected
            && !self.entries[i].loaded
        {
            paths.push((i, self.entries[i].path.clone()));
        }
        if self.options.needs_all() || !self.query.is_empty() {
            for (i, e) in self.entries.iter().enumerate() {
                if !e.loaded && Some(i) != selected {
                    paths.push((i, e.path.clone()));
                }
            }
        }
        if paths.is_empty() {
            return;
        }
        let (tx, rx) = std::sync::mpsc::sync_channel(64);
        self.reading = Some(rx);
        std::thread::spawn(move || {
            for (i, path) in paths {
                if tx.send((i, Info::read(&path).ok())).is_err() {
                    break;
                }
            }
        });
    }
    fn poll_headers(&mut self) {
        let Some(rx) = self.reading.as_ref() else {
            return;
        };
        let mut changed = false;
        for _ in 0..128 {
            match rx.try_recv() {
                Ok((i, info)) => {
                    let e = &mut self.entries[i];
                    self.missing -= 1;
                    e.loaded = true;
                    if let Some(info) = &info {
                        e.search.push(' ');
                        e.search.push_str(&info.header.map_name.to_lowercase());
                    }
                    e.info = info;
                    changed = true;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.reading = None;
                    break;
                }
            }
        }
        if changed && (!self.query.is_empty() || matches!(self.options.key, 1 | 2)) {
            self.filter(self.selected_path().as_deref());
        }
    }
    pub fn show(&mut self, c: &Canvas, app: &mut App, mouse: Vec2) -> bool {
        if let Some(dialog) = &mut self.action {
            if let Some(result) = dialog.show(c, app, mouse) {
                let previous = self.selected_path();
                self.action = None;
                if result != previous {
                    if result.is_some() {
                        self.query.clear();
                    }
                    self.after_refresh = result;
                    self.refresh();
                }
            }
            return true;
        }
        if let Some(dialog) = &mut self.export {
            if !dialog.show(c, app, mouse) {
                self.export = None;
            }
            return true;
        }
        let tr = language(app.ru);
        let k = &app.keys;
        if self.job.as_ref().is_some_and(|job| job.is_finished()) {
            match self
                .job
                .take()
                .unwrap()
                .join()
                .unwrap_or_else(|_| Err(anyhow::anyhow!("demo reader stopped")))
            {
                Ok(items) => {
                    let keep = self.after_refresh.take().or_else(|| self.selected_path());
                    self.missing = items.len();
                    self.entries = items;
                    self.filter(keep.as_deref());
                }
                Err(e) => self.error = e.to_string(),
            }
        }
        self.poll_headers();
        if self.details {
            if let Some(&index) = self.indices.get(self.row) {
                self.details = details::show(c, app, mouse, &self.entries[index]);
                self.fetch();
                return true;
            }
            self.details = false;
        }
        c.rounded(Rect::new(56., 46., 912., 626.), 14., BLACK.with_alpha(0.73));
        text(c, tr("Demo browser", "Записи игры"), 83., 99., 32, WHITE);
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
            tr("Refresh   F5", "Обновить   F5"),
            mouse,
            false,
        ) || k.pressed(KeyCode::F5)
        {
            self.refresh();
        }
        let old = self.query.clone();
        k.edit(&mut self.query, 80, &mut self.selected);
        let switch = button(
            k,
            c,
            Rect::new(678., 126., 262., 40.),
            if self.auto_only {
                tr("Automatic only   Tab", "Только автозаписи   Tab")
            } else {
                tr("All recordings   Tab", "Все записи   Tab")
            },
            mouse,
            false,
        ) || k.pressed(KeyCode::Tab);
        if switch {
            self.auto_only = !self.auto_only;
        }
        if switch || old != self.query {
            self.filter(None);
        }
        c.draw_rectangle(83., 126., 584., 40., WHITE.with_alpha(0.12));
        let placeholder = tr("Search by file or map", "Поиск по имени файла или карте");
        let (query, color) = if self.query.is_empty() {
            (placeholder, MUTED)
        } else {
            (self.query.as_str(), WHITE)
        };
        text(c, &fit(c, query, 550., 19), 98., 152., 19, color);
        let fetch_area = Rect::new(374., 66., 237., 42.);
        if fetch_area.contains(mouse) && k.clicked() {
            app.demo_options.fetch ^= true;
        }
        c.rounded(
            fetch_area,
            6.,
            WHITE.with_alpha(if fetch_area.contains(mouse) {
                0.18
            } else {
                0.08
            }),
        );
        ui::checkbox(c, vec2(393., 87.), 8., app.demo_options.fetch);
        text(
            c,
            tr("Fetch all info", "Загрузить все данные"),
            412.,
            93.,
            16,
            WHITE,
        );
        c.rounded(Rect::new(83., 177., 857., 33.), 4., WHITE.with_alpha(0.09));
        for (x, w, key, label) in [
            (83., 257., 0, tr("File", "Файл")),
            (340., 188., 4, tr("Map", "Карта")),
            (528., 95., 1, tr("Markers", "Метки")),
            (623., 101., 2, tr("Length", "Длина")),
            (724., 216., 3, tr("Date", "Дата")),
        ] {
            let area = Rect::new(x, 177., w, 33.);
            if key != 4 && area.contains(mouse) {
                c.rounded(area, 4., WHITE.with_alpha(0.10));
                if k.clicked() {
                    app.demo_options.select(key);
                }
            }
            let active = app.demo_options.key == key;
            let arrow = if active {
                if app.demo_options.reverse {
                    " ↓"
                } else {
                    " ↑"
                }
            } else {
                ""
            };
            text(
                c,
                &format!("{label}{arrow}"),
                x + 9.,
                200.,
                16,
                if active { MINT } else { WHITE },
            );
        }
        if self.options != app.demo_options {
            self.options = app.demo_options;
            self.filter(self.selected_path().as_deref());
        }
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
        if k.pressed(KeyCode::Home) {
            self.row = 0;
            self.offset = 0;
        }
        if k.pressed(KeyCode::End) {
            self.row = count.saturating_sub(1);
            self.offset = count.saturating_sub(ROWS);
        }
        let mut play = k.enter();
        for (local, &index) in self.indices.iter().skip(self.offset).take(ROWS).enumerate() {
            let row = self.offset + local;
            let e = &self.entries[index];
            let y = 212. + local as f32 * 34.;
            let rect = Rect::new(83., y, 857., 33.);
            let hover = rect.contains(mouse);
            if hover && k.clicked() {
                play = self.last_click.is_some_and(|(prev, t)| {
                    prev == row && t.elapsed() < Duration::from_millis(450)
                });
                self.last_click = Some((row, Instant::now()));
                self.error.clear();
                self.row = row;
            }
            if self.row == row || hover || local % 2 == 0 {
                c.draw_rectangle(
                    rect.x,
                    y,
                    rect.w,
                    rect.h,
                    if self.row == row {
                        WHITE.with_alpha(0.2)
                    } else {
                        WHITE.with_alpha(if hover { 0.12 } else { 0.04 })
                    },
                );
            }
            let name = if e.race {
                format!("RACE   {}", e.name)
            } else if e.auto {
                format!("AUTO  {}", e.name)
            } else {
                e.name.clone()
            };
            text(
                c,
                &fit(c, &name, 234., 17),
                96.,
                y + 23.,
                17,
                if self.row == row { MINT } else { WHITE },
            );
            if let Some(info) = &e.info {
                let h = &info.header;
                text(c, &fit(c, &h.map_name, 173., 16), 349., y + 23., 16, WHITE);
                text(c, &info.markers.to_string(), 546., y + 23., 16, WHITE);
                text(
                    c,
                    &format!("{:02}:{:02}", h.seconds / 60, h.seconds % 60),
                    632.,
                    y + 23.,
                    16,
                    WHITE,
                );
            } else if e.loaded {
                text(
                    c,
                    tr("Unsupported recording", "Запись не поддерживается"),
                    349.,
                    y + 23.,
                    16,
                    Color::from_hex(0xffad97),
                );
            } else {
                text(c, "—", 349., y + 23., 16, MUTED);
            }
            text(c, &e.date, 733., y + 23., 16, MUTED);
        }
        self.fetch();
        if count == 0 {
            center(
                c,
                if self.job.is_some() || self.reading.is_some() {
                    tr("Loading…", "Загрузка…")
                } else {
                    tr("No recordings found", "Нет подходящих записей")
                },
                512.,
                373.,
                22,
                MUTED,
            );
        }
        if let Some(&index) = self.indices.get(self.row) {
            let e = &self.entries[index];
            let info = format!(
                "{} / {}    ·    {:.2} MiB    ·    {}",
                self.row + 1,
                count,
                e.size as f64 / 1048576.,
                e.path.file_name().unwrap_or_default().to_string_lossy()
            );
            text(c, &fit(c, &info, 385., 17), 86., 598., 17, WHITE);
            if e.info.is_some()
                && (button(
                    k,
                    c,
                    Rect::new(484., 566., 203., 52.),
                    tr("Export MP4   F4", "Экспорт MP4   F4"),
                    mouse,
                    false,
                ) || k.pressed(KeyCode::F4))
            {
                self.export = Some(export::Dialog::new(app, e.path.clone()));
                return true;
            }
            play |= button(
                k,
                c,
                Rect::new(698., 566., 242., 52.),
                tr("Play   Enter", "Смотреть   Enter"),
                mouse,
                true,
            );
            if play {
                match app.open_demo(&e.path) {
                    Ok(()) => self.error.clear(),
                    Err(e) => self.error = e.to_string(),
                }
                return true;
            }
        }
        if let Some(&index) = self.indices.get(self.row)
            && self.job.is_none()
        {
            let rename = button(
                k,
                c,
                Rect::new(83., 628., 226., 32.),
                tr("Rename   F2", "Переименовать   F2"),
                mouse,
                false,
            ) || k.pressed(KeyCode::F2);
            let delete =
                button(
                    k,
                    c,
                    Rect::new(317., 628., 173., 32.),
                    tr("Delete   Del", "Удалить   Del"),
                    mouse,
                    false,
                ) || (old.is_empty() && self.query.is_empty() && k.pressed(KeyCode::Delete));
            if rename || delete {
                self.action = Some(files::Dialog::new(&self.entries[index], rename));
            }
        }
        if button(
            k,
            c,
            Rect::new(498., 628., 201., 32.),
            tr("Open folder", "Папка записей"),
            mouse,
            false,
        ) {
            let folder = self
                .selected_path()
                .and_then(|path| path.parent().map(Path::to_owned))
                .map(Ok)
                .unwrap_or_else(demos::directory);
            if let Err(e) = folder.and_then(settings::open_directory) {
                self.error = e.to_string();
            }
        }
        if !self.indices.is_empty()
            && (button(
                k,
                c,
                Rect::new(707., 628., 233., 32.),
                tr("Details   F6", "Сведения   F6"),
                mouse,
                false,
            ) || k.pressed(KeyCode::F6))
        {
            self.details = true;
        }
        if !self.error.is_empty() {
            c.rounded(Rect::new(83., 552., 385., 59.), 5., BLACK.with_alpha(0.96));
            text(
                c,
                &fit(c, &self.error, 365., 16),
                93.,
                588.,
                16,
                Color::from_hex(0xffad97),
            );
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivive::demo::DemoMetadata;
    use std::io::Cursor;

    fn header(version: u8, count: u32, duration: u32) -> Vec<u8> {
        let mut h = vec![0; 176];
        h[..7].copy_from_slice(b"TWDEMO\0");
        h[7] = version;
        h[8..11].copy_from_slice(b"0.6");
        h[72..80].copy_from_slice(b"Tutorial");
        h[152..156].copy_from_slice(&duration.to_be_bytes());
        if version >= 4 {
            h.extend(count.to_be_bytes());
            for t in 0..64i32 {
                h.extend((t * 50).to_be_bytes());
            }
        }
        h
    }

    #[test]
    fn timelines_versions_missing_extension_and_bad_counts() -> Result<()> {
        for version in 3..=6 {
            let mut data = header(version, 2, 120);
            let end = data.len();
            data.extend([7; 32]);
            let mut f = Cursor::new(data);
            let meta = DemoMetadata::read(&mut f)?;
            assert_eq!(meta.header.net_version, "0.6");
            assert_eq!(meta.header.seconds, 120);
            assert_eq!(
                meta.markers,
                if version >= 4 { vec![0, 50] } else { vec![] }
            );
            assert_eq!(f.position(), end as u64);
            assert!(meta.sha.is_none());
        }
        let mut data = header(6, 64, 99);
        data.extend([
            0x6b, 0xe6, 0xda, 0x4a, 0xce, 0xbd, 0x38, 0x0c, 0x9b, 0x5b, 0x12, 0x89, 0xc8, 0x42,
            0xd7, 0x80,
        ]);
        data.extend([42; 32]);
        let mut f = Cursor::new(data);
        let meta = DemoMetadata::read(&mut f)?;
        assert_eq!(meta.sha, Some([42; 32]));
        assert_eq!(meta.markers.len(), 64);
        assert_eq!(f.position(), 484);
        assert!(DemoMetadata::read(&mut Cursor::new(header(5, 65, 1))).is_err());
        assert!(DemoMetadata::read(&mut Cursor::new(&header(4, 3, 1)[..201])).is_err());
        Ok(())
    }

    #[test]
    fn async_browse_search_sort_and_keep_selection() -> Result<()> {
        let root = std::env::temp_dir().join(format!("rivive-library-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(root.join("auto/race"))?;
        fs::write(root.join("Run2.demo"), header(4, 1, 95))?;
        fs::write(root.join("Run10.demo"), header(4, 2, 19))?;
        fs::write(root.join("auto/race/Run3.demo"), header(4, 0, 25))?;
        fs::write(root.join("zzz.demo"), b"broken")?;
        let entries = list(&root)?;
        let mut l = Library {
            missing: entries.len(),
            entries,
            ..Default::default()
        };
        l.filter(None);
        let selected = root.join("Run2.demo");
        assert_eq!(l.selected_path().as_ref(), Some(&selected));
        let drain = |l: &mut Library| {
            l.fetch();
            let start = Instant::now();
            while l.reading.is_some() {
                l.poll_headers();
                assert!(start.elapsed() < Duration::from_secs(5));
                std::thread::sleep(Duration::from_millis(1));
            }
        };
        drain(&mut l);
        assert_eq!(l.missing, 3);
        l.options.select(1);
        drain(&mut l);
        assert_eq!(l.missing, 0);
        assert_eq!(l.selected_path().as_ref(), Some(&selected));
        let names = |l: &Library| {
            l.indices
                .iter()
                .map(|&i| l.entries[i].name.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(names(&l), ["Run3", "Run2", "Run10", "zzz"]);
        l.options.select(2);
        l.filter(Some(&selected));
        assert_eq!(names(&l), ["Run10", "Run3", "Run2", "zzz"]);
        l.options.select(2);
        l.filter(Some(&selected));
        assert_eq!(names(&l), ["Run2", "Run3", "Run10", "zzz"]);
        l.query = "tuTORial".into();
        l.filter(None);
        assert_eq!(l.indices.len(), 3);
        l.auto_only = true;
        l.filter(None);
        assert_eq!(names(&l), ["Run3"]);
        fs::remove_dir_all(root)?;
        Ok(())
    }
}
