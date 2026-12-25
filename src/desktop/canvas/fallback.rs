//! Rasterize only the missing glyphs. Precomputing the complete Source Han
//! collection with the primary text renderer would cost substantial memory.
use ab_glyph::{Font, FontVec, GlyphId};
use std::{
    env, fs,
    path::{Path, PathBuf},
    sync::OnceLock,
};

static FALLBACK: OnceLock<Option<FontVec>> = OnceLock::new();

fn open(path: &Path) -> Option<FontVec> {
    let info = fs::metadata(path).ok()?;
    if !info.is_file() || info.len() > 64 * 1024 * 1024 {
        return None;
    }
    let face = FontVec::try_from_vec(fs::read(path).ok()?).ok()?;
    (face.units_per_em()? > 0. && face.height_unscaled() > 0.).then_some(face)
}

fn load() -> Option<FontVec> {
    let data = env::var_os("XDG_DATA_HOME")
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
        .or_else(|| env::var_os("HOME").map(|v| PathBuf::from(v).join(".local/share")));
    let original = env::current_exe().ok().and_then(|file| {
        Some(
            file.parent()?
                .parent()?
                .join("ddnet/data/fonts/SourceHanSans.ttc"),
        )
    });
    let paths = [
        data.map(|p| p.join("rivive/fonts/SourceHanSans.ttc")),
        original,
        Some("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc".into()),
        Some("/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc".into()),
        Some("/usr/share/fonts/TTF/IBMPlexSansTC-Regular.ttf".into()),
    ];
    paths.iter().flatten().find_map(|p| open(p))
}

fn lookup(ch: char) -> Option<(&'static FontVec, GlyphId)> {
    if ch.is_control() {
        return None;
    }
    let face = FALLBACK.get_or_init(load).as_ref()?;
    let id = face.glyph_id(ch);
    (id.0 != 0).then_some((face, id))
}

pub(super) fn advance(font: &fontdue::Font, ch: char, size: u16) -> f32 {
    let id = font.lookup_glyph_index(ch);
    if id == 0
        && let Some((face, glyph)) = lookup(ch)
    {
        return face.h_advance_unscaled(glyph) * size as f32 / face.units_per_em().unwrap();
    }
    font.metrics_indexed(id, size as f32).advance_width
}

pub(super) fn rasterize(font: &fontdue::Font, ch: char, size: u16) -> (fontdue::Metrics, Vec<u8>) {
    let id = font.lookup_glyph_index(ch);
    if id == 0
        && let Some((face, glyph)) = lookup(ch)
        && let Some(result) = rasterize_outline(face, glyph, size)
    {
        return result;
    }
    font.rasterize_indexed(id, size as f32)
}

fn rasterize_outline(
    face: &FontVec,
    glyph: GlyphId,
    size: u16,
) -> Option<(fontdue::Metrics, Vec<u8>)> {
    let scale = size as f32 / face.units_per_em()?;
    let outline = face.outline_glyph(glyph.with_scale(scale * face.height_unscaled()))?;
    let rect = outline.px_bounds();
    let width = rect.width() as usize;
    let height = rect.height() as usize;
    if width > 1024 || height > 1024 {
        return None;
    }
    let mut pixels = vec![0; width * height];
    outline.draw(|x, y, coverage| {
        pixels[y as usize * width + x as usize] = (coverage * 255.).round() as u8
    });
    Some((
        fontdue::Metrics {
            width,
            height,
            xmin: rect.min.x as i32,
            ymin: -rect.max.y as i32,
            advance_width: scale * face.h_advance_unscaled(glyph),
            ..Default::default()
        },
        pixels,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_cjk_ink_baseline_and_scale() {
        let face = open(Path::new("tests/fixtures/RiviveTestCJK.otf")).unwrap();
        for ch in ['中', '文', '名', 'あ', '한'] {
            let id = face.glyph_id(ch);
            assert_ne!(id.0, 0);
            let (small, ink) = rasterize_outline(&face, id, 16).unwrap();
            let (big, _) = rasterize_outline(&face, id, 32).unwrap();
            assert_eq!(ink.len(), small.width * small.height);
            assert!(ink.iter().any(|&p| p > 100));
            assert!(small.ymin < 5 && small.height >= 8);
            assert!((big.advance_width - 2. * small.advance_width).abs() < 0.01);
        }
    }
}
