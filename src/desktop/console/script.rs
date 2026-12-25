//! Only local F1 input and files explicitly selected from F1 are scripts.
//! Messages, profile fields, binds and remote console input stay single actions.
use super::*;
use std::{
    fs,
    io::Read,
    path::{Component, Path, PathBuf},
};

const MAX_BYTES: usize = 1024 * 1024;
const MAX_COMMANDS: usize = 4096;
const MAX_DEPTH: usize = 8;

fn statements(line: &str) -> Result<Vec<&str>> {
    ensure!(
        line.len() <= 4096 && !line.contains('\0'),
        "invalid console line"
    );
    let line = line.trim_start();
    let line = line.strip_prefix("mc;").unwrap_or(line);
    let mut result = Vec::new();
    let mut quoted = false;
    let mut escaped = false;
    let mut start = 0;
    let mut end = line.len();
    for (i, c) in line.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match c {
            '\\' if quoted => escaped = true,
            '"' => quoted = !quoted,
            '#' if !quoted => {
                end = i;
                break;
            }
            ';' if !quoted => {
                let part = line[start..i].trim();
                if !part.is_empty() {
                    result.push(part);
                }
                start = i + 1;
            }
            _ => {}
        }
    }
    ensure!(!quoted, "missing closing quote");
    let part = line[start..end].trim();
    if !part.is_empty() {
        result.push(part);
    }
    Ok(result)
}

struct Script {
    root: Option<PathBuf>,
    stack: Vec<PathBuf>,
    bytes: usize,
    commands: usize,
}

impl Script {
    fn new(root: Option<PathBuf>) -> Self {
        Self {
            root,
            stack: Vec::new(),
            bytes: 0,
            commands: 0,
        }
    }

    fn line(&mut self, app: &mut App, line: &str) -> Result<()> {
        for part in statements(line)? {
            self.commands += 1;
            ensure!(self.commands <= MAX_COMMANDS, "exec command limit");
            let (name, arg) = split(part);
            if name.eq_ignore_ascii_case("exec") {
                self.file(app, &binds::decode_argument(arg))?;
            } else if name.eq_ignore_ascii_case("bind") {
                let (key, action) = split(arg);
                if action.starts_with('"') && action.ends_with('"') && action != "\"\"" {
                    app.command(&format!("bind {key} {}", binds::decode_argument(action)))?;
                } else {
                    app.command(part)?;
                }
            } else if arg.starts_with('"')
                && arg.ends_with('"')
                && binds::unquote(arg).parse::<i64>().is_ok()
                && defaults::values()
                    .get(&name.to_ascii_lowercase())
                    .is_some_and(|v| v.parse::<i64>().is_ok())
            {
                app.command(&format!("{name} {}", binds::unquote(arg)))?;
            } else {
                app.command(part)?;
            }
            if app.console.quit {
                break;
            }
        }
        Ok(())
    }

    fn file(&mut self, app: &mut App, name: &str) -> Result<()> {
        ensure!(self.stack.len() < MAX_DEPTH, "exec nesting limit");
        let relative = Path::new(name);
        ensure!(
            relative
                .components()
                .all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
                && relative
                    .extension()
                    .is_some_and(|v| v.eq_ignore_ascii_case("cfg")),
            "exec <relative file.cfg>"
        );
        let root = self
            .root
            .as_ref()
            .context("missing config directory")?
            .canonicalize()?;
        let path = root
            .join(relative)
            .canonicalize()
            .with_context(|| format!("exec {name}"))?;
        ensure!(
            path.starts_with(&root)
                && path.is_file()
                && path
                    .extension()
                    .is_some_and(|v| v.eq_ignore_ascii_case("cfg")),
            "expected .cfg in Rivive config directory"
        );
        ensure!(!self.stack.contains(&path), "recursive exec {name}");
        let remaining = MAX_BYTES - self.bytes;
        ensure!(
            path.metadata()?.len() <= remaining as u64,
            "exec size limit"
        );
        let mut contents = String::new();
        fs::File::open(&path)?
            .take(remaining as u64 + 1)
            .read_to_string(&mut contents)?;
        ensure!(contents.len() <= remaining, "exec size limit");
        self.bytes += contents.len();
        self.stack.push(path);
        app.console.print(format!("exec {name}"));
        let mut failures = 0;
        for (n, line) in contents.trim_start_matches('\u{feff}').lines().enumerate() {
            if let Err(e) = self.line(app, line) {
                app.console.error(format!("{name} · {} · {e}", n + 1));
                failures += 1;
            }
            if app.console.quit || self.commands > MAX_COMMANDS {
                break;
            }
        }
        self.stack.pop();
        ensure!(failures == 0, "exec {name} · {failures} errors");
        Ok(())
    }
}

impl App {
    pub(super) fn local_line(&mut self, line: &str) -> Result<()> {
        Script::new(prefs::path().and_then(|p| p.parent().map(Path::to_owned))).line(self, line)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Directory(PathBuf);
    impl Directory {
        fn create() -> Result<Self> {
            let dir = std::env::temp_dir().join(format!("rivive-script-{}", uuid::Uuid::new_v4()));
            fs::create_dir(&dir)?;
            Ok(Self(dir))
        }
    }
    impl Drop for Directory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn separators_are_only_active_in_local_input() -> Result<()> {
        let mut a = super::super::tests::app();
        a.local_line(r#"mc; inp_mousesens "3"; snd_volume 18; echo "бег; #1"; # exit"#)?;
        assert_eq!(a.keys.sensitivity, 0.03);
        assert_eq!(a.levels.master, 18);
        assert_eq!(a.console.lines.back().unwrap().0, "бег; #1");
        a.local_line(r#"bind g "say \"jump; #1\"; +hook"; cl_chat_size 80"#)?;
        assert_eq!(
            a.keys.bindings.get(binds::Button::Key(KeyCode::KeyG), 0),
            &[Action::Say("jump; #1".into(), false), Action::Hook]
        );
        assert!(a.local_line(r#"snd_volume 1; echo "unterminated"#).is_err());
        assert_eq!(a.levels.master, 18);
        a.command("echo text; exit")?;
        assert!(!a.console.quit);
        Ok(())
    }

    #[test]
    fn nested_configs_reuse_the_profile_and_report_line_numbers() -> Result<()> {
        let dir = Directory::create()?;
        let mut script = Script::new(Some(dir.0.clone()));
        let mut a = super::super::tests::app();
        fs::create_dir(dir.0.join("binds"))?;
        fs::write(
            dir.0.join("flight.cfg"),
            "\u{feff}# profile\r\nexec \"binds/air pair.cfg\"\r\nreset snd_volume\r\n",
        )?;
        fs::write(
            dir.0.join("binds/air pair.cfg"),
            "inp_mousesens 2; snd_volume 17\nbind g \"+toggle cl_hud_scale 180 135; +hook\"",
        )?;
        script.line(&mut a, "exec flight.cfg")?;
        assert_eq!(a.keys.sensitivity, 0.02);
        assert_eq!(a.levels.master, audio::Levels::default().master);
        assert_eq!(
            a.keys
                .bindings
                .get(binds::Button::Key(KeyCode::KeyG), 0)
                .len(),
            2
        );
        fs::write(
            dir.0.join("binds/air pair.cfg"),
            "snd_volume 10\nexec ./flight.cfg\nsnd_game_volume 25",
        )?;
        assert!(script.line(&mut a, "exec flight.cfg").is_err());
        assert!(script.stack.is_empty());
        assert_eq!(a.levels.game, 25);
        assert!(
            a.console
                .lines
                .iter()
                .any(|(line, _)| line.contains("air pair.cfg · 2 · recursive"))
        );
        Ok(())
    }

    #[test]
    fn reject_escaping_paths_and_limit_script_expansion() -> Result<()> {
        let dir = Directory::create()?;
        let root = dir.0.join("profile");
        fs::create_dir(&root)?;
        let mut s = Script::new(Some(root.clone()));
        let mut a = super::super::tests::app();
        fs::write(dir.0.join("other.cfg"), "exit")?;
        fs::write(root.join("settings.json"), "exit")?;
        fs::write(root.join("big.cfg"), vec![b' '; MAX_BYTES + 1])?;
        #[cfg(unix)]
        std::os::unix::fs::symlink(dir.0.join("other.cfg"), root.join("link.cfg"))?;
        for bad in [
            "../other.cfg",
            "settings.json",
            "link.cfg",
            "big.cfg",
            "/tmp/other.cfg",
        ] {
            assert!(s.line(&mut a, &format!("exec {bad}")).is_err());
        }
        for i in 0..MAX_DEPTH {
            fs::write(root.join(format!("{i}.cfg")), format!("exec {}.cfg", i + 1))?;
        }
        fs::write(root.join(format!("{MAX_DEPTH}.cfg")), "exit")?;
        assert!(s.line(&mut a, "exec 0.cfg").is_err());
        s.commands = MAX_COMMANDS - 1;
        assert!(s.line(&mut a, "snd_volume 3;exit").is_err());
        assert!(!a.console.quit);
        Ok(())
    }
}
