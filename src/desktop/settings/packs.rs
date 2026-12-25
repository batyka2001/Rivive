use super::*;
use anyhow::{Context, ensure};
use serde_json::Value;
use std::{
    fs,
    io::{Cursor, Read},
    path::PathBuf,
};

pub const ASSETS: &[&str] = &[
    "cl_assets_entities",
    "cl_asset_game",
    "cl_asset_emoticons",
    "cl_asset_particles",
    "cl_asset_hud",
    "cl_asset_extras",
];
const DIRS: [&str; 6] = [
    "entities",
    "game",
    "emoticons",
    "particles",
    "hud",
    "extras",
];
const BASE: [&[u8]; 6] = [
    include_bytes!("../../../assets/entities_default.png"),
    include_bytes!("../../../assets/game.png"),
    include_bytes!("../../../assets/emoticons.png"),
    include_bytes!("../../../assets/particles.png"),
    include_bytes!("../../../assets/hud.png"),
    include_bytes!("../../../assets/extras.png"),
];
fn folder(i: usize) -> Result<PathBuf> {
    Ok(demos::directory()?.with_file_name("assets").join(DIRS[i]))
}
fn valid(name: &str) -> bool {
    !name.trim().is_empty()
        && name.len() < 50
        && !matches!(name, "." | "..")
        && !name
            .chars()
            .any(|c| c.is_control() || matches!(c, '/' | '\\'))
}
fn file(i: usize, name: &str) -> Result<PathBuf> {
    ensure!(valid(name), "Invalid asset name");
    let dir = folder(i)?;
    if i == 0 && dir.join(name).is_dir() {
        Ok(dir.join(name).join("ddnet.png"))
    } else {
        Ok(dir.join(format!("{name}.png")))
    }
}

fn decode(i: usize, bytes: &[u8]) -> Result<image::RgbaImage> {
    let mut reader = image::io::Reader::with_format(Cursor::new(bytes), image::ImageFormat::Png);
    let mut limits = image::io::Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(96 * 1024 * 1024);
    reader.limits(limits);
    let pixels = reader.decode()?.into_rgba8();
    let (w, h) = match i {
        0 => (1024, 1024),
        1 => (1024, 512),
        _ => (512, 512),
    };
    ensure!(
        pixels.width() >= 32
            && pixels.width() % 16 == 0
            && pixels.width() * h == pixels.height() * w,
        "Unexpected sprite grid"
    );
    Ok(if pixels.dimensions() == (w, h) {
        pixels
    } else {
        image::imageops::resize(&pixels, w, h, image::imageops::FilterType::Triangle)
    })
}

fn pixels(i: usize, name: &str) -> Result<image::RgbaImage> {
    let mut data = Vec::new();
    let bytes: &[u8] = match (i, name) {
        (_, "default") => BASE[i],
        (0, "comfort") => include_bytes!("../../../assets/entities.png"),
        (1, "game_06") => include_bytes!("../../../assets/game_06.png"),
        _ => {
            let path = file(i, name)?;
            ensure!(path.is_file(), "Asset not found");
            fs::File::open(path)?
                .take(16 * 1024 * 1024 + 1)
                .read_to_end(&mut data)?;
            ensure!(data.len() <= 16 * 1024 * 1024, "Asset exceeds 16 MiB");
            &data
        }
    };
    decode(i, bytes)
}

pub struct Packs {
    names: [String; 6],
    pending: [Option<image::RgbaImage>; 6],
    choices: Vec<String>,
    tab: usize,
    page: usize,
    query: String,
}
impl Default for Packs {
    fn default() -> Self {
        Self {
            names: std::array::from_fn(|i| {
                if i == 0 {
                    "comfort".into()
                } else {
                    "default".into()
                }
            }),
            pending: Default::default(),
            choices: vec![],
            tab: 0,
            page: 0,
            query: String::new(),
        }
    }
}
impl Packs {
    fn select(&mut self, i: usize, name: &str) -> Result<()> {
        self.pending[i] = Some(pixels(i, name)?);
        self.names[i] = name.into();
        Ok(())
    }
    pub fn command(&mut self, name: &str, arg: &str) -> Result<String> {
        let i = ASSETS
            .iter()
            .position(|&n| n == name)
            .context("Unknown asset")?;
        if !arg.is_empty() {
            self.select(i, binds::unquote(arg))?;
        }
        Ok(format!("{name}  {}", self.names[i]))
    }
    pub fn save(&self, v: &mut Value) {
        for (i, key) in ASSETS.iter().enumerate() {
            v[*key] = self.names[i].clone().into();
        }
    }
    pub fn load(&mut self, v: &Value) {
        for (i, key) in ASSETS.iter().enumerate() {
            if let Some(name) = v[*key].as_str()
                && name != self.names[i]
                && let Err(e) = self.select(i, name)
            {
                eprintln!("{key} {name:?}: {e}");
            }
        }
    }
    fn scan(&mut self) {
        let i = self.tab;
        self.choices = vec!["default".into()];
        if i == 0 {
            self.choices.push("comfort".into());
        }
        if i == 1 {
            self.choices.push("game_06".into());
        }
        if let Ok(dir) = folder(i)
            && let Ok(files) = fs::read_dir(dir)
        {
            for entry in files.flatten().take(4096) {
                let path = entry.path();
                let key = if i == 0 && path.is_dir() && path.join("ddnet.png").is_file() {
                    path.file_name()
                } else if path.extension().is_some_and(|ext| ext == "png") && path.is_file() {
                    path.file_stem()
                } else {
                    continue;
                };
                if let Some(s) = key.and_then(|v| v.to_str()).filter(|n| valid(n)) {
                    self.choices.push(s.into());
                }
            }
        }
        self.choices
            .sort_by_cached_key(|n| (n != "default", n.to_lowercase(), n.clone()));
        self.choices.dedup();
        self.page = 0;
    }
}

impl Renderer {
    pub(in crate::desktop) fn update_packs(&mut self, app: &mut App) {
        for (i, p) in app.packs.pending.iter_mut().enumerate() {
            let Some(pixels) = p.take() else { continue };
            let tex =
                self.canvas
                    .gpu
                    .texture(pixels.width(), pixels.height(), Some(&pixels), false);
            *match i {
                0 => &mut self.entities,
                1 => &mut self.game,
                2 => &mut self.icons,
                3 => &mut self.particles,
                4 => &mut self.hud_sheet,
                _ => &mut self.extras,
            } = tex;
            if i == 0 {
                self.invalidate_entity_grid();
            }
        }
    }
    pub(super) fn assets_page(&self, a: &mut App, m: Vec2) {
        let c = &self.canvas;
        let tr = language(a.ru);
        let k = &a.keys;
        let packs = &mut a.packs;
        for (i, label) in [
            tr("Entities", "Тайлы"),
            tr("Game", "Игра"),
            tr("Emoticons", "Эмоции"),
            tr("Particles", "Частицы"),
            "HUD",
            tr("Extras", "Прочее"),
        ]
        .into_iter()
        .enumerate()
        {
            if button(
                k,
                c,
                Rect::new(54. + i as f32 * 122., 116., 116., 41.),
                label,
                m,
                i == packs.tab,
            ) {
                packs.tab = i;
                packs.query.clear();
                packs.scan();
                a.selected = false;
            }
        }
        let i = packs.tab;
        if button(
            k,
            c,
            Rect::new(614., 174., 166., 39.),
            tr("Refresh  F5", "Обновить  F5"),
            m,
            false,
        ) || k.pressed(KeyCode::F5)
            || packs.choices.is_empty()
        {
            packs.scan();
        }
        let old = packs.query.clone();
        k.edit(&mut packs.query, 48, &mut a.selected);
        if old != packs.query {
            packs.page = 0;
        }
        c.rounded(Rect::new(54., 174., 551., 39.), 6., WHITE.with_alpha(0.13));
        if packs.query.is_empty() {
            text(
                c,
                tr("Search assets", "Поиск по названию"),
                68.,
                200.,
                17,
                MUTED,
            );
        } else {
            text(
                c,
                &fit(c, &format!("{}│", packs.query), 520., 17),
                68.,
                200.,
                17,
                WHITE,
            );
        }
        let query = packs.query.to_lowercase();
        let names: Vec<_> = packs
            .choices
            .iter()
            .filter(|n| n.to_lowercase().contains(&query))
            .collect();
        let pages = names.len().div_ceil(7).max(1);
        let mut pick = None;
        for (j, name) in names.iter().skip(7 * packs.page).take(7).enumerate() {
            if button(
                k,
                c,
                Rect::new(54., 231. + j as f32 * 47., 317., 42.),
                name,
                m,
                packs.names[i] == name.as_str(),
            ) {
                pick = Some((*name).clone());
            }
        }
        if names.is_empty() {
            text(
                c,
                tr("No matches", "Ничего не найдено"),
                66.,
                264.,
                17,
                MUTED,
            );
        }
        paginate(c, k, m, &mut packs.page, pages, 54., 568.);
        let tex = [
            &self.entities,
            &self.game,
            &self.icons,
            &self.particles,
            &self.hud_sheet,
            &self.extras,
        ][i];
        c.rounded(
            Rect::new(385., 231., 395., 376.),
            9.,
            BLACK.with_alpha(0.32),
        );
        c.sprite(
            tex,
            Rect::new(0., 0., tex.size.x, tex.size.y),
            vec2(582., 409.),
            vec2(321., 321. * tex.size.y / tex.size.x),
            0.,
            false,
            WHITE,
        );
        center(c, &fit(c, &packs.names[i], 368., 16), 582., 593., 16, MINT);
        if let Some(name) = pick {
            a.settings.error = packs
                .select(i, &name)
                .err()
                .map(|e| e.to_string())
                .unwrap_or_default();
        }
        if button(
            k,
            c,
            Rect::new(556., 619., 222., 40.),
            tr("Open directory", "Открыть папку"),
            m,
            false,
        ) {
            a.settings.error = folder(i)
                .and_then(files::directory)
                .err()
                .map(|e| e.to_string())
                .unwrap_or_default();
        }
        if a.settings.error.is_empty() {
            text(
                c,
                &format!("rivive/assets/{}/", DIRS[i]),
                55.,
                652.,
                15,
                MUTED,
            );
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn asset_selection_rejects_bad_paths_and_wrong_grid() -> Result<()> {
        let mut p = Packs::default();
        for key in ASSETS {
            p.command(key, "default")?;
        }
        p.command("cl_asset_game", "game_06")?;
        let mut value = Value::Null;
        p.save(&mut value);
        let mut another = Packs::default();
        another.load(&value);
        assert_eq!(p.names, another.names);
        assert_eq!(
            another.pending[1].as_ref().unwrap().dimensions(),
            (1024, 512)
        );
        assert!(p.command("cl_asset_game", "../no").is_err());
        assert_eq!(p.names[1], "game_06");
        assert!(decode(1, BASE[0]).is_err());
        assert!(decode(3, b"not a PNG").is_err());
        Ok(())
    }
}
