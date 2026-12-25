//! Parse a complete local layout before replacing the live controls.
use super::{Action, Behavior, Color, Context, Control, vec2};
use anyhow::{Context as _, Result, bail, ensure};
use serde_json::Value;
use std::{fs, path::Path, sync::LazyLock};

pub(super) const DEFAULT: &str = include_str!("../../../assets/touch_controls.json");
pub(super) static BUNDLED: LazyLock<Layout> =
    LazyLock::new(|| Layout::parse(DEFAULT).expect("bundled touch layout"));
const MAX_FILE: u64 = 256 * 1024;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Mode {
    Off,
    Selected,
    Aim,
    Relative,
    Fire,
    Hook,
}
impl Mode {
    fn parse(v: &Value) -> Result<Self> {
        if let Some(b) = v.as_bool() {
            return Ok(if b { Self::Selected } else { Self::Off });
        }
        Ok(match v.as_str() {
            Some("disabled") => Self::Off,
            Some("action") => Self::Selected,
            Some("aim") => Self::Aim,
            Some("aim-relative") => Self::Relative,
            Some("hook") => Self::Hook,
            Some("fire") => Self::Fire,
            _ => bail!("invalid direct-touch-ingame"),
        })
    }
    pub fn action(self, selected: Action) -> Option<Action> {
        match self {
            Self::Selected => Some(selected),
            Self::Fire => Some(Action::Fire),
            Self::Hook => Some(Action::Hook),
            _ => None,
        }
    }
}
pub(super) struct Layout {
    pub buttons: Vec<Control>,
    pub direct: Mode,
    pub pan: bool,
    pub colors: [Color; 2],
}
impl Layout {
    pub fn read(path: &Path) -> Result<Self> {
        let info = fs::metadata(path)?;
        ensure!(
            info.is_file() && info.len() <= MAX_FILE,
            "invalid touch layout file size"
        );
        Self::parse(&fs::read_to_string(path)?)
    }
    pub fn parse(raw: &str) -> Result<Self> {
        ensure!(
            raw.len() <= MAX_FILE as usize,
            "touch layout exceeds 256 KiB"
        );
        let data: Value = serde_json::from_str(raw)?;
        let direct = Mode::parse(&data["direct-touch-ingame"])?;
        let pan = match &data["direct-touch-spectate"] {
            Value::Bool(b) => *b,
            v if v == "aim" => true,
            v if v == "disabled" => false,
            _ => bail!("invalid direct-touch-spectate"),
        };
        let list = data["touch-buttons"]
            .as_array()
            .context("missing touch-buttons")?;
        ensure!(list.len() <= 256, "too many touch buttons");
        let buttons = list
            .iter()
            .enumerate()
            .map(|(i, b)| button(b).with_context(|| format!("touch button {}", i + 1)))
            .collect::<Result<Vec<_>>>()?;
        let colors = [
            color(data.get("background-color-inactive"), "00000040")?,
            color(data.get("background-color-active"), "33333340")?,
        ];
        Ok(Self {
            buttons,
            direct,
            pan,
            colors,
        })
    }
    pub fn mode(&self, ctx: Context) -> Mode {
        if ctx.ingame {
            self.direct
        } else if self.pan {
            Mode::Aim
        } else {
            Mode::Off
        }
    }
}
fn color(value: Option<&Value>, default: &str) -> Result<Color> {
    let v = match value {
        Some(v) => v.as_str().context("invalid touch color")?,
        None => default,
    };
    let v = v.strip_prefix('#').unwrap_or(v);
    ensure!(
        matches!(v.len(), 6 | 8) && v.bytes().all(|b| b.is_ascii_hexdigit()),
        "expected RRGGBB or RRGGBBAA"
    );
    let n = u32::from_str_radix(v, 16)?;
    Ok(if v.len() == 6 {
        Color::from_hex(n)
    } else {
        Color::from_hex(n >> 8).with_alpha((n & 255) as f32 / 255.)
    })
}
fn binding(v: &Value) -> Result<(String, Action)> {
    let label = v["label"].as_str().context("missing label")?;
    ensure!(label.len() <= 256, "label too long");
    let cmd = v["command"].as_str().context("missing command")?;
    ensure!(cmd.len() <= 512, "command too long");
    Ok((label.to_owned(), Action::parse(cmd)?))
}
fn button(b: &Value) -> Result<Control> {
    let unit = |key: &str, lo, hi| {
        b[key]
            .as_i64()
            .filter(|n| (lo..=hi).contains(n))
            .with_context(|| format!("invalid {key}"))
    };
    let w = unit("w", 50000, 500000)?;
    let h = unit("h", 50000, 500000)?;
    let x = unit("x", 0, 1000000 - w)?;
    let y = unit("y", 0, 1000000 - h)?;
    let circle = match b["shape"].as_str() {
        Some("rect") => false,
        Some("circle") => true,
        _ => bail!("invalid shape"),
    };
    let mut visible = Vec::new();
    for entry in b["visibilities"]
        .as_array()
        .context("missing visibilities")?
    {
        let rule = entry.as_str().context("invalid visibility")?;
        let key = rule.strip_prefix('-').unwrap_or(rule);
        ensure!(
            matches!(
                key,
                "ingame"
                    | "zoom-allowed"
                    | "vote-active"
                    | "dummy-allowed"
                    | "dummy-connected"
                    | "rcon-authed"
                    | "demo-player"
                    | "extra-menu"
                    | "extra-menu-2"
                    | "extra-menu-3"
                    | "extra-menu-4"
                    | "extra-menu-5"
            ),
            "unknown visibility {key}"
        );
        ensure!(
            !visible
                .iter()
                .any(|v: &String| v.trim_start_matches('-') == key),
            "duplicate visibility"
        );
        visible.push(rule.to_owned());
    }
    let v = &b["behavior"];
    let mut label = String::new();
    let kind = match v["type"].as_str() {
        Some("bind") => {
            let (name, action) = binding(v)?;
            label = name;
            Behavior::Bind(action)
        }
        Some("bind-toggle") => {
            let entries = v["commands"].as_array().context("missing commands")?;
            ensure!(
                (2..=32).contains(&entries.len()),
                "expected 2 to 32 commands"
            );
            Behavior::Toggle(entries.iter().map(binding).collect::<Result<_>>()?)
        }
        Some("predefined") => match v["id"].as_str() {
            Some("extra-menu") => {
                let n = match v.get("number") {
                    Some(n) => n
                        .as_u64()
                        .filter(|v| (1..=5).contains(v))
                        .context("invalid extra menu")?,
                    None => 1,
                };
                Behavior::Extra(1 << (n - 1))
            }
            Some("ingame-menu") => Behavior::Menu,
            Some("swap-action") => Behavior::Swap,
            Some("use-action") => Behavior::Use,
            Some("emoticon") => Behavior::Bind(Action::Emote),
            Some("spectate") => Behavior::Bind(Action::SpecMenu),
            Some("joystick-action") => Behavior::Stick(Mode::Selected),
            Some("joystick-aim") => Behavior::Stick(Mode::Aim),
            Some("joystick-aim-relative") => Behavior::Stick(Mode::Relative),
            Some("joystick-fire") => Behavior::Stick(Mode::Fire),
            Some("joystick-hook") => Behavior::Stick(Mode::Hook),
            _ => bail!("unknown predefined behavior"),
        },
        _ => bail!("invalid behavior type"),
    };
    Ok(Control {
        origin: vec2(x as f32, y as f32) / 1e6,
        size: vec2(w as f32, h as f32) / 1e6,
        circle,
        kind,
        label,
        localized: v["label-type"] == "localized",
        visible,
    })
}
