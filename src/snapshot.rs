//! Reassemble snapshot parts, then apply a delta to the referenced tick atomically.
#[cfg(test)]
mod antiping;
mod demo;
use crate::codec::Reader;
use uuid::{Uuid, uuid};
pub const FINISH: Uuid = uuid!("68bf8939-ef55-3878-9082-13527eb0a597");
pub const MAP_SOUND_WORLD: Uuid = uuid!("54ecad2e-bfad-3be5-8903-621ba052458e");
pub const BIRTHDAY: Uuid = uuid!("1fd35746-6263-358c-b4d6-6ef60e0efaaa");
pub const DDNET_CHARACTER: Uuid = uuid!("76ce455b-f9eb-3a48-add7-e04b941d045c");
pub const DDNET_LASER: Uuid = uuid!("29de68a2-6928-31b8-8360-a2307e0d844f");
pub const DDRACE_PROJECTILE: Uuid = uuid!("0e6db85c-2b61-386f-bbf2-d0d0471b9272");
pub const ENTITY_EX: Uuid = uuid!("2de9aec3-32e4-3986-8f7e-e7459da7f535");
pub const DDNET_PROJECTILE: Uuid = uuid!("6550fbce-f317-3b31-8ffe-d2b37f3ab40e");
pub const DDNET_PICKUP: Uuid = uuid!("ea5e4a51-58fb-3684-96e4-e0d267f4ca65");
use crate::Skin7;
use anyhow::{Context, Result, ensure};
use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, OnceLock};
// Optional Rivive demo extension. Standard 0.6 readers retain ClientInfo.
const SKIN7: Uuid = uuid!("f3248d6f-fa49-4890-808b-afde0855e912");
// Private normalized metadata, also preserved by record6. Never sent to a server.
const RACE7: Uuid = uuid!("8d4e5d9e-6ada-49e6-8976-9f9d0ece16d8");

pub const SWITCH_STATE: Uuid = uuid!("ec15e669-ce11-3367-ae8e-b90e5b27b9d5");
pub const DDNET_PLAYER: Uuid = uuid!("22ca938d-1380-3e2b-9e7b-d2558ea6be11");
// spec-char@netobj.ddnet.tw carries the paused tee, not the spectator camera.
const SPEC_CHAR: Uuid = uuid!("4b801c74-e24c-3ce0-b92c-b754d02cfc8a");
pub const GAME_INFO_EX: Uuid = uuid!("933dea6a-da79-30ea-a98f-8af03689a945");
pub const MAP_BEST: Uuid = uuid!("9ebfc6ed-bf50-30ca-988a-0ce8921ad85f");
pub const CHARACTER: i32 = 9;
pub const PLAYER_INFO: i32 = 10;

/// Race times are integral milliseconds. A server may request 0–3 digits.
/// Truncate at the displayed precision so a time never rolls over early.
pub fn format_race_time(ms: i64, precision: usize) -> String {
    let ms = ms.max(0);
    let sec = ms / 1000;
    let mut time = if sec >= 3600 {
        format!("{}:{:02}:{:02}", sec / 3600, sec / 60 % 60, sec % 60)
    } else {
        format!("{:02}:{:02}", sec / 60, sec % 60)
    };
    if precision > 0 {
        let fraction = format!("{:03}", ms % 1000);
        time.push('.');
        time.push_str(&fraction[..precision.min(3)]);
    }
    time
}
pub const CLIENT_INFO: i32 = 11;
// Word counts in datasrc/network.py, including inherited fields. Type 0
// (UUID registration) and non-vanilla objects carry their size on the wire.
pub(crate) const SIZES: [usize; 21] = [
    0, 10, 6, 5, 4, 3, 8, 4, 15, 22, 5, 17, 3, 2, 2, 2, 2, 3, 3, 3, 3,
];
const MAX_ITEMS: usize = 1024;
const MAX_WORDS: usize = 65536 / 4;

/// Common GameInfo fields after protocol translation. The fourth word is
/// either a warmup countdown or the negated race start tick.
#[derive(Debug, Clone, Copy)]
pub struct RoundInfo {
    pub teams: bool,
    pub over: bool,
    pub sudden_death: bool,
    pub paused: bool,
    pub warmup_ticks: i32,
    pub score_limit: i32,
    pub time_limit: i32,
    pub rounds: i32,
    pub round: i32,
    pub countdown: bool,
    pub clock_ms: Option<i64>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase7 {
    Playing,
    Warmup,
    Starting,
    Paused,
    RoundOver,
    GameOver,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Match7 {
    pub survival: bool,
    pub phase: Phase7,
    pub remaining_ticks: Option<i32>,
    /// Active players only. Team zero contains all participants in solo modes.
    pub players: [u8; 2],
    pub alive: [u8; 2],
    pub ready: u8,
    ready_ids: u128,
    dead_ids: u128,
    watching_ids: u128,
    pub(crate) flag_drop_ticks: [Option<i32>; 2],
}

impl Match7 {
    fn bit(id: i32) -> u128 {
        1u128.checked_shl(id as u32).unwrap_or_default()
    }

    pub(crate) fn add_player(&mut self, id: i32, team: i32, flags: i32) {
        let bit = Self::bit(id);
        if bit == 0 {
            return;
        }
        if flags & 32 != 0 {
            self.watching_ids |= bit;
        }
        if !(0..=1).contains(&team) {
            return;
        }
        let team = team as usize;
        self.players[team] += 1;
        if flags & 8 != 0 {
            self.ready_ids |= bit;
            self.ready += 1;
        }
        // A live tee outside the camera may have no Character object.
        if flags & 16 != 0 {
            self.dead_ids |= bit;
        } else {
            self.alive[team] += 1;
        }
    }

    pub fn is_ready(self, id: i32) -> bool {
        self.ready_ids & Self::bit(id) != 0
    }

    pub fn eliminated(self, id: i32) -> bool {
        self.survival && self.dead_ids & Self::bit(id) != 0
    }

    pub fn watching(self, id: i32) -> bool {
        self.watching_ids & Self::bit(id) != 0
    }

    pub fn watchers(self, local: Option<i32>, partner: Option<i32>) -> u8 {
        let mut ids = self.watching_ids;
        for id in [local, partner].into_iter().flatten() {
            ids &= !Self::bit(id);
        }
        ids.count_ones() as u8
    }

    pub(crate) fn decode(flags: i32, state: i32, end: i32, tick: i32) -> Self {
        // A start countdown can also be marked PAUSED by the server.
        let phase = match state {
            n if n & 8 != 0 => Phase7::GameOver,
            n if n & 4 != 0 => Phase7::RoundOver,
            n if n & 32 != 0 => Phase7::Starting,
            n if n & 16 != 0 => Phase7::Paused,
            n if n & 1 != 0 => Phase7::Warmup,
            _ => Phase7::Playing,
        };
        Self {
            players: [0; 2],
            alive: [0; 2],
            ready: 0,
            ready_ids: 0,
            dead_ids: 0,
            watching_ids: 0,
            flag_drop_ticks: [None; 2],
            survival: flags & 4 != 0,
            phase,
            remaining_ticks: (end > tick && phase != Phase7::Playing)
                .then(|| end.saturating_sub(tick)),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Flag {
    Red,
    Blue,
}

impl Flag {
    pub fn team(self) -> usize {
        match self {
            Self::Red => 0,
            Self::Blue => 1,
        }
    }
}

#[derive(Default, Clone, Debug)]
pub struct Snapshot {
    pub tick: i32,
    pub(crate) items: BTreeMap<i32, Vec<i32>>,
    pub(crate) spectator_flag7: Option<Flag>,
    pub(crate) match7: Option<Match7>,
    local: OnceLock<Option<i32>>,
    skins7: OnceLock<BTreeMap<i32, (Arc<Skin7>, i32)>>,
    character_kind: OnceLock<Option<i32>>,
    player_kind: OnceLock<Option<i32>>,
    spec_kind: OnceLock<Option<i32>>,
    game_info_kind: OnceLock<Option<i32>>,
    race7_kind: OnceLock<Option<i32>>,
}
impl Snapshot {
    pub fn objects(&self, kind: i32) -> impl Iterator<Item = (i32, &[i32])> {
        self.items
            .range((kind << 16)..=((kind << 16) | 65535))
            .map(|(&key, v)| (key & 65535, v.as_slice()))
    }
    pub fn get(&self, kind: i32, id: i32) -> Option<&[i32]> {
        self.items
            .get(&((kind << 16) | (id & 65535)))
            .map(Vec::as_slice)
    }
    /// UUID registration numbers belong to a single snapshot. Cache the
    /// frequent per-tee lookups and address their objects directly by id.
    fn kind(&self, uuid: Uuid) -> Option<i32> {
        let find = || {
            self.objects(0).find_map(|(kind, v)| {
                ((0x4000..=0x7fff).contains(&kind)
                    && v.len() >= 4
                    && v[..4]
                        .iter()
                        .flat_map(|x| x.to_be_bytes())
                        .eq(uuid.as_bytes().iter().copied()))
                .then_some(kind)
            })
        };
        match uuid {
            DDNET_CHARACTER => *self.character_kind.get_or_init(find),
            DDNET_PLAYER => *self.player_kind.get_or_init(find),
            SPEC_CHAR => *self.spec_kind.get_or_init(find),
            GAME_INFO_EX => *self.game_info_kind.get_or_init(find),
            RACE7 => *self.race7_kind.get_or_init(find),
            _ => find(),
        }
    }
    pub fn extended_get(&self, uuid: Uuid, id: i32) -> Option<&[i32]> {
        self.get(self.kind(uuid)?, id)
    }
    pub fn extended(&self, uuid: Uuid) -> impl Iterator<Item = (i32, &[i32])> {
        self.kind(uuid)
            .into_iter()
            .flat_map(|kind| self.objects(kind))
    }
    pub fn match7(&self) -> Option<Match7> {
        self.match7
    }
    pub fn game_over(&self) -> bool {
        self.get(6, 0)
            .and_then(|g| g.get(1))
            .is_some_and(|state| state & 1 != 0)
    }
    pub fn game_clock(&self) -> Option<i64> {
        self.round_info()?.clock_ms
    }
    pub fn round_info(&self) -> Option<RoundInfo> {
        let &[
            mode,
            state,
            start,
            timer,
            score_limit,
            time_limit,
            rounds,
            round,
            ..,
        ] = self.get(6, 0)?
        else {
            return None;
        };
        let over = state & 1 != 0;
        let sudden_death = state & 2 != 0;
        let race = state & 8 != 0;
        let countdown = !race && time_limit > 0 && timer <= 0;
        let tick = i64::from(self.tick);
        let elapsed = tick - i64::from(start);
        let ticks = if countdown {
            if over {
                0
            } else {
                i64::from(time_limit) * 3000 - elapsed
            }
        } else if race {
            tick + i64::from(timer)
        } else {
            elapsed
        };
        Some(RoundInfo {
            teams: mode & 1 != 0,
            over,
            sudden_death,
            paused: state & 4 != 0 && !over,
            warmup_ticks: if race { 0 } else { timer.max(0) },
            score_limit,
            time_limit,
            rounds,
            round,
            countdown,
            clock_ms: (!sudden_death).then_some(ticks.max(0) * 20),
        })
    }
    pub fn team_sizes(&self) -> [usize; 2] {
        let mut counts = [0; 2];
        for (_, player) in self.objects(PLAYER_INFO) {
            if let Some(&team @ (0 | 1)) = player.get(2) {
                counts[team as usize] += 1;
            }
        }
        counts
    }
    pub fn with_flags(&self) -> bool {
        self.get(6, 0).is_some_and(|g| g[0] & 2 != 0)
    }
    pub fn flag_carriers(&self) -> Option<[i32; 2]> {
        if !self.with_flags() {
            return None;
        }
        let data = self.get(7, 0)?;
        Some([*data.get(2)?, *data.get(3)?])
    }
    pub fn time_score(&self) -> bool {
        self.race7().is_some()
            || self
                .extended(GAME_INFO_EX)
                .any(|(_, v)| v.first().is_some_and(|f| f & 1 != 0))
    }

    fn race7(&self) -> Option<&[i32]> {
        self.extended_get(RACE7, 0)
            .filter(|v| matches!(v, [_, 0..=3, _]) && v[0] >= -1)
    }

    pub fn hide_kill_messages(&self) -> bool {
        self.race7().is_some_and(|v| v[2] & 1 != 0)
    }
    pub fn finish_as_chat(&self) -> bool {
        self.race7().is_some_and(|v| v[2] & 2 != 0)
    }
    pub fn race_precision(&self) -> usize {
        self.race7().map_or(2, |v| v[1] as usize)
    }

    pub(crate) fn attach_race7(&mut self, data: [i32; 3]) {
        if self.items.len() + 2 > MAX_ITEMS
            || self.items.values().map(|v| v.len() + 2).sum::<usize>() + 13 > MAX_WORDS
        {
            return;
        }
        let Some(kind) = (0x4000..=0x7fff)
            .find(|&k| self.get(0, k).is_none() && self.objects(k).next().is_none())
        else {
            return;
        };
        self.items.insert(
            kind,
            RACE7
                .as_bytes()
                .as_chunks::<4>()
                .0
                .iter()
                .copied()
                .map(i32::from_be_bytes)
                .collect(),
        );
        self.items.insert(kind << 16, data.to_vec());
    }

    pub fn map_best(&self) -> Option<i64> {
        if let Some(&[best, ..]) = self.race7()
            && best >= 0
        {
            return Some(i64::from(best));
        }
        let (_, v) = self.extended(MAP_BEST).next()?;
        Self::milliseconds(v)
    }
    fn milliseconds(v: &[i32]) -> Option<i64> {
        let &[seconds, millis, ..] = v else {
            return None;
        };
        (seconds >= 0 && (0..1000).contains(&millis))
            .then_some(i64::from(seconds) * 1000 + i64::from(millis))
    }
    pub fn player_time(&self, id: i32) -> Option<i64> {
        if let Some(v) = self.extended_get(DDNET_PLAYER, id)
            && v.get(2).is_some_and(|&n| n != -2)
        {
            return Self::milliseconds(&v[2..]);
        }
        let score = self.get(PLAYER_INFO, id)?[3];
        if self.race7().is_some() {
            return (score >= 0).then_some(i64::from(score));
        }
        (score != -9999 && score <= 0 && self.time_score()).then_some(-i64::from(score) * 1000)
    }
    pub fn local_id(&self) -> Option<i32> {
        *self.local.get_or_init(|| {
            self.objects(PLAYER_INFO)
                .find(|(_, obj)| obj[0] == 1)
                .map(|(id, _)| id)
        })
    }
    pub fn spectating(&self) -> bool {
        self.local_id()
            .and_then(|id| self.get(PLAYER_INFO, id))
            .is_some_and(|p| p[2] == -1)
    }
    /// Keep a flag target distinct from free view even while nobody carries it.
    pub fn spectator_flag(&self) -> Option<Flag> {
        self.spectator_flag7.filter(|_| self.with_flags())
    }
    pub fn spectator_view(&self) -> Option<(i32, [i32; 2])> {
        self.objects(12).next().map(|(_, v)| (v[0], [v[1], v[2]]))
    }
    pub fn paused_position(&self, id: i32) -> Option<[f32; 2]> {
        if !(0..128).contains(&id) || self.get(CHARACTER, id).is_some() {
            return None;
        }
        let &[x, y, ..] = self.extended_get(SPEC_CHAR, id)? else {
            return None;
        };
        Some([x as f32, y as f32])
    }
    pub fn paused_players(&self) -> impl Iterator<Item = (i32, [f32; 2])> {
        self.extended(SPEC_CHAR).filter_map(|(id, _)| {
            self.get(PLAYER_INFO, id)?;
            Some((id, self.paused_position(id)?))
        })
    }
    pub fn colors(&self, id: i32) -> Option<[i32; 2]> {
        let info = self.get(CLIENT_INFO, id)?;
        (info[14] != 0).then_some([info[15], info[16]])
    }
    pub fn clan(&self, id: i32) -> String {
        self.get(CLIENT_INFO, id)
            .map_or_else(String::new, |info| Self::text(&info[4..7]))
    }
    pub fn country(&self, id: i32) -> Option<i32> {
        self.get(CLIENT_INFO, id).map(|info| info[7])
    }
    /// Live frames share the immutable appearance until Sv_SkinChange.
    /// Demo playback decodes the optional objects once per snapshot.
    pub fn skin7(&self, id: i32) -> Option<&Skin7> {
        self.appearance7(id).map(|(skin, _)| skin)
    }
    pub fn appearance7(&self, id: i32) -> Option<(&Skin7, i32)> {
        self.skins7
            .get_or_init(|| {
                self.extended(SKIN7)
                    .filter_map(|(id, data)| {
                        let (flags, parts) = data.split_first()?;
                        Some((id, (Arc::new(Skin7::from_words(parts)?), *flags)))
                    })
                    .collect()
            })
            .get(&id)
            .map(|(skin, flags)| (skin.as_ref(), *flags))
    }
    pub(crate) fn attach_skins7<'a>(
        &mut self,
        profiles: impl Iterator<Item = (i32, Arc<Skin7>, &'a [i32], i32)>,
    ) {
        let mut cache = BTreeMap::new();
        let kind = (0x4000..=0x7fff)
            .find(|&k| self.get(0, k).is_none() && self.objects(k).next().is_none());
        let mut free =
            MAX_WORDS.saturating_sub(2 + self.items.values().map(|v| v.len() + 2).sum::<usize>());
        for (id, skin, words, flags) in profiles {
            // Leave room for the UUID registration and ordinary game objects.
            if let Some(kind) = kind
                && self.items.len() + 2 <= MAX_ITEMS
                && free >= words.len() + 9
            {
                if let std::collections::btree_map::Entry::Vacant(entry) = self.items.entry(kind) {
                    entry.insert(
                        SKIN7
                            .as_bytes()
                            .as_chunks::<4>()
                            .0
                            .iter()
                            .copied()
                            .map(i32::from_be_bytes)
                            .collect(),
                    );
                    free -= 6;
                }
                let mut packed = Vec::with_capacity(1 + words.len());
                packed.push(flags);
                packed.extend_from_slice(words);
                self.items.insert((kind << 16) | id, packed);
                free -= words.len() + 3;
            }
            cache.insert(id, (skin, flags));
        }
        let _ = self.skins7.set(cache);
    }
    pub fn skin_label(&self, id: i32) -> String {
        match self.skin7(id) {
            Some(skin) => skin.preset_name().unwrap_or("custom 0.7").to_owned(),
            None => self.skin(id),
        }
    }
    pub fn skin(&self, id: i32) -> String {
        self.get(CLIENT_INFO, id)
            .map_or_else(|| "default".into(), |info| Self::text(&info[8..14]))
    }
    pub(crate) fn same_name(&self, other: &Self, id: i32) -> bool {
        self.get(CLIENT_INFO, id).and_then(|v| v.get(..4))
            == other.get(CLIENT_INFO, id).and_then(|v| v.get(..4))
    }
    pub fn name(&self, id: i32) -> String {
        let Some(info) = self.get(CLIENT_INFO, id) else {
            return format!("#{id}");
        };
        Self::text(&info[..4])
    }
    pub(crate) fn text(words: &[i32]) -> String {
        let bytes: Vec<_> = words
            .iter()
            .flat_map(|x| x.to_be_bytes())
            .map(|b| b.wrapping_sub(128))
            .take_while(|&b| b != 0)
            .take(words.len() * 4 - 1)
            .collect();
        String::from_utf8_lossy(&bytes).into_owned()
    }
    #[cfg(test)]
    pub(crate) fn delta(&self, tick: i32, data: &[u8], crc: Option<i32>) -> Result<Self> {
        self.delta_sizes(tick, data, crc, &SIZES)
    }
    pub(crate) fn check_bounds(&self) -> Result<()> {
        let words: usize = self.items.values().map(|v| 2 + v.len()).sum();
        ensure!(
            self.items.len() <= MAX_ITEMS && words + 2 <= MAX_WORDS,
            "snapshot exceeds limits"
        );
        Ok(())
    }
    pub(crate) fn delta_sizes(
        &self,
        tick: i32,
        data: &[u8],
        crc: Option<i32>,
        sizes: &[usize],
    ) -> Result<Self> {
        let mut next = Self {
            tick,
            items: self.items.clone(),
            ..Default::default()
        };
        if !data.is_empty() {
            let mut r = Reader(data);
            let deleted = r.size(MAX_ITEMS)?;
            let updated = r.size(MAX_ITEMS)?;
            r.int()?; // unused temporary item count
            for _ in 0..deleted {
                next.items.remove(&r.int()?);
            }
            for _ in 0..updated {
                let kind = r.size(0x7fff)?;
                let id = r.size(0xffff)?;
                let n = match sizes.get(kind) {
                    None | Some(0) => r.size(MAX_WORDS)?,
                    Some(&n) => n,
                };
                let key = ((kind << 16) | id) as i32;
                let old = self.items.get(&key);
                ensure!(
                    old.is_none_or(|v| v.len() == n) && n <= r.0.len(),
                    "invalid delta size"
                );
                let mut values = Vec::with_capacity(n);
                for i in 0..n {
                    values.push(r.int()?.wrapping_add(old.map_or(0, |v| v[i])));
                }
                next.items.insert(key, values);
            }
            ensure!(r.0.is_empty(), "trailing delta data");
        }
        next.check_bounds()?;
        if let Some(expected) = crc {
            let actual = next
                .items
                .values()
                .flatten()
                .copied()
                .fold(0, i32::wrapping_add);
            ensure!(expected == actual, "snapshot checksum mismatch");
        }
        Ok(next)
    }
}

struct Parts {
    tick: i32,
    base: i32,
    crc: Option<i32>,
    data: Vec<Option<Vec<u8>>>,
}

#[derive(Default)]
pub(crate) struct History {
    partial: Option<Parts>,
    frames: VecDeque<Snapshot>,
}
impl History {
    pub fn previous(&self) -> Option<&Snapshot> {
        self.frames.iter().rev().nth(1)
    }
    pub fn latest(&self) -> Option<&Snapshot> {
        self.frames.back()
    }
    pub fn receive(&mut self, kind: i32, r: Reader<'_>) -> Result<bool> {
        self.receive_sizes(kind, r, &SIZES)
    }
    pub(crate) fn receive_sizes(
        &mut self,
        kind: i32,
        mut r: Reader<'_>,
        sizes: &[usize],
    ) -> Result<bool> {
        let tick = r.int()?;
        ensure!((0..=0x6fff_ffff).contains(&tick), "bad tick");
        if self.latest().is_some_and(|s| tick <= s.tick)
            || self.partial.as_ref().is_some_and(|p| p.tick > tick)
        {
            return Ok(false);
        }
        let base = tick.checked_sub(r.int()?).context("invalid base tick")?;
        let (count, part) = if kind == 5 {
            (r.size(64)?, r.size(63)?)
        } else {
            (1, 0)
        };
        ensure!(part < count, "invalid snapshot part");
        let (crc, size) = if kind == 6 {
            (None, 0)
        } else {
            (Some(r.int()?), r.size(900)?)
        };
        ensure!(
            r.0.len() == size && (part + 1 == count || size == 900),
            "invalid part length"
        );
        if self.partial.as_ref().is_none_or(|p| p.tick != tick) {
            self.partial = Some(Parts {
                tick,
                base,
                crc,
                data: vec![None; count],
            });
        }
        let p = self.partial.as_mut().unwrap();
        ensure!(
            p.data.len() == count && p.crc == crc && p.base == base,
            "inconsistent snapshot parts"
        );
        p.data[part] = Some(r.0.to_vec());
        if p.data.iter().any(Option::is_none) {
            return Ok(false);
        }
        let parts = self.partial.take().unwrap();
        let data = parts
            .data
            .into_iter()
            .flatten()
            .flatten()
            .collect::<Vec<_>>();
        let empty = Snapshot::default();
        let prev = if base < 0 {
            &empty
        } else {
            self.frames
                .iter()
                .find(|f| f.tick == base)
                .context("missing base tick")?
        };
        self.push(prev.delta_sizes(tick, &data, crc, sizes)?);
        Ok(true)
    }
    pub(crate) fn push(&mut self, frame: Snapshot) {
        self.frames.push_back(frame);
        if self.frames.len() > 150 {
            self.frames.pop_front();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codec::Message;
    fn ints(data: &[i32]) -> Vec<u8> {
        data.iter()
            .copied()
            .fold(Message::default(), Message::int)
            .0
    }

    #[test]
    fn survival_counts_active_teams_and_excludes_own_watchers() {
        let mut m = Match7::decode(5, 0, 0, 500);
        m.add_player(0, 0, 8);
        m.add_player(127, 1, 16 | 32);
        m.add_player(1, -1, 8 | 32);
        m.add_player(2, -1, 32);
        m.add_player(128, 1, 8 | 32);
        m.add_player(-1, 0, 8 | 32);
        assert_eq!(m.players, [1, 1]);
        assert_eq!(m.alive, [1, 0]);
        assert_eq!(m.ready, 1);
        assert!(m.is_ready(0) && !m.is_ready(1));
        assert!(m.eliminated(127) && !m.eliminated(-1));
        assert_eq!(m.watchers(None, None), 3);
        assert_eq!(m.watchers(Some(1), Some(127)), 1);
        assert_eq!(m.watchers(Some(1), Some(1)), 2);
    }

    #[test]
    fn match_phases_distinguish_pause_countdown_and_round_end() {
        for (state, phase) in [
            (0, Phase7::Playing),
            (1, Phase7::Warmup),
            (2, Phase7::Playing),
            (16, Phase7::Paused),
            (48, Phase7::Starting),
            (20, Phase7::RoundOver),
            (12, Phase7::GameOver),
        ] {
            let game = Match7::decode(5, state, 150, 100);
            assert!(game.survival);
            assert_eq!(game.phase, phase);
            assert_eq!(
                game.remaining_ticks,
                (phase != Phase7::Playing).then_some(50)
            );
            assert_eq!(Match7::decode(0, state, -1, 25).remaining_ticks, None);
        }
    }
    #[test]
    fn ctf_flag_carriers_require_flag_mode_and_complete_game_data() {
        let mut s = Snapshot::default();
        assert!(!s.with_flags());
        assert_eq!(s.flag_carriers(), None);

        s.items.insert(6 << 16, vec![1, 0, 0, 0, 0, 0]);
        s.items.insert(7 << 16, vec![3, 5, 17, 81]);
        assert!(!s.with_flags());
        assert_eq!(s.flag_carriers(), None);

        s.items.insert(6 << 16, vec![3, 0, 0, 0, 0, 0]);
        assert!(s.with_flags());
        assert_eq!(s.flag_carriers(), Some([17, 81]));

        s.items.insert(7 << 16, vec![3, 5]);
        assert_eq!(s.flag_carriers(), None);
    }
    #[test]
    fn preinput_only_affects_visible_peers_at_the_specified_tick() {
        use crate::{
            Input,
            map::Map,
            physics::{PreInputs, Prediction, Tuning},
        };
        let mut s = Snapshot {
            tick: 40,
            ..Default::default()
        };
        s.items.insert(PLAYER_INFO << 16, vec![1, 0, 0, 0, 0]);
        for id in 0..=1 {
            let mut c = vec![0; 22];
            c[1] = 100 + id * 200;
            c[2] = 100;
            c[8] = -1;
            s.items.insert((CHARACTER << 16) | id, c);
        }
        let map = Map {
            width: 20,
            height: 20,
            tiles: vec![0; 400],
            ..Default::default()
        };
        let mut pre = PreInputs::default();
        let relay = |pre: &mut PreInputs, id, t| {
            pre.receive(Reader(&ints(&[1, 100, 0, 0, 0, 0, 0, 0, 0, id, t])), &s)
                .unwrap()
        };
        for (id, tick) in [(0, 42), (1, 40), (1, 242), (2, 42), (-1, 42), (128, 42)] {
            assert!(!relay(&mut pre, id, tick));
        }
        assert!(relay(&mut pre, 1, 42));
        let predict = |last| {
            Prediction::new(
                &map,
                &Tuning::default(),
                &s,
                &[0; 128],
                &[(41, Input::default()), (last, Input::default())].into(),
                &pre,
                Default::default(),
            )
        };
        assert_eq!(predict(41).pose(1).unwrap().position[0], 300);
        assert!(predict(43).pose(1).unwrap().position[0] > 300);
        assert_eq!(predict(43).pose(0).unwrap().position[0], 100);
        let simulate = |options| {
            Prediction::new(
                &map,
                &Tuning::default(),
                &s,
                &[0; 128],
                &[
                    (
                        41,
                        Input {
                            direction: 1,
                            ..Default::default()
                        },
                    ),
                    (44, Input::default()),
                ]
                .into(),
                &pre,
                options,
            )
        };
        let mut options = crate::PredictionOptions::default();
        options.set("cl_antiping_limit", 200).unwrap();
        let delayed = simulate(options);
        assert!(delayed.pose(1).unwrap().position[0] > 300);
        assert_eq!(delayed.visual(1).unwrap().position[0], 300);
        assert!(delayed.visual(0).unwrap().position[0] > 100);
        assert_eq!(delayed.authoritative(0).unwrap().position[0], 100);
        options.set("cl_predict", 0).unwrap();
        let disabled = simulate(options);
        assert_eq!(disabled.pose(0).unwrap().position[0], 100);
        assert_eq!(disabled.pose(1).unwrap().position[0], 300);
        assert_eq!(s.get(CHARACTER, 1).unwrap()[1], 300);
        let partner = [
            (41, Input::default()),
            (
                42,
                Input {
                    hook: true,
                    ..Default::default()
                },
            ),
        ]
        .into();
        assert!(pre.share(40, 1, &partner));
        assert!(!relay(&mut pre, 1, 42));
        assert!(!relay(&mut pre, 1, 43));
        assert!(pre.get(42, 1).unwrap().hook);
        assert!(pre.get(43, 1).is_none());
        s.tick = 42;
        pre.advance(&s, None);
        assert!(pre.get(42, 1).is_none());
    }
    #[test]
    fn extended_ids_follow_snapshot_registration() {
        let mut s = Snapshot::default();
        for (kind, uuid) in [(0x4000, DDNET_CHARACTER), (0x4001, DDNET_PLAYER)] {
            s.items.insert(
                kind,
                uuid.as_bytes()
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|p| i32::from_be_bytes(*p))
                    .collect(),
            );
            s.items.insert((kind << 16) | 3, vec![kind]);
        }
        assert_eq!(s.extended_get(DDNET_CHARACTER, 3), Some(&[0x4000][..]));
        assert_eq!(s.extended_get(DDNET_PLAYER, 3), Some(&[0x4001][..]));
        let next = s.delta(2, &ints(&[2, 0, 0, 0x4000, 0x4001]), None).unwrap();
        assert_eq!(next.extended_get(DDNET_CHARACTER, 3), None);
        assert_eq!(next.extended_get(DDNET_PLAYER, 3), None);
        assert_eq!(s.extended(DDNET_CHARACTER).count(), 1);
    }
    #[test]
    fn delta_deletes_updates_and_checks_crc() {
        let a = Snapshot::default()
            .delta(
                1,
                &ints(&[0, 2, 0, 10, 3, 1, 3, 0, -1, 22, 100, 5, 1, i32::MAX]),
                Some(i32::MIN + 24),
            )
            .unwrap();
        assert_eq!(a.local_id(), Some(3));
        let data = ints(&[1, 1, 0, (10 << 16) | 3, 100, 5, 1, 1]);
        let b = a.delta(2, &data, Some(i32::MIN)).unwrap();
        assert_eq!(b.get(100, 5), Some(&[i32::MIN][..]));
        assert!(b.local_id().is_none());
        assert!(a.delta(2, &data, Some(0)).is_err());
        assert!(a.delta(2, &data[..data.len() - 1], None).is_err());
    }
    #[test]
    fn out_of_order_parts_then_empty() {
        let mut h = History::default();
        let mut data = ints(&[0, 1, 0, 40, 1, 940]);
        data.extend([1; 940]);
        for i in [1, 1, 0] {
            let part = data.chunks(900).nth(i).unwrap();
            let mut msg = ints(&[10, 11, 2, i as i32, 940, part.len() as i32]);
            msg.extend(part);
            assert_eq!(h.receive(5, Reader(&msg)).unwrap(), i == 0);
        }
        assert!(h.receive(6, Reader(&[12, 2])).unwrap());
        assert_eq!(h.latest().unwrap().get(40, 1).unwrap().len(), 940);
        assert!(h.receive(6, Reader(&[13, 2])).is_err());
        assert_eq!(h.latest().unwrap().tick, 12);
    }
}
