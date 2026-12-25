use super::{
    ui::{INK, MINT, fit, text},
    *,
};
use std::collections::VecDeque;

pub(super) const NAMES: &[&str] = &["cl_chat_reset", "cl_chat_size", "cl_chat_width"];
pub struct Settings {
    pub reset: bool,
    size: u16,
    width: u16,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            reset: true,
            size: 60,
            width: 200,
        }
    }
}
impl Settings {
    pub fn field(&self, name: &str) -> Option<(i32, i32, i32)> {
        Some(match name {
            "cl_chat_reset" => (i32::from(self.reset), 0, 1),
            "cl_chat_size" => (i32::from(self.size), 10, 100),
            "cl_chat_width" => (i32::from(self.width), 140, 400),
            _ => return None,
        })
    }
    pub fn set(&mut self, name: &str, value: i32) -> Result<()> {
        let (_, min, max) = self.field(name).context("unknown chat setting")?;
        anyhow::ensure!((min..=max).contains(&value), "{name} {min}..{max}");
        let v = value as u16;
        match name {
            "cl_chat_reset" => self.reset = v != 0,
            "cl_chat_size" => {
                self.size = v;
                self.width = self.width.max((v * 5).div_ceil(2));
            }
            _ => {
                self.width = v;
                self.size = self.size.min(v * 2 / 5);
            }
        }
        Ok(())
    }
    pub fn command(&mut self, name: &str, arg: &str) -> Result<String> {
        if !arg.is_empty() {
            self.set(name, arg.parse()?)?;
        }
        let v = self.field(name).context("unknown chat setting")?.0;
        Ok(format!("{name}  {v}"))
    }
    pub fn load(&mut self, prefs: &serde_json::Value) {
        for &name in NAMES {
            if let Some(v) = prefs[name].as_u64() {
                let _ = self.command(name, &v.to_string());
            }
        }
    }
    pub fn save(&self, prefs: &mut serde_json::Value) {
        prefs["cl_chat_reset"] = u8::from(self.reset).into();
        prefs["cl_chat_size"] = self.size.into();
        prefs["cl_chat_width"] = self.width.into();
    }
}

struct Completion {
    choices: Vec<String>,
    index: usize,
    start: usize,
}

#[derive(Default)]
pub(super) struct Editor {
    history: VecDeque<String>,
    pub cancelled: String,
    draft: String,
    index: usize,
    cursor: usize,
    selected: bool,
    scroll: usize,
    completion: Option<Completion>,
}
impl Editor {
    pub fn begin(&mut self, prefill: &str, reset: bool) -> String {
        self.open();
        let saved = std::mem::take(&mut self.cancelled);
        let text = if !reset && prefill.is_empty() {
            saved
        } else {
            prefill.to_owned()
        };
        self.cursor = text.len();
        text
    }
    pub fn open(&mut self) {
        self.index = self.history.len();
        self.draft.clear();
        self.completion = None;
        self.scroll = 0;
        self.selected = false;
        self.cursor = 0;
    }
    pub fn remember(&mut self, line: &str) {
        if self.history.back().is_none_or(|last| last != line) {
            if self.history.len() >= 64 {
                self.history.pop_front();
            }
            self.history.push_back(line.into());
        }
    }
    fn recall(&mut self, line: &mut String, previous: bool) {
        if self.index == self.history.len() {
            self.draft.clone_from(line);
        }
        self.index = if previous {
            self.index.saturating_sub(1)
        } else {
            (self.index + 1).min(self.history.len())
        };
        line.clone_from(self.history.get(self.index).unwrap_or(&self.draft));
        self.cursor = line.len();
        self.selected = false;
        self.completion = None;
    }
    pub fn edit(&mut self, line: &mut String, keys: &Keys, c: &Client) {
        if keys.pressed(KeyCode::PageUp) || keys.wheel > 0. {
            self.scroll = (self.scroll + if keys.wheel > 0. { 3 } else { 10 })
                .min(c.messages.len().saturating_sub(1));
        }
        if keys.pressed(KeyCode::PageDown) || keys.wheel < 0. {
            self.scroll = self
                .scroll
                .saturating_sub(if keys.wheel < 0. { 3 } else { 10 });
        }
        if keys.pressed(KeyCode::ArrowUp) || keys.pressed(KeyCode::ArrowDown) {
            self.recall(line, keys.pressed(KeyCode::ArrowUp));
        }
        let before = self
            .completion
            .as_ref()
            .map(|_| (self.cursor, line.clone()));
        keys.edit_at(line, &mut self.cursor, 255, &mut self.selected);
        if before.is_some_and(|(cursor, text)| cursor != self.cursor || text != *line)
            || self.selected
        {
            self.completion = None;
        }
        if keys.pressed(KeyCode::Tab) {
            let reverse = keys.down(KeyCode::ShiftLeft) || keys.down(KeyCode::ShiftRight);
            let names = c
                .snapshot()
                .into_iter()
                .flat_map(|s| s.objects(PLAYER_INFO).map(|(id, _)| s.name(id)));
            self.complete(line, reverse, &c.chat, names);
        }
    }
    fn complete(
        &mut self,
        line: &mut String,
        reverse: bool,
        chat: &rivive::Chat,
        names: impl Iterator<Item = String>,
    ) {
        if let Some(c) = &mut self.completion {
            let n = c.choices.len();
            c.index = if reverse {
                (c.index + n - 1) % n
            } else {
                (c.index + 1) % n
            };
        } else {
            let start = line[..self.cursor].rfind(' ').map_or(0, |i| i + 1);
            let end = line[self.cursor..]
                .find(' ')
                .map_or(line.len(), |i| i + self.cursor);
            let prefix = line[start..self.cursor].to_lowercase();
            let command = start == 0 && prefix.starts_with('/');
            let mut choices = if command {
                chat.commands
                    .keys()
                    .filter(|n| n.starts_with(&prefix[1..]))
                    .map(|n| format!("/{n}"))
                    .collect::<Vec<_>>()
            } else {
                let mut v = names
                    .filter(|n| !n.is_empty() && n.to_lowercase().contains(&prefix))
                    .collect::<Vec<_>>();
                v.sort_by_key(|n| (!n.to_lowercase().starts_with(&prefix), n.to_lowercase()));
                v
            };
            let suffix = match (command, start == 0, end == line.len()) {
                (false, true, true) => ": ",
                (false, true, false) => ":",
                (_, _, true) => " ",
                _ => "",
            };
            for n in &mut choices {
                n.push_str(suffix);
            }
            choices.retain(|n| line.len() - (end - start) + n.len() <= 255);
            if choices.is_empty() {
                return;
            }
            self.cursor = end;
            self.selected = false;
            self.completion = Some(Completion {
                index: if reverse { choices.len() - 1 } else { 0 },
                choices,
                start,
            });
        }
        let c = self.completion.as_ref().unwrap();
        let choice = &c.choices[c.index];
        line.replace_range(c.start..self.cursor, choice);
        self.cursor = c.start + choice.len();
    }
}

pub(super) fn wrap(mut line: &str, limit: f32, width: impl Fn(&str) -> f32) -> Vec<&str> {
    let mut parts = Vec::new();
    while !line.is_empty() {
        let mut size = 0.;
        let mut space = 0;
        let mut end = line.len();
        for (i, c) in line.char_indices() {
            size += width(&line[i..i + c.len_utf8()]);
            if i > 0 && size > limit {
                end = if space > 0 { space } else { i };
                break;
            }
            if c == ' ' {
                space = i;
            }
        }
        parts.push(&line[..end]);
        line = line[end..].trim_start();
    }
    parts
}

fn name_tint(team: Option<i32>, race: Option<i32>, team_colors: bool) -> Color {
    match team {
        Some(-1) => Color([0.75, 0.5, 0.75, 1.]),
        Some(0) => Color([1., 0.5, 0.5, 1.]),
        Some(1) => Color([0.7, 0.7, 1., 1.]),
        _ if team_colors && race.is_some_and(|n| n > 0) => skin::hsl(
            ((race.unwrap() - 1) as f32 * (137.50776 / 360.)).fract(),
            1.,
            0.75,
        ),
        _ => Color([0.8, 0.8, 0.8, 1.]),
    }
}

const PRIVATE_COMMANDS: [&str; 6] = ["/login", "/register", "/code", "/timeout", "/save", "/load"];

pub(super) fn contains_code(line: &str) -> bool {
    line.split_whitespace().any(|word| {
        let word = word.trim_matches(['"', '\'', '\\']);
        PRIVATE_COMMANDS
            .iter()
            .any(|cmd| word.eq_ignore_ascii_case(cmd))
    })
}

fn mask_input(line: &str, cursor: usize) -> Option<(String, usize)> {
    let cursor = line.floor_char_boundary(cursor.min(line.len()));
    let trimmed = line.trim_start();
    let (cmd, secret) = trimmed.split_once(char::is_whitespace)?;
    if !PRIVATE_COMMANDS.iter().any(|s| cmd.eq_ignore_ascii_case(s)) {
        return None;
    }
    let start = line.len() - secret.len();
    let mut display = line[..start].to_owned();
    display.extend(secret.chars().map(|_| '*'));
    let caret = if cursor <= start {
        cursor
    } else {
        start + line[start..cursor].chars().count()
    };
    Some((display, caret))
}

pub(super) fn draw(renderer: &Renderer, app: &App, c: &Client) {
    let canvas = &renderer.canvas;
    let (w, h) = (canvas.size.x, canvas.size.y);
    let controls = &app.controls;
    let editor = &controls.editor;
    let tr = language(app.ru);
    let open = controls.chat.is_some();
    let held = !app.exporting && !app.keys.overlay_open() && app.keys.held(Action::ShowChat);
    if (!open && !held && app.hud.cl_showchat == 0)
        || (app.exporting && app.hud.cl_video_showchat == 0)
    {
        return;
    }
    let mut y = h - (app.touch_margin(false, true) + 12.).max(62.);
    if c.playback().is_some() && !app.exporting && !app.demo_panel.hidden {
        y = y.min(demos::timeline(canvas.size).y - 50.);
    }
    if let Some(chat) = &controls.chat {
        canvas.draw_rectangle(12., h - 46., w - 24., 34., INK.with_alpha(0.9));
        let header = if controls.team {
            tr("Team   ", "Команда   ")
        } else {
            tr("Say   ", "Чат   ")
        };
        let x = 22. + canvas.width(header, 19);
        text(canvas, header, 22., h - 23., 19, MINT);
        let masked = if app.options.cl_streamer_mode != 0 {
            mask_input(chat, editor.cursor)
        } else {
            None
        };
        let (input, caret) = masked
            .as_ref()
            .map_or((chat.as_str(), editor.cursor), |(s, pos)| {
                (s.as_str(), *pos)
            });
        let (shown, offset) = canvas.visible_input(input, caret, 19, w - x - 34.);
        if editor.selected {
            canvas.draw_rectangle(x, h - 43., canvas.width(shown, 19), 27., BLUE);
        } else if canvas.start.elapsed().as_millis() % 1000 < 650 {
            canvas.draw_rectangle(x + offset, h - 41., 2., 24., MINT);
        }
        text(canvas, shown, x, h - 23., 19, WHITE);
        if let Some(cmd) = chat
            .strip_prefix('/')
            .map(|s| s.split_once(' ').map_or(s, |(name, _)| name))
        {
            let help = if c.chat.receiving_commands() {
                super::language(app.ru)("Loading chat commands…", "Загрузка команд чата…")
                    .to_owned()
            } else if let Some((args, help)) = c.chat.commands.get(cmd) {
                format!("/{cmd} {args}    {help}")
            } else {
                c.chat
                    .commands
                    .keys()
                    .filter(|n| n.starts_with(cmd))
                    .take(8)
                    .map(|n| format!("/{n}"))
                    .collect::<Vec<_>>()
                    .join("   ")
            };
            if !help.is_empty() {
                let line = fit(canvas, &help, w - 56., 16);
                canvas.draw_rectangle(
                    12.,
                    y - 17.,
                    canvas.width(&line, 16) + 14.,
                    21.,
                    INK.with_alpha(0.9),
                );
                text(canvas, &line, 19., y, 16, MINT);
                y -= 25.;
            }
        }
        if editor.scroll > 0 {
            text(
                canvas,
                &format!("↑ {}", editor.scroll),
                w - 78.,
                y,
                16,
                MINT,
            );
        }
    }

    let expanded = open || held || app.hud.cl_showchat == 2;
    let scale = h / 300.;
    let font = (f32::from(app.keys.chat.size) * scale / 10.)
        .round()
        .clamp(7., 64.) as u16;
    let step = f32::from(font) + 6.;
    let width = (scale * f32::from(app.keys.chat.width)).clamp(120., (w - 50.).max(120.));
    let mut rows = if expanded { 12 } else { 5 };
    let own = c.snapshot().and_then(|s| s.local_id().map(|id| s.name(id)));
    let visible = c.messages.iter().rev().filter(|msg| {
        if msg.sender == -2 {
            true
        } else if msg.server {
            app.hud.cl_show_chat_system != 0
        } else if app.hud.cl_show_chat_team_members_only != 0 && msg.outside_team {
            false
        } else {
            app.hud.cl_show_chat_friends == 0
                || msg.channel == 2
                || own.as_ref() == Some(&msg.name)
                || app.browser.friends.contains(&msg.name, &msg.clan)
        }
    });
    let scroll = if open && editor.scroll > 0 {
        editor.scroll.min(visible.clone().count().saturating_sub(1))
    } else {
        0
    };
    for msg in visible.skip(scroll) {
        let age = c
            .game_now()
            .saturating_duration_since(msg.received)
            .as_secs_f32();
        let alpha = if expanded {
            1.
        } else {
            ((16. - age) * 0.5).clamp(0., 1.)
        };
        if alpha == 0. {
            break;
        }
        let o = &app.options;
        let friend = o.cl_message_friend != 0
            && msg.sender >= 0
            && app.browser.friends.contains(&msg.name, &msg.clan);
        let color = settings::color(if msg.sender == -2 {
            o.cl_message_client_color
        } else if msg.highlighted || msg.channel >= 2 {
            o.cl_message_highlight_color
        } else if msg.server {
            o.cl_message_system_color
        } else if msg.channel == 1 {
            o.cl_message_team_color
        } else if friend {
            o.cl_message_friend_color
        } else {
            o.cl_message_color
        });
        let mut line = String::new();
        if friend {
            line.push_str("♥ ");
        }
        if app.hud.cl_show_ids != 0 && msg.sender >= 0 {
            line.push_str(&format!("{}  ", msg.sender));
        }
        let identity = c.snapshot().filter(|s| {
            msg.sender >= 0
                && s.get(PLAYER_INFO, msg.sender).is_some()
                && s.name(msg.sender) == msg.name
                && s.clan(msg.sender) == msg.clan
        });
        let tint = if msg.server || msg.sender < 0 || msg.channel != 0 {
            color
        } else {
            let team = identity.and_then(|s| {
                let team = s.get(PLAYER_INFO, msg.sender)?[2];
                (team == -1 || s.get(6, 0).is_some_and(|g| g[0] & 1 != 0)).then_some(team)
            });
            name_tint(
                team,
                identity.and_then(|_| c.race_team(msg.sender)),
                app.hud.cl_chat_teamcolors != 0,
            )
        };
        let name_end = if msg.sender >= 0 && msg.starts_with(&msg.name) && msg.name != " " {
            line.len() + msg.name.len()
        } else {
            line.len()
        };
        if o.cl_streamer_mode != 0 && msg.sender < 0 && contains_code(msg) {
            if msg.contains("Team successfully saved") {
                line.push_str(tr(
                    "Team saved. Load code hidden.",
                    "Команда сохранена. Код загрузки скрыт.",
                ));
            } else if msg.contains("Team save in progress") {
                line.push_str(tr(
                    "Saving team. Load code hidden.",
                    "Сохранение команды. Код загрузки скрыт.",
                ));
            } else {
                line.push_str("***");
            }
        } else {
            line.push_str(msg);
        }
        if msg.count > 1 {
            line.push_str(&format!(" [{}]", msg.count));
        }
        let modern = app.hud.cl_chat_old == 0;
        let avatar = modern && identity.is_some();
        let indent = if avatar { step + 4. } else { 0. };
        let x = 14. + indent;
        let wrapped = wrap(&line, (width - indent).max(30.), |t| canvas.width(t, font));
        let count = wrapped.len().min(rows);
        let visible = &wrapped[wrapped.len() - count..];
        let first_y = y - (count.saturating_sub(1) as f32) * step;
        if modern {
            let bg = app.hud.chat_background(alpha);
            if bg.0[3] > 0. {
                let width = visible
                    .iter()
                    .map(|t| canvas.width(t, font))
                    .fold(0., f32::max);
                canvas.rounded(
                    Rect::new(
                        8.,
                        first_y - f32::from(font),
                        width + indent + 12.,
                        step * count as f32 - 1.,
                    ),
                    step * 0.3,
                    bg,
                );
            }
            if let Some(s) = identity
                && count == wrapped.len()
            {
                renderer.player_tee(
                    (s, msg.sender, alpha),
                    vec2(14. + step * 0.5, first_y - f32::from(font) * 0.37),
                    step / 48.,
                    0.,
                    Default::default(),
                    0,
                );
            }
        }
        for part in visible.iter().rev() {
            let start = part.as_ptr() as usize - line.as_ptr() as usize;
            let (head, body) = part.split_at(name_end.saturating_sub(start).min(part.len()));
            if !head.is_empty() {
                canvas.outlined(head, x, y, font, tint.with_alpha(alpha));
            }
            if !body.is_empty() {
                canvas.outlined(
                    body,
                    x + canvas.width(head, font),
                    y,
                    font,
                    color.with_alpha(alpha),
                );
            }
            y -= step;
            rows -= 1;
            if rows == 0 || y < 40. {
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cancelled_drafts_and_prefills() {
        let mut e = Editor {
            cancelled: "Привет".into(),
            ..Editor::default()
        };
        assert_eq!(e.begin("", false), "Привет");
        assert_eq!(e.cursor, "Привет".len());
        e.cancelled = "old".into();
        assert_eq!(e.begin("/w ", false), "/w ");
        assert_eq!(e.cursor, 3);
        e.cancelled = "discard".into();
        assert_eq!(e.begin("", true), "");
    }
    #[test]
    fn history_and_multibyte_completion() {
        let mut e = Editor::default();
        e.remember("текст");
        e.open();
        let mut line = "те".to_string();
        e.recall(&mut line, true);
        assert_eq!(line, "текст");
        e.recall(&mut line, false);
        assert_eq!(line, "те");
        let mut chat = rivive::Chat::default();
        e.complete(
            &mut line,
            false,
            &chat,
            ["тест", "Ателье"].map(String::from).into_iter(),
        );
        assert_eq!(line, "тест: ");
        e.complete(&mut line, true, &chat, std::iter::empty());
        assert_eq!(line, "Ателье: ");
        e.open();
        chat.commands.insert("team".into(), Default::default());
        line = "/te 1".into();
        e.cursor = 3;
        e.complete(&mut line, false, &chat, std::iter::empty());
        assert_eq!(line, "/team 1");
        assert_eq!(e.cursor, 5);
    }
    #[test]
    fn chat_style_and_team_colors() {
        let mut h = hud::Settings::default();
        assert_eq!(h.chat_background(1.).0[3], 12. / 255.);
        h.command("cl_chat_background_color", "0xff00ff80").unwrap();
        assert_eq!(h.chat_background(0.5).0[3], 0.5);
        assert!(h.command("cl_chat_background_color", "4294967296").is_err());
        let neutral = name_tint(None, None, true).0;
        assert_eq!(neutral, name_tint(None, Some(3), false).0);
        assert_ne!(neutral, name_tint(None, Some(3), true).0);
        assert_ne!(
            name_tint(Some(0), None, false).0,
            name_tint(Some(1), None, false).0
        );
    }
    #[test]
    fn wrapping() {
        assert_eq!(wrap("тест hello", 4., |_| 1.), ["тест", "hell", "o"]);
    }
}
