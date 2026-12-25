//! Automatic recordings have their own writer. Only rotate completed files
//! created in our auto directory, never manual demos or ongoing recordings.
use super::*;
use crate::demo::Recorder;
use std::path::Path;

#[derive(Default)]
pub(super) struct Automatic {
    active: Option<(Recorder, PathBuf)>,
    over: bool,
    failed: bool,
    limit: u32,
}
impl Automatic {
    pub fn recording(&self) -> bool {
        self.active.is_some()
    }
    pub fn finish(&mut self, limit: u32) -> Result<()> {
        if let Some((mut writer, path)) = self.active.take() {
            writer.finish()?;
            drop(writer);
            let final_path = path.with_extension("demo");
            fs::hard_link(&path, &final_path)?;
            fs::remove_file(&path)?;
            rotate(&final_path, limit)?;
        }
        Ok(())
    }
    pub fn message(&mut self, bytes: &[u8]) -> Result<()> {
        if let Some((writer, _)) = &mut self.active {
            writer.message(bytes)?;
        }
        Ok(())
    }
}
fn generated(name: &str) -> bool {
    name.strip_prefix("rivive_")
        .and_then(|s| s.strip_suffix(".demo"))
        .and_then(|s| s.split_once('_'))
        .is_some_and(|(stamp, id)| {
            stamp.len() == 13
                && stamp.bytes().all(|b| b.is_ascii_digit())
                && id.len() == 32
                && id.bytes().all(|b| b.is_ascii_hexdigit())
        })
}
fn rotate(current: &Path, limit: u32) -> Result<()> {
    if limit == 0 {
        return Ok(());
    }
    let mut files = vec![];
    for entry in fs::read_dir(current.parent().context("missing auto directory")?)? {
        let entry = entry?;
        if entry.file_name().to_str().is_some_and(generated)
            && entry.file_type()?.is_file()
            && entry.path() != current
        {
            files.push(entry.path());
        }
    }
    files.sort();
    let excess = files.len().saturating_sub((limit - 1) as usize);
    for file in files.iter().take(excess) {
        fs::remove_file(file)?;
    }
    Ok(())
}
impl Client {
    pub fn auto_recording(&self) -> bool {
        self.automatic.recording()
    }
    pub fn set_auto_demo(&mut self, dir: Option<PathBuf>, limit: u32, once: bool) -> Result<()> {
        self.config.auto_demo_max = limit.min(1000);
        self.automatic.limit = self.config.auto_demo_max;
        self.config.auto_demo_on_connect = once;
        if dir != self.config.auto_demo_dir {
            self.config.auto_demo_dir = dir;
            self.automatic.failed = false;
            self.automatic.finish(self.config.auto_demo_max)?;
        }
        Ok(())
    }
    pub(super) fn auto_snapshot(&mut self, native: Option<&Snapshot>) -> Result<()> {
        if self.is_dummy || self.playback.is_some() || self.automatic.failed {
            return Ok(());
        }
        let Some(dir) = self.config.auto_demo_dir.as_ref() else {
            return Ok(());
        };
        let s = self.history.latest().context("missing snapshot")?;
        let over = s.game_over();
        if self.automatic.over && !over && !self.config.auto_demo_on_connect {
            self.automatic.finish(self.config.auto_demo_max)?;
        }
        self.automatic.over = over;
        if let Some((writer, _)) = &mut self.automatic.active {
            return writer.snapshot(native.unwrap_or(s));
        }
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_millis();
        fs::create_dir_all(dir)?;
        let path = dir.join(format!(
            "rivive_{stamp:013}_{}.part",
            Uuid::new_v4().simple()
        ));
        let writer = self.make_recorder(&path, self.sixup.is_some())?;
        self.automatic.limit = self.config.auto_demo_max;
        self.automatic.active = Some((writer, path));
        Ok(())
    }
    pub(super) fn auto_result(&mut self, result: Result<()>) {
        if let Err(e) = result {
            self.automatic.failed = true;
            self.automatic.active = None;
            self.recording_error = Some(format!("Auto demo · {e}"));
            eprintln!("Auto demo: {e:#}");
        }
    }
}
impl Drop for Automatic {
    fn drop(&mut self) {
        if let Err(e) = self.finish(self.limit) {
            eprintln!("Auto demo: {e:#}");
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_rotate_our_completed_recordings() -> Result<()> {
        let dir = std::env::temp_dir().join(Uuid::new_v4().to_string());
        fs::create_dir(&dir)?;
        let files: Vec<_> = (0..4)
            .map(|i| dir.join(format!("rivive_{i:013}_{}.demo", Uuid::new_v4().simple())))
            .collect();
        for path in &files {
            fs::write(path, [])?;
        }
        for name in ["favorite.demo", "rivive_1_test.demo", "manual.part"] {
            fs::write(dir.join(name), [])?;
        }
        rotate(&files[3], 0)?;
        assert_eq!(fs::read_dir(&dir)?.count(), 7);
        rotate(&files[3], 2)?;
        assert!(files[2].exists() && files[3].exists() && !files[1].exists());
        assert_eq!(fs::read_dir(&dir)?.count(), 5);
        fs::remove_dir_all(dir)?;
        Ok(())
    }
}
