//! Sound layer data shared by the scene loader and editor.
use super::*;

pub const MAX_SOUND_SOURCES: usize = 512;

impl Datafile<'_> {
    /// Normalize old circular sources using the DDNet editor's import rules.
    /// Keep signed envelope indices and 22.10 positions in their original units.
    pub fn sound_sources(&self, layer: &[u8]) -> Result<Vec<[i32; 13]>> {
        let kind = word(layer, 1)?;
        ensure!(
            matches!(kind, 9 | 10) && (1..=2).contains(&word(layer, 3)?),
            "unsupported sound layer"
        );
        let count = word(layer, 4)?;
        ensure!(count <= MAX_SOUND_SOURCES, "too many sound sources");
        if count == 0 {
            return Ok(Vec::new());
        }
        let stride = if kind == 9 { 36 } else { 52 };
        let raw = self.block(word(layer, 5)?, count * stride)?;
        ensure!(raw.len() == count * stride, "truncated sound sources");
        Ok(raw
            .chunks_exact(stride)
            .map(|source| {
                let mut words = source
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|w| i32::from_le_bytes(*w));
                if kind == 9 {
                    let [x, y, repeat, delay, radius, pos, po, vol, vo] =
                        std::array::from_fn(|_| words.next().unwrap());
                    [x, y, repeat, 1, delay, 0, pos, po, vol, vo, 1, radius, 0]
                } else {
                    std::array::from_fn(|_| words.next().unwrap())
                }
            })
            .collect())
    }
}
