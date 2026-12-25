//! Scan only the local user's six part directories. Match remote names
//! against this index, never against paths on the filesystem.
use super::*;
use std::{
    fs,
    io::{Cursor, Read},
    path::Path,
};

const MAX_BYTES: u64 = 4 * 1024 * 1024;
const MAX_PIXELS: usize = 8 * 1024 * 1024;
const MAX_PARTS: usize = 96;

fn read_part(path: &Path, index: usize) -> Option<image::RgbaImage> {
    let file = fs::File::open(path).ok()?;
    let mut data = Vec::new();
    file.take(MAX_BYTES + 1).read_to_end(&mut data).ok()?;
    if data.len() as u64 > MAX_BYTES {
        return None;
    }
    let mut reader = image::io::Reader::with_format(Cursor::new(data), image::ImageFormat::Png);
    let mut limits = image::io::Limits::default();
    limits.max_image_width = Some(1024);
    limits.max_image_height = Some(1024);
    limits.max_alloc = Some(16 * 1024 * 1024);
    reader.limits(limits);
    let image::DynamicImage::ImageRgba8(pixels) = reader.decode().ok()? else {
        return None;
    };
    let [cols, rows] = [[2, 2], [1, 1], [2, 1], [2, 1], [2, 1], [2, 4]][index];
    (pixels.width().is_multiple_of(cols) && pixels.height().is_multiple_of(rows)).then_some(pixels)
}

type Catalog = [Vec<(String, image::RgbaImage)>; 6];

fn scan(root: &Path) -> Catalog {
    let mut remaining = MAX_PIXELS;
    let mut count = 0;
    let mut attempts = 0;
    let mut catalog: Catalog = Default::default();
    for (index, category) in Skin7::NAMES.iter().enumerate() {
        let path = root.join(category);
        if !fs::symlink_metadata(&path).is_ok_and(|m| m.is_dir()) {
            continue;
        }
        let Ok(entries) = fs::read_dir(path) else {
            continue;
        };
        let mut files = entries
            .flatten()
            .take(10000)
            .filter_map(|entry| {
                let filename = entry.file_name().into_string().ok()?;
                let name = filename.strip_suffix(".png")?;
                if name.is_empty()
                    || name.starts_with("x_")
                    || !Skin7::valid_part_name(name)
                    || !entry.file_type().is_ok_and(|kind| kind.is_file())
                    || !entry.metadata().is_ok_and(|m| m.len() <= MAX_BYTES)
                {
                    return None;
                }
                Some((name.to_owned(), entry.path()))
            })
            .collect::<Vec<_>>();
        files.sort_unstable();
        for (name, path) in files {
            if count >= MAX_PARTS || remaining == 0 || attempts >= 256 {
                return catalog;
            }
            attempts += 1;
            if let Some(pixels) = read_part(&path, index) {
                let size = pixels.len() / 4;
                if size <= remaining {
                    remaining -= size;
                    count += 1;
                    catalog[index].push((name, pixels));
                }
            }
        }
    }
    catalog
}

impl Renderer {
    pub(in crate::desktop) fn reload_parts7(&mut self, app: &mut App) {
        // Discard all overrides, including ones deleted since the last refresh.
        let mut parts = Textures::bundled();
        app.local_parts7 = Default::default();
        if let Ok(path) = crate::wardrobe::directory() {
            for (index, entries) in scan(&path).into_iter().enumerate() {
                for (name, pixels) in entries {
                    if !parts[index].contains_key(name.as_str()) {
                        app.local_parts7[index].push(name.clone());
                    }
                    parts[index].insert(name, Part::new(Source::Local(pixels)));
                }
            }
        }
        self.parts.parts = parts;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_parts_are_checked_before_upload() -> Result<()> {
        let root = std::env::temp_dir().join(format!("rivive-parts-{}", uuid::Uuid::new_v4()));
        let body = root.join("body");
        fs::create_dir_all(&body)?;
        let valid = include_bytes!("../../../../assets/skins7/body/fox.png");
        fs::write(body.join("Лиса.png"), valid)?;
        fs::write(body.join("x_frozen.png"), valid)?;
        fs::write(body.join("bad.png"), b"no")?;
        image::RgbImage::new(64, 64).save(body.join("rgb.png"))?;
        image::RgbaImage::new(65, 66).save(body.join("odd.png"))?;
        image::RgbaImage::new(1026, 2).save(body.join("wide.png"))?;
        #[cfg(unix)]
        std::os::unix::fs::symlink(body.join("Лиса.png"), body.join("alias.png"))?;
        let entries = scan(&root);
        assert_eq!(entries[0].len(), 1);
        assert_eq!(entries[0][0].0, "Лиса");
        assert_eq!(entries[0][0].1.dimensions(), (256, 256));
        fs::remove_dir_all(&root)?;
        assert!(scan(&root).iter().all(Vec::is_empty));
        Ok(())
    }
}
