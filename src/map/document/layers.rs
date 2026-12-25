//! Auxiliary DDNet layers. Tile fields are normalized for the editor so the
//! first byte always selects the brush. Files use the original CTile layouts.
use super::*;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Copy, Clone, PartialEq, Eq, Default, PartialOrd, Ord)]
pub enum PhysicsLayer {
    #[default]
    Game,
    Tele,
    Speedup,
    Front,
    Switch,
    Tune,
}
use PhysicsLayer::*;
pub type Cell = [u8; 6];
impl PhysicsLayer {
    pub const ALL: [Self; 6] = [Game, Tele, Speedup, Front, Switch, Tune];
    fn stride(self) -> usize {
        match self {
            Tele | Tune => 2,
            Speedup => 6,
            _ => 4,
        }
    }
    pub(super) fn flag(self) -> usize {
        1 << (self as usize)
    }
    pub(super) fn field(self, version: usize) -> usize {
        if self == Game {
            14
        } else {
            (if version == 2 { 14 } else { 17 }) + self as usize
        }
    }
    pub(super) fn read(self, m: &Map) -> &[u8] {
        match self {
            Game => &m.tiles,
            Tele => m.tele.as_flattened(),
            Speedup => m.speedup.as_flattened(),
            Front => m.front.as_flattened(),
            Switch => m.switch.as_flattened(),
            Tune => m.tune.as_flattened(),
        }
    }
    fn descriptor(self, map: &Map, id: usize, index: usize) -> Vec<u8> {
        let mut fields = vec![
            (5 << 16) | id,
            23 * 4,
            0,
            2,
            0,
            3,
            map.width,
            map.height,
            self.flag(),
            255,
            255,
            255,
            255,
            u32::MAX as usize,
            0,
            u32::MAX as usize,
            index,
            0x80808080,
            0x80808080,
            0x80808000,
            u32::MAX as usize,
            u32::MAX as usize,
            u32::MAX as usize,
            u32::MAX as usize,
            u32::MAX as usize,
        ];
        fields[2 + self.field(3)] = index + 1;
        fields
            .into_iter()
            .flat_map(|x| (x as u32).to_le_bytes())
            .collect()
    }
}
impl Document {
    /// Game/front use [type, flags]. Tele/tune use [type, number].
    /// Switch uses [type, number, flags, delay]. Speedup uses
    /// [type, force, max speed, reserved, angle low, angle high].
    pub fn layer_cell(&self, layer: PhysicsLayer, i: usize) -> Option<Cell> {
        let m = &self.map;
        let mut c = [0; 6];
        if i >= m.tiles.len() {
            return None;
        }
        if layer == Game {
            c[..2].copy_from_slice(&self.cell(i)?);
        } else {
            let n = layer.stride();
            if let Some(raw) = layer.read(m).get(i * n..(i + 1) * n) {
                c[..n].copy_from_slice(raw);
                match layer {
                    Tele | Tune | Switch => c.swap(0, 1),
                    Speedup => c[..3].rotate_right(1),
                    _ => {}
                }
            }
        }
        Some(c)
    }
    pub fn set_layer_cell(&mut self, layer: PhysicsLayer, i: usize, mut c: Cell) -> Result<()> {
        if layer == Game {
            return self.set(i, [c[0], c[1]]);
        }
        let m = &mut self.map;
        let count = m.tiles.len();
        ensure!(i < count, "outside map");
        let n = layer.stride();
        ensure!(c[n..].iter().all(|&b| b == 0), "extra tile fields");
        if layer.read(m).is_empty() {
            if c == [0; 6] {
                return Ok(());
            }
            let allocated = 4 * count
                + [Tele, Speedup, Front, Switch, Tune]
                    .iter()
                    .map(|l| l.read(m).len())
                    .sum::<usize>();
            ensure!(
                allocated + n * count <= 192 * 1024 * 1024,
                "gameplay layers exceed memory limit"
            );
            match layer {
                Tele => m.tele.resize(count, [0; 2]),
                Speedup => m.speedup.resize(count, [0; 6]),
                Front => m.front.resize(count, [0; 4]),
                Switch => m.switch.resize(count, [0; 4]),
                Tune => m.tune.resize(count, [0; 2]),
                Game => unreachable!(),
            }
        }
        ensure!(
            layer.read(m).len() == count * n,
            "layer size differs from game layer"
        );
        match layer {
            Game => unreachable!(),
            Tele => m.tele[i] = [c[1], c[0]],
            Tune => m.tune[i] = [c[1], c[0]],
            Speedup => {
                c[..3].rotate_left(1);
                m.speedup[i] = c;
            }
            Switch => m.switch[i] = [c[1], c[0], c[2], c[3]],
            Front => m.front[i] = [c[0], c[1], c[2], c[3]],
        }
        self.edited.insert(layer);
        Ok(())
    }
    pub fn refresh_exits(&mut self) {
        self.map.index_exits();
    }

    pub(super) fn with_layers(&self, game: Vec<u8>) -> Result<Vec<u8>> {
        let file = Datafile::parse(&game)?;
        // Append converted blocks. Old block IDs may be referenced by other items.
        let mut converted = BTreeMap::new();
        let mut remaining = MAX_SOUND_SOURCES;
        for (i, item) in file.items().enumerate() {
            let (kind, data) = item?;
            if kind == 5
                && data.len() >= 28
                && word(data, 1)? == 9
                && word(data, 4)? <= remaining
                && let Ok(sources) = file.sound_sources(data)
            {
                remaining -= sources.len();
                let raw: Vec<_> = sources
                    .into_iter()
                    .flatten()
                    .flat_map(i32::to_le_bytes)
                    .collect();
                converted.insert(i, raw);
            }
        }
        if self.edited.is_empty() && converted.is_empty() {
            return Ok(game);
        }
        let mut ids = BTreeSet::new();
        let mut targets = BTreeMap::new();
        let mut order = 0;
        let mut insert = None;
        for (i, item) in file.entries().enumerate() {
            let (kind, id, data) = item?;
            if kind != 5 {
                continue;
            }
            ids.insert(id);
            if word(data, 1)? == 2 {
                let flag = word(data, 6)?;
                if flag == 1 {
                    insert = Some((i + 1, order));
                }
                for layer in &self.edited {
                    if layer.flag() == flag {
                        ensure!(
                            word(data, 4)? == self.map.width && word(data, 5)? == self.map.height,
                            "mismatched layer size"
                        );
                        let block = word(data, layer.field(word(data, 3)?))?;
                        ensure!(
                            block != self.game_block && targets.insert(block, *layer).is_none(),
                            "shared physics block"
                        );
                    }
                }
            }
            order += 1;
        }
        let (after, game_pos) = insert.context("missing game layer")?;
        let new: Vec<_> = self
            .edited
            .iter()
            .copied()
            .filter(|l| {
                !targets.values().any(|k| k == l) && l.read(&self.map).iter().any(|&b| b != 0)
            })
            .collect();
        let blocks = file.offsets.len() / 4;
        let sound_base = blocks + 2 * new.len();
        let total = sound_base + converted.values().filter(|data| !data.is_empty()).count();
        let items = file.item_offsets.len() / 4;
        ensure!(
            items + new.len() <= 1_000_000 && total <= 1_000_000,
            "too many map entries"
        );
        let mut descriptors = Vec::new();
        let mut free = (0..=65535).filter(|id| !ids.contains(id));
        for (j, &layer) in new.iter().enumerate() {
            descriptors.push(layer.descriptor(
                &self.map,
                free.next().context("no free layer ID")?,
                blocks + 2 * j,
            ));
        }
        // Insert just after the game layer. Existing item IDs, block references
        // and group order remain stable. Only layer ordinals shift.
        let mut out = game[..36 + 12 * word(&game, 4)?].to_vec();
        let mut found = false;
        for entry in out[36..].as_chunks_mut::<12>().0 {
            let start = word(entry, 1)?;
            let len = word(entry, 2)?;
            if word(entry, 0)? == 5 {
                ensure!(
                    start + game_pos + 1 == after && len == order,
                    "invalid layer item range"
                );
                put(entry, 2, len + new.len());
                found = true;
            } else if start >= after {
                put(entry, 1, start + new.len());
            }
        }
        ensure!(found, "missing layer type");
        put(&mut out, 5, items + new.len());

        put(&mut out, 6, total);
        let item_base = out.len() / 4;
        let block_base = item_base + items + new.len();
        let size_base = block_base + total;
        out.resize(
            (size_base + if file.sizes.is_some() { total } else { 0 }) * 4,
            0,
        );
        let object_start = out.len();
        let mut groups = 0;
        let mut sound_blocks = Vec::new();
        for i in 0..items {
            let item = indexed(file.objects, file.item_offsets, i)?;
            let offset = out.len() - object_start;
            put(
                &mut out,
                item_base + i + if i >= after { new.len() } else { 0 },
                offset,
            );
            let start = out.len();
            out.extend(item);
            if let Some(data) = converted.get(&i) {
                let layer = &mut out[start + 8..];
                put(layer, 1, 10);
                put(layer, 3, 2);
                if !data.is_empty() {
                    put(layer, 5, sound_base + sound_blocks.len());
                    sound_blocks.push(data.as_slice());
                }
            }
            if word(item, 0)? >> 16 == 4 {
                let group = &mut out[start + 8..];
                let first = word(group, 5)?;
                let n = word(group, 6)?;
                if first > game_pos {
                    put(group, 5, first + new.len());
                } else if first + n > game_pos {
                    put(group, 6, n + new.len());
                    groups += 1;
                }
            }
            if i + 1 == after {
                for (j, d) in descriptors.iter().enumerate() {
                    let offset = out.len() - object_start;
                    put(&mut out, item_base + after + j, offset);
                    out.extend(d);
                }
            }
        }
        ensure!(
            new.is_empty() || groups == 1,
            "missing or overlapping game group"
        );
        let base = out.len();
        put(&mut out, 7, base - object_start);
        put(&mut out, 3, base - 16);
        let blank = if new.is_empty() {
            Vec::new()
        } else {
            vec![0; 4 * self.map.tiles.len()]
        };
        for id in 0..total {
            let offset = out.len() - base;
            put(&mut out, block_base + id, offset);
            let changed = if id < blocks {
                targets.get(&id).map(|l| l.read(&self.map))
            } else if id >= sound_base {
                Some(sound_blocks[id - sound_base])
            } else if (id - blocks) % 2 == 0 {
                Some(blank.as_slice())
            } else {
                Some(new[(id - blocks) / 2].read(&self.map))
            };
            if let Some(raw) = changed {
                if file.sizes.is_some() {
                    put(&mut out, size_base + id, raw.len());
                    out.extend(compress(raw)?);
                } else {
                    out.extend(raw);
                }
            } else {
                if let Some(sizes) = file.sizes {
                    put(&mut out, size_base + id, word(sizes, id)?);
                }
                out.extend(indexed(file.data, file.offsets, id)?);
            }
            ensure!(out.len() <= MAX_FILE, "edited map too large");
        }
        let size = out.len();
        put(&mut out, 2, size - 16);
        put(&mut out, 8, size - base);
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_sound_layer_survives_physics_edits_and_second_save() -> Result<()> {
        // Reuse a DATA writer to construct an old layer with eight 36-byte sources.
        let mut doc = Document::new(18, 8)?;
        let words = [-1234_i32, 4567, 1, 3, 800, -1, -80, 2, 120];
        let data: Vec<_> = words.into_iter().flat_map(i32::to_le_bytes).collect();
        for (i, pair) in data.as_chunks::<2>().0.iter().enumerate() {
            doc.set_layer_cell(Tele, i, [pair[1], pair[0], 0, 0, 0, 0])?;
        }
        let mut bytes = doc.encode()?;
        let file = Datafile::parse(&bytes)?;
        let (i, (_, _, layer)) = file
            .entries()
            .enumerate()
            .find_map(|(i, e)| {
                let e = e.ok()?;
                (e.0 == 5 && word(e.2, 6).ok()? == Tele.flag()).then_some((i, e))
            })
            .unwrap();
        let offset =
            bytes.len() - file.data.len() - file.objects.len() + word(file.item_offsets, i)? + 8;
        let block = word(layer, Tele.field(3))?;
        let raw = file.block(block, 288)?;
        let layer = &mut bytes[offset..];
        for (i, value) in [0, 9, 1, 1, 8, block, 0].into_iter().enumerate() {
            put(layer, i, value);
        }
        let mut doc = Document::open(bytes)?;
        doc.set_layer_cell(Front, 3, [7, 0, 0, 0, 0, 0])?;
        let out = doc.encode()?;
        let file = Datafile::parse(&out)?;
        let layer = file
            .items()
            .find_map(|e| {
                let (kind, layer) = e.ok()?;
                (kind == 5 && word(layer, 1).ok()? == 10).then_some(layer)
            })
            .context("modern layer missing")?;
        assert_eq!(word(layer, 2)?, 1);
        assert_eq!(word(layer, 3)?, 2);
        assert_eq!(word(layer, 6)?, 0);
        let sources = file.sound_sources(layer)?;
        assert_eq!(sources.len(), 8);
        assert_eq!(
            sources[0],
            [-1234, 4567, 1, 1, 3, 0, -1, -80, 2, 120, 1, 800, 0]
        );
        assert_eq!(file.block(block, 288)?, raw);
        let mut bad = layer.to_vec();
        put(&mut bad, 4, 9);
        assert!(file.sound_sources(&bad).is_err());
        put(&mut bad, 4, MAX_SOUND_SOURCES + 1);
        assert!(file.sound_sources(&bad).is_err());
        let reopened = Document::open(out.clone())?;
        assert_eq!(reopened.layer_cell(Front, 3).unwrap()[0], 7);
        assert_eq!(reopened.encode()?, out);
        Ok(())
    }
}
