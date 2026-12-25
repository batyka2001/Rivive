//! Preserve unknown DATA items and unedited compressed blocks.
mod art;
mod courses;
mod layers;
mod portal_run;
use super::*;
use flate2::{Compression, write::ZlibEncoder};
pub use layers::{Cell, PhysicsLayer};
use std::io::Write;

pub struct Document {
    source: Vec<u8>,
    game_block: usize,
    edited: std::collections::BTreeSet<PhysicsLayer>,
    map: Map,
    art: crate::map_art::ArtState,
    art_dirty: bool,
}
fn put(buf: &mut [u8], index: usize, value: usize) {
    buf[index * 4..index * 4 + 4].copy_from_slice(&(value as u32).to_le_bytes());
}
fn compress(bytes: &[u8]) -> Result<Vec<u8>> {
    let mut out = ZlibEncoder::new(Vec::new(), Compression::default());
    out.write_all(bytes)?;
    Ok(out.finish()?)
}
impl Document {
    /// A DATA v4 map with one DDNet v3 tile layer and a playable short race.
    pub fn new(width: usize, height: usize) -> Result<Self> {
        ensure!(
            (16..=2048).contains(&width) && (8..=2048).contains(&height),
            "map size must be 16–2048 by 8–2048"
        );
        let mut tiles = vec![0; 4 * width * height];
        let mut set = |x: usize, y: usize, t: u8| tiles[(y * width + x) * 4] = t;
        for x in 0..width {
            set(x, height - 3, 1);
            set(x, height - 1, 2);
        }
        for y in 0..height - 3 {
            set(0, y, 1);
            set(width - 1, y, 1);
        }
        set(2, height - 4, 192);
        for y in height - 7..=height - 4 {
            set(5, y, 33);
            set(width - 4, y, 34);
        }
        let block = compress(&tiles)?;
        // Gamecore StrToInts adds 128 to each byte and leaves the last byte zero.
        let name = [
            i32::from_be_bytes((*b"Game").map(|v| v + 128)),
            i32::from_be_bytes([128; 4]),
            i32::from_be_bytes([128, 128, 128, 0]),
        ];
        let items: [(i32, &[i32]); 4] = [
            (0, &[1]),
            (1, &[1, -1, -1, -1, -1, -1]),
            (
                4,
                &[
                    3, 0, 0, 100, 100, 0, 1, 0, 0, 0, 0, 0, name[0], name[1], name[2],
                ],
            ),
            (
                5,
                &[
                    0,
                    2,
                    0,
                    3,
                    width as i32,
                    height as i32,
                    1,
                    255,
                    255,
                    255,
                    255,
                    -1,
                    0,
                    -1,
                    0,
                    name[0],
                    name[1],
                    name[2],
                    -1,
                    -1,
                    -1,
                    -1,
                    -1,
                ],
            ),
        ];
        let mut words = vec![4, 0, 0, 4, 4, 1, 0, block.len() as i32];
        for (index, (kind, _)) in items.iter().enumerate() {
            words.extend([*kind, index as i32, 1]);
        }
        let mut offsets = 0;
        for (_, values) in items {
            words.push(offsets);
            offsets += 8 + 4 * values.len() as i32;
        }
        words[6] = offsets;
        words.extend([0, tiles.len() as i32]);
        for (kind, values) in items {
            words.extend([kind << 16, values.len() as i32 * 4]);
            words.extend_from_slice(values);
        }
        words[2] = words.len() as i32 * 4 + 4 - 16;
        words[1] = words[2] + block.len() as i32;
        let mut bytes = b"DATA".to_vec();
        bytes.extend(words.into_iter().flat_map(i32::to_le_bytes));
        bytes.extend(block);
        Self::open(bytes)
    }
    pub fn open(source: Vec<u8>) -> Result<Self> {
        let map = Map::read(&source)?;
        let file = Datafile::parse(&source)?;
        let mut game = None;
        for item in file.items() {
            let (kind, layer) = item?;
            if kind == 5 && word(layer, 1)? == 2 && word(layer, 6)? == 1 {
                game = Some(word(layer, 14)?);
            }
        }
        let game_block = game.context("missing game layer")?;
        // Old DATA v4 writers omitted the inflated block sizes from both
        // header lengths. Check the actual sections before normalizing them.
        let base = 36
            + 12 * word(&source, 4)?
            + file.item_offsets.len()
            + file.offsets.len()
            + file.sizes.map_or(0, <[u8]>::len)
            + file.objects.len();
        let size = word(&source, 2)? + 16;
        ensure!(
            base + file.data.len() == source.len()
                && (size == source.len()
                    || file.sizes.is_some() && size + file.offsets.len() == source.len()),
            "unexpected map footer or invalid file size"
        );
        let art = art::parse_art(&file);
        Ok(Self {
            source,
            game_block,
            edited: Default::default(),
            map,
            art,
            art_dirty: false,
        })
    }
    pub fn map(&self) -> &Map {
        &self.map
    }
    pub fn cell(&self, i: usize) -> Option<[u8; 2]> {
        Some([*self.map.tiles.get(i)?, self.map.flags[i]])
    }
    pub fn set(&mut self, i: usize, tile: [u8; 2]) -> Result<()> {
        ensure!(i < self.map.tiles.len(), "outside map");
        self.map.tiles[i] = tile[0];
        self.map.flags[i] = tile[1];
        Ok(())
    }
    /// Only the temporary server copy excludes embedded console commands.
    pub fn playtest(&self) -> Result<Vec<u8>> {
        let mut out = self.encode()?;
        let data = Datafile::parse(&out)?;
        let mut patches = vec![];
        let base = out.len() - data.data.len() - data.objects.len();
        for (i, item) in data.entries().enumerate() {
            let (kind, id, bytes) = item?;
            if kind == 1 && id == 0 && bytes.len() >= 24 {
                patches.push(base + word(data.item_offsets, i)? + 8 + 20);
            }
        }
        for offset in patches {
            out[offset..offset + 4].fill(255);
        }
        Ok(out)
    }
    pub fn encode(&self) -> Result<Vec<u8>> {
        if self.art_dirty {
            return self.encode_with_art();
        }
        let file = Datafile::parse(&self.source)?;
        let offsets = 9 + 3 * word(&self.source, 4)? + word(&self.source, 5)?;
        let blocks = file.offsets.len() / 4;
        let id = self.game_block;
        let base = self.source.len() - file.data.len();
        let start = word(file.offsets, id)?;
        let old = indexed(file.data, file.offsets, id)?;
        let mut raw = Vec::with_capacity(self.map.tiles.len() * 4);
        for (&tile, &flags) in self.map.tiles.iter().zip(&self.map.flags) {
            raw.extend([tile, flags, 0, 0]);
        }
        let bytes = if file.sizes.is_some() {
            compress(&raw)?
        } else {
            raw
        };
        let size = self.source.len() - old.len() + bytes.len();
        ensure!(size <= MAX_FILE, "edited map too large");
        let mut result = Vec::with_capacity(size);
        result.extend_from_slice(&self.source[..base + start]);
        result.extend_from_slice(&bytes);
        result.extend_from_slice(&file.data[start + old.len()..]);
        put(&mut result, 2, size - 16);
        put(&mut result, 3, base - 16);
        put(&mut result, 8, size - base);
        for i in id + 1..blocks {
            let next = word(file.offsets, i)?;
            ensure!(
                (start + old.len()..=file.data.len()).contains(&next),
                "invalid map block order"
            );
            put(&mut result, offsets + i, next - old.len() + bytes.len());
        }
        if file.sizes.is_some() {
            put(&mut result, offsets + blocks + id, self.map.tiles.len() * 4);
        }
        self.with_layers(result)
    }
}
