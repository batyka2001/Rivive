//! Read gameplay layers from DATA v3/v4. All offsets are relative to their
//! individual sections. Limit inflated tile data independently of file size.
mod document;
mod sounds;
pub use crate::physics::ZoneSettings;
use anyhow::{Context, Result, ensure};
pub use document::{Cell, Document, PhysicsLayer};
use flate2::read::ZlibDecoder;
pub use sounds::MAX_SOUND_SOURCES;
use std::io::Read;

const MAX_TILES: usize = 16 * 1024 * 1024;
pub(crate) const MAX_FILE: usize = 128 * 1024 * 1024;
#[derive(Default)]
pub struct Map {
    pub width: usize,
    pub height: usize,
    pub tiles: Vec<u8>,
    pub flags: Vec<u8>,
    pub front: Vec<[u8; 4]>,
    pub tele: Vec<[u8; 2]>,
    pub speedup: Vec<[u8; 6]>,
    pub switch: Vec<[u8; 4]>,
    pub tune: Vec<[u8; 2]>,
    pub zone_settings: ZoneSettings,
    pub exits: std::collections::BTreeMap<(u8, u8), Option<[f32; 2]>>,
}
fn word(data: &[u8], index: usize) -> Result<usize> {
    let bytes = data
        .get(index * 4..index * 4 + 4)
        .context("truncated map")?;
    Ok(u32::from_le_bytes(bytes.try_into()?) as usize)
}
fn section<'a>(input: &mut &'a [u8], len: usize) -> Result<&'a [u8]> {
    let (a, b) = input
        .split_at_checked(len)
        .context("invalid section length")?;
    *input = b;
    Ok(a)
}
fn indexed<'a>(data: &'a [u8], offsets: &[u8], i: usize) -> Result<&'a [u8]> {
    let start = word(offsets, i)?;
    let end = if i + 1 == offsets.len() / 4 {
        data.len()
    } else {
        word(offsets, i + 1)?
    };
    data.get(start..end).context("bad datafile offset")
}
pub struct Datafile<'a> {
    item_offsets: &'a [u8],
    offsets: &'a [u8],
    sizes: Option<&'a [u8]>,
    objects: &'a [u8],
    data: &'a [u8],
}
impl<'a> Datafile<'a> {
    pub fn parse(mut file: &'a [u8]) -> Result<Self> {
        ensure!(file.len() <= MAX_FILE, "map too large");
        let header = section(&mut file, 36)?;
        ensure!(
            matches!(&header[..4], b"DATA" | b"ATAD"),
            "bad datafile signature"
        );
        let version = word(header, 1)?;
        ensure!((3..=4).contains(&version), "unsupported datafile version");
        let (types, items, blocks) = (word(header, 4)?, word(header, 5)?, word(header, 6)?);
        ensure!(
            types <= 65536 && items <= 1_000_000 && blocks <= 1_000_000,
            "map index too large"
        );
        section(&mut file, types * 12)?;
        let item_offsets = section(&mut file, items * 4)?;
        let offsets = section(&mut file, blocks * 4)?;
        let sizes = if version == 4 {
            Some(section(&mut file, blocks * 4)?)
        } else {
            None
        };
        let objects = section(&mut file, word(header, 7)?)?;
        let data = section(&mut file, word(header, 8)?)?;
        Ok(Self {
            item_offsets,
            offsets,
            sizes,
            objects,
            data,
        })
    }
    pub fn items(&self) -> impl Iterator<Item = Result<(usize, &'a [u8])>> + '_ {
        self.entries()
            .map(|item| item.map(|(kind, _, data)| (kind, data)))
    }
    fn entries(&self) -> impl Iterator<Item = Result<(usize, usize, &'a [u8])>> + '_ {
        (0..self.item_offsets.len() / 4).map(|i| {
            let item = indexed(self.objects, self.item_offsets, i)?;
            let kind = word(item, 0)? >> 16;
            Ok((
                kind,
                word(item, 0)? & 65535,
                item.get(8..).context("truncated item")?,
            ))
        })
    }
    /// Extended DATA item types are registered by a type 0xffff descriptor.
    /// UUID words use network byte order inside little-endian DATA integers.
    pub fn extended_type(&self, uuid: uuid::Uuid) -> Result<Option<usize>> {
        for entry in self.entries() {
            let (kind, id, data) = entry?;
            if kind == 0xffff
                && id > 0x8000
                && data.len() >= 16
                && data[..16]
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .flat_map(|w| u32::from_le_bytes(*w).to_be_bytes())
                    .eq(uuid.as_bytes().iter().copied())
            {
                return Ok(Some(id));
            }
        }
        Ok(None)
    }
    pub fn block(&self, id: usize, max: usize) -> Result<Vec<u8>> {
        ensure!(id < self.offsets.len() / 4, "invalid block id");
        let raw = indexed(self.data, self.offsets, id)?;
        if let Some(sizes) = self.sizes {
            let n = word(sizes, id)?;
            ensure!(n <= max, "block exceeds size limit");
            let mut data = Vec::new();
            ZlibDecoder::new(raw)
                .take(n as u64 + 1)
                .read_to_end(&mut data)?;
            ensure!(data.len() == n, "invalid zlib stream");
            Ok(data)
        } else {
            ensure!(raw.len() <= max, "raw block exceeds size limit");
            Ok(raw.to_vec())
        }
    }
}
impl Map {
    pub fn read(file: &[u8]) -> Result<Self> {
        let datafile = Datafile::parse(file)?;
        let mut map = Self::default();
        let mut seen = 0;
        let mut budget = 192 * 1024 * 1024;
        let mut settings_seen = false;
        for entry in datafile.entries() {
            let (kind, id, layer) = entry?;
            if !settings_seen && kind == 1 && id == 0 && layer.len() >= 24 {
                settings_seen = true;
                let settings = word(layer, 5)?;
                if settings != u32::MAX as usize
                    && let Ok(data) = datafile.block(settings, 1024 * 1024)
                {
                    map.zone_settings.read(&data);
                }
            }
            if kind != 5 {
                continue;
            }
            if word(layer, 1)? != 2 {
                continue;
            }
            let flag = word(layer, 6)?;
            let stride = match flag {
                1 | 8 | 16 => 4,
                2 | 32 => 2,
                4 => 6,
                _ => continue,
            };
            ensure!(seen & flag == 0, "duplicate gameplay layer");
            seen |= flag;
            let (width, height) = (word(layer, 4)?, word(layer, 5)?);
            let count = width.checked_mul(height).context("tile count overflow")?;
            ensure!((1..=MAX_TILES).contains(&count), "invalid map dimensions");
            ensure!(
                stride * count <= budget,
                "gameplay layers exceed memory limit"
            );
            budget -= stride * count;
            let version = word(layer, 3)?;
            // DDRace v2 extends the tile layer directly. Starting with v3
            // there are three words for the layer name before these indices.
            let extra = if version == 2 { 15 } else { 18 };
            let field = if flag == 1 {
                14
            } else {
                extra + flag.trailing_zeros() as usize - 1
            };
            let id = word(layer, field)?;
            let bytes = datafile.block(id, stride * count)?;
            if flag != 1 {
                ensure!(
                    version < 4 && bytes.len() == count * stride,
                    "invalid physics layer"
                );
                match flag {
                    2 => map.tele = bytes.as_chunks::<2>().0.to_vec(),
                    4 => map.speedup = bytes.as_chunks::<6>().0.to_vec(),
                    8 => map.front = bytes.as_chunks::<4>().0.to_vec(),
                    16 => map.switch = bytes.as_chunks::<4>().0.to_vec(),
                    32 => map.tune = bytes.as_chunks::<2>().0.to_vec(),
                    _ => unreachable!(),
                }
                continue;
            }
            let packed = version >= 4;
            ensure!(bytes.len().is_multiple_of(4), "truncated tile");
            let mut tiles = Vec::with_capacity(count);
            let mut flags = Vec::with_capacity(count);
            for tile in bytes.as_chunks::<4>().0 {
                let n = if packed { 1 + tile[2] as usize } else { 1 };
                ensure!(tiles.len() + n <= count, "tile run exceeds layer size");
                tiles.extend(std::iter::repeat_n(tile[0], n));
                flags.extend(std::iter::repeat_n(tile[1], n));
            }
            ensure!(tiles.len() == count, "incomplete tile layer");
            map.width = width;
            map.height = height;
            map.tiles = tiles;
            map.flags = flags;
        }
        ensure!(!map.tiles.is_empty(), "missing game layer");
        for len in [
            map.front.len(),
            map.tele.len(),
            map.speedup.len(),
            map.switch.len(),
            map.tune.len(),
        ] {
            ensure!(
                len == 0 || len >= map.tiles.len(),
                "physics layer smaller than game layer"
            );
        }
        map.index_exits();
        Ok(map)
    }
    pub(crate) fn index_exits(&mut self) {
        self.exits.clear();
        for (i, &[number, kind]) in self.tele.iter().take(self.tiles.len()).enumerate() {
            if number > 0 && matches!(kind, 27 | 30) {
                let pos = [i % self.width, i / self.width].map(|v| (v * 32 + 16) as f32);
                // Ambiguous exits are chosen by the server.
                self.exits
                    .entry((number, kind))
                    .and_modify(|p| *p = None)
                    .or_insert(Some(pos));
            }
        }
    }
    pub(crate) fn exit(&self, number: u8, kind: u8) -> Option<[f32; 2]> {
        self.exits.get(&(number, kind)).copied().flatten()
    }
    pub fn index(&self, x: i32, y: i32) -> Option<usize> {
        if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height {
            return None;
        }
        Some(y as usize * self.width + x as usize)
    }
    pub fn tile(&self, x: i32, y: i32) -> u8 {
        self.index(x, y).map_or(0, |i| self.tiles[i])
    }
}
