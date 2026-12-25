use super::*;
use anyhow::{bail, ensure};
use std::{
    fs,
    path::{Path, PathBuf},
};

const CURRENT: &str = "%current%";

#[derive(Default)]
pub(in crate::desktop) struct Background {
    pub(in crate::desktop) name: String,
    scene: Option<Scene>,
    choices: Vec<String>,
    dirty: bool,
}

fn roots(maps: Option<&Path>) -> impl Iterator<Item = PathBuf> {
    editor::directory()
        .ok()
        .into_iter()
        .chain(maps.map(Path::to_owned))
}

fn valid(name: &str) -> bool {
    name.len() <= 500
        && !name.contains(['\\', ':'])
        && !name.chars().any(char::is_control)
        && name.split('/').all(|part| !matches!(part, "" | "." | ".."))
}

impl Background {
    pub(in crate::desktop) fn select(&mut self, value: &str) -> Result<()> {
        let name = value.strip_suffix(".map").unwrap_or(value);
        ensure!(
            value.is_empty() || valid(name),
            "invalid background map name"
        );
        self.name = name.to_owned();
        self.dirty = true;
        Ok(())
    }

    fn scan(&mut self, maps: Option<&Path>) {
        self.choices = vec![String::new(), CURRENT.into()];
        for dir in roots(maps) {
            if let Ok(files) = fs::read_dir(dir) {
                for entry in files.flatten().take(10000) {
                    if entry.file_type().is_ok_and(|t| t.is_file())
                        && let Some(file) = entry.file_name().to_str()
                        && let Some(name) = file.strip_suffix(".map").filter(|n| valid(n))
                    {
                        self.choices.push(name.into());
                    }
                }
            }
        }
        if !self.name.is_empty() && self.name != CURRENT {
            self.choices.push(self.name.clone());
        }
        self.choices[2..].sort_unstable();
        self.choices.dedup();
    }

    pub(in crate::desktop) fn prepare(
        &mut self,
        canvas: &Canvas,
        maps: Option<&Path>,
    ) -> Result<()> {
        if !self.dirty {
            return Ok(());
        }
        self.dirty = false;
        self.scene = None;
        if self.name.is_empty() || self.name == CURRENT {
            return Ok(());
        }
        for dir in roots(maps) {
            let file = dir.join(format!("{}.map", self.name));
            if !file.is_file() {
                continue;
            }
            ensure!(
                file.canonicalize()?.starts_with(dir.canonicalize()?),
                "invalid background path"
            );
            let scene = Scene::load(canvas, &editor::read(&file)?)?;
            ensure!(scene.has_art(), "background map has no artwork");
            self.scene = Some(scene);
            return Ok(());
        }
        bail!("background map not found  {}", self.name)
    }

    pub(in crate::desktop) fn scene<'a>(&'a self, current: Option<&'a Scene>) -> Option<&'a Scene> {
        if self.name == CURRENT {
            current
        } else {
            self.scene.as_ref()
        }
    }
}

impl App {
    pub(super) fn background_buttons(&mut self, c: &Canvas, m: Vec2) {
        let tr = language(self.ru);
        let bg = &mut self.entity_background;
        if bg.choices.is_empty() {
            bg.scan(self.config.maps.as_deref());
        }
        text(
            c,
            tr("Entity background", "Фон тайлов"),
            58.,
            141.,
            17,
            WHITE,
        );
        let label = match bg.name.as_str() {
            "" => tr("Solid color", "Сплошной цвет"),
            CURRENT => tr("Current map", "Текущая карта"),
            name => name,
        };
        center(c, &fit(c, label, 305., 17), 430., 141., 17, MINT);
        for (x, step, label) in [(224., -1, "‹"), (596., 1, "›")] {
            if button(&self.keys, c, Rect::new(x, 113., 40., 42.), label, m, false) {
                let i = bg
                    .choices
                    .iter()
                    .position(|v| v == &bg.name)
                    .unwrap_or_default();
                let next = (i as isize + step).rem_euclid(bg.choices.len() as isize) as usize;
                bg.name.clone_from(&bg.choices[next]);
                bg.dirty = true;
                self.settings.error.clear();
            }
        }
        if button(
            &self.keys,
            c,
            Rect::new(646., 113., 130., 42.),
            tr("Refresh", "Обновить"),
            m,
            false,
        ) {
            bg.scan(self.config.maps.as_deref());
            bg.dirty = true;
            self.settings.error.clear();
        }
    }
}
