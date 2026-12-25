//! DDNet team save notifications. Save codes are data, never console input.
use super::*;

pub(super) const SAVE_CODE: Uuid = uuid!("dc9edffb-266a-3bd6-b101-a949fa44e16b");

#[derive(PartialEq, Eq, Clone, Debug)]
pub struct TeamSave {
    pub players: String,
    pub map: String,
    pub code: String,
}

impl Client {
    pub fn take_team_save(&mut self) -> Option<TeamSave> {
        self.team_saves.pop_front()
    }

    fn remember_save(&mut self, players: &str, code: &str) {
        if self.playback().is_some()
            || self.state != State::Online
            || code.is_empty()
            || code.len() > 128
            || players.len() > 1024
            || self.team_saves.len() >= 8
            || [code, players, self.map_name.as_str()]
                .iter()
                .any(|s| s.chars().any(char::is_control))
        {
            return;
        }
        self.team_saves.push_back(TeamSave {
            players: players.into(),
            map: self.map_name.clone(),
            code: code.into(),
        });
    }
    pub(super) fn legacy_save(&mut self, line: &str) {
        if let Some((name, rest)) = line
            .strip_prefix("Team successfully saved by ")
            .and_then(|s| s.split_once(". Use '/load "))
            && let Some(s) = rest.strip_suffix(" to continue")
            && let Some(code) = s
                .strip_suffix('\'')
                .or_else(|| s.split_once("' on ").map(|p| p.0))
        {
            self.remember_save(name, code);
        }
    }
    pub(super) fn save_code(&mut self, mut r: Reader<'_>) -> Result<()> {
        let state = r.int()?;
        let (error, who, server, generated, custom, players) = (
            r.string()?,
            r.string()?,
            r.string()?,
            r.string()?,
            r.string()?,
            r.string()?,
        );
        if !(0..=4).contains(&state) {
            return Ok(());
        }
        if !error.is_empty() {
            self.echo(error);
        }
        let code = if custom.is_empty() || state == 2 {
            generated
        } else {
            custom
        };
        let destination = if server.is_empty() {
            String::new()
        } else {
            format!(" on {server}")
        };
        match state {
            0 => self.echo(&format!("Team save in progress. /load {code}")),
            1 | 2 => self.echo(&format!(
                "Team successfully saved by {who}. Use '/load {code}'{destination} to continue"
            )),
            4 => self.echo("Save failed!"),
            _ => {}
        }
        if matches!(state, 1..=3) {
            self.remember_save(players, code);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_store_confirmed_team_codes() -> Result<()> {
        let socket = std::net::UdpSocket::bind("127.0.0.1:0")?;
        let mut c = Client::connect(socket.local_addr()?, Config::default())?;
        c.state = State::Online;
        c.map_name = "Tutorial".into();
        for (state, expected) in [
            (0, None),
            (1, Some("oasis")),
            (2, Some("auto code")),
            (4, None),
            (8, None),
        ] {
            let msg = Message::game(0)
                .bytes(SAVE_CODE.as_bytes())
                .int(state)
                .string("")
                .string("A")
                .string("RUS")
                .string("auto code")
                .string("oasis")
                .string("A, B");
            c.message(true, Reader(&msg.0))?;
            assert_eq!(
                c.take_team_save().as_ref().map(|s| s.code.as_str()),
                expected
            );
        }
        for id in [2, -1] {
            let msg = Message::game(3)
                .int(0)
                .int(id)
                .string("Team successfully saved by Tee. Use '/load test save' on GER to continue");
            c.message(true, Reader(&msg.0))?;
            assert_eq!(c.take_team_save().is_some(), id == -1);
        }
        Ok(())
    }
}
