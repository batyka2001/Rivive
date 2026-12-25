use super::*;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) const COMMAND: Uuid = uuid!("90778f65-1b8f-322a-9713-cf741aa44a05");
pub(crate) const REMOVE: Uuid = uuid!("eb2e77ce-e9a2-35aa-94be-235f523ac1aa");
const GROUP: Uuid = uuid!("9e220138-d393-3cb0-90f1-e587c00ab1d0");

const GROUP_END: Uuid = uuid!("054125d8-0062-3891-840b-47462285a01f");

type Commands = BTreeMap<String, (String, String)>;

#[derive(Debug)]
pub struct ChatLine {
    pub sender: i32,
    pub count: u32,
    pub name: String,
    pub clan: String,
    pub channel: i32,
    pub highlighted: bool,
    pub server: bool,
    pub outside_team: bool,
    pub received: Instant,
    text: String,
}
impl std::ops::Deref for ChatLine {
    type Target = str;
    fn deref(&self) -> &str {
        &self.text
    }
}

#[derive(Default)]
pub struct Chat {
    pub commands: Commands,
    pending_commands: Option<Commands>,
    ignored: BTreeSet<String>,
    // Slot-based menu choices expire when the player leaves. Console
    // ignores are name based and stay in force until disconnect.
    slots: BTreeMap<i32, (bool, bool)>,
    friends_only: Option<crate::Contacts>,
    hide_system: bool,
    team_only: bool,
    muted_sounds: [bool; 4],
}

fn mentions(text: &str, name: &str) -> bool {
    if name.is_empty() {
        return false;
    }
    let text = text.to_lowercase();
    let name = name.to_lowercase();
    text.match_indices(&name).any(|(i, hit)| {
        (i == 0 || text[..i].ends_with(' '))
            && text[i + hit.len()..]
                .chars()
                .next()
                .is_none_or(|c| " .!,:?".contains(c))
    })
}

impl Chat {
    pub fn set_sounds(&mut self, server: bool, chat: bool, team: bool, highlight: bool) {
        self.muted_sounds = [!server, !chat, !team, !highlight];
    }
    fn sound_id(&self, channel: i32, server: bool, highlight: bool) -> Option<i32> {
        if channel == 2 {
            return None;
        }
        let (index, id) = if server {
            (0, 32)
        } else if highlight {
            (3, 34)
        } else if channel == 1 {
            (2, 33)
        } else {
            (1, 33)
        };
        (!self.muted_sounds[index]).then_some(id)
    }
    pub fn set_visibility(
        &mut self,
        friends: Option<&crate::Contacts>,
        show_system: bool,
        team_only: bool,
    ) {
        self.friends_only = friends.cloned();
        self.hide_system = !show_system;
        self.team_only = team_only;
    }
    pub fn show_emoticon(&self, s: &Snapshot, id: i32) -> bool {
        s.local_id() == Some(id)
            || (!self.slot_mutes(id).1
                && self
                    .friends_only
                    .as_ref()
                    .is_none_or(|f| f.contains(&s.name(id), &s.clan(id))))
    }
    pub fn slot_mutes(&self, id: i32) -> (bool, bool) {
        self.slots.get(&id).copied().unwrap_or_default()
    }
    pub fn set_slot_mutes(&mut self, id: i32, chat: bool, emoticons: bool) {
        if !(0..128).contains(&id) {
            return;
        }
        if chat || emoticons {
            self.slots.insert(id, (chat, emoticons));
        } else {
            self.slots.remove(&id);
        }
    }
    pub(super) fn retain_players(&mut self, s: &Snapshot) {
        self.slots
            .retain(|&id, _| s.get(crate::snapshot::PLAYER_INFO, id).is_some());
    }
    pub(super) fn clear_slots(&mut self) {
        self.slots.clear();
    }
    pub fn ignored(&self) -> impl Iterator<Item = &str> {
        self.ignored.iter().map(String::as_str)
    }
    pub fn ignore(&mut self, name: &str, enabled: bool) -> Result<()> {
        ensure!(!name.is_empty() && name.len() <= 15, "invalid player name");
        if enabled {
            ensure!(self.ignored.len() < 256, "ignore list full");
            self.ignored.insert(name.to_owned());
        } else {
            self.ignored.remove(name);
        }
        Ok(())
    }
    pub fn receiving_commands(&self) -> bool {
        self.pending_commands.is_some()
    }
    pub(super) fn clear_commands(&mut self) {
        self.commands.clear();
        self.pending_commands = None;
    }
    // DDNet brackets a refresh with two UUID messages, even when the entries
    // are native 0.7 messages. Vanilla servers can send standalone changes.
    pub(super) fn command(&mut self, kind: Uuid, mut r: Reader<'_>) {
        match kind {
            GROUP if r.0.is_empty() => self.pending_commands = Some(Commands::new()),
            GROUP_END if r.0.is_empty() => {
                if let Some(commands) = self.pending_commands.take() {
                    self.commands = commands;
                }
            }
            REMOVE => {
                if let Ok(name) = r.string() {
                    self.pending_commands
                        .as_mut()
                        .unwrap_or(&mut self.commands)
                        .remove(name);
                }
            }
            COMMAND => {
                let (Ok(name), Ok(args), Ok(help)) = (r.string(), r.string(), r.string()) else {
                    return;
                };
                let commands = self.pending_commands.as_mut().unwrap_or(&mut self.commands);
                if (commands.len() < 1024 || commands.contains_key(name))
                    && (1..=64).contains(&name.len())
                    && name
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || "_-".contains(c))
                {
                    commands.insert(name.into(), (args.into(), help.into()));
                }
            }
            _ => {}
        }
    }
}

// DDNet uses an empty fake client and "Name: message" when translating
// chat into a smaller ID space (IServer::SendPackMsgTranslateChat). Resolve
// only an unambiguous roster entry, never a name supplied by a regular tee.
fn translated_sender<'a>(snapshot: &Snapshot, from: i32, text: &'a str) -> Option<(i32, &'a str)> {
    if !matches!(from, 15 | 63 | 127) || snapshot.name(from) != " " {
        return None;
    }
    let mut candidates = snapshot
        .objects(crate::snapshot::PLAYER_INFO)
        .filter_map(|(id, _)| {
            let name = snapshot.name(id);
            if name.trim().is_empty() {
                return None;
            }
            let body = text.strip_prefix(&name)?.strip_prefix(": ")?;
            Some((id, body))
        });
    let sender = candidates.next()?;
    candidates.next().is_none().then_some(sender)
}

impl Client {
    pub fn inherit_slot_mutes(&mut self, source: &Self) {
        let (Some(a), Some(b)) = (source.snapshot(), self.history.latest()) else {
            return;
        };
        for (&id, &flags) in &source.chat.slots {
            if a.get(crate::snapshot::CLIENT_INFO, id).is_some()
                && b.get(crate::snapshot::CLIENT_INFO, id).is_some()
                && a.name(id) == b.name(id)
                && a.clan(id) == b.clan(id)
            {
                self.chat.slots.insert(id, flags);
            }
        }
    }
    fn push_chat(&mut self, line: ChatLine) {
        if let Some(last) = self.messages.back_mut()
            && last.sender == line.sender
            && last.channel == line.channel
            && last.text == line.text
            && last.clan == line.clan
        {
            last.count = last.count.saturating_add(1);
            last.received = line.received;
            return;
        }
        if self.messages.len() >= 128 {
            self.messages.pop_front();
        }
        self.messages.push_back(line);
    }
    pub fn echo(&mut self, text: &str) {
        self.push_chat(ChatLine {
            sender: -2,
            count: 1,
            name: String::new(),
            clan: String::new(),
            channel: 0,
            server: false,
            outside_team: false,
            highlighted: false,
            received: self.event_time(),
            text: text.to_owned(),
        });
    }
    pub fn set_foes(&mut self, foes: crate::Contacts) {
        self.config.foes = foes;
    }
    pub(super) fn chat_message(&mut self, mut r: Reader<'_>) -> Result<()> {
        let (channel, from, text) = (r.int()?, r.int()?, r.string()?);
        if from == -1
            && let Some(s) = self.history.latest()
        {
            self.stats.capture(s, text);
            if let Some(id) = s.local_id()
                && self.race_recording()
                && let Some(time) = race_demo::finish_time(text, &s.name(id))
            {
                self.race_rec.finish(s.tick, time);
            }
        }
        if !(-1..128).contains(&from) || !(-2..=3).contains(&channel) || text.trim().is_empty() {
            return Ok(());
        }
        let server = from == -1;
        if server {
            self.legacy_save(text);
        }
        let s = self.snapshot();
        let (from, text) = s
            .and_then(|snap| translated_sender(snap, from, text))
            .unwrap_or((from, text));
        let name = if server {
            "***".into()
        } else {
            s.map_or_else(|| format!("#{from}"), |s| s.name(from))
        };
        let clan = if server {
            String::new()
        } else {
            s.map_or_else(String::new, |s| s.clan(from))
        };
        let other = !server && s.and_then(Snapshot::local_id) != Some(from);
        if server && self.chat.hide_system {
            return Ok(());
        }
        if !server && channel != 2 {
            let blocked = other
                && (self.chat.slot_mutes(from).0
                    || self.config.foes.player(&name, &clan)
                    || self
                        .chat
                        .friends_only
                        .as_ref()
                        .is_some_and(|friends| !friends.contains(&name, &clan)));
            if blocked || self.chat.ignored.contains(&name) {
                return Ok(());
            }
        }
        let highlighted = channel == 3
            || (channel != 2
                && s.is_some_and(|s| {
                    s.local_id()
                        .is_some_and(|id| id != from && mentions(text, &s.name(id)))
                }));
        let outside_team = !server
            && channel != 2
            && s.and_then(|s| s.local_id())
                .and_then(|id| self.race_team(id))
                .is_some_and(|team| team != 0)
            && self.other_team(from);
        if self.chat.team_only && outside_team {
            return Ok(());
        }
        if let Some(id) = self.chat.sound_id(channel, server, highlighted) {
            self.sound(SoundEvent::global(id));
        }
        let prefix = match channel {
            1 => "[Team] ",
            2 => "[→] ",
            3 => "[←] ",
            _ => "",
        };
        for line in text.lines().take(8).filter(|l| !l.is_empty()) {
            self.push_chat(ChatLine {
                sender: from,
                count: 1,
                name: name.clone(),
                clan: clan.clone(),
                channel,
                server,
                outside_team,
                highlighted,
                received: self.event_time(),
                text: if name == " " {
                    format!("{prefix}{line}")
                } else {
                    format!("{prefix}{name}: {line}")
                },
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slot_choices_do_not_follow_a_reused_id() -> Result<()> {
        let mut chat = Chat::default();
        chat.ignore("Name", true)?;
        chat.set_slot_mutes(5, true, true);
        chat.set_slot_mutes(128, true, true);
        assert_eq!(chat.slot_mutes(5), (true, true));
        assert_eq!(chat.slot_mutes(128), (false, false));
        chat.retain_players(&Snapshot::default());
        assert_eq!(chat.slot_mutes(5), (false, false));
        assert_eq!(chat.ignored().collect::<Vec<_>>(), ["Name"]);
        Ok(())
    }
    #[test]
    fn translated_chat_requires_a_unique_real_player() {
        let mut s = Snapshot::default();
        let player = |s: &mut Snapshot, id: i32, name: &str| {
            let mut info = vec![0x80808080u32 as i32; 17];
            for (i, b) in name.bytes().enumerate() {
                info[i / 4] ^= i32::from(b) << (24 - 8 * (i % 4));
            }
            s.items
                .insert((crate::snapshot::CLIENT_INFO << 16) | id, info);
            s.items.insert(
                (crate::snapshot::PLAYER_INFO << 16) | id,
                vec![0, id, 0, 0, 0],
            );
        };
        player(&mut s, 63, " ");
        player(&mut s, 4, "Player");
        assert_eq!(translated_sender(&s, 63, "Player: msg"), Some((4, "msg")));
        assert_eq!(translated_sender(&s, 63, "Other: msg"), None);
        assert_eq!(translated_sender(&s, 4, "Player: msg"), None);
        player(&mut s, 6, "Player: X");
        assert_eq!(translated_sender(&s, 63, "Player: X: msg"), None);
    }
    #[test]
    fn highlight_whole_names_only() {
        assert!(mentions("one Никита 2: привет!", "никита 2"));
        assert!(!mentions("болтик", "тик"));
        assert!(!mentions("коробка", "короб"));
        assert!(mentions("ещё Неон, Нео?", "нео"));
        assert!(!mentions("привет", ""));
    }
    #[test]
    fn command_lifecycle() {
        let mut c = Chat::default();
        for name in ["team", "pause"] {
            let bytes = format!("{name}\0?i\0Help\0");
            c.command(COMMAND, Reader(bytes.as_bytes()));
        }
        assert_eq!(c.commands.len(), 2);
        c.command(REMOVE, Reader(b"team\0"));
        assert_eq!(c.commands["pause"].0, "?i");
        c.command(GROUP, Reader(&[]));
        c.command(COMMAND, Reader(b"stale\0\0\0"));
        c.command(GROUP, Reader(&[]));
        c.command(COMMAND, Reader(b"team\0?i\0Join\0"));
        c.command(COMMAND, Reader(b"help\0\0\0"));
        c.command(REMOVE, Reader(b"help\0"));
        c.command(COMMAND, Reader(b"team\0broken"));
        c.command(GROUP_END, Reader(&[1]));
        assert!(c.receiving_commands());
        assert_eq!(c.commands["pause"].0, "?i");
        assert!(!c.commands.contains_key("team"));
        c.command(GROUP_END, Reader(&[]));
        c.command(GROUP_END, Reader(&[]));
        assert!(!c.receiving_commands());
        assert_eq!(c.commands.len(), 1);
        assert_eq!(c.commands["team"].1, "Join");
        c.command(GROUP, Reader(&[]));
        c.command(COMMAND, Reader(b"oldmap\0\0\0"));
        c.clear_commands();
        c.command(GROUP_END, Reader(&[]));
        assert!(c.commands.is_empty());
    }
}

#[test]
fn separate_sound_categories() {
    let mut chat = Chat::default();
    assert_eq!(chat.sound_id(1, false, false), Some(33));
    chat.set_sounds(false, true, false, true);
    assert_eq!(chat.sound_id(0, true, false), None);
    assert_eq!(chat.sound_id(0, false, false), Some(33));
    assert_eq!(chat.sound_id(1, false, false), None);
    assert_eq!(chat.sound_id(1, false, true), Some(34));
    assert_eq!(chat.sound_id(2, false, false), None);
    chat.set_sounds(true, false, true, false);
    assert_eq!(chat.sound_id(0, true, false), Some(32));
    assert_eq!(chat.sound_id(0, false, false), None);
    assert_eq!(chat.sound_id(1, false, false), Some(33));
    assert_eq!(chat.sound_id(3, false, true), None);
}
