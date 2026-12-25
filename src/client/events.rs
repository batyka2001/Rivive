//! Game messages from datasrc/network.py. Times are stored in milliseconds.
use super::*;

pub(super) const MAP_SOUND_GLOBAL: Uuid = uuid!("669c9741-695a-369b-856c-a254f6b7f0cb");
const PROFILE_COOLDOWN: Uuid = uuid!("746cb54c-6b2b-39a7-8cd8-7c7a1c6c3009");
use crate::demo::TEAMS;
const TIME: Uuid = uuid!("5dde8b3c-6f6f-37ac-a72a-bb341fe76de5");
const RECORD: Uuid = uuid!("804f149f-9b53-3b0a-897f-59663a1c4eb9");
const FINISH: Uuid = uuid!("c915ba68-0a49-3324-915a-7a6220cecf33");
const TEAM_KILL: Uuid = uuid!("ee610b6f-909f-311e-93f7-11a95f55a086");
const MAP_INFO: Uuid = uuid!("da46b81d-a060-30c3-9abb-dd2945e8edb4");
const VOTE_START: Uuid = uuid!("969d127c-b768-390d-8879-6104993769fa");
const VOTE_END: Uuid = uuid!("4f096765-39b1-3766-82dc-61b20ccf589a");
const YOUR_VOTE: Uuid = uuid!("bfd7f0fc-16d5-3e10-8015-a78380f13870");

#[derive(Debug)]
pub struct Split {
    /// Elapsed milliseconds, absent on a native 0.7 checkpoint.
    pub time: Option<i64>,
    pub difference: i64,
    pub finish: bool,
    pub received: Instant,
}
#[derive(Debug)]
pub enum Notice {
    Kill {
        killer: String,
        victim: String,
        weapon: i32,
    },
    TeamKill(i32),
    Finish {
        name: String,
        time: i64,
        difference: i64,
        personal: bool,
        server: bool,
    },
}
#[derive(Default)]
pub struct Race {
    pub split: Option<Split>,
    pub server_best: Option<i64>,
    pub personal_best: Option<i64>,
    pub notices: VecDeque<(Instant, Notice)>,
}
impl Race {
    fn push(&mut self, at: Instant, notice: Notice) {
        if self.notices.len() >= 5 {
            self.notices.pop_front();
        }
        self.notices.push_back((at, notice));
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlayerVote {
    Spectate,
    Kick,
}

impl Client {
    /// Settings are advertised per 0.7 connection. Missing metadata must not
    /// disable controls on legacy servers or during the initial handshake.
    pub fn server_settings7(&self) -> Option<crate::ServerSettings7> {
        self.sixup.as_ref()?.settings
    }

    /// Seconds left on the active connection's Sv_Team cooldown.
    pub fn team_change_wait(&self) -> u32 {
        match (&self.sixup, self.snapshot()) {
            (Some(session), Some(s)) => session
                .team_unlock_tick
                .saturating_sub(s.tick)
                .max(0)
                .cast_unsigned()
                .div_ceil(50),
            _ => 0,
        }
    }

    pub fn player_vote_enabled(&self, kind: PlayerVote) -> bool {
        self.server_settings7().is_none_or(|rules| match kind {
            PlayerVote::Kick => rules.kick_vote || self.rcon.authenticated,
            PlayerVote::Spectate => rules.spec_vote || self.rcon.authenticated,
        })
    }

    // The server also deduplicates addresses. We can only tell when there
    // are definitely too few active players, never guarantee eligibility.
    pub fn kick_minimum_unmet(&self) -> Option<usize> {
        if self.rcon.authenticated {
            return None;
        }
        let min = self.server_settings7()?.kick_min;
        if min == 0 {
            return None;
        }
        let s = self.snapshot()?;
        if self.race_team(s.local_id()?)? != 0 {
            return None;
        }
        let count = s
            .objects(crate::snapshot::PLAYER_INFO)
            .filter(|(id, p)| p[2] >= 0 && self.race_team(*id) == Some(0))
            .count();
        (count < min).then_some(min)
    }

    // game/voting.h includes the trailing NUL in VOTE_REASON_LENGTH.
    pub const VOTE_REASON_MAX: usize = 15;

    /// DDNet restricts player votes to active characters on the same DDRace team.
    pub fn vote_players(&self) -> Vec<(i32, String)> {
        use crate::snapshot::{CHARACTER, PLAYER_INFO};
        let Some(s) = self.snapshot() else {
            return Vec::new();
        };
        let Some(me) = s.local_id() else {
            return Vec::new();
        };
        if s.spectating() || s.get(CHARACTER, me).is_none() || self.playback().is_some() {
            return Vec::new();
        }
        let mut players: Vec<_> = s
            .objects(PLAYER_INFO)
            .filter(|(id, p)| {
                (0..128).contains(id)
                    && *id != me
                    && p[2] >= 0
                    && self.race_team(*id) == self.race_team(me)
                    && s.get(CHARACTER, *id).is_some()
            })
            .map(|(id, _)| (id, s.name(id)))
            .collect();
        players.sort_by_cached_key(|(id, name)| (name.to_lowercase(), *id));
        players
    }
    pub fn call_player_vote(
        &mut self,
        kind: PlayerVote,
        id: i32,
        name: &str,
        reason: &str,
    ) -> Result<()> {
        ensure!(
            self.player_vote_enabled(kind),
            "Vote disabled by the server"
        );
        if kind == PlayerVote::Kick
            && let Some(min) = self.kick_minimum_unmet()
        {
            anyhow::bail!("Kick voting requires {min} players");
        }
        ensure!(
            self.vote_players()
                .iter()
                .any(|(i, n)| *i == id && n == name),
            "Player is no longer available"
        );
        self.send_vote(
            match kind {
                PlayerVote::Spectate => "spectate",
                PlayerVote::Kick => "kick",
            },
            &id.to_string(),
            reason,
        )
    }
    pub fn call_vote(&mut self, option: usize, reason: &str) -> Result<()> {
        let value = self
            .vote_options
            .get(option)
            .context("unknown vote option")?
            .clone();
        self.send_vote("option", &value, reason)
    }
    fn send_vote(&mut self, kind: &str, value: &str, reason: &str) -> Result<()> {
        ensure!(
            self.state == State::Online && self.vote.is_none() && self.playback().is_none(),
            "cannot call vote now"
        );
        ensure!(
            reason.len() <= Self::VOTE_REASON_MAX && !reason.contains(['\0', '\r', '\n']),
            "invalid vote reason (max 15 UTF-8 bytes)"
        );
        self.net.send(
            Message::game(25).string(kind).string(value).string(reason),
            true,
        )
    }
    fn player_name(&self, id: i32) -> String {
        self.snapshot()
            .map_or_else(|| format!("#{id}"), |s| s.name(id))
    }
    pub(super) fn reset_map_info(&mut self) {
        self.map_description.clear();
        self.chat.clear_commands();
        self.vote_options.clear();
        self.receiving_vote_options = false;
    }
    pub(super) fn game_event(&mut self, id: i32, mut r: Reader<'_>) -> Result<()> {
        let kind = match id {
            0 => Uuid::from_slice(r.take(16)?)?,
            27 => TIME,
            28 => RECORD,
            30 => TEAMS,
            1 => {
                let msg = r.string()?;
                if self.playback.is_none() {
                    self.motd = msg.replace("\\n", "\n");
                    self.push_server_text(ServerText::Welcome(self.motd.clone()));
                }
                return Ok(());
            }
            4 => {
                let (killer, victim, weapon) = (r.int()?, r.int()?, r.int()?);
                let _special = r.int()?;
                if (0..128).contains(&killer)
                    && (0..128).contains(&victim)
                    && (-3..=5).contains(&weapon)
                {
                    self.stats.kill(killer, victim, weapon);
                    if !self.snapshot().is_some_and(Snapshot::hide_kill_messages) {
                        self.race.push(
                            self.event_time(),
                            Notice::Kill {
                                killer: self.player_name(killer),
                                victim: self.player_name(victim),
                                weapon,
                            },
                        );
                    }
                    if self.snapshot().and_then(Snapshot::local_id) == Some(victim) {
                        self.race.split = None;
                        self.ghost.reset_run();
                        let r = self.race_rec.stop();
                        self.race_result(r);
                    }
                }
                return Ok(());
            }
            11 => {
                self.vote_options.clear();
                self.receiving_vote_options = false;
                return Ok(());
            }
            12 | 13 => {
                let count = if id == 12 { r.size(255)? } else { 1 };
                let options = (0..count).map(|_| r.string()).collect::<Result<Vec<_>>>()?;
                for option in options {
                    if self.vote_options.len() < 8192 && (1..=128).contains(&option.len()) {
                        self.vote_options.push(option.to_owned());
                    }
                }
                return Ok(());
            }
            14 => {
                let option = r.string()?;
                self.vote_options.retain(|v| v != option);
                return Ok(());
            }
            _ => return Ok(()),
        };
        match kind {
            MAP_SOUND_GLOBAL => self.map_sound(SoundEvent::global(r.int()?)),
            saves::SAVE_CODE => self.save_code(r)?,
            alert::SERVER | alert::MODERATOR => self.alert = Some(ImportantAlert::parse(kind, r)?),
            PROFILE_COOLDOWN => self.profile_unlock = r.int()?.max(0),
            TEAMS => {
                let mut teams = [0; 128];
                for team in &mut teams {
                    if r.0.is_empty() {
                        break;
                    }
                    let n = r.int()?;
                    if !(0..=128).contains(&n) {
                        break;
                    }
                    *team = n;
                }
                self.teams = teams;
                self.prediction.take();
            }
            crate::demo::CHECKPOINT7
                if self.playback.is_some()
                    && self.snapshot().and_then(Snapshot::match7).is_some() =>
            {
                self.race.split = Some(Split {
                    time: None,
                    difference: i64::from(r.int()?),
                    finish: false,
                    received: self.event_time(),
                });
            }
            TIME => {
                let (time, difference, finish) = (r.int()?, r.int()?, r.int()?);
                if time >= 0 && matches!(finish, 0 | 1) {
                    self.race.split = Some(Split {
                        time: Some(i64::from(time) * 10),
                        difference: i64::from(difference) * 10,
                        finish: finish == 1,
                        received: self.event_time(),
                    });
                }
            }
            RECORD => {
                let (server, player) = (r.int()?, r.int()?);
                self.race.server_best = (server > 0).then_some(i64::from(server) * 10);
                self.race.personal_best = (player > 0).then_some(i64::from(player) * 10);
            }
            FINISH => {
                let id = r.int()?;
                let time = i64::from(r.int()?);
                let difference = i64::from(r.int()?);
                let personal = r.int()? == 1;
                let server = !r.0.is_empty() && r.int()? == 1;
                if (0..128).contains(&id) && time > 0 {
                    self.stats.finish(id, time);
                    let name = self.player_name(id);
                    if let Some(s) = self.snapshot().filter(|s| s.finish_as_chat()) {
                        let stamp = crate::snapshot::format_race_time(time, s.race_precision());
                        let suffix = if server {
                            "  ·  Server record"
                        } else if personal {
                            "  ·  PB"
                        } else {
                            ""
                        };
                        // This is a local notification. Feeding it back through
                        // chat_message would process the finish twice.
                        self.echo(&format!("{name}  ·  {stamp}{suffix}"));
                    } else {
                        self.race.push(
                            self.event_time(),
                            Notice::Finish {
                                name,
                                time,
                                difference,
                                personal,
                                server,
                            },
                        );
                    }
                    if server {
                        self.race.server_best = Some(time);
                    }
                    if self.snapshot().and_then(Snapshot::local_id) == Some(id) {
                        self.ghost.finish(time as i32);
                        if let Some(s) = self.history.latest() {
                            self.race_rec.finish(s.tick, time as i32);
                        }
                        if personal {
                            self.race.personal_best = Some(time);
                        }
                        self.race.split = Some(Split {
                            time: Some(time),
                            difference,
                            finish: true,
                            received: self.event_time(),
                        });
                    }
                }
            }
            TEAM_KILL => {
                let team = r.int()?;
                let _first = r.int()?;
                if (0..128).contains(&team) {
                    self.stats.team_kill(&self.teams, team);
                    if self
                        .snapshot()
                        .and_then(Snapshot::local_id)
                        .and_then(|id| self.race_team(id))
                        == Some(team)
                    {
                        self.ghost.reset_run();
                        let r = self.race_rec.stop();
                        self.race_result(r);
                    }
                    self.race.push(self.event_time(), Notice::TeamKill(team));
                }
            }
            MAP_INFO => {
                if let Ok(description) = r.string() {
                    let end = description.floor_char_boundary(511);
                    self.map_description = description[..end]
                        .chars()
                        .filter(|ch| !ch.is_control() || *ch == '\n')
                        .collect();
                }
            }
            VOTE_START if r.0.is_empty() => {
                // Starts a complete list at offset zero, including after a refresh.
                self.vote_options.clear();
                self.receiving_vote_options = true;
            }
            VOTE_END if r.0.is_empty() => self.receiving_vote_options = false,
            YOUR_VOTE => {
                let choice = r.int()?;
                if let Some(v) = &mut self.vote {
                    v.choice = match choice {
                        1 => Some(true),
                        -1 => Some(false),
                        _ => None,
                    };
                }
            }
            _ => self.chat.command(kind, r),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn server_triggered_map_sounds() -> Result<()> {
        let socket = std::net::UdpSocket::bind("127.0.0.1:0")?;
        let mut client = Client::connect(
            socket.local_addr()?,
            Config {
                visuals: true,
                ..Default::default()
            },
        )?;
        let packet = |id| Message::game(0).bytes(MAP_SOUND_GLOBAL.as_bytes()).int(id);
        for id in [-1, 64, 42] {
            client.message(false, Reader(&packet(id).0))?;
        }
        let mut delta = Message::default()
            .int(0)
            .int(2)
            .int(0)
            .int(0)
            .int(0x4007)
            .int(4);
        let mut crc = 0i32;
        for v in crate::snapshot::MAP_SOUND_WORLD
            .as_bytes()
            .as_chunks::<4>()
            .0
        {
            let word = i32::from_be_bytes(*v);
            delta = delta.int(word);
            crc = crc.wrapping_add(word);
        }
        delta = delta.int(0x4007).int(2).int(3).int(-12).int(456).int(7);
        let wire = Message::default()
            .int(100)
            .int(101)
            .int(crc.wrapping_add(-12 + 456 + 7))
            .int(delta.0.len() as i32)
            .bytes(&delta.0);
        assert!(client.history.receive(7, Reader(&wire.0))?);
        client.accept_frame();
        assert_eq!(
            client
                .map_sounds()
                .map(|(_, _, sound)| sound)
                .collect::<Vec<_>>(),
            [
                SoundEvent::global(42),
                SoundEvent {
                    id: 7,
                    position: Some([-12, 456])
                }
            ]
        );
        assert!(client.sounds.is_empty());
        for _ in 0..30 {
            client.message(true, Reader(&packet(5).0))?;
        }
        assert_eq!(client.map_sounds().count(), 24);
        client.clear_effects();
        assert_eq!(client.map_sounds().count(), 0);
        Ok(())
    }
    #[test]
    fn map_description_and_vote_batches_follow_world_lifetime() -> Result<()> {
        for sixup in [false, true] {
            let socket = std::net::UdpSocket::bind("127.0.0.1:0")?;
            let mut c = Client::connect(
                socket.local_addr()?,
                Config {
                    sixup,
                    ..Default::default()
                },
            )?;
            let ext = |id: Uuid| Message::game(0).bytes(id.as_bytes());
            let feed = |c: &mut Client, vital, packet: Message| -> Result<()> {
                if let Some(session) = &mut c.sixup {
                    for m in session.packet(&packet.0, vital)?.into_iter().flatten() {
                        c.message(vital, Reader(&m.0))?;
                    }
                } else {
                    c.message(vital, Reader(&packet.0))?;
                }
                Ok(())
            };
            feed(&mut c, true, ext(MAP_INFO).string("Map\nАвтор"))?;
            feed(&mut c, true, ext(MAP_INFO).bytes(b"truncated"))?;
            feed(&mut c, false, ext(MAP_INFO).string("ignored"))?;
            assert_eq!(c.map_description, "Map\nАвтор");
            feed(&mut c, true, ext(MAP_INFO).string(&"я".repeat(300)))?;
            assert_eq!(c.map_description.len(), 510);
            for _ in 0..2 {
                feed(&mut c, true, ext(VOTE_START))?;
                feed(
                    &mut c,
                    true,
                    Message::game(12).int(2).string("First").string("Second"),
                )?;
                feed(&mut c, false, ext(VOTE_END))?;
                assert!(c.receiving_vote_options);
                feed(&mut c, true, Message::game(13).string("Third"))?;
                feed(&mut c, true, ext(VOTE_END))?;
                assert!(!c.receiving_vote_options);
                assert_eq!(c.vote_options, ["First", "Second", "Third"]);
            }
            feed(&mut c, true, ext(VOTE_START))?;
            c.reset_map_info();
            assert!(
                c.vote_options.is_empty()
                    && c.map_description.is_empty()
                    && !c.receiving_vote_options
            );
        }
        Ok(())
    }

    #[test]
    fn native_checkpoint_uses_signed_milliseconds_only_on_seven() -> Result<()> {
        for seven in [false, true] {
            let socket = std::net::UdpSocket::bind("127.0.0.1:0")?;
            let mut c = Client::connect(
                socket.local_addr()?,
                Config {
                    sixup: seven,
                    ..Default::default()
                },
            )?;
            for (seq, delta) in [(1, -747), (2, 0), (3, 5)] {
                c.net
                    .0
                    .as_mut()
                    .unwrap()
                    .loopback_messages(&socket, &[(Some(seq), Message::game(36).int(delta))])?;
                c.update(&Input::default())?;
                if seven {
                    let split = c.race.split.as_ref().unwrap();
                    assert_eq!(split.time, None);
                    assert_eq!(split.difference, i64::from(delta));
                    assert!(!split.finish);
                } else {
                    assert!(c.race.split.is_none());
                }
            }
        }
        Ok(())
    }

    #[test]
    fn native_race_notifications_keep_stats_and_local_finish() -> Result<()> {
        let socket = std::net::UdpSocket::bind("127.0.0.1:0")?;
        let mut c = Client::connect(
            socket.local_addr()?,
            Config {
                sixup: true,
                ..Default::default()
            },
        )?;
        let mut s = Snapshot::default();
        s.items.insert(10 << 16, vec![1, 0, 0, 0, 0]);
        s.attach_race7([-1, 3, 3]);
        c.stats.update(&s);
        c.history.push(s);
        let finish = Message::game(35).int(0).int(61059).int(-30).int(1).int(1);
        c.net
            .0
            .as_mut()
            .unwrap()
            .loopback_messages(&socket, &[(Some(1), finish)])?;
        c.update(&Input::default())?;
        assert!(c.race.notices.is_empty());
        assert_eq!(c.race.personal_best, Some(61059));
        assert_eq!(c.race.server_best, Some(61059));
        assert!(c.messages.back().unwrap().contains("01:01.059"));
        assert!(c.race.split.is_some());
        let kill = Message::game(5).int(0).int(0).int(-2).int(0);
        c.net
            .0
            .as_mut()
            .unwrap()
            .loopback_messages(&socket, &[(Some(2), kill)])?;
        c.update(&Input::default())?;
        assert!(c.race.split.is_none());
        assert!(c.race.notices.is_empty());
        assert_eq!(c.stats(0).unwrap().deaths, 1);
        Ok(())
    }

    #[test]
    fn extended_and_legacy_events() -> Result<()> {
        let socket = std::net::UdpSocket::bind("127.0.0.1:0")?;
        let mut c = Client::connect(socket.local_addr()?, Config::default())?;
        let extended = |uuid: Uuid| Message::game(0).bytes(uuid.as_bytes());
        for packet in [
            extended(TEAMS).int(1).int(7),
            Message::game(30).int(1).int(7),
        ] {
            c.message(true, Reader(&packet.0))?;
            assert_eq!(c.race_team(1), Some(7));
            assert_eq!(c.race_team(2), Some(0));
        }
        c.message(true, Reader(&extended(RECORD).int(4201).int(5300).0))?;
        assert_eq!(c.race.personal_best, Some(53000));
        c.message(true, Reader(&Message::game(27).int(312).int(-52).int(0).0))?;
        assert_eq!(c.race.split.as_ref().unwrap().difference, -520);
        assert_eq!(c.race.split.as_ref().unwrap().time, Some(3120));
        c.message(
            true,
            Reader(&extended(FINISH).int(1).int(41987).int(-100).int(1).int(1).0),
        )?;
        assert_eq!(c.race.server_best, Some(41987));
        assert_eq!(c.race.notices.len(), 1);
        c.message(
            true,
            Reader(&Message::game(12).int(2).string("First").string("Second").0),
        )?;
        c.message(true, Reader(&Message::game(14).string("First").0))?;
        assert_eq!(c.vote_options, ["Second"]);
        assert!(
            c.message(
                true,
                Reader(&Message::game(12).int(2).string("Truncated").0)
            )
            .is_err()
        );
        assert_eq!(c.vote_options, ["Second"]);
        c.message(true, Reader(&Message::game(11).0))?;
        assert!(c.vote_options.is_empty());
        Ok(())
    }

    #[test]
    fn rcon_auth_bypasses_seven_player_vote_restrictions() -> Result<()> {
        let socket = std::net::UdpSocket::bind("127.0.0.1:0")?;
        let mut c = Client::connect(
            socket.local_addr()?,
            Config {
                sixup: true,
                ..Default::default()
            },
        )?;
        c.sixup.as_mut().unwrap().settings = Some(crate::ServerSettings7 {
            kick_vote: false,
            kick_min: 3,
            spec_vote: false,
            team_lock: false,
            team_balance: false,
            player_slots: 16,
        });
        let mut s = Snapshot::default();
        s.items.insert(10 << 16, vec![1, 0, 0, 0, 0]);
        s.items.insert((10 << 16) | 1, vec![0, 1, 0, 0, 0]);
        c.history.push(s);

        assert!(!c.player_vote_enabled(PlayerVote::Kick));
        assert!(!c.player_vote_enabled(PlayerVote::Spectate));
        assert_eq!(c.kick_minimum_unmet(), Some(3));

        c.rcon.authenticated = true;
        assert!(c.player_vote_enabled(PlayerVote::Kick));
        assert!(c.player_vote_enabled(PlayerVote::Spectate));
        assert_eq!(c.kick_minimum_unmet(), None);
        Ok(())
    }
}
