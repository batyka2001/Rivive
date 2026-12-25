//! File actions always apply to the recording displayed in the confirmation.
use super::*;
use anyhow::ensure;

pub(super) struct Dialog {
    path: PathBuf,
    modified: std::time::SystemTime,
    size: u64,
    rename: bool,
    name: String,
    selected: bool,
    error: String,
}
impl Dialog {
    pub fn new(entry: &Entry, rename: bool) -> Self {
        Self {
            path: entry.path.clone(),
            modified: entry.modified,
            size: entry.size,
            rename,
            name: entry.name.clone(),
            selected: true,
            error: String::new(),
        }
    }
    fn apply(&self) -> Result<Option<PathBuf>> {
        let meta = self.path.symlink_metadata()?;
        ensure!(
            meta.is_file() && meta.modified()? == self.modified && meta.len() == self.size,
            "Recording changed, refresh with F5"
        );
        if !self.rename {
            fs::remove_file(&self.path)?;
            return Ok(None);
        }
        let name = self.name.trim();
        let name = if name.to_ascii_lowercase().ends_with(".demo") {
            name[..name.len() - 5].trim()
        } else {
            name
        };
        ensure!(
            !name.is_empty()
                && name.len() <= 180
                && !matches!(name, "." | "..")
                && !name.contains(['/', '\\'])
                && !name.chars().any(char::is_control),
            "Invalid recording name"
        );
        let destination = self.path.with_file_name(format!("{name}.demo"));
        if destination != self.path {
            // Creating a link fails if the destination already exists, including symlinks.
            fs::hard_link(&self.path, &destination)?;
            fs::remove_file(&self.path)?;
        }
        Ok(Some(destination))
    }
    pub fn show(&mut self, c: &Canvas, app: &App, mouse: Vec2) -> Option<Option<PathBuf>> {
        let k = &app.keys;
        let tr = language(app.ru);
        c.rounded(
            Rect::new(164., 221., 696., 278.),
            14.,
            BLACK.with_alpha(0.87),
        );
        let label = if self.rename {
            tr("Rename recording", "Переименовать запись")
        } else {
            tr(
                "Permanently delete recording?",
                "Удалить запись безвозвратно?",
            )
        };
        text(c, label, 195., 273., 27, WHITE);
        if self.rename {
            k.edit(&mut self.name, 185, &mut self.selected);
            c.rounded(
                Rect::new(195., 300., 634., 48.),
                5.,
                if self.selected {
                    MINT.with_alpha(0.25)
                } else {
                    WHITE.with_alpha(0.13)
                },
            );
        }
        let value = if self.rename {
            self.name.clone()
        } else {
            self.path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        };
        text(c, &fit(c, &value, 604., 20), 207., 332., 20, WHITE);
        text(
            c,
            &fit(c, &self.error, 630., 16),
            195.,
            383.,
            16,
            Color::from_hex(0xffad97),
        );
        if k.pressed(KeyCode::Escape)
            || button(
                k,
                c,
                Rect::new(195., 410., 275., 54.),
                tr("Cancel   Esc", "Отмена   Esc"),
                mouse,
                false,
            )
        {
            return Some(Some(self.path.clone()));
        }
        let confirm = if self.rename {
            tr("Rename   Enter", "Переименовать   Enter")
        } else {
            tr("Delete   Enter", "Удалить   Enter")
        };
        if k.enter() || button(k, c, Rect::new(552., 410., 277., 54.), confirm, mouse, true) {
            match self.apply() {
                Ok(result) => return Some(result),
                Err(e) => self.error = e.to_string(),
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_replacements_escape_and_changed_recording() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("rivive-rename-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&dir)?;
        let path = dir.join("a.demo");
        fs::write(&path, b"source")?;
        fs::write(dir.join("b.demo"), b"existing")?;
        let mut dialog = Dialog::new(&list(&dir)?[0], true);
        for name in [
            "..",
            "../escape",
            "a/b",
            "a\\b",
            "b",
            "b.demo",
            ".demo",
            "\n",
        ] {
            dialog.name = name.into();
            assert!(dialog.apply().is_err(), "{name}");
        }
        assert_eq!(fs::read(dir.join("b.demo"))?, b"existing");
        assert_eq!(fs::read(&path)?, b"source");
        dialog.rename = false;
        fs::write(&path, b"replaced file")?;
        assert!(dialog.apply().is_err());
        assert_eq!(fs::read(path)?, b"replaced file");
        fs::remove_dir_all(dir)?;
        Ok(())
    }
}
