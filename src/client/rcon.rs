use super::*;
use std::collections::{BTreeMap, BTreeSet};
const MAP_ADD: Uuid = uuid!("ca956101-b034-3339-92ca-aa104b20d770");
const MAP_START: Uuid = uuid!("d2fafec0-5cd2-319a-a84d-480f2072dee4");
const MAP_END: Uuid = uuid!("43fd0a8b-8b23-350d-b3f6-0de549246a70");
const CMD_START: Uuid = uuid!("85f67ffe-f1b1-3af3-98c4-26dbf77111b7");
const CMD_END: Uuid = uuid!("5e02c980-6ca1-3c99-a9af-4650ae956252");

#[derive(Default)]
pub struct Rcon {
    pub authenticated: bool,
    // A vote can start and finish within one network update on small servers.
    pub latest_vote: Option<(Instant, String)>,
    pub username_required: bool,
    pub maps: BTreeSet<String>,
    pub expected_maps: Option<usize>,
    pub expected_commands: Option<usize>,
    pub commands: BTreeMap<String, (String, String)>,
    pub lines: VecDeque<String>,
}
impl Rcon {
    fn add_map(&mut self, name: &str) {
        let name = name.trim();
        // Map names are suggested in the console. Exclude command separators.
        if self.maps.len() < 65_536
            && !name.is_empty()
            && name.len() <= 128
            && !name.contains([';', '"', '\\'])
            && !name.chars().any(char::is_control)
        {
            self.maps.insert(name.to_owned());
        }
    }

    pub(super) fn map_entry7(&mut self, add: bool, mut r: Reader<'_>) {
        if self.authenticated
            && let Ok(name) = r.string()
            && r.0.is_empty()
        {
            if add {
                self.add_map(name);
            } else {
                self.maps.remove(name.trim());
            }
        }
    }
    pub(super) fn group(&mut self, kind: Uuid, mut r: Reader<'_>) -> Result<()> {
        if !self.authenticated {
            return Ok(());
        }
        match kind {
            CMD_START => self.expected_commands = Some(r.size(1_000_000)?),
            CMD_END => self.expected_commands = None,
            MAP_START => {
                self.expected_maps = Some(r.size(1_000_000)?);
                self.maps.clear();
            }
            MAP_END => self.expected_maps = None,
            MAP_ADD => {
                while !r.0.is_empty() && self.maps.len() < 65_536 {
                    self.add_map(r.string()?);
                }
            }
            _ => {}
        }
        Ok(())
    }

    pub(super) fn receive(&mut self, kind: i32, mut r: Reader<'_>) -> Result<()> {
        match kind {
            10 => {
                self.authenticated = r.int()? != 0;
                if !self.authenticated {
                    self.latest_vote = None;
                }
                let list = !r.0.is_empty() && r.int()? != 0;
                if !list || !self.authenticated {
                    self.commands.clear();
                    self.maps.clear();
                    self.expected_maps = None;
                    self.expected_commands = None;
                }
            }
            11 => {
                let text = r.string()?;
                if self.lines.len() == 256 {
                    self.lines.pop_front();
                }
                self.lines
                    .push_back(text.chars().filter(|c| !c.is_control()).collect());
            }
            25 => {
                let (name, help, params) = (r.string()?, r.string()?, r.string()?);
                if self.authenticated
                    && self.commands.len() < 4096
                    && !name.is_empty()
                    && name.len() < 128
                    && name
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '+' | '-'))
                {
                    self.commands
                        .insert(name.to_owned(), (help.to_owned(), params.to_owned()));
                }
            }
            26 => {
                self.commands.remove(r.string()?);
            }
            _ => {}
        }
        Ok(())
    }
}
impl Client {
    pub fn rcon_auth(&mut self, user: &str, password: &str) -> Result<()> {
        ensure!(
            self.state == State::Online && !self.rcon.authenticated && self.playback.is_none(),
            "RCON unavailable"
        );
        ensure!(
            user.len() < 64
                && password.len() < 128
                && !password.is_empty()
                && !user.contains('\0')
                && !password.contains('\0'),
            "invalid RCON credentials"
        );
        self.net.send(
            Message::system(18).string(user).string(password).int(1),
            true,
        )
    }
    pub fn rcon_command(&mut self, line: &str) -> Result<()> {
        ensure!(
            self.state == State::Online && self.rcon.authenticated && self.playback.is_none(),
            "RCON not authenticated"
        );
        ensure!(
            !line.is_empty() && line.len() < 512 && !line.chars().any(char::is_control),
            "invalid RCON command"
        );
        self.net.send(Message::system(17).string(line), true)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_map_list_is_guarded_and_removes_only_the_named_entry() -> Result<()> {
        let socket = std::net::UdpSocket::bind("127.0.0.1:0")?;
        let mut c = Client::connect(
            socket.local_addr()?,
            Config {
                sixup: true,
                ..Default::default()
            },
        )?;
        let mut send = |id, vital, text: &str| -> Result<()> {
            let data = Message::system(id).string(text);
            for m in c
                .sixup
                .as_mut()
                .unwrap()
                .packet(&data.0, vital)?
                .into_iter()
                .flatten()
            {
                c.message(vital, Reader(&m.0))?;
            }
            Ok(())
        };
        send(29, true, "before auth")?;
        send(11, true, "")?;
        send(29, false, "unreliable")?;
        send(29, true, "map;bad")?;
        send(29, true, "Sunny Side Up")?;
        send(29, true, "ctf1")?;
        send(30, true, "ctf1")?;
        assert_eq!(c.rcon.maps, BTreeSet::from(["Sunny Side Up".into()]));
        Ok(())
    }

    #[test]
    fn command_list_is_scoped_to_remote_session() -> Result<()> {
        let mut rcon = Rcon::default();
        let data = Message::default()
            .string("status")
            .string("Show players")
            .string("");
        rcon.receive(25, Reader(&data.0))?;
        assert!(rcon.commands.is_empty());
        rcon.receive(10, Reader(&[1, 1]))?;
        rcon.receive(25, Reader(&data.0))?;
        assert_eq!(rcon.commands["status"].0, "Show players");
        rcon.receive(26, Reader(&data.0))?;
        assert!(rcon.commands.is_empty());
        rcon.receive(25, Reader(&data.0))?;
        let list = Message::default()
            .string("Tutorial")
            .string("Sunny Side Up")
            .string("bad;command");
        rcon.group(MAP_START, Reader(&[3]))?;
        rcon.group(MAP_ADD, Reader(&list.0))?;
        assert_eq!(rcon.maps.len(), 2);
        rcon.group(MAP_END, Reader(&[]))?;
        assert!(rcon.expected_maps.is_none());
        rcon.receive(10, Reader(&[0]))?;
        rcon.group(MAP_ADD, Reader(&list.0))?;
        assert!(rcon.maps.is_empty());
        assert!(!rcon.authenticated && rcon.commands.is_empty());
        Ok(())
    }
}
