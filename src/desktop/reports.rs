//! Optional round reports. A race finish is not a match-end transition.
use super::*;
use anyhow::ensure;
use serde_json::{Value, json};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

pub(super) const NAMES: &[&str] = &[
    "cl_auto_screenshot",
    "cl_auto_statboard_screenshot",
    "cl_auto_csv",
    "cl_auto_screenshot_max",
    "cl_auto_statboard_screenshot_max",
    "cl_auto_csv_max",
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Score,
    Stats,
    Csv,
}
impl Kind {
    fn dir(self) -> Result<PathBuf> {
        let root = demos::directory()?;
        Ok(match self {
            Self::Score => root.with_file_name("screenshots").join("auto"),
            Self::Stats => root
                .with_file_name("screenshots")
                .join("auto")
                .join("statboard"),
            Self::Csv => root.with_file_name("stats").join("auto"),
        })
    }
    fn path(self) -> Result<PathBuf> {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_millis();
        let ext = if self == Self::Csv { "csv" } else { "png" };
        Ok(self.dir()?.join(format!(
            "rivive_{stamp:013}_{}.{ext}",
            uuid::Uuid::new_v4().simple()
        )))
    }
    fn delay(self) -> Duration {
        Duration::from_millis(if self == Self::Score { 250 } else { 3200 })
    }
}
#[derive(Debug)]
struct Round {
    generation: u64,
    since: Instant,
    pending: [bool; 3],
}
pub(super) struct Reports {
    values: [u32; 6],
    round: Option<Round>,
    pub drawing: Option<Kind>,
}
impl Default for Reports {
    fn default() -> Self {
        Self {
            values: [0, 0, 0, 10, 10, 10],
            round: None,
            drawing: None,
        }
    }
}
impl Reports {
    pub fn reset(&mut self) {
        self.round = None;
        self.drawing = None;
    }
    pub fn load(&mut self, v: &Value) {
        for &name in NAMES {
            if let Some(n) = v[name].as_u64() {
                let _ = self.command(name, &n.to_string());
            }
        }
    }
    pub fn save(&self, v: &mut Value) {
        for (name, value) in NAMES.iter().zip(self.values) {
            v[*name] = json!(value);
        }
    }
    pub fn command(&mut self, name: &str, arg: &str) -> Result<String> {
        let i = NAMES
            .iter()
            .position(|&n| n == name)
            .context("unknown report option")?;
        if !arg.is_empty() {
            let n = arg.parse::<u32>()?;
            let max = if i < 3 { 1 } else { 1000 };
            ensure!(n <= max, "{name} 0..{max}");
            self.values[i] = n;
            if i < 3
                && n == 0
                && let Some(round) = &mut self.round
            {
                round.pending[i] = false;
            }
        }
        Ok(format!("{name}  {}", self.values[i]))
    }
    fn poll(&mut self, generation: Option<u64>, now: Instant, busy: bool) -> Option<(Kind, u32)> {
        self.drawing = None;
        let Some(generation) = generation else {
            self.reset();
            return None;
        };
        if self
            .round
            .as_ref()
            .is_none_or(|r| r.generation != generation)
        {
            self.round = Some(Round {
                generation,
                since: now,
                pending: std::array::from_fn(|i| self.values[i] != 0),
            });
        }
        let round = self.round.as_mut()?;
        for kind in [Kind::Score, Kind::Stats, Kind::Csv] {
            let i = kind as usize;
            if round.pending[i]
                && (kind == Kind::Csv || !busy)
                && now.saturating_duration_since(round.since) >= kind.delay()
            {
                round.pending[i] = false;
                return Some((kind, self.values[i + 3]));
            }
        }
        None
    }
}
fn generated(path: &Path, extension: &std::ffi::OsStr) -> bool {
    path.extension() == Some(extension)
        && path
            .file_stem()
            .and_then(|v| v.to_str())
            .and_then(|s| s.strip_prefix("rivive_"))
            .and_then(|v| v.split_once('_'))
            .is_some_and(|(stamp, id)| {
                stamp.len() == 13
                    && stamp.bytes().all(|v| v.is_ascii_digit())
                    && id.len() == 32
                    && id.bytes().all(|v| v.is_ascii_hexdigit())
            })
}
pub(super) fn rotate(current: &Path, limit: u32) -> Result<()> {
    if limit == 0 {
        return Ok(());
    }
    let mut old = Vec::new();
    let extension = current.extension().context("missing extension")?;
    for entry in fs::read_dir(current.parent().context("missing directory")?)? {
        let entry = entry?;
        let path = entry.path();
        if path != current && entry.file_type()?.is_file() && generated(&path, extension) {
            old.push(path);
        }
    }
    old.sort();
    let count = old.len().saturating_sub(limit as usize - 1);
    for path in old.into_iter().take(count) {
        fs::remove_file(path)?;
    }
    Ok(())
}
impl App {
    pub fn round_report(&mut self, now: Instant) {
        let generation = self.client.as_ref().and_then(|c| {
            (c.state() == State::Online && c.playback().is_none() && c.snapshot()?.game_over())
                .then(|| c.map_generation())
        });
        let Some((kind, limit)) = self.reports.poll(generation, now, self.screenshot.busy()) else {
            return;
        };
        if let Err(e) = self.write_report(kind, limit) {
            self.console.error(format!("{e:#}"));
            self.notice = Some((e.to_string(), now));
        }
    }
    fn write_report(&mut self, kind: Kind, limit: u32) -> Result<()> {
        let path = kind.path()?;
        if kind == Kind::Csv {
            let mut data = Vec::new();
            self.active_client().write_stats(&mut data)?;
            fs::create_dir_all(kind.dir()?)?;
            fs::File::create_new(&path)?.write_all(&data)?;
            rotate(&path, limit)?;
            self.console.print(path.display().to_string());
        } else {
            self.screenshot.automatic(path, limit)?;
            self.reports.drawing = Some(kind);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn report_once_per_round_even_with_slow_png_encoder() -> Result<()> {
        let mut r = Reports::default();
        for &name in &NAMES[..3] {
            r.command(name, "1")?;
        }
        let now = Instant::now();
        assert_eq!(r.poll(Some(2), now, false), None);
        let later = now + Duration::from_secs(4);
        assert_eq!(r.poll(Some(2), later, true), Some((Kind::Csv, 10)));
        assert_eq!(r.poll(Some(2), later, false), Some((Kind::Score, 10)));
        assert_eq!(r.poll(Some(2), later, false), Some((Kind::Stats, 10)));
        assert_eq!(r.poll(Some(2), later, false), None);
        assert_eq!(r.poll(None, later, false), None);
        assert_eq!(r.poll(Some(2), later, false), None);
        assert_eq!(
            r.poll(Some(2), later + Duration::from_secs(1), false),
            Some((Kind::Score, 10))
        );
        assert_eq!(r.poll(Some(3), later + Duration::from_secs(8), false), None);
        Ok(())
    }
    #[test]
    fn retention_skips_other_files_and_subdirectories() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("rivive-reports-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&dir)?;
        let name = |n| {
            dir.join(format!(
                "rivive_{n:013}_00000000000000000000000000000000.png"
            ))
        };
        for i in 1..=4 {
            fs::write(name(i), b"test")?;
        }
        fs::write(dir.join("manual.png"), b"test")?;
        fs::write(name(0).with_extension("csv"), b"test")?;
        fs::create_dir(name(0))?;
        rotate(&name(4), 0)?;
        assert!(name(1).exists());
        rotate(&name(4), 2)?;
        assert!(!name(1).exists() && !name(2).exists() && name(3).exists() && name(4).exists());
        assert_eq!(fs::read_dir(&dir)?.count(), 5);
        fs::remove_dir_all(dir)?;
        Ok(())
    }
}
