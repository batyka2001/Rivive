use super::*;
use chrono::{NaiveDateTime, Utc};
use uuid::Uuid;

const DATE: &str = "%Y%m%d-%H%M%S-%9f";

#[derive(Default)]
pub(super) struct Timer {
    elapsed: Duration,
    changed: Option<Instant>,
    previous: Option<Instant>,
}

impl Timer {
    pub(super) fn changed(&mut self) {
        self.changed = Some(Instant::now());
    }

    fn due(&mut self, minutes: i32) -> bool {
        let now = Instant::now();
        if let Some(last) = self.previous.replace(now) {
            let dt = now.duration_since(last);
            if dt < Duration::from_secs(10) {
                self.elapsed += dt;
            }
        }
        let interval = Duration::from_secs(minutes as u64 * 60);
        minutes > 0
            && self.elapsed >= interval
            && self.changed.is_some_and(|last| {
                now.duration_since(last) >= Duration::from_secs(5)
                    || self.elapsed >= interval + Duration::from_secs(60)
            })
    }
}

pub(in crate::desktop) struct CopyInfo {
    pub path: PathBuf,
    pub map: String,
    pub date: NaiveDateTime,
    id: String,
    pub automatic: bool,
}

fn folder() -> Result<PathBuf> {
    let dir = directory()?.join("auto");
    fs::create_dir_all(&dir)?;
    ensure!(
        fs::symlink_metadata(&dir)?.is_dir(),
        "invalid backup directory"
    );
    Ok(dir)
}

fn parse(file: &str, path: PathBuf) -> Option<CopyInfo> {
    let mut parts = file.strip_suffix(".map")?.rsplitn(4, '_');
    let id = parts.next()?;
    let uuid = Uuid::parse_str(id).ok()?;
    if uuid.simple().to_string() != id || uuid.get_version_num() != 4 {
        return None;
    }
    let date = NaiveDateTime::parse_from_str(parts.next()?, DATE).ok()?;
    let automatic = match parts.next()? {
        "auto" => true,
        "manual" => false,
        _ => return None,
    };
    let map = parts.next()?;
    name(map).ok()?;
    Some(CopyInfo {
        path,
        map: map.to_owned(),
        date,
        id: id.to_owned(),
        automatic,
    })
}

pub(in crate::desktop) fn copies() -> Result<Vec<CopyInfo>> {
    let mut out = vec![];
    for entry in fs::read_dir(folder()?)? {
        let entry = entry?;
        if entry.file_type()?.is_file()
            && let Some(file) = entry.file_name().to_str()
            && let Some(info) = parse(file, entry.path())
        {
            out.push(info);
        }
    }
    out.sort_unstable_by_key(|item| std::cmp::Reverse(item.date));
    Ok(out)
}

pub(super) fn list(app: &mut App, filter: &str) -> Result<()> {
    let items = copies()?;
    let mut count = 0;
    for item in items
        .iter()
        .filter(|i| filter.is_empty() || i.map == filter)
        .take(100)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
    {
        app.console.print(format!(
            "{}   {} UTC   {}   {}",
            &item.id[..10],
            item.date.format("%F %T"),
            if item.automatic { "auto" } else { "manual" },
            item.map
        ));
        count += 1;
    }
    app.console
        .print(format!("{}   ·   editor_recover <id>", count));
    Ok(())
}

pub(super) fn recover(id: &str) -> Result<Editor> {
    let mut found = copies()?.into_iter().filter(|i| i.id.starts_with(id));
    let item = found
        .next()
        .context("no matching backup, use editor_backups")?;
    ensure!(
        id.is_empty() || found.next().is_none(),
        "ambiguous backup id"
    );
    let doc = Document::open(read(&item.path)?)?;
    recover_document(doc, item.map)
}

pub(in crate::desktop) fn recover_document(doc: Document, mut prefix: String) -> Result<Editor> {
    while prefix.len() > 40 {
        prefix.pop();
    }
    let mut title = format!("{prefix}_recovered");
    let mut n = 1;
    while path(&title)?.try_exists()? {
        title = format!("{prefix}_recovered{n}");
        n += 1;
    }
    let mut editor = Editor::new(doc, title, None);
    editor.dirty = true;
    Ok(editor)
}

impl Editor {
    pub(super) fn backup(&mut self, limit: Option<usize>) -> Result<String> {
        self.commit();
        let dir = folder()?;
        let id = Uuid::new_v4().simple().to_string();
        let kind = if limit.is_some() { "auto" } else { "manual" };
        let date = Utc::now().format(DATE);
        let file = dir.join(format!("{}_{kind}_{date}_{id}.map", self.name));
        let data = self.doc.encode()?;
        let temp = file.with_extension("part");
        let mut f = fs::File::create_new(&temp)?;
        let result = (|| -> Result<()> {
            f.write_all(&data)?;
            f.sync_all()?;
            drop(f);
            fs::hard_link(&temp, &file)?;
            Ok(())
        })();
        let _ = fs::remove_file(temp);
        result?;
        self.timer = Timer::default();
        if let Some(keep) = limit.filter(|&n| n > 0) {
            for old in copies()?
                .into_iter()
                .filter(|i| i.automatic && i.map == self.name && i.path != file)
                .skip(keep - 1)
            {
                fs::remove_file(old.path)?;
            }
        }
        Ok(id[..10].to_owned())
    }

    pub(super) fn autosave(&mut self, opts: &settings::Options, ru: bool) {
        if self.timer.due(opts.ed_autosave_interval)
            && self.drag.is_none()
            && self.stroke.is_empty()
        {
            let label = language(ru)("Autosave", "Автосохранение");
            self.status = match self.backup(Some(opts.ed_autosave_max as usize)) {
                Ok(id) => format!("{label}  {id}"),
                Err(e) => {
                    self.timer.elapsed = Duration::ZERO;
                    format!("{label}  {e:#}")
                }
            };
        }
    }
}
