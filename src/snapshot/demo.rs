use super::*;
use crate::codec::Message;

// Optional, demo-only Rivive object. The ordinary 0.6 game, player and
// spectator objects stay usable by readers that don't know this UUID.
const MATCH7: Uuid = uuid!("5ea2404c-6a06-42e3-afa9-12760752fccd");

impl Snapshot {
    pub(crate) fn for_legacy_demo(&self) -> std::borrow::Cow<'_, Self> {
        let Some(game) = self.match7 else {
            return std::borrow::Cow::Borrowed(self);
        };
        if self.kind(MATCH7).is_some() {
            return std::borrow::Cow::Borrowed(self);
        }
        let words: usize = self.items.values().map(|v| 2 + v.len()).sum();
        if self.items.len() + 2 > MAX_ITEMS || words + 29 > MAX_WORDS {
            return std::borrow::Cow::Borrowed(self);
        }
        let Some(kind) = (0x4000..=0x7fff)
            .find(|&k| self.get(0, k).is_none() && self.objects(k).next().is_none())
        else {
            return std::borrow::Cow::Borrowed(self);
        };
        let state = match game.phase {
            Phase7::Playing => 0,
            Phase7::Warmup => 1,
            Phase7::Starting => 32,
            Phase7::Paused => 16,
            Phase7::RoundOver => 4,
            Phase7::GameOver => 8,
        };
        // Absolute end ticks let unchanged delta frames count down correctly.
        let mut data = vec![
            1,
            i32::from(game.survival),
            state,
            game.remaining_ticks
                .map_or(0, |ticks| self.tick.saturating_add(ticks)),
            self.spectator_flag()
                .map_or(0, |flag| flag.team() as i32 + 1),
            game.flag_drop_ticks[0].unwrap_or(0),
            game.flag_drop_ticks[1].unwrap_or(0),
        ];
        for bits in [game.ready_ids, game.dead_ids, game.watching_ids] {
            data.extend((0..4).map(|i| (bits >> (32 * i)) as i32));
        }
        let mut result = self.clone();
        let uuid = MATCH7
            .as_bytes()
            .as_chunks::<4>()
            .0
            .iter()
            .copied()
            .map(i32::from_be_bytes)
            .collect();
        result.items.insert(kind, uuid);
        result.items.insert(kind << 16, data);
        debug_assert!(result.check_bounds().is_ok());
        std::borrow::Cow::Owned(result)
    }

    pub(crate) fn restore_demo_match(&mut self) {
        let Some(data) = self.extended_get(MATCH7, 0) else {
            return;
        };
        let &[
            1,
            survival @ 0..=1,
            phase @ (0 | 1 | 4 | 8 | 16 | 32),
            end,
            target @ 0..=2,
            red,
            blue,
            ref bits @ ..,
        ] = data
        else {
            return;
        };
        if bits.len() != 12 || end < 0 {
            return;
        }
        let mut game = Match7::decode(survival * 4, phase, end, self.tick);
        for (id, player) in self.objects(PLAYER_INFO).filter(|(id, _)| *id < 128) {
            let bit = 1u32 << (id % 32);
            let mut flags = 0;
            for (words, flag) in bits.as_chunks::<4>().0.iter().zip([8, 16, 32]) {
                if words[id as usize / 32] as u32 & bit != 0 {
                    flags |= flag;
                }
            }
            game.add_player(id, player[2], flags);
        }
        if let Some(carriers) = self.flag_carriers() {
            for (i, tick) in [red, blue].into_iter().enumerate() {
                if carriers[i] == -1 && (1..=self.tick).contains(&tick) {
                    game.flag_drop_ticks[i] = Some(tick);
                }
            }
        }
        self.spectator_flag7 = match target {
            1 => Some(Flag::Red),
            2 => Some(Flag::Blue),
            _ => None,
        };
        self.match7 = Some(game);
    }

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
    fn legacy_match_round_trip_recounts_players_and_uses_absolute_ticks() -> Result<()> {
        let mut s = Snapshot {
            tick: 100,
            ..Default::default()
        };
        s.items.insert(6 << 16, vec![3, 4, 0, 0, 0, 0, 0, 0]);
        s.items.insert(7 << 16, vec![2, 3, -1, -2]);
        s.items.insert(0x40000000, vec![42]);
        let mut game = Match7::decode(7, 32, 200, s.tick);
        for (id, team, flags) in [(0, 0, 8), (31, 1, 16), (32, -1, 32), (127, 0, 8 | 32)] {
            game.add_player(id, team, flags);
            s.items.insert(
                (PLAYER_INFO << 16) | id,
                vec![i32::from(id == 32), id, team, 0, 15],
            );
        }
        game.flag_drop_ticks = [Some(71), None];
        s.match7 = Some(game);
        s.spectator_flag7 = Some(Flag::Blue);
        let stored = s.for_legacy_demo();
        assert!(s.extended_get(MATCH7, 0).is_none());
        assert_eq!(stored.get(0x4000, 0), Some(&[42][..]));
        let mut read = Snapshot::unpack_full(s.tick, &stored.pack_full(), &SIZES)?;
        read.restore_demo_match();
        assert_eq!(read.match7(), Some(game));
        assert_eq!(read.spectator_flag(), Some(Flag::Blue));
        let mut next = read.delta(150, &[], None)?;
        next.restore_demo_match();
        assert_eq!(next.match7().unwrap().remaining_ticks, Some(50));
        let kind = read.kind(MATCH7).unwrap();
        let data = read.items.get_mut(&(kind << 16)).unwrap();
        data.truncate(8);
        let mut truncated = Snapshot::unpack_full(150, &read.pack_full(), &SIZES)?;
        truncated.restore_demo_match();
        assert!(truncated.match7().is_none());
        assert!(truncated.spectator_flag().is_none());
        Ok(())
    }

    #[test]
    fn legacy_match_metadata_is_omitted_when_snapshot_is_full() -> Result<()> {
        let mut by_items = Snapshot {
            tick: 10,
            match7: Some(Match7::decode(0, 1, 60, 10)),
            ..Default::default()
        };
        for id in 0..(MAX_ITEMS - 1) as i32 {
            by_items.items.insert((0x4001 << 16) | id, vec![0]);
        }
        let stored = by_items.for_legacy_demo();
        assert!(stored.kind(MATCH7).is_none());
        stored.check_bounds()?;

        let mut by_words = Snapshot {
            tick: 10,
            match7: Some(Match7::decode(0, 1, 60, 10)),
            ..Default::default()
        };
        by_words
            .items
            .insert(0x4001 << 16, vec![0; MAX_WORDS - 2 - 2 - 20]);
        let stored = by_words.for_legacy_demo();
        assert!(stored.kind(MATCH7).is_none());
        stored.check_bounds()?;
        Ok(())
    }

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
