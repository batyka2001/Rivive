//! Teeworlds 0.7 wire formats. Keep the raw delta history separate from
//! the normalized snapshots consumed by rendering, demos and prediction.
use crate::{
    codec::{Message, Reader},
    server_info::{Player, ServerInfo},
    snapshot::{History, Snapshot},
};
use anyhow::{Result, bail, ensure};
use skins::Skin7;
use std::{collections::BTreeMap, sync::Arc};
mod demo;
mod events;
pub use events::ServerSettings7;
pub(crate) mod skins;

pub(crate) const CHECKPOINT: i32 = 36;

/// Only the explicit 0.6 recording path needs DDNet's placeholder time
/// and centisecond resolution (sixup_translate_game.cpp).
pub(crate) fn legacy_demo_message(data: &[u8]) -> Result<std::borrow::Cow<'_, [u8]>> {
    let mut r = Reader(data);
    if r.int()? == CHECKPOINT << 1 {
        let diff_ms = r.int()?;
        Ok(Message::game(27).int(1).int(diff_ms / 10).int(0).0.into())
    } else {
        Ok(data.into())
    }
}

pub(crate) fn token() -> [u8; 4] {
    let mut t = [0; 4];
    t.copy_from_slice(&uuid::Uuid::new_v4().as_bytes()[..4]);
    if t == [255; 4] {
        t[3] = 254;
    }
    t
}
pub(crate) fn outgoing(msg: Message) -> Result<Message> {
    let mut r = Reader(&msg.0);
    let h = r.int()?;
    let id = h >> 1;
    if id == 0 {
        return Ok(msg);
    }
    if h & 1 != 0 {
        let mapped = match id {
            1 => {
                r.string()?;
                return Ok(Message::system(1)
                    .string("0.7 802f1be60a05665f")
                    .string(r.string()?)
                    .int(0x0705));
            }
            14 => 18,
            15 => 19,
            16 => {
                let mut m = Message::system(20);
                for _ in 0..9 {
                    m = m.int(r.int()?);
                }
                let flags = r.int()?;
                return Ok(m.int((flags & 12) >> 1 | (flags & 16) << 3).bytes(r.0));
            }
            17 => 21,
            18 => {
                r.string()?;
                return Ok(Message::system(22).string(r.string()?));
            }
            19 => return Ok(Message::system(23)),
            22 => 26,
            23 => 27,
            _ => bail!("unsupported 0.7 system message {id}"),
        };
        return Ok(Message::system(mapped).bytes(r.0));
    }
    Ok(match id {
        17 => Message::game(24)
            .int(if r.int()? != 0 { 2 } else { 1 })
            .int(-1)
            .string(r.string()?),
        18 => Message::game(25).bytes(r.0),
        19 => {
            let target = r.int()?;
            Message::game(26).int(i32::from(target >= 0)).int(target)
        }
        // Config builds the protocol-specific profile payload.
        20 => Message::game(27).bytes(r.0),
        21 => Message::game(34).bytes(r.0),
        22 => Message::game(28),
        23 => Message::game(30).bytes(r.0),
        24 => Message::game(31).bytes(r.0),
        25 => Message::game(32).bytes(r.0).int(0),
        26 => Message::game(29),
        _ => bail!("unsupported 0.7 game message {id}"),
    })
}

pub(crate) fn info(mut r: Reader<'_>) -> Result<ServerInfo> {
    let version = r.string()?.to_owned();
    let name = r.string()?.split_whitespace().collect::<Vec<_>>().join(" ");
    let hostname = r.string()?.trim().to_owned();
    let map = r.string()?.to_owned();
    let game_type = r.string()?.to_owned();
    ensure!(
        !name.is_empty()
            && [&version, &hostname, &map, &game_type]
                .iter()
                .all(|text| !text.chars().any(char::is_control)),
        "invalid server data"
    );
    let flags = r.int()?;
    let password = flags & 1 != 0;
    let skill = match r.int()? {
        n @ 0..=2 => Some(n as u8),
        _ => None,
    };
    let (players, max_players, clients, max_clients) = (
        r.size(128)? as u8,
        r.size(128)? as u8,
        r.size(128)? as u8,
        r.size(128)? as u8,
    );
    ensure!(
        players <= clients
            && players <= max_players
            && max_players <= max_clients
            && clients <= max_clients,
        "invalid server counts"
    );
    let mut roster = Vec::new();
    while !r.0.is_empty() && roster.len() < usize::from(clients) {
        roster.push(Player {
            name: r.string()?.to_owned(),
            clan: r.string()?.to_owned(),
            country: r.int()?,
            score: r.int()?,
            playing: r.int()? & 1 == 0,
        });
    }
    Ok(ServerInfo {
        seven: Some(crate::server_info::ServerInfo7 {
            hostname,
            skill,
            time_score: flags & 2 != 0,
        }),
        version,
        name,
        map,
        game_type,
        password,
        players,
        max_players,
        clients,
        max_clients,
        roster,
    })
}

struct Profile {
    skin: Arc<Skin7>,
    packed: Vec<i32>,
    team: i32,
    words: Vec<i32>,
}

fn pack_text(s: &str, count: usize, out: &mut Vec<i32>) {
    let mut bytes = vec![0x80; count * 4];
    for (v, &b) in bytes.iter_mut().zip(
        s.as_bytes()
            .iter()
            .take(s.floor_char_boundary((count * 4 - 1).min(s.len()))),
    ) {
        *v = b.wrapping_add(128);
    }
    bytes[count * 4 - 1] = 0;
    out.extend(
        bytes
            .as_chunks::<4>()
            .0
            .iter()
            .copied()
            .map(i32::from_be_bytes),
    );
}
#[derive(Default)]
pub(crate) struct Session {
    raw: History,
    demo_tune: Option<[i32; 32]>,
    full_demo_tune: bool,
    local: Option<i32>,
    profiles: BTreeMap<i32, Profile>,
    game: [i32; 5],
    pub settings: Option<ServerSettings7>,
    pub team_unlock_tick: i32,
    damage: BTreeMap<i32, (i32, u32)>,
    pub window: i32,
    pub chunk: usize,
}
impl Session {
    pub fn map_change(&mut self, r: &mut Reader<'_>) -> Result<()> {
        let window = r.size(1024)? as i32;
        let chunk = r.size(1390)?;
        ensure!(window != 0 && chunk != 0, "invalid map download window");
        *self = Self {
            window,
            chunk,
            ..Default::default()
        };
        Ok(())
    }
    pub fn packet(&mut self, data: &[u8], vital: bool) -> Result<[Option<Message>; 2]> {
        self.incoming(data, vital, &mut None)
    }

    pub fn incoming(
        &mut self,
        data: &[u8],
        vital: bool,
        demo_event: &mut Option<Message>,
    ) -> Result<[Option<Message>; 2]> {
        let mut r = Reader(data);
        let h = r.int()?;
        if h == CHECKPOINT << 1 {
            // Sv_Checkpoint carries only a signed millisecond difference.
            // Keep it intact for both the live HUD and native demo playback.
            let checkpoint = if vital {
                r.int().ok().map(|diff| Message::game(CHECKPOINT).int(diff))
            } else {
                None
            };
            return Ok([checkpoint, None]);
        }
        if h == 15 << 1 {
            return Ok(if vital {
                self.vote_message(r).unwrap_or_default()
            } else {
                [None, None]
            });
        }
        if h == 21 << 1 {
            return Ok(if vital {
                self.game_message(r).unwrap_or_default()
            } else {
                [None, None]
            });
        }
        let result = self.translate(data, vital, h, r, demo_event);
        // A bad optional profile or team announcement must not terminate
        // an otherwise healthy connection. Parse before mutating state.
        if h & 1 == 0 && matches!(h >> 1, 4 | 17..=20 | 33) {
            return Ok([result.unwrap_or_default(), None]);
        }
        Ok([result?, None])
    }

    fn translate(
        &mut self,
        data: &[u8],
        vital: bool,
        h: i32,
        mut r: Reader<'_>,
        demo_event: &mut Option<Message>,
    ) -> Result<Option<Message>> {
        let id = h >> 1;
        if id == 0 {
            return Ok(Some(Message(data.to_vec())));
        }
        if h & 1 != 0 {
            return Ok(Some(match id {
                2 | 3 | 29 | 30 => Message(data.to_vec()),
                5..=10 => Message::system(id - 1).bytes(r.0),
                11 | 12 => Message::system(10)
                    .int(i32::from(id == 11))
                    .int(i32::from(id == 11)),
                13 => Message::system(11).bytes(r.0),
                14 | 15 => Message::system(id + 11).bytes(r.0),
                26 | 27 => Message::system(id - 4).bytes(r.0),
                _ => return Ok(None),
            }));
        }
        if !vital && matches!(id, 4 | 17..=20 | 33) {
            return Ok(None);
        }
        Ok(Some(match id {
            1 | 2 | 8..=14 | 16 => Message(data.to_vec()),
            6 => {
                // 0.7 dropped laser_damage at index 30. Keep subsequent
                // player collision, hook and weapon tuning at their 0.6 indices.
                for _ in 0..30 {
                    if r.0.is_empty() {
                        return Ok(Some(Message(data.to_vec())));
                    }
                    r.int()?;
                }
                let prefix = &data[..data.len() - r.0.len()];
                Message(prefix.to_vec()).int(500).bytes(r.0)
            }
            3 => {
                let (mode, from, target) = (r.int()?, r.int()?, r.int()?);
                let (channel, sender) = match mode {
                    3 if self.local == Some(target) => (3, from),
                    3 => (2, target),
                    2 => (1, from),
                    _ => (0, from),
                };
                Message::game(3)
                    .int(channel)
                    .int(sender)
                    .string(r.string()?)
            }
            4 => {
                let cid = r.int()?;
                let team = events::team(&mut r)?;
                let silent = r.size(1)? != 0;
                let cooldown = r.int()?;
                if let Some(p) = self.profiles.get_mut(&cid) {
                    if self.local == Some(cid) {
                        self.team_unlock_tick = cooldown.max(0);
                    }
                    let changed = p.team != team;
                    p.team = team;
                    if changed && !silent {
                        let name = p.name();
                        return Ok(Some(events::chat(&format!(
                            "'{name}' joined {}",
                            self.team_name(team)
                        ))));
                    }
                }
                return Ok(None);
            }
            5 => Message::game(4).bytes(r.0),
            17 => return Ok(self.settings_message(r)),
            18 => {
                let cid = r.size(127)? as i32;
                let local = r.size(1)? != 0;
                let team = events::team(&mut r)?;
                let mut words = Vec::with_capacity(17);
                let name = r.string()?;
                pack_text(name, 4, &mut words);
                pack_text(r.string()?, 3, &mut words);
                words.push(r.int()?);
                let skin = Arc::new(Skin7::read(&mut r)?);
                let silent = !r.0.is_empty() && r.size(1)? != 0;
                skin.legacy_fields(&mut words);
                let packed = skin.words();
                if local {
                    self.local = Some(cid);
                }
                let previous = self.profiles.insert(
                    cid,
                    Profile {
                        team,
                        words,
                        skin,
                        packed,
                    },
                );
                if !local && !silent && self.local.is_some() && previous.is_none() {
                    *demo_event = Some(Message::game(22).string(name).int(cid).int(team));
                    return Ok(Some(events::chat(&format!(
                        "'{name}' entered and joined {}",
                        self.team_name(team)
                    ))));
                }
                return Ok(None);
            }
            19 => {
                let game = [r.int()?, r.int()?, r.int()?, r.int()?, r.int()?];
                self.game = game;
                return Ok(None);
            }
            20 => {
                let cid = r.size(127)? as i32;
                let reason = r.string()?;
                let silent = !r.0.is_empty() && r.size(1)? != 0;
                let profile = self.profiles.remove(&cid);
                if self.local == Some(cid) {
                    self.local = None;
                }
                if !silent && let Some(profile) = profile {
                    let name = profile.name();
                    *demo_event = Some(Message::game(23).string(&name).int(cid).string(reason));
                    let mut text = format!("'{name}' has left the game");
                    if !reason.is_empty() {
                        text.push_str(&format!(" ({reason})"));
                    }
                    return Ok(Some(events::chat(&text)));
                }
                return Ok(None);
            }
            33 => {
                let cid = r.int()?;
                if let Some(p) = self.profiles.get_mut(&cid) {
                    let skin = Arc::new(Skin7::read(&mut r)?);
                    skin.legacy_fields(&mut p.words);
                    p.packed = skin.words();
                    p.skin = skin;
                }
                return Ok(None);
            }
            37 | 38 => {
                let uuid = if id == 37 {
                    crate::client::COMMAND
                } else {
                    crate::client::REMOVE
                };
                Message::game(0).bytes(uuid.as_bytes()).bytes(r.0)
            }
            35 => {
                let (cid, time, diff, personal) = (r.int()?, r.int()?, r.int()?, r.int()?);
                let server = if r.0.is_empty() { 0 } else { r.int()? };
                Message::game(0)
                    .bytes(uuid::uuid!("c915ba68-0a49-3324-915a-7a6220cecf33").as_bytes())
                    .int(cid)
                    .int(time)
                    .int(diff)
                    .int(personal)
                    .int(server)
            }
            _ => return Ok(None),
        }))
    }
}
// The first release froze sizes through Damage. Newer objects carry their size.
pub(crate) const SIZES: [usize; 23] = [
    0, 10, 6, 5, 3, 3, 3, 2, 4, 15, 22, 3, 4, 58, 5, 32, 2, 2, 2, 2, 3, 3, 7,
];
impl Session {
    pub fn receive(&mut self, history: &mut History, kind: i32, r: Reader<'_>) -> Result<bool> {
        if !self.raw.receive_sizes(kind, r, &SIZES)? {
            return Ok(false);
        }
        history.push(Self::normalize(
            self.raw.latest().unwrap(),
            &self.profiles,
            self.local,
            self.game,
            &mut self.damage,
            false,
        ));
        Ok(true)
    }

    fn normalize(
        raw: &Snapshot,
        profiles: &BTreeMap<i32, Profile>,
        local: Option<i32>,
        game: [i32; 5],
        damage: &mut BTreeMap<i32, (i32, u32)>,
        playback: bool,
    ) -> Snapshot {
        let mut frame = Snapshot::default();
        frame.tick = raw.tick;
        let mut put = |kind: i32, id: i32, words: Vec<i32>| {
            frame.items.insert((kind << 16) | id, words);
        };
        let mut spec = local;
        if let Some((id, v)) = raw.objects(12).next() {
            use crate::snapshot::Flag;
            frame.spectator_flag7 = match v[0] {
                2 => Some(Flag::Red),
                3 => Some(Flag::Blue),
                _ => None,
            };
            // Only SPEC_PLAYER pins a client. A flag can change hands on every tick.
            let target = if v[0] == 1 && (0..128).contains(&v[1]) {
                v[1]
            } else {
                -1
            };
            if target >= 0 {
                spec = Some(target);
            }
            put(12, id, vec![target, v[2], v[3]]);
        }
        let [flags, limit, time, total, round] = game;
        let data = raw.objects(6).next().map(|(_, v)| v).unwrap_or(&[0; 3]);
        let mut game7 = crate::snapshot::Match7::decode(flags, data[1], data[2], raw.tick);
        let mut state = ((data[1] & 8) >> 3) | (data[1] & 2) | ((data[1] & 16) >> 2);
        let mut timer = if data[1] & 33 != 0 {
            data[2].saturating_sub(raw.tick)
        } else {
            0
        };
        if let Some(&start) = spec
            .and_then(|cid| raw.get(23, cid))
            .and_then(|v| v.first())
            .filter(|&&t| t >= 0)
        {
            state |= 8;
            timer = -start;
        }
        put(
            6,
            0,
            vec![flags & 3, state, data[0], timer, limit, time, total, round],
        );
        let flag_data = raw.objects(8).next().map(|(_, f)| f);
        if let Some(f) = flag_data.filter(|_| flags & 2 != 0) {
            for team in 0..2 {
                let dropped = f[team + 2];
                if f[team] == -1 && (1..=raw.tick).contains(&dropped) {
                    game7.flag_drop_ticks[team] = Some(dropped);
                }
            }
        }
        if let Some((_, v)) = raw.objects(7).next() {
            let f = flag_data.unwrap_or(&[-3, -3]);
            put(7, 0, vec![v[0], v[1], f[0], f[1]]);
        }
        for (&cid, p) in profiles {
            put(11, cid, p.words.clone());
        }
        let mut damage_id = 0;
        for (&key, v) in &raw.items {
            let kind = key >> 16;
            let id = key & 65535;
            match kind {
                0 | 2 | 3 | 5 | 0x4000..=0x7fff => put(kind, id, v.clone()),
                4 => {
                    let (weapon, subtype) = match v[2] {
                        0 | 1 => (v[2], 0),
                        2 => (2, 3),
                        3 => (2, 2),
                        4 => (2, 4),
                        5 => (3, 5),
                        6 => (2, 1),
                        7 => (2, 0),
                        _ => continue,
                    };
                    put(4, id, vec![v[0], v[1], weapon, subtype]);
                }
                9 => put(8, id, v.clone()),
                10 => {
                    let f = raw.get(11, id).map_or(0, |p| p[0]);
                    let mut character = v[..15].to_vec();
                    character.push((f & 6) << 1 | (f & 128) >> 3);
                    character.extend(&v[15..21]);
                    put(9, id, character);
                    // Local jump/ground hook are predicted. Give simultaneous
                    // cues distinct IDs outside the normal server event range.
                    if id < 128 {
                        for (flag, sound) in [(4, 22), (1, 15), (8, 21), (16, 23)] {
                            if v[21] & flag != 0 && (playback || flag == 4 || local != Some(id)) {
                                put(19, 0x4000 + 128 * flag + id, vec![v[1], v[2], sound]);
                            }
                        }
                    }
                }
                11 if id < 128 => {
                    let team = profiles.get(&id).map_or(0, |p| p.team);
                    game7.add_player(id, team, v[0]);
                    put(
                        10,
                        id,
                        vec![i32::from(Some(id) == local), id, team, v[1], v[2]],
                    );
                }
                17..=20 => put(kind - 3, id, v.clone()),
                21 => put(19, id, v.clone()),
                22 if (0..128).contains(&v[2])
                    && (0..=9).contains(&v[4])
                    && (0..=9).contains(&v[5]) =>
                {
                    let count = v[4] + v[5];
                    if count == 0 {
                        continue;
                    }
                    let previous = damage.entry(v[2]).or_insert((-25, 0));
                    let combo = if raw.tick.saturating_sub(previous.0) < 25 {
                        previous.1.saturating_add(1)
                    } else {
                        0
                    };
                    *previous = (raw.tick, combo);
                    // A single damage event can produce several stars. The
                    // per-frame cap keeps cosmetic events bounded on busy maps.
                    for n in 1..=count {
                        if damage_id >= 128 {
                            break;
                        }
                        let angle = std::f32::consts::PI
                            * (1.5 + (2. * n as f32 / (count + 2) as f32 - 1.) / 3.)
                            + combo as f32 * 0.25;
                        put(20, damage_id, vec![v[0], v[1], (angle * 256.) as i32]);
                        damage_id += 1;
                    }
                }
                _ => {}
            }
        }
        frame.match7 = Some(game7);
        // Native race scores are milliseconds (-1 means no finish). A
        // vanilla 0.7 server need not send any DDNet-specific objects.
        let race = raw.objects(24).next().and_then(|(_, data)| match data {
            &[best, precision @ 0..=3, race_flags] if best >= -1 => {
                Some([best, precision, race_flags])
            }
            _ => None,
        });
        if let Some(data) = race.or_else(|| (flags & 8 != 0).then_some([-1, 2, 0])) {
            frame.attach_race7(data);
        }
        frame.attach_skins7(profiles.iter().map(|(&id, p)| {
            (
                id,
                p.skin.clone(),
                p.packed.as_slice(),
                raw.get(11, id).map_or(0, |p| p[0]),
            )
        }));
        frame
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flag_targets_survive_carrier_changes_without_becoming_players() {
        use crate::snapshot::Flag;
        for (mode, carrier, flags, expected, player) in [
            (0, 7, 3, None, -1),
            (1, 7, 3, None, 7),
            (2, 7, 3, Some(Flag::Red), -1),
            (2, -1, 3, Some(Flag::Red), -1),
            (3, 5, 3, Some(Flag::Blue), -1),
            (3, -1, 1, None, -1),
            (1, 128, 3, None, -1),
            (4, 7, 3, None, -1),
        ] {
            let mut raw = Snapshot::default();
            raw.items.insert(12 << 16, vec![mode, carrier, 101, 202]);
            let frame = Session::normalize(
                &raw,
                &BTreeMap::new(),
                Some(0),
                [flags, 0, 0, 0, 0],
                &mut BTreeMap::new(),
                false,
            );
            assert_eq!(frame.spectator_view(), Some((player, [101, 202])));
            assert_eq!(frame.spectator_flag(), expected);
        }
    }
    #[test]
    fn native_drop_ticks_and_race_clock_survive_normalization() {
        let mut raw = Snapshot::default();
        raw.tick = 1300;
        raw.items.insert(7 << 16, vec![1, 2]);
        raw.items.insert(8 << 16, vec![-1, -1, 50, 9000]);
        let normalize = |s: &Snapshot, flags| {
            Session::normalize(
                s,
                &BTreeMap::new(),
                Some(0),
                [flags, 0, 10, 0, 0],
                &mut BTreeMap::new(),
                false,
            )
        };
        let ctf = normalize(&raw, 3);
        assert_eq!(ctf.match7().unwrap().flag_drop_ticks, [Some(50), None]);
        assert!(ctf.round_info().unwrap().countdown);
        raw.items.insert(23 << 16, vec![1200]);
        let race = normalize(&raw, 8);
        assert_eq!(race.match7().unwrap().flag_drop_ticks, [None; 2]);
        let info = race.round_info().unwrap();
        assert!(!info.countdown);
        assert_eq!(info.clock_ms, Some(2000));
    }

    #[test]
    fn race_milliseconds_survive_normalization_and_record6() -> Result<()> {
        let mut raw = Snapshot::default();
        raw.items.insert(24 << 16, vec![56347, 3, 4]);
        raw.items.insert(11 << 16, vec![0, 61234, 18]);
        raw.items.insert((11 << 16) | 1, vec![0, -1, 50]);
        let normalize = |raw: &Snapshot, flags| {
            Session::normalize(
                raw,
                &BTreeMap::new(),
                Some(0),
                [flags, 0, 0, 0, 0],
                &mut BTreeMap::new(),
                false,
            )
        };
        let check = |frame: &Snapshot| {
            assert!(frame.time_score());
            assert_eq!(frame.race_precision(), 3);
            assert_eq!(frame.map_best(), Some(56347));
            assert_eq!(frame.player_time(0), Some(61234));
            assert_eq!(frame.player_time(1), None);
        };
        let frame = normalize(&raw, 8);
        check(&frame);
        let base = Snapshot::default();
        let delta = frame.pack_delta(&base, crate::demo::sizes(false)).unwrap();
        check(&base.delta(1, &delta, None)?);
        raw.items.remove(&(24 << 16));
        assert_eq!(normalize(&raw, 8).player_time(0), Some(61234));
        assert!(!normalize(&raw, 0).time_score());
        raw.items.insert(24 << 16, vec![1000, 9, 0]);
        assert!(!normalize(&raw, 0).time_score());
        Ok(())
    }
    #[test]
    fn translated_controls_and_chat() -> Result<()> {
        let mut session = Session {
            local: Some(7),
            ..Default::default()
        };
        let whisper = |sender, target| Message::game(3).int(3).int(sender).int(target).string("Hi");
        for (a, b, channel) in [(7, 3, 2), (3, 7, 3)] {
            assert_eq!(
                session.packet(&whisper(a, b).0, true)?[0].take().unwrap().0,
                Message::game(3).int(channel).int(3).string("Hi").0
            );
        }
        assert_eq!(
            outgoing(Message::game(19).int(-1))?.0,
            Message::game(26).int(0).int(-1).0
        );
        assert_eq!(
            outgoing(Message::game(19).int(2))?.0,
            Message::game(26).int(1).int(2).0
        );
        assert_eq!(outgoing(Message::game(26))?.0, Message::game(29).0);
        let cp = Message::game(36).int(-747);
        assert_eq!(session.packet(&cp.0, true)?[0].take().unwrap().0, cp.0);
        assert!(session.packet(&cp.0, false)?[0].is_none());
        assert!(session.packet(&Message::game(36).0, true)?[0].is_none());
        assert_eq!(
            legacy_demo_message(&cp.0)?.as_ref(),
            Message::game(27).int(1).int(-74).int(0).0
        );
        let old = Message::game(35).int(7).int(1200).int(-11).int(1);
        let translated = session.packet(&old.0, true)?[0].take().unwrap();
        assert_eq!(
            translated.0,
            session.packet(&old.int(0).0, true)?[0].take().unwrap().0
        );
        assert!(
            session
                .packet(&Message::game(21).int(0).0, false)?
                .into_iter()
                .all(|m| m.is_none())
        );
        assert!(session.packet(&Message::game(21).int(0).0, true)?[0].is_some());
        Ok(())
    }

    #[test]
    fn malformed_map_window_does_not_reset_live_profiles() -> Result<()> {
        let mut s = Session {
            local: Some(1),
            ..Default::default()
        };
        for (window, chunk) in [(0, 1), (2, 0), (-1, 1370), (1, 1391)] {
            let msg = Message::default().int(window).int(chunk);
            assert!(s.map_change(&mut Reader(&msg.0)).is_err());
            assert_eq!(s.local, Some(1));
        }
        let msg = Message::default().int(15).int(896);
        s.map_change(&mut Reader(&msg.0))?;
        assert_eq!((s.local, s.window, s.chunk), (None, 15, 896));
        Ok(())
    }

    #[test]
    fn translated_character_events_and_damage() -> Result<()> {
        // A full 0.7 delta with two tees, a sound and three damage stars.
        let mut delta = Message::default().int(0).int(4).int(0);
        let mut crc = 0;
        for (kind, id, fields) in [
            (10, 0, vec![0; 22]),
            (10, 1, vec![0; 22]),
            (21, 0, vec![5, 6, 9]),
            (22, 0, vec![5, 6, 1, 0, 2, 1, 0]),
        ] {
            delta = delta.int(kind).int(id);
            for (i, n) in fields.into_iter().enumerate() {
                let value = if i == 21 { 29 } else { n };
                delta = delta.int(value);
                crc += value;
            }
        }
        let msg = Message::default()
            .int(1)
            .int(2)
            .int(crc)
            .int(delta.0.len() as i32)
            .bytes(&delta.0);
        let mut s = Session {
            local: Some(0),
            ..Default::default()
        };
        let mut h = History::default();
        assert!(s.receive(&mut h, 7, Reader(&msg.0))?);
        let frame = h.latest().unwrap();
        let mut sounds = frame.objects(19).map(|(_, v)| v[2]).collect::<Vec<_>>();
        sounds.sort_unstable();
        assert_eq!(sounds, [9, 15, 21, 22, 22, 23]);
        assert_eq!(frame.objects(20).count(), 3);
        Ok(())
    }
}
