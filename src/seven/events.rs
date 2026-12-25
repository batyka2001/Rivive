//! Teeworlds 0.7-only messages. Keep all state scoped to this connection/map.
use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ServerSettings7 {
    pub kick_vote: bool,
    pub kick_min: usize,
    pub spec_vote: bool,
    pub team_lock: bool,
    pub team_balance: bool,
    pub player_slots: usize,
}
impl ServerSettings7 {
    fn read(mut r: Reader<'_>) -> Result<Self> {
        Ok(Self {
            kick_vote: r.size(1)? != 0,
            kick_min: r.size(128)?,
            spec_vote: r.size(1)? != 0,
            team_lock: r.size(1)? != 0,
            team_balance: r.size(1)? != 0,
            player_slots: r.size(128)?,
        })
    }
}

pub(super) fn chat(text: &str) -> Message {
    Message::game(3).int(0).int(-1).string(text)
}
fn broadcast(text: &str) -> Message {
    Message::game(2).string(text)
}
fn sound(id: i32) -> Message {
    Message::game(5).int(id)
}
pub(super) fn team(r: &mut Reader<'_>) -> Result<i32> {
    let team = r.int()?;
    ensure!((-1..=1).contains(&team), "invalid 0.7 team");
    Ok(team)
}

impl Session {
    pub(super) fn team_name(&self, team: i32) -> &'static str {
        match (self.game[0] & 1 != 0, team) {
            (true, 0) => "the red team",
            (true, 1) => "the blue team",
            (false, 0) => "the game",
            _ => "the spectators",
        }
    }

    pub(super) fn settings_message(&mut self, r: Reader<'_>) -> Option<Message> {
        // Ignore malformed optional metadata without losing the previous state.
        let settings = ServerSettings7::read(r).ok()?;
        let locked = self.settings.is_some_and(|s| s.team_lock);
        self.settings = Some(settings);
        (settings.team_lock != locked).then(|| {
            chat(if settings.team_lock {
                "Teams were locked"
            } else {
                "Teams were unlocked"
            })
        })
    }

    fn name(&self, id: i32) -> String {
        self.profiles
            .get(&id)
            .map_or_else(|| format!("#{id}"), Profile::name)
    }

    pub(super) fn vote_message(&self, mut r: Reader<'_>) -> Result<[Option<Message>; 2]> {
        let caller = r.int()?;
        ensure!((-1..128).contains(&caller), "invalid vote initiator");
        let kind = r.int()?;
        let payload = r.0;
        let timeout = r.size(i32::MAX as usize)?;
        let description = r.string()?;
        let reason = r.string()?;
        let announcement = match (timeout, kind, caller) {
            (0, 1, _) => format!("Admin forced server option '{description}' ({reason})"),
            (0, 3, _) => format!("Admin moved '{description}' to spectator ({reason})"),
            (0, 4, _) => "Vote aborted".to_owned(),
            (0, 5, -1) => "Admin forced vote yes".to_owned(),
            (0, 5, _) => "Vote passed".to_owned(),
            (0, 6, -1) => "Admin forced vote no".to_owned(),
            (0, 6, _) => "Vote failed".to_owned(),
            (0, _, _) | (_, _, -1) => String::new(),
            (_, 1, _) => format!(
                "'{}' called vote to change server option '{description}' ({reason})",
                self.name(caller)
            ),
            (_, 2, _) => format!(
                "'{}' called for vote to kick '{description}' ({reason})",
                self.name(caller)
            ),
            (_, 3, _) => format!(
                "'{}' called for vote to move '{description}' to spectators ({reason})",
                self.name(caller)
            ),
            _ => String::new(),
        };
        Ok([
            Some(Message::game(15).bytes(payload)),
            (!announcement.is_empty()).then(|| chat(&announcement)),
        ])
    }

    // The capture event carries both a sound and an announcement. Deliver the
    // pair in order to live play, record6 and the native 0.7 demo reader.
    pub(super) fn game_message(&self, mut r: Reader<'_>) -> Result<[Option<Message>; 2]> {
        let msg = match r.int()? {
            0 => chat("Teams were swapped"),
            1 => chat("Invalid spectator id used"),
            2 => chat("Teams were shuffled"),
            3 => chat("Teams have been balanced"),
            4 => sound(35),
            5 => sound(36),
            6 => broadcast(&format!(
                "All players were moved to {}",
                self.team_name(team(&mut r)?)
            )),
            7 => {
                let t = r.size(1)? as i32;
                if self.game[0] & 1 == 0 {
                    return Ok([None, None]);
                }
                broadcast(&format!(
                    "You were moved to {} due to team balancing",
                    self.team_name(t)
                ))
            }
            8 => {
                r.size(1)?;
                sound(38)
            }
            9 => {
                let flag = if r.size(1)? == 0 { "red" } else { "blue" };
                let name = self.name(r.size(127)? as i32);
                let ticks = r.size(i32::MAX as usize)?;
                let mut text = format!("The {flag} flag was captured by '{name}'");
                if ticks <= 60 * 50 {
                    text.push_str(&format!(" ({:.2} seconds)", ticks as f64 / 50.));
                }
                return Ok([Some(sound(39)), Some(chat(&text))]);
            }
            10 => chat(&format!(
                "'{}' initiated a pause",
                self.name(r.size(127)? as i32)
            )),
            _ => return Ok([None, None]),
        };
        Ok([Some(msg), None])
    }
}
impl Profile {
    pub(super) fn name(&self) -> String {
        Snapshot::text(&self.words[..4])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn messages(s: &mut Session, msg: Message) -> Result<Vec<Vec<u8>>> {
        Ok(s.packet(&msg.0, true)?
            .into_iter()
            .flatten()
            .map(|m| m.0)
            .collect())
    }

    fn profile(id: i32, name: &str, local: bool, silent: bool) -> Message {
        let start = Message::game(18)
            .int(id)
            .int(local.into())
            .int(0)
            .string(name)
            .string("")
            .int(-1);
        Skin7::from_legacy("default", Default::default())
            .write(start)
            .int(silent.into())
    }

    #[test]
    fn settings_are_atomic_connection_local_and_reset_per_map() -> Result<()> {
        let mut s = Session::default();
        let other = Session::default();
        let settings = |lock| {
            Message::game(17)
                .int(1)
                .int(5)
                .int(0)
                .int(lock)
                .int(1)
                .int(12)
        };
        assert!(
            s.packet(&settings(1).0, false)?
                .into_iter()
                .all(|m| m.is_none())
        );
        assert!(s.settings.is_none());
        assert_eq!(
            messages(&mut s, settings(1))?,
            [chat("Teams were locked").0]
        );
        assert!(messages(&mut s, settings(1))?.is_empty());
        let expected = ServerSettings7 {
            kick_vote: true,
            kick_min: 5,
            spec_vote: false,
            team_lock: true,
            team_balance: true,
            player_slots: 12,
        };
        for msg in [
            settings(2),
            Message::game(17).int(1),
            Message::game(17)
                .int(0)
                .int(129)
                .int(1)
                .int(0)
                .int(0)
                .int(1),
        ] {
            assert!(messages(&mut s, msg)?.is_empty());
            assert_eq!(s.settings, Some(expected));
        }
        assert!(other.settings.is_none());
        assert_eq!(
            messages(&mut s, settings(0))?,
            [chat("Teams were unlocked").0]
        );
        s.map_change(&mut Reader(&Message::default().int(8).int(896).0))?;
        assert!(s.settings.is_none());
        Ok(())
    }

    #[test]
    fn team_changes_honor_silent_and_initial_roster() -> Result<()> {
        let mut s = Session::default();
        s.game[0] = 1;
        assert!(messages(&mut s, profile(2, "Old", false, false))?.is_empty());
        assert!(messages(&mut s, profile(0, "Me", true, false))?.is_empty());
        assert!(messages(&mut s, profile(3, "Quiet", false, true))?.is_empty());
        assert_eq!(
            messages(&mut s, profile(1, "Tee", false, false))?,
            [chat("'Tee' entered and joined the red team").0]
        );
        let change = |team, silent| Message::game(4).int(1).int(team).int(silent).int(500);
        assert_eq!(
            messages(&mut s, change(1, 0))?,
            [chat("'Tee' joined the blue team").0]
        );
        for m in [change(-1, 1), change(5, 0), Message::game(4).int(1).int(0)] {
            assert!(messages(&mut s, m)?.is_empty());
        }
        assert_eq!(s.profiles[&1].team, -1);
        assert_eq!(s.team_unlock_tick, 0);
        let local = |tick| Message::game(4).int(0).int(-1).int(1).int(tick);
        assert!(messages(&mut s, local(250))?.is_empty());
        assert_eq!(s.team_unlock_tick, 250);
        messages(&mut s, change(0, 1))?;
        assert_eq!(s.team_unlock_tick, 250);
        messages(&mut s, local(-1))?;
        assert_eq!(s.team_unlock_tick, 0);
        assert_eq!(
            messages(&mut s, Message::game(20).int(1).string("timeout").int(0))?,
            [chat("'Tee' has left the game (timeout)").0]
        );
        assert!(!s.profiles.contains_key(&1));
        assert!(messages(&mut s, Message::game(20).int(2).string("").int(1))?.is_empty());
        assert!(!s.profiles.contains_key(&2));
        Ok(())
    }

    #[test]
    fn all_game_events_and_capture_time() -> Result<()> {
        let mut s = Session::default();
        messages(&mut s, profile(12, "Runner", true, false))?;
        s.game[0] = 3;
        let event = |kind| Message::game(21).int(kind);
        for (kind, line) in [
            "Teams were swapped",
            "Invalid spectator id used",
            "Teams were shuffled",
            "Teams have been balanced",
        ]
        .iter()
        .enumerate()
        {
            assert_eq!(messages(&mut s, event(kind as i32))?, [chat(line).0]);
        }
        for (packet, id) in [(event(4), 35), (event(5), 36), (event(8).int(1), 38)] {
            assert_eq!(messages(&mut s, packet)?, [sound(id).0]);
        }
        assert_eq!(
            messages(&mut s, event(6).int(-1))?,
            [broadcast("All players were moved to the spectators").0]
        );
        assert_eq!(
            messages(&mut s, event(7).int(0))?,
            [broadcast("You were moved to the red team due to team balancing").0]
        );
        assert_eq!(
            messages(&mut s, event(9).int(1).int(12).int(3000))?,
            [
                sound(39).0,
                chat("The blue flag was captured by 'Runner' (60.00 seconds)").0
            ]
        );
        assert_eq!(
            messages(&mut s, event(9).int(0).int(12).int(3001))?,
            [sound(39).0, chat("The red flag was captured by 'Runner'").0]
        );
        assert_eq!(
            messages(&mut s, event(10).int(12))?,
            [chat("'Runner' initiated a pause").0]
        );
        for bad in [
            event(11),
            event(9).int(0).int(12),
            event(9).int(1).int(128).int(10),
            event(10).int(-1),
            event(8),
        ] {
            assert!(messages(&mut s, bad)?.is_empty());
        }
        Ok(())
    }

    #[test]
    fn vote_set_keeps_payload_and_announces_result_once() -> Result<()> {
        let mut s = Session::default();
        messages(&mut s, profile(2, "Tester", true, false))?;
        let vote = |id, kind, timeout| {
            Message::game(15)
                .int(id)
                .int(kind)
                .int(timeout)
                .string("Tutorial")
                .string("practice")
        };
        let body = |timeout| {
            Message::game(15)
                .int(timeout)
                .string("Tutorial")
                .string("practice")
                .0
        };
        assert_eq!(
            messages(&mut s, vote(2, 1, 25))?,
            [
                body(25),
                chat("'Tester' called vote to change server option 'Tutorial' (practice)").0
            ]
        );
        for (id, kind, text) in [
            (2, 4, "Vote aborted"),
            (2, 5, "Vote passed"),
            (2, 6, "Vote failed"),
            (-1, 5, "Admin forced vote yes"),
            (-1, 6, "Admin forced vote no"),
        ] {
            assert_eq!(
                messages(&mut s, vote(id, kind, 0))?,
                [body(0), chat(text).0]
            );
        }
        assert!(
            s.packet(&vote(2, 1, 25).0, false)?
                .into_iter()
                .all(|m| m.is_none())
        );
        assert!(messages(&mut s, Message::game(15).int(1).int(1).int(10))?.is_empty());
        Ok(())
    }
}
