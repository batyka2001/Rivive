use super::*;
use crate::codec::Message;

impl Snapshot {
    /// Packed full snapshot. Sizes and item offsets in the header are bytes.
    pub(crate) fn pack_full(&self) -> Vec<u8> {
        let mut offsets = Vec::with_capacity(self.items.len());
        let mut size = 0;
        for data in self.items.values() {
            offsets.push(size);
            size += 4 * (1 + data.len() as i32);
        }
        let mut output = Message::default().int(size).int(self.items.len() as i32);
        for n in offsets {
            output = output.int(n);
        }
        for (&key, values) in &self.items {
            output = output.int(key);
            for &v in values {
                output = output.int(v);
            }
        }
        output.0
    }
    pub(crate) fn unpack_full(tick: i32, packed: &[u8], sizes: &[usize]) -> Result<Self> {
        let mut input = Reader(packed);
        let size = input.size(MAX_WORDS * 4)?;
        let count = input.size(MAX_ITEMS)?;
        ensure!(
            size.is_multiple_of(4) && size / 4 + count + 2 <= MAX_WORDS,
            "invalid demo snapshot size"
        );
        let mut offsets = Vec::with_capacity(count + 1);
        for _ in 0..count {
            let offset = input.size(size)?;
            ensure!(offset.is_multiple_of(4), "unaligned demo offset");
            offsets.push(offset / 4);
        }
        offsets.push(size / 4);
        ensure!(offsets[0] == 0, "invalid initial offset");
        let mut result = Self {
            tick,
            ..Default::default()
        };
        for pair in offsets.windows(2) {
            ensure!(pair[0] < pair[1], "invalid demo offsets");
            let words = pair[1] - pair[0] - 1;
            let key = input.int()?;
            ensure!(key >= 0, "invalid object key");
            let kind = (key >> 16) as usize;
            if let Some(&expected) = sizes.get(kind)
                && expected != 0
            {
                ensure!(expected == words, "wrong demo object size");
            }
            let values = (0..words)
                .map(|_| input.int())
                .collect::<Result<Vec<_>>>()?;
            ensure!(
                result.items.insert(key, values).is_none(),
                "duplicate demo item"
            );
        }
        ensure!(input.0.is_empty(), "trailing demo snapshot data");
        Ok(result)
    }
    /// Return None if a dynamic object changed size. In that case the
    /// recorder must start a new keyframe rather than diff unequal arrays.
    pub(crate) fn pack_delta(&self, base: &Self, sizes: &[usize]) -> Option<Vec<u8>> {
        let deleted: Vec<_> = base
            .items
            .keys()
            .filter(|k| !self.items.contains_key(k))
            .collect();
        let mut changes = Message::default();
        let mut count = 0;
        for (&key, data) in &self.items {
            let old = base.items.get(&key);
            if old == Some(data) {
                continue;
            }
            if old.is_some_and(|v| v.len() != data.len()) {
                return None;
            }
            let kind = key >> 16;
            changes = changes.int(kind).int(key & 65535);
            if sizes.get(kind as usize).copied().unwrap_or(0) == 0 {
                changes = changes.int(data.len() as i32);
            }
            for (i, &value) in data.iter().enumerate() {
                changes = changes.int(value.wrapping_sub(old.map_or(0, |v| v[i])));
            }
            count += 1;
        }
        if count == 0 && deleted.is_empty() {
            return Some(Vec::new());
        }
        let mut packed = Message::default()
            .int(deleted.len() as i32)
            .int(count)
            .int(0);
        for &key in deleted {
            packed = packed.int(key);
        }
        Some(packed.bytes(&changes.0).0)
    }
}
impl History {
    pub(crate) fn replace(&mut self, frame: Snapshot) {
        self.frames.clear();
        self.frames.push_back(frame);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn full_and_delta_round_trip() -> Result<()> {
        let mut a = Snapshot::default();
        a.items.insert(CHARACTER << 16, vec![0; 22]);
        a.items.insert(0x40000001, vec![i32::MAX, 0, -500]);
        let mut b = Snapshot::unpack_full(10, &a.pack_full(), &SIZES)?;
        assert_eq!(a.items, b.items);
        b.items.remove(&(CHARACTER << 16));
        b.items.insert(0x40000001, vec![i32::MIN, 3, -500]);
        b.items.insert(PLAYER_INFO << 16, vec![1, 0, 0, -1, 50]);
        let decoded = a.delta(11, &b.pack_delta(&a, &SIZES).unwrap(), None)?;
        assert_eq!(decoded.items, b.items);
        assert!(b.pack_delta(&decoded, &SIZES).unwrap().is_empty());
        b.items.insert(0x40000001, vec![1]);
        assert!(b.pack_delta(&a, &SIZES).is_none());
        assert!(Snapshot::unpack_full(1, &[4, 1, 4, 9], &SIZES).is_err());
        Ok(())
    }
}
