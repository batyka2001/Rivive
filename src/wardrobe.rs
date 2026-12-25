//! Named local 0.7 JSON presets. Only the local picker, console and command
//! line resolve filenames. Network appearances always contain six parts.
use anyhow::{Context, Result, ensure};
use rivive::Skin7;
use std::{
    env, fs,
    io::Read,
    path::{Path, PathBuf},
};

pub fn directory() -> Result<PathBuf> {
    let home = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| {
            if cfg!(windows) {
                std::env::var_os("APPDATA")
                    .map(PathBuf::from)
                    .filter(|p| p.is_absolute())
            } else {
                None
            }
        })
        .or_else(|| env::var_os("HOME").map(|p| PathBuf::from(p).join(".local/share")))
        .context("missing user data directory")?;
    Ok(home.join("rivive/skins7"))
}

fn local_path(dir: &Path, name: &str) -> Result<PathBuf> {
    ensure!(
        !name.is_empty()
            && name.len() <= 48
            && name.trim() == name
            && !name.starts_with(['.', '-'])
            && !name.contains(['/', '\\', ':'])
            && !name.chars().any(char::is_control),
        "Invalid skin name"
    );
    ensure!(
        !name.starts_with("x_")
            && !matches!(name, "auto" | "custom")
            && Skin7::preset(name).is_none(),
        "Reserved skin name"
    );
    Ok(dir.join(format!("{name}.json")))
}

fn read(dir: &Path, name: &str) -> Result<Skin7> {
    const LIMIT: u64 = 32 * 1024;
    let path = local_path(dir, name)?;
    let meta = fs::symlink_metadata(&path)?;
    ensure!(meta.is_file() && meta.len() <= LIMIT, "Invalid skin file");
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take(LIMIT + 1)
        .read_to_end(&mut bytes)?;
    ensure!(bytes.len() as u64 <= LIMIT, "Skin file too large");
    let data: serde_json::Value = serde_json::from_slice(&bytes)?;
    let skin = Skin7::from_json(&data)?;
    ensure!(
        skin.parts.iter().all(|p| !p.starts_with("x_")),
        "Reserved skin part"
    );
    Ok(skin)
}

pub fn named(name: &str) -> Result<Skin7> {
    if let Some(preset) = Skin7::preset(name).filter(|_| !name.starts_with("x_")) {
        return Ok(preset.clone());
    }
    read(&directory()?, name).context("unknown 0.7 skin")
}

#[cfg(feature = "desktop")]
pub fn list() -> Vec<(String, Skin7)> {
    directory().map_or_else(|_| vec![], |dir| scan(&dir))
}

#[cfg(feature = "desktop")]
fn scan(dir: &Path) -> Vec<(String, Skin7)> {
    let Ok(entries) = fs::read_dir(dir) else {
        return vec![];
    };
    let mut names = entries
        .flatten()
        .take(10000)
        .filter_map(|entry| {
            let filename = entry.file_name().into_string().ok()?;
            let name = filename.strip_suffix(".json")?;
            local_path(dir, name).ok()?;
            Some(name.to_string())
        })
        .collect::<Vec<_>>();
    names.sort_unstable();
    names
        .into_iter()
        .take(1024)
        .filter_map(|name| Some((name.clone(), read(dir, &name).ok()?)))
        .collect()
}

#[cfg(feature = "desktop")]
pub fn save(name: &str, skin: &Skin7) -> Result<()> {
    create(&directory()?, name, skin)
}

#[cfg(feature = "desktop")]
fn create(dir: &Path, name: &str, skin: &Skin7) -> Result<()> {
    use std::io::Write;
    let path = local_path(dir, name)?;
    let data = serde_json::to_vec_pretty(&skin.json())?;
    fs::create_dir_all(dir)?;
    let temp = dir.join(format!(".{}.tmp", uuid::Uuid::new_v4()));
    let mut file = fs::File::create_new(&temp)?;
    let result = (|| {
        file.write_all(&data)?;
        file.sync_all()?;
        fs::hard_link(&temp, path)
    })();
    drop(file);
    fs::remove_file(temp)?;
    result.context("Cannot save skin. Choose an unused name")
}

#[cfg(feature = "desktop")]
pub fn remove(name: &str, expected: &Skin7) -> Result<()> {
    remove_from(&directory()?, name, expected)
}

#[cfg(feature = "desktop")]
fn remove_from(dir: &Path, name: &str, expected: &Skin7) -> Result<()> {
    ensure!(read(dir, name)? == *expected, "Skin changed on disk");
    Ok(fs::remove_file(local_path(dir, name)?)?)
}

#[cfg(all(feature = "desktop", test))]
mod tests {
    use super::*;
    #[test]
    fn personal_sets_roundtrip_without_clobbering() -> Result<()> {
        let dir = env::temp_dir().join(format!("rivive-preset-{}", uuid::Uuid::new_v4()));
        let mut skin = named("fox")?;
        skin.custom[1] = true;
        skin.colors[1] = 0xc0123456_u32 as i32;
        let name = "Лиса 1";
        create(&dir, name, &skin)?;
        let other = named("bluekitty")?;
        assert!(create(&dir, name, &other).is_err());
        assert!(remove_from(&dir, name, &other).is_err());
        assert_eq!(scan(&dir), vec![(name.into(), skin.clone())]);
        remove_from(&dir, name, &skin)?;
        assert!(scan(&dir).is_empty());
        fs::remove_dir(dir)?;
        Ok(())
    }

    #[test]
    fn only_regular_user_json_is_listed() -> Result<()> {
        let dir = env::temp_dir().join(format!("rivive-preset-{}", uuid::Uuid::new_v4()));
        for name in ["", "a/b", "..", "x_ninja", "auto", "fox", "hello\n", "a\\b"] {
            assert!(local_path(&dir, name).is_err());
        }
        fs::create_dir(&dir)?;
        fs::write(dir.join("large.json"), vec![b' '; 32769])?;
        fs::write(dir.join("broken.json"), b"{")?;
        fs::write(
            dir.join("ok.json"),
            include_bytes!("../assets/skins7/brownbear.json"),
        )?;
        #[cfg(unix)]
        std::os::unix::fs::symlink(dir.join("ok.json"), dir.join("link.json"))?;
        assert_eq!(scan(&dir), vec![("ok".into(), named("brownbear")?)]);
        fs::remove_dir_all(dir)?;
        Ok(())
    }
}
