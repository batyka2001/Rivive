mod panel;
use super::*;
use anyhow::{bail, ensure};
pub(super) use panel::Panel;
use std::{fs, path::PathBuf};

fn directory() -> Result<PathBuf> {
    Ok(super::demos::directory()?.with_file_name("ghosts"))
}
fn ghost_path(name: &str) -> Result<PathBuf> {
    let name = name.strip_suffix(".gho").unwrap_or(name);
    ensure!(
        !name.trim().is_empty()
            && name.len() <= 150
            && !name.contains(['/', '\\'])
            && !name.chars().any(char::is_control),
        "invalid ghost name"
    );
    Ok(directory()?.join(format!("{name}.gho")))
}
fn files() -> Result<Vec<String>> {
    let dir = directory()?;
    if !dir.is_dir() {
        return Ok(vec![]);
    }
    let mut names: Vec<_> = fs::read_dir(dir)?
        .flatten()
        .take(10000)
        .filter(|f| f.file_type().is_ok_and(|t| t.is_file()))
        .filter_map(|f| f.file_name().into_string().ok())
        .filter(|name| name.ends_with(".gho"))
        .collect();
    names.sort();
    Ok(names)
}
fn best_prefix(c: &Client) -> Result<String> {
    Ok(format!("best_{}_", c.ghost_key()?))
}
pub(super) fn load_best(c: &mut Client) -> Result<()> {
    let prefix = best_prefix(c)?;
    for name in files()?
        .into_iter()
        .filter(|n| n.starts_with(&prefix))
        .take(20)
    {
        if c.load_best_ghost(&ghost_path(&name)?).is_ok() {
            break;
        }
    }
    Ok(())
}
pub(super) fn save_run(
    c: &mut Client,
    ghost: &rivive::ghost::Ghost,
    only_best: bool,
) -> Result<()> {
    let prefix = best_prefix(c)?;
    let name = format!("{prefix}{:010}.gho", ghost.time_ms);
    if files()?
        .iter()
        .any(|n| n.starts_with(&prefix) && n <= &name)
    {
        if only_best {
            return Ok(());
        }
        let filename = format!(
            "run_{}_{:010}_{}.gho",
            c.ghost_key()?,
            ghost.time_ms,
            uuid::Uuid::new_v4().simple()
        );
        return ghost.save(&ghost_path(&filename)?);
    }
    fs::create_dir_all(directory()?)?;
    let path = ghost_path(&name)?;
    ghost.save(&path)?;
    c.saved_best_ghost(ghost, &path);
    Ok(())
}

impl App {
    pub(super) fn ghost_command(&mut self, cmd: &str, arg: &str) -> Result<String> {
        let tr = language(self.ru);
        match cmd {
            "ghosts" => {
                let names = files()?;
                for name in &names {
                    self.console.print(name);
                }
                return Ok(format!("{}   ·   {}", directory()?.display(), names.len()));
            }
            "cl_race_ghost_alpha" => {
                if !arg.is_empty() {
                    self.ghost_alpha = arg
                        .parse()
                        .ok()
                        .filter(|n| *n <= 100)
                        .context("cl_race_ghost_alpha 0–100")?;
                }
                return Ok(format!("{cmd}  {}", self.ghost_alpha));
            }
            "cl_race_ghost" | "cl_race_save_ghost" | "cl_race_show_ghost" => {
                let field = match cmd {
                    "cl_race_ghost" => &mut self.config.ghosts,
                    "cl_race_save_ghost" => &mut self.save_ghost,
                    _ => &mut self.show_ghost,
                };
                if !arg.is_empty() {
                    *field = match arg {
                        "1" => true,
                        "0" => false,
                        _ => bail!("{cmd} 0 / 1"),
                    };
                    if cmd == "cl_race_ghost"
                        && let Some(c) = &mut self.client
                    {
                        c.set_ghosts(*field);
                    }
                }
                return Ok(format!("{cmd}  {}", u8::from(*field)));
            }
            _ => {}
        }
        let c = self
            .client
            .as_mut()
            .filter(|c| c.playback().is_none() && c.state() == State::Online)
            .context("join a game first")?;
        c.set_ghost_options(
            self.options.cl_race_ghost_strict_map != 0,
            self.options.cl_race_ghost_server_control != 0,
        );
        match cmd {
            "ghost_record" => {
                c.ghost_record()?;
                Ok(tr("Recording ghost", "Запись призрака").into())
            }
            "ghost_stop" => {
                let path = ghost_path(arg)?;
                fs::create_dir_all(directory()?)?;
                c.ghost_stop(&path)?;
                Ok(format!(
                    "{}  {}",
                    tr("Ghost saved", "Призрак сохранён"),
                    path.display()
                ))
            }
            "ghost_load" => {
                c.load_ghost(&ghost_path(arg)?)?;
                Ok(format!("{}  {arg}", tr("Loaded", "Загружен")))
            }
            "ghost_add" => {
                let path = ghost_path(arg)?;
                c.add_ghost(&path, rivive::ghost::Ghost::open(&path)?)?;
                Ok(format!("{}  {arg}", tr("Added", "Добавлен")))
            }
            "ghost_active" => {
                for (i, (path, g)) in c.active_ghosts().enumerate() {
                    let name = path.and_then(|p| p.file_stem()?.to_str()).unwrap_or("—");
                    self.console.print(format!(
                        "{}   {}    {}   {name}",
                        i + 1,
                        g.owner,
                        draw::race_time(i64::from(g.time_ms), true)
                    ));
                }
                Ok(format!(
                    "{}   {}",
                    tr("Active", "Активно"),
                    c.active_ghosts().count()
                ))
            }
            "ghost_play" | "gplay" => {
                c.play_ghost()?;
                Ok(tr("Playing ghost", "Показ призрака").into())
            }
            "ghost_unload" => {
                if arg.is_empty() {
                    c.unload_ghost();
                } else {
                    c.remove_ghost(
                        arg.parse::<usize>()
                            .ok()
                            .and_then(|i| i.checked_sub(1))
                            .context("ghost_unload [number]")?,
                    )?;
                }
                Ok(tr("Ghost unloaded", "Призрак убран").into())
            }
            _ => bail!("unknown ghost command"),
        }
    }
}
