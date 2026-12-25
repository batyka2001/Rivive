//! Gameplay bindings use physical keys. Text editing and menus keep their own shortcuts.
use super::settings_bind::Setting as ConfigSetting;
use anyhow::{Result, bail, ensure};
use serde_json::Value;
use std::collections::HashMap;
use winit::{event::MouseButton, keyboard::KeyCode};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Button {
    Key(KeyCode),
    Pad(u8),
    Mouse(MouseButton),
    WheelUp,
    WheelDown,
}
use Button::{Key, Mouse, WheelDown, WheelUp};
use KeyCode::*;

const KEYS: &[(&str, Button)] = &[
    ("a", Key(KeyA)),
    ("b", Key(KeyB)),
    ("c", Key(KeyC)),
    ("d", Key(KeyD)),
    ("e", Key(KeyE)),
    ("f", Key(KeyF)),
    ("g", Key(KeyG)),
    ("h", Key(KeyH)),
    ("i", Key(KeyI)),
    ("j", Key(KeyJ)),
    ("k", Key(KeyK)),
    ("l", Key(KeyL)),
    ("m", Key(KeyM)),
    ("n", Key(KeyN)),
    ("o", Key(KeyO)),
    ("p", Key(KeyP)),
    ("q", Key(KeyQ)),
    ("r", Key(KeyR)),
    ("s", Key(KeyS)),
    ("t", Key(KeyT)),
    ("u", Key(KeyU)),
    ("v", Key(KeyV)),
    ("w", Key(KeyW)),
    ("x", Key(KeyX)),
    ("y", Key(KeyY)),
    ("z", Key(KeyZ)),
    ("0", Key(Digit0)),
    ("1", Key(Digit1)),
    ("2", Key(Digit2)),
    ("3", Key(Digit3)),
    ("4", Key(Digit4)),
    ("5", Key(Digit5)),
    ("6", Key(Digit6)),
    ("7", Key(Digit7)),
    ("8", Key(Digit8)),
    ("9", Key(Digit9)),
    ("f2", Key(F2)),
    ("f3", Key(F3)),
    ("f4", Key(F4)),
    ("f5", Key(F5)),
    ("f6", Key(F6)),
    ("f7", Key(F7)),
    ("f9", Key(F9)),
    ("f12", Key(F12)),
    ("printscreen", Key(PrintScreen)),
    ("left", Key(ArrowLeft)),
    ("right", Key(ArrowRight)),
    ("up", Key(ArrowUp)),
    ("down", Key(ArrowDown)),
    ("tab", Key(Tab)),
    ("space", Key(Space)),
    ("return", Key(Enter)),
    ("kp_enter", Key(NumpadEnter)),
    ("minus", Key(Minus)),
    ("equals", Key(Equal)),
    ("leftbracket", Key(BracketLeft)),
    ("rightbracket", Key(BracketRight)),
    ("slash", Key(Slash)),
    ("backslash", Key(Backslash)),
    ("comma", Key(Comma)),
    ("period", Key(Period)),
    ("semicolon", Key(Semicolon)),
    ("apostrophe", Key(Quote)),
    ("grave", Key(Backquote)),
    ("capslock", Key(CapsLock)),
    ("lshift", Key(ShiftLeft)),
    ("rshift", Key(ShiftRight)),
    ("lctrl", Key(ControlLeft)),
    ("rctrl", Key(ControlRight)),
    ("lgui", Key(SuperLeft)),
    ("rgui", Key(SuperRight)),
    ("home", Key(Home)),
    ("end", Key(End)),
    ("delete", Key(Delete)),
    ("insert", Key(Insert)),
    ("backspace", Key(Backspace)),
    ("kp_0", Key(Numpad0)),
    ("kp_1", Key(Numpad1)),
    ("kp_2", Key(Numpad2)),
    ("kp_3", Key(Numpad3)),
    ("kp_4", Key(Numpad4)),
    ("kp_5", Key(Numpad5)),
    ("kp_6", Key(Numpad6)),
    ("kp_7", Key(Numpad7)),
    ("kp_8", Key(Numpad8)),
    ("kp_9", Key(Numpad9)),
    ("kp_plus", Key(NumpadAdd)),
    ("kp_minus", Key(NumpadSubtract)),
    ("kp_multiply", Key(NumpadMultiply)),
    ("kp_divide", Key(NumpadDivide)),
    ("kp_period", Key(NumpadDecimal)),
    ("lalt", Key(AltLeft)),
    ("ralt", Key(AltRight)),
    ("mouse1", Mouse(MouseButton::Left)),
    ("mouse2", Mouse(MouseButton::Right)),
    ("mouse3", Mouse(MouseButton::Middle)),
    ("mouse4", Mouse(MouseButton::Back)),
    ("mouse5", Mouse(MouseButton::Forward)),
    ("mousewheelup", WheelUp),
    ("mousewheeldown", WheelDown),
    ("joystick0", Button::Pad(0)),
    ("joystick1", Button::Pad(1)),
    ("joystick2", Button::Pad(2)),
    ("joystick3", Button::Pad(3)),
    ("joystick4", Button::Pad(4)),
    ("joystick5", Button::Pad(5)),
    ("joystick6", Button::Pad(6)),
    ("joystick7", Button::Pad(7)),
    ("joystick8", Button::Pad(8)),
    ("joystick9", Button::Pad(9)),
    ("joystick10", Button::Pad(10)),
    ("joystick11", Button::Pad(11)),
    ("joystick12", Button::Pad(12)),
    ("joystick13", Button::Pad(13)),
    ("joystick14", Button::Pad(14)),
    ("joystick15", Button::Pad(15)),
    ("joystick16", Button::Pad(16)),
    ("joystick17", Button::Pad(17)),
    ("joystick18", Button::Pad(18)),
    ("joystick19", Button::Pad(19)),
    ("joystick20", Button::Pad(20)),
    ("joystick21", Button::Pad(21)),
    ("joystick22", Button::Pad(22)),
    ("joystick23", Button::Pad(23)),
    ("joy_hat0_up", Button::Pad(24)),
    ("joy_hat0_down", Button::Pad(25)),
    ("joy_hat0_left", Button::Pad(26)),
    ("joy_hat0_right", Button::Pad(27)),
    ("joy_hat1_up", Button::Pad(28)),
    ("joy_hat1_down", Button::Pad(29)),
    ("joy_hat1_left", Button::Pad(30)),
    ("joy_hat1_right", Button::Pad(31)),
    ("joy_axis0_left", Button::Pad(32)),
    ("joy_axis0_right", Button::Pad(33)),
    ("joy_axis1_left", Button::Pad(34)),
    ("joy_axis1_right", Button::Pad(35)),
    ("joy_axis2_left", Button::Pad(36)),
    ("joy_axis2_right", Button::Pad(37)),
    ("joy_axis3_left", Button::Pad(38)),
    ("joy_axis3_right", Button::Pad(39)),
    ("joy_axis4_left", Button::Pad(40)),
    ("joy_axis4_right", Button::Pad(41)),
    ("joy_axis5_left", Button::Pad(42)),
    ("joy_axis5_right", Button::Pad(43)),
    ("joy_axis6_left", Button::Pad(44)),
    ("joy_axis6_right", Button::Pad(45)),
    ("joy_axis7_left", Button::Pad(46)),
    ("joy_axis7_right", Button::Pad(47)),
    ("joy_axis8_left", Button::Pad(48)),
    ("joy_axis8_right", Button::Pad(49)),
    ("joy_axis9_left", Button::Pad(50)),
    ("joy_axis9_right", Button::Pad(51)),
    ("joy_axis10_left", Button::Pad(52)),
    ("joy_axis10_right", Button::Pad(53)),
    ("joy_axis11_left", Button::Pad(54)),
    ("joy_axis11_right", Button::Pad(55)),
];

pub(super) fn translated_key(s: &str) -> Option<KeyCode> {
    let name = match s {
        "-" => "minus",
        "=" => "equals",
        "[" => "leftbracket",
        "]" => "rightbracket",
        "/" => "slash",
        "\\" => "backslash",
        "," => "comma",
        "." => "period",
        ";" => "semicolon",
        "'" => "apostrophe",
        "`" => "grave",
        s if s.len() == 1 && s.as_bytes()[0].is_ascii_alphanumeric() => s,
        _ => return None,
    };
    match button(name).ok()? {
        Key(code) => Some(code),
        _ => None,
    }
}

fn button(name: &str) -> Result<Button> {
    KEYS.iter()
        .find(|(k, _)| name.eq_ignore_ascii_case(k))
        .map(|(_, b)| *b)
        .ok_or_else(|| anyhow::anyhow!("Unknown or reserved key '{name}'"))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    Left,
    Right,
    Jump,
    Fire,
    Hook,
    Preview,
    Emote,
    Statboard,
    Scoreboard,
    ScoreCursor,
    Weapon(i32),
    Previous,
    Next,
    Chat,
    TeamChat,
    Kill,
    Ready,
    Yes,
    No,
    Spectate,
    SpecMenu,
    SpecNext,
    SpecPrevious,
    SpecClosest,
    SpecAuto,
    SpecPlayer(i32),
    SpecGroup(i32),
    SpecLock,
    Dummy,
    DummyConnect,
    DummyDisconnect,
    DummyReset,
    Teleport,
    TeleportPartner,
    Swap,
    Copy,
    Hammer,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    ZoomValue(String, String),
    Mute,
    Louder,
    Quieter,
    SoundPanel,
    Voting,
    GhostMenu,
    Entities,
    Screenshot,
    SaveReplay,
    SensUp,
    SensDown,
    Setting(ConfigSetting),
    Say(String, bool),
    ChatDraft(String, bool),
    ShowChat,
    Echo(String),
    ClearChat,
    Icon(i32),
    SwitchTeam(i32),
}
use Action::*;

const ACTIONS: &[(Action, &str, &[Button])] = &[
    (Left, "+left", &[Key(KeyA), Key(ArrowLeft)]),
    (Right, "+right", &[Key(KeyD), Key(ArrowRight)]),
    (Jump, "+jump", &[Key(Space), Key(KeyW), Key(ArrowUp)]),
    (Hook, "+hook", &[Mouse(MouseButton::Right)]),
    (Fire, "+fire", &[Mouse(MouseButton::Left)]),
    (Preview, "+showhookcoll", &[Key(KeyS)]),
    (Emote, "+emote", &[Key(ShiftLeft), Key(KeyE)]),
    (Statboard, "+statboard", &[Key(KeyI)]),
    (Scoreboard, "+scoreboard", &[Key(Tab)]),
    (
        ScoreCursor,
        "toggle_scoreboard_cursor",
        &[Key(AltLeft), Mouse(MouseButton::Middle)],
    ),
    (Weapon(1), "+weapon1", &[Key(Digit1)]),
    (Weapon(2), "+weapon2", &[Key(Digit2)]),
    (Weapon(3), "+weapon3", &[Key(Digit3)]),
    (Weapon(4), "+weapon4", &[Key(Digit4)]),
    (Weapon(5), "+weapon5", &[Key(Digit5)]),
    (Previous, "+prevweapon", &[WheelUp]),
    (Next, "+nextweapon", &[WheelDown]),
    (Chat, "chat all", &[Key(KeyT), Key(Enter), Key(NumpadEnter)]),
    (TeamChat, "chat team", &[Key(KeyY)]),
    (ShowChat, "+show_chat", &[Key(KeyU)]),
    (ClearChat, "clear_chat", &[]),
    (Kill, "kill", &[Key(KeyK)]),
    (Ready, "ready_change", &[]),
    (Yes, "vote yes", &[Key(F3)]),
    (No, "vote no", &[Key(F4)]),
    (Spectate, "spectate", &[Key(F6)]),
    (
        SpecMenu,
        "+spectate",
        &[Key(ShiftRight), Mouse(MouseButton::Middle)],
    ),
    (SpecNext, "spectate_next", &[Key(ArrowRight)]),
    (SpecPrevious, "spectate_previous", &[Key(ArrowLeft)]),
    (SpecClosest, "spectate_closest", &[]),
    (SpecAuto, "spectate_multiview auto", &[]),
    (SpecLock, "spec_lock", &[Key(KeyF)]),
    (Dummy, "dummy_toggle", &[Key(F7)]),
    (DummyConnect, "dummy_connect", &[]),
    (DummyDisconnect, "dummy_disconnect", &[]),
    (DummyReset, "dummy_reset", &[]),
    (Teleport, "tp_to_cursor", &[]),
    (TeleportPartner, "tp_dummy_to_cursor", &[]),
    (Swap, "toggle cl_dummy 0 1", &[Key(KeyX)]),
    (Action::Copy, "toggle cl_dummy_copy_moves 0 1", &[Key(KeyC)]),
    (Hammer, "toggle cl_dummy_hammer 0 1", &[Key(KeyH)]),
    (ZoomIn, "zoom+", &[Key(Equal), Key(NumpadAdd)]),
    (ZoomOut, "zoom-", &[Key(Minus), Key(NumpadSubtract)]),
    (ZoomReset, "zoom", &[Key(Digit0), Key(NumpadMultiply)]),
    (Mute, "mute", &[Key(KeyM)]),
    (Louder, "volume+", &[Key(Period)]),
    (Quieter, "volume-", &[Key(Comma)]),
    (GhostMenu, "ghost_menu", &[Key(KeyG)]),
    (Voting, "vote_menu", &[Key(KeyV)]),
    (SoundPanel, "sound_settings", &[Key(F9)]),
    (Entities, "toggle cl_overlay_entities 0 100", &[Key(F5)]),
    (Screenshot, "screenshot", &[Key(PrintScreen)]),
    (SaveReplay, "save_replay", &[Key(F12)]),
    (SensUp, "sens+", &[Key(BracketRight)]),
    (SensDown, "sens-", &[Key(BracketLeft)]),
];

pub(super) fn parse_team(arg: &str) -> Result<i32> {
    Ok(match arg.trim() {
        "red" | "0" => 0,
        "blue" | "1" => 1,
        "spec" | "spectators" | "-1" => -1,
        _ => bail!("team <red|blue|spec|0|1|-1>"),
    })
}

impl Action {
    pub(super) fn parse(command: &str) -> Result<Self> {
        let cmd = unquote(command);
        if let Some((action, _, _)) = ACTIONS
            .iter()
            .find(|(_, name, _)| cmd.eq_ignore_ascii_case(name))
        {
            return Ok(action.clone());
        }
        if let Some(setting) = ConfigSetting::parse(cmd)? {
            return Ok(Setting(setting));
        }
        for prefix in ["say ", "say_team ", "chat all ", "chat team ", "echo "] {
            if let Some(arg) = cmd.strip_prefix(prefix) {
                let message = chat_text(arg)?;
                return Ok(match prefix {
                    "chat all " | "chat team " => ChatDraft(message, prefix == "chat team "),
                    "echo " => Echo(message),
                    _ => Say(message, prefix == "say_team "),
                });
            }
        }
        if let Some(id) = cmd.strip_prefix("emote ") {
            let id = id.trim().parse()?;
            ensure!((0..16).contains(&id), "emote 0..15");
            return Ok(Icon(id));
        }
        if let Some((kind, value)) = cmd.split_once(' ')
            && matches!(kind, "zoom" | "zoom+" | "zoom-")
        {
            super::camera::target(1., &Default::default(), kind, value.trim())?;
            return Ok(ZoomValue(kind.into(), value.trim().into()));
        }
        if let Some((kind, arg)) = cmd.split_once(' ')
            && matches!(kind, "spectate" | "spectate_multiview")
        {
            if kind == "spectate" {
                return Ok(SpecPlayer(super::spectator::parse_target(arg)?));
            }
            let id = arg.trim().parse()?;
            ensure!((-1..128).contains(&id), "invalid spectator id");
            return Ok(SpecGroup(id));
        }
        if let Some(id) = cmd.strip_prefix("team ") {
            return Ok(SwitchTeam(parse_team(id)?));
        }
        bail!("Unknown action '{cmd}'")
    }
    pub fn command(&self) -> String {
        if let Setting(setting) = self {
            return setting.command();
        }
        match self {
            Say(message, team) => {
                return format!(
                    "{} {}",
                    if *team { "say_team" } else { "say" },
                    quote(message)
                );
            }
            ZoomValue(cmd, value) => return format!("{cmd} {value}"),
            SpecPlayer(id) => return super::spectator::target_command(*id),
            SpecGroup(id) => return format!("spectate_multiview {id}"),
            Echo(text) => return format!("echo {}", quote(text)),
            Icon(id) => return format!("emote {id}"),
            SwitchTeam(id) => return format!("team {id}"),
            ChatDraft(message, team) => {
                return format!(
                    "chat {} {}",
                    if *team { "team" } else { "all" },
                    quote(message)
                );
            }
            _ => {}
        }
        ACTIONS.iter().find(|(a, _, _)| a == self).unwrap().1.into()
    }
}

fn quote(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}
pub(super) fn decode_argument(arg: &str) -> String {
    let inner = unquote(arg);
    let mut chars = inner.chars().peekable();
    let mut out = String::new();
    while let Some(c) = chars.next() {
        if c == '\\' && inner.len() != arg.trim().len() && matches!(chars.peek(), Some('\\' | '"'))
        {
            out.push(chars.next().unwrap());
        } else {
            out.push(c)
        }
    }
    out
}
pub fn chat_text(arg: &str) -> Result<String> {
    let out = decode_argument(arg);
    ensure!(
        !out.is_empty() && out.len() <= 255 && !out.chars().any(char::is_control),
        "Invalid chat message"
    );
    Ok(out)
}

pub fn unquote(value: &str) -> &str {
    let v = value.trim();
    v.strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .unwrap_or(v)
}

pub fn actions() -> impl Iterator<Item = &'static str> {
    ACTIONS
        .iter()
        .map(|(_, name, _)| *name)
        .chain([
            "say", "say_team", "echo", "emote", "team", "toggle", "+toggle",
        ])
        .chain(super::settings_bind::names())
}

const MODIFIERS: [&str; 4] = ["shift", "ctrl", "alt", "gui"];
pub fn modifier(b: Button) -> u8 {
    match b {
        Key(ShiftLeft | ShiftRight) => 1,
        Key(ControlLeft | ControlRight) => 2,
        Key(AltLeft | AltRight) => 4,
        Key(SuperLeft | SuperRight) => 8,
        _ => 0,
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
struct Chord(Button, u8);
impl Chord {
    fn parse(name: &str) -> Result<Self> {
        let mut parts = name.rsplit('+');
        let key = button(parts.next().unwrap())?;
        let mut mask = 0;
        for part in parts {
            let Some(i) = MODIFIERS.iter().position(|v| part.eq_ignore_ascii_case(v)) else {
                bail!("unknown modifier '{part}'")
            };
            ensure!(mask & (1 << i) == 0, "repeated modifier");
            mask |= 1 << i;
        }
        ensure!(mask & modifier(key) == 0, "modifier matches primary key");
        ensure!(
            !(key == Key(F9) && mask & 2 != 0),
            "Ctrl+F9 opens HUD settings"
        );
        Ok(Self(key, mask))
    }
    fn name(self) -> String {
        let key = KEYS.iter().find(|(_, b)| *b == self.0).unwrap().0;
        MODIFIERS
            .iter()
            .enumerate()
            .filter_map(|(i, name)| (self.1 & (1 << i) != 0).then_some(*name))
            .chain([key])
            .collect::<Vec<_>>()
            .join("+")
    }
}

// Parse all actions before replacing a binding. Chat text inside quotes can
// contain a semicolon, and loading an old single-action binding stays valid.
fn sequence(line: &str) -> Result<Vec<Action>> {
    let line = unquote(line);
    ensure!(line.len() <= 1024, "binding too long");
    let mut actions = Vec::new();
    let mut quoted = false;
    let mut escaped = false;
    let mut start = 0;
    for (i, c) in line.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match c {
            '\\' if quoted => escaped = true,
            '"' => quoted = !quoted,
            ';' if !quoted => {
                actions.push(Action::parse(line[start..i].trim())?);
                start = i + 1;
            }
            _ => {}
        }
    }
    ensure!(!quoted, "missing closing quote");
    if !line[start..].trim().is_empty() {
        actions.push(Action::parse(line[start..].trim())?);
    }
    ensure!(
        !actions.is_empty() && actions.len() <= 16,
        "expected 1 to 16 actions"
    );
    Ok(actions)
}
fn commands(actions: &[Action]) -> String {
    actions
        .iter()
        .map(Action::command)
        .collect::<Vec<_>>()
        .join("; ")
}

pub struct Bindings(HashMap<Chord, Vec<Action>>);
impl Default for Bindings {
    fn default() -> Self {
        let mut map = HashMap::new();
        for (action, _, keys) in ACTIONS {
            for b in *keys {
                // Arrow keys move the local tee in play and cycle targets in spec.
                map.entry(Chord(*b, 0))
                    .or_insert_with(Vec::new)
                    .push(action.clone());
            }
        }
        map.insert(Chord(Key(KeyQ), 0), vec![Say("/spec".into(), false)]);
        map.insert(Chord(Key(Slash), 0), vec![ChatDraft("/".into(), false)]);
        Self(map)
    }
}
impl Bindings {
    pub fn key_name(b: Button, mask: u8) -> Result<String> {
        ensure!(KEYS.iter().any(|(_, key)| *key == b), "reserved key");
        let name = Chord(b, mask).name();
        Chord::parse(&name)?;
        Ok(name)
    }
    pub fn assigned(&self, action: &Action) -> Vec<String> {
        let mut keys = self
            .0
            .iter()
            .filter(|(_, a)| a.contains(action))
            .map(|(k, _)| k.name())
            .collect::<Vec<_>>();
        keys.sort();
        keys
    }
    pub fn remove_action(&mut self, action: &Action) {
        self.0.retain(|_, seq| {
            seq.retain(|a| a != action);
            !seq.is_empty()
        });
    }
    pub fn clear(&mut self) {
        self.0.clear();
    }
    pub fn resolve(&self, key: Button, mask: u8) -> u8 {
        let mask = mask & !modifier(key);
        // As in CBinds, Ctrl+Shift and GUI+Shift have no implicit fallback.
        if self.0.contains_key(&Chord(key, mask)) || matches!(mask, 3 | 9) {
            mask
        } else {
            0
        }
    }
    pub fn get(&self, key: Button, mask: u8) -> &[Action] {
        self.0.get(&Chord(key, mask)).map_or(&[], Vec::as_slice)
    }
    pub fn bind(&mut self, name: &str, command: &str) -> Result<()> {
        let b = Chord::parse(name)?;
        if unquote(command).is_empty() {
            self.0.remove(&b);
        } else {
            self.0.insert(b, sequence(command)?);
        }
        Ok(())
    }
    pub fn label(&self, action: Action, ru: bool) -> String {
        match KEYS
            .iter()
            .find(|(_, key)| self.get(*key, 0).contains(&action))
            .map(|(name, _)| *name)
        {
            Some("mouse1") => if ru { "ЛКМ" } else { "LMB" }.into(),
            Some("mouse2") => if ru { "ПКМ" } else { "RMB" }.into(),
            Some("mousewheelup") => "Wheel ↑".into(),
            Some("mousewheeldown") => "Wheel ↓".into(),
            Some(name) => name.to_ascii_uppercase(),
            None => self
                .0
                .iter()
                .filter(|(_, a)| a.contains(&action))
                .map(|(chord, _)| chord.name().to_ascii_uppercase())
                .min()
                .unwrap_or_else(|| "—".into()),
        }
    }
    pub fn describe(&self, name: &str) -> Result<String> {
        let chord = Chord::parse(name)?;
        let action = self
            .0
            .get(&chord)
            .map_or_else(|| "—".into(), |a| commands(a));
        Ok(format!("{name}  →  {action}"))
    }
    pub fn list(&self) -> impl Iterator<Item = String> {
        let mut list = self
            .0
            .iter()
            .map(|(k, a)| format!("{}  →  {}", k.name(), commands(a)))
            .collect::<Vec<_>>();
        list.sort();
        list.into_iter()
    }
    pub fn save(&self) -> Value {
        let base = Self::default();
        let mut entries = serde_json::Map::new();
        for chord in self.0.keys().chain(base.0.keys()) {
            if base.0.get(chord) != self.0.get(chord) {
                entries.insert(
                    chord.name(),
                    Value::String(commands(self.get(chord.0, chord.1))),
                );
            }
        }
        Value::Object(entries)
    }
    pub fn load(&mut self, data: &Value) {
        if let Some(map) = data.as_object() {
            for (key, value) in map {
                if let Some(command) = value.as_str() {
                    let _ = self.bind(key, command);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn team_commands_and_ready_binds() -> Result<()> {
        for (alias, team) in [("spec", -1), ("red", 0), ("blue", 1)] {
            let action = Action::parse(&format!("team {alias}"))?;
            assert_eq!(action, SwitchTeam(team));
            assert_eq!(Action::parse(&action.command())?, action);
        }
        assert!(Action::parse("team 2").is_err());
        assert_eq!(Action::parse("ready_change")?, Ready);
        Ok(())
    }
    #[test]
    fn quoted_chat_and_prefill_survive_restart() -> Result<()> {
        let mut b = Bindings::default();
        b.bind("j", r#"+show_chat; chat team "/w Синий ""#)?;
        b.bind("l", r#"echo "A; \"B\" \\ C"; emote 12; team -1"#)?;
        let saved = b.save();
        let mut loaded = Bindings::default();
        loaded.load(&saved);
        assert_eq!(
            loaded.get(Key(KeyJ), 0),
            &[ShowChat, ChatDraft("/w Синий ".into(), true)]
        );
        assert_eq!(
            loaded.get(Key(KeyL), 0),
            &[Echo(r#"A; "B" \ C"#.into()), Icon(12), SwitchTeam(-1)]
        );
        assert_eq!(loaded.save(), saved);
        for bad in ["emote -1", "emote 16", "team 2", "chat xyz nope"] {
            assert!(b.bind("j", bad).is_err());
        }
        Ok(())
    }
    #[test]
    fn chord_sequences_are_atomic_and_quotes_preserve_chat() -> Result<()> {
        let mut b = Bindings::default();
        b.bind(
            "ctrl+shift+mouse4",
            r#"+jump; +hook; say_team "hi; go"; toggle cl_showhud 0 1"#,
        )?;
        let m = Mouse(MouseButton::Back);
        assert!(b.get(m, 0).is_empty());
        assert_eq!(
            b.get(m, 3),
            &[
                Jump,
                Hook,
                Say("hi; go".into(), true),
                Setting(ConfigSetting::parse("toggle cl_showhud 0 1")?.unwrap())
            ]
        );
        let before = b.save();
        for line in [
            "+hook; unknown",
            "say_team \"unterminated",
            "snd_volume 101",
            "toggle cl_showhud 8 9",
            "+fire; bind q kill",
        ] {
            assert!(b.bind("shift+ctrl+mouse4", line).is_err());
        }
        assert!(b.bind("ctrl+ctrl+j", "+hook").is_err());
        assert_eq!(before, b.save());
        let mut copy = Bindings::default();
        copy.load(&before);
        assert_eq!(copy.0, b.0);
        copy.bind("shift+ctrl+mouse4", "")?;
        assert!(copy.get(m, 3).is_empty());
        Ok(())
    }
    #[test]
    fn overrides_round_trip_and_bad_entries_leave_defaults() -> Result<()> {
        let mut b = Bindings::default();
        assert_eq!(b.list().count(), b.0.len());
        assert_eq!(b.save(), serde_json::json!({}));
        b.bind("space", "")?;
        b.bind("MOUSE4", "\"+jump\"")?;
        b.bind("r", "say_team Привет!")?;
        b.bind("mouse2", "+fire")?;
        assert!(b.bind("mouse2", "invalid").is_err());
        assert!(b.bind("f1", "kill").is_err());
        let mut copy = Bindings::default();
        copy.load(&b.save());
        assert_eq!(b.0, copy.0);
        assert!(copy.get(Key(Space), 0).is_empty());
        assert_eq!(copy.get(Mouse(MouseButton::Back), 0), &[Jump]);
        assert_eq!(copy.get(Mouse(MouseButton::Right), 0), &[Fire]);
        Ok(())
    }
}
