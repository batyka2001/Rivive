//! DDNet's OnDemoRecSnap7 appends De_ClientInfo, De_GameInfo and
//! De_TuneParams to the untouched 0.7 network snapshot.
use super::*;
use crate::{demo::Frame, physics::Tuning};
use anyhow::Context;

impl Profile {
    fn demo_words(&self, local: bool) -> Vec<i32> {
        let mut data = Vec::with_capacity(58);
        data.extend([i32::from(local), self.team]);
        data.extend_from_slice(&self.words[..8]);
        for part in &self.skin.parts {
            pack_text(part, 6, &mut data);
        }
        data.extend(self.skin.custom.map(i32::from));
        data.extend(self.skin.colors);
        data
    }
    fn from_demo(v: &[i32]) -> Result<Self> {
        ensure!(
            v.len() == 58 && (0..=1).contains(&v[0]) && (-1..=1).contains(&v[1]),
            "invalid 0.7 demo profile"
        );
        let skin = Skin7 {
            parts: std::array::from_fn(|i| Snapshot::text(&v[10 + 6 * i..16 + 6 * i])),
            custom: std::array::from_fn(|i| v[46 + i] != 0),
            colors: v[52..58].try_into()?,
        };
        skin.validate()?;
        let mut words = v[2..10].to_vec();
        skin.legacy_fields(&mut words);
        Ok(Self {
            team: v[1],
            words,
            packed: skin.words(),
            skin: Arc::new(skin),
        })
    }
}

impl Session {
    // CGameClient::OnNewSnapshot also writes synthetic tuning packets with
    // the complete DDNet array. A real wire Sv_TuneParams omits laser_damage.
    pub(crate) fn playback_tune(&mut self, data: &[u8]) -> Result<Vec<u8>> {
        let mut input = Reader(data);
        ensure!(input.int()? == 12, "invalid 0.7 tuning header");
        let mut fields = Vec::with_capacity(47);
        while !input.0.is_empty() && fields.len() < 47 {
            fields.push(input.int()?);
        }
        let full = fields.len() == 47
            && fields[30] == 500
            && matches!(fields[31], 0 | 100)
            && matches!(fields[32], 0 | 100);
        self.full_demo_tune = true;
        if full {
            Ok(fields.into_iter().fold(Message::game(6), Message::int).0)
        } else {
            Ok(self.packet(data, true)?[0]
                .take()
                .context("missing tuning")?
                .0)
        }
    }
    pub(crate) fn recording_frame(&self, tuning: &Tuning) -> Result<Snapshot> {
        let mut frame = self
            .raw
            .latest()
            .context("missing 0.7 network frame")?
            .clone();
        for (&id, profile) in &self.profiles {
            frame
                .items
                .insert((13 << 16) | id, profile.demo_words(Some(id) == self.local));
        }
        frame.items.insert(14 << 16, self.game.to_vec());
        let tune = tuning.demo_values();
        if tune != Tuning::default().demo_values() {
            frame.items.insert(15 << 16, tune[..32].to_vec());
        }
        frame.check_bounds()?;
        Ok(frame)
    }

    // Two snapshots can straddle the initial Dummy handshake with no
    // local bit set. Only keep the last player while both objects exist.
    pub(crate) fn demo_perspective(raw: &Snapshot, previous: Option<i32>) -> Option<i32> {
        raw.objects(13)
            .find_map(|(id, data)| (data.first() == Some(&1)).then_some(id))
            .or_else(|| {
                previous.filter(|id| raw.get(13, *id).is_some() && raw.get(11, *id).is_some())
            })
    }

    pub(crate) fn play_frame(&mut self, frame: &mut Frame) -> Result<()> {
        let raw = &frame.snapshot;
        // Each decoded frame is authoritative, including dropped players.
        self.local = Self::demo_perspective(raw, self.local);
        self.profiles.clear();
        for (id, v) in raw.objects(13) {
            ensure!(id < 128, "invalid 0.7 demo player id");
            let profile = Profile::from_demo(v)?;
            self.profiles.insert(id, profile);
        }
        if let Some((_, game)) = raw.objects(14).next() {
            self.game = game.try_into()?;
        }
        let snapshot = Self::normalize(
            raw,
            &self.profiles,
            self.local,
            self.game,
            &mut self.damage,
            true,
        );
        let mut messages = Vec::with_capacity(frame.messages.len() + 1);
        // DDNet stores its first 32 internal parameters (including laser_damage)
        // here. A full Sv_TuneParams message also carries the DDNet extensions.
        let tune = raw.objects(15).next().map(|(_, v)| v);
        if !self.full_demo_tune && (tune.is_some() || self.demo_tune.is_some()) {
            let next = tune.map(<[i32; 32]>::try_from).transpose()?;
            if next != self.demo_tune {
                let mut params = Tuning::default().demo_values();
                if let Some(data) = next {
                    if data[30] == 0 || data[30] == 100 {
                        params[..30].copy_from_slice(&data[..30]);
                        params[31..33].copy_from_slice(&data[30..32]);
                    } else {
                        params[..32].copy_from_slice(&data);
                    }
                }
                messages.push(params.into_iter().fold(Message::game(6), Message::int).0);
                self.demo_tune = next;
            }
        }
        for data in frame.messages.drain(..) {
            let mut r = Reader(&data);
            let tag = r.int()?;
            if tag & 1 != 0 {
                continue;
            }
            match tag >> 1 {
                // De_ClientInfo and De_GameInfo above have already captured
                // these, including the perspective in effect for this tick.
                18..=20 | 33 => continue,
                4 => {
                    // The snapshot is authoritative for roster state. Only
                    // reproduce the announcement, even if the team is current.
                    let id = r.int()?;
                    let team = events::team(&mut r)?;
                    if r.size(1)? == 0
                        && let Some(profile) = self.profiles.get(&id)
                    {
                        messages.push(
                            events::chat(&format!(
                                "'{}' joined {}",
                                profile.name(),
                                self.team_name(team)
                            ))
                            .0,
                        );
                    }
                }
                6 => messages.push(self.playback_tune(&data)?),
                22 | 23 => {
                    let name = r.string()?;
                    r.int()?;
                    let text = if tag >> 1 == 22 {
                        let team = self.team_name(r.int()?);
                        format!("'{name}' entered and joined {team}")
                    } else {
                        let reason = r.string()?;
                        if reason.is_empty() {
                            format!("'{name}' left the game")
                        } else {
                            format!("'{name}' left the game ({reason})")
                        }
                    };
                    messages.push(Message::game(3).int(0).int(-1).string(&text).0);
                }
                _ => {
                    messages.extend(self.packet(&data, true)?.into_iter().flatten().map(|m| m.0));
                }
            }
        }
        frame.snapshot = snapshot;
        frame.messages = messages;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tuning_preserves_laser_slot_and_weapon_delays() -> Result<()> {
        let mut session = Session::default();
        for seven in [false, true] {
            let mut values = Tuning::default().demo_values();
            values[12] = 73;
            values[34] = 1250;
            values[41] = 42300;
            let mut packet = Message::game(6);
            for (i, &v) in values.iter().enumerate() {
                if !(seven && i == 30) {
                    packet = packet.int(v);
                }
            }
            packet.0.resize(packet.0.len().next_multiple_of(4), 0);
            let msg = session.playback_tune(&packet.0)?;
            assert_eq!(Tuning::parse(Reader(&msg[1..]))?.demo_values(), values);
        }
        Ok(())
    }

    #[test]
    fn demo_events_are_local_and_invalid_profiles_are_rejected() -> Result<()> {
        let mut session = Session::default();
        let mut frame = Frame {
            snapshot: Snapshot::default(),
            messages: vec![
                Message::system(2).string("not-a-map").0,
                Message::game(22).string("Player").int(1).int(0).0,
                Message::game(23)
                    .string("Player")
                    .int(1)
                    .string("timeout")
                    .0,
            ],
        };
        session.play_frame(&mut frame)?;
        assert_eq!(frame.messages.len(), 2);
        for (msg, needle) in frame.messages.iter().zip(["Player", "timeout"]) {
            assert_eq!(msg[0], 6);
            assert!(msg.windows(needle.len()).any(|b| b == needle.as_bytes()));
        }
        for data in [vec![0; 57], vec![2; 58], vec![0; 59]] {
            assert!(Profile::from_demo(&data).is_err());
        }
        Ok(())
    }
}
