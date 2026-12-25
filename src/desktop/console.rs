//! Local console. Only commands entered here are interpreted, never server text.
use super::{
    ui::{INK, MINT, MUTED, text},
    *,
};
use anyhow::{bail, ensure};
use std::collections::VecDeque;
mod defaults;
mod remote;
mod script;

pub(super) const COMMANDS: &[&str] = &[
    "cl_menu_map",
    "cl_map_download_url",
    "gfx_gpu_name",
    "gfx_backend",
    "gfx_list_gpus",
    "gfx_list_modes",
    "cl_background_entities",
    "cl_languagefile",
    "ui_server_address",
    "ui_page",
    "ui_toolbox_page",
    "br_max_requests",
    "br_cached_best_serverinfo_url",
    "password",
    "spectate",
    "spec_lock",
    "spectate_next",
    "spectate_previous",
    "spectate_closest",
    "spectate_multiview",
    "goto_tele",
    "goto_switch",
    "set_view",
    "set_view_relative",
    "help",
    "reset",
    "exec",
    "clear",
    "status",
    "server_info",
    "dbg_graphs",
    "dbg_lognetwork",
    "dbg_tuning",
    "net_stats",
    "ping",
    "leak_ip_address_to_all_servers",
    "tune_dump",
    "save_stats",
    "screenshot",
    "editor",
    "editor_new",
    "cl_editor",
    "editor_backup",
    "editor_backups",
    "editor_recover",
    "editor_save_as",
    "editor_save_copy",
    "editor_test",
    "editor_add_tile_layer",
    "editor_set_tile",
    "editor_add_quad_layer",
    "editor_add_quad",
    "editor_add_image",
    "editor_add_sound",
    "editor_add_env",
    "editor_add_env_point",
    "editor_add_sound_layer",
    "editor_add_sound_source",
    "editor_tune_zone",
    "editor_zone_list",
    "quit",
    "restart",
    "exit",
    "minimize",
    "benchmark_quit",
    "connect",
    "reconnect",
    "cl_reconnect_timeout",
    "cl_reconnect_full",
    "disconnect",
    "chat",
    "echo",
    "echo_config",
    "clear_chat",
    "emote",
    "team",
    "clear_local_console",
    "clear_remote_console",
    "dump_local_console",
    "dump_remote_console",
    "console_page_top",
    "console_page_bottom",
    "console_page_up",
    "console_page_down",
    "toggle_local_console",
    "toggle_remote_console",
    "say",
    "say_team",
    "whisper",
    "ignore",
    "unignore",
    "ignores",
    "add_friend",
    "remove_friend",
    "friends",
    "add_foe",
    "remove_foe",
    "foes",
    "cl_friends_ignore_clan",
    "add_favorite_community",
    "remove_favorite_community",
    "add_excluded_community",
    "remove_excluded_community",
    "add_excluded_country",
    "remove_excluded_country",
    "add_excluded_type",
    "remove_excluded_type",
    "br_indicate_finished",
    "br_location",
    "br_demo_sort",
    "br_demo_sort_order",
    "br_demo_fetch_info",
    "br_sort",
    "br_sort_order",
    "begin_favorite_group",
    "end_favorite_group",
    "add_favorite",
    "remove_favorite",
    "add_favorite_skin",
    "remove_favorite_skin",
    "kill",
    "ready_change",
    "tp_to_cursor",
    "tp_dummy_to_cursor",
    "vote",
    "votes",
    "callvote",
    "motd",
    "cl_auto_race_record",
    "cl_race_record_server_control",
    "cl_demo_name",
    "cl_auto_demo_record",
    "cl_auto_demo_max",
    "cl_auto_demo_on_connect",
    "cl_replays",
    "cl_replay_length",
    "save_replay",
    "ghosts",
    "ghost_record",
    "ghost_stop",
    "ghost_load",
    "ghost_add",
    "ghost_active",
    "ghost_play",
    "gplay",
    "ghost_unload",
    "cl_race_ghost",
    "cl_race_show_ghost",
    "cl_race_save_ghost",
    "cl_race_ghost_alpha",
    "record",
    "record6",
    "stoprecord",
    "add_demomarker",
    "demos",
    "play",
    "demo_clip",
    "demo_clip6",
    "demo_seek",
    "demo_status",
    "start_video",
    "stop_video",
    "video_status",
    "demo_live",
    "demo_speed",
    "demo_pause",
    "demo_play",
    "demo_slice_start",
    "cl_demo_slice_begin",
    "cl_demo_slice_end",
    "demo_slice_end",
    "player_name",
    "player_clan",
    "player_country",
    "skins",
    "refresh_skins",
    "cl_download_skins",
    "cl_download_community_skins",
    "cl_vanilla_skins_only",
    "cl_skin_prefix",
    "cl_skins_loaded_max",
    "cl_skin_filter_string",
    "cl_skin_download_url",
    "cl_skin_community_download_url",
    "player_default_eyes",
    "dummy_default_eyes",
    "cl_eye_duration",
    "cl_eye_wheel",
    "cl_run_on_join",
    "player_skin",
    "player7_skin",
    "player7_skin_body",
    "player7_skin_marking",
    "player7_skin_decoration",
    "player7_skin_hands",
    "player7_skin_feet",
    "player7_skin_eyes",
    "player7_color_body",
    "player7_color_marking",
    "player7_color_decoration",
    "player7_color_hands",
    "player7_color_feet",
    "player7_color_eyes",
    "player7_use_custom_color_body",
    "player7_use_custom_color_marking",
    "player7_use_custom_color_decoration",
    "player7_use_custom_color_hands",
    "player7_use_custom_color_feet",
    "player7_use_custom_color_eyes",
    "dummy7_skin",
    "dummy7_skin_body",
    "dummy7_skin_marking",
    "dummy7_skin_decoration",
    "dummy7_skin_hands",
    "dummy7_skin_feet",
    "dummy7_skin_eyes",
    "dummy7_color_body",
    "dummy7_color_marking",
    "dummy7_color_decoration",
    "dummy7_color_hands",
    "dummy7_color_feet",
    "dummy7_color_eyes",
    "dummy7_use_custom_color_body",
    "dummy7_use_custom_color_marking",
    "dummy7_use_custom_color_decoration",
    "dummy7_use_custom_color_hands",
    "dummy7_use_custom_color_feet",
    "dummy7_use_custom_color_eyes",
    "player_use_custom_color",
    "player_color_body",
    "player_color_feet",
    "dummy_name",
    "dummy_skin",
    "dummy_use_custom_color",
    "dummy_color_body",
    "dummy_color_feet",
    "toggle",
    "bind",
    "binds",
    "actions",
    "unbind",
    "unbindall",
    "binds_reset",
    "cl_antiping_weapons",
    "cl_antiping_preinput",
    "inp_mousesens",
    "inp_controller_guid",
    "controller_list",
    "touch_reload",
    "touch_default",
    "zoom",
    "zoom+",
    "zoom-",
    "snd_enable",
    "snd_volume",
    "snd_game_volume",
    "snd_chat_volume",
    "snd_ambient_volume",
    "snd_background_music_volume",
    "dummy_toggle",
    "dummy_status",
    "dummy_clan",
    "dummy_country",
    "dummy_connect",
    "dummy_disconnect",
    "cl_dummy",
    "bindaddr",
    "net_reset",
    "conn_timeout",
    "conn_resend_requests_per_second",
    "rcon",
    "rcon_auth",
    "rcon_login",
    "cl_port",
    "cl_contact_port",
    "cl_dummy_port",
    "cl_dummy_control",
    "cl_dummy_fire",
    "cl_dummy_jump",
    "cl_dummy_hook",
    "cl_dummy_resetonswitch",
    "cl_dummy_restore_weapon",
    "dummy_reset",
    "cl_dummy_hammer",
    "cl_dummy_copy_moves",
];

#[derive(Default)]
pub(super) struct Remote {
    pub open: bool,
    pub console: Console,
    username: Option<String>,
    mirror: Option<remote::Mirror>,
    dummy: bool,
}
#[derive(Default, PartialEq, Clone, Copy)]
enum Prompt {
    #[default]
    Local,
    Username,
    Password,
    Remote,
}
struct Benchmark {
    limit: f64,
    elapsed: f64,
    path: std::path::PathBuf,
    frames: Vec<f32>,
}

#[derive(Default)]
pub(super) struct Console {
    pub quit: bool,
    pub restart: bool,
    pub minimize: bool,
    benchmark: Option<Benchmark>,
    prompt: Prompt,
    remote_status: String,
    lines: VecDeque<(String, Color)>,
    scroll: usize,
    history: VecDeque<String>,
    index: Option<usize>,
    draft: String,
    input: String,
    cursor: usize,
    selected: bool,
}

fn split(line: &str) -> (&str, &str) {
    line.trim()
        .split_once(char::is_whitespace)
        .map_or((line.trim(), ""), |(cmd, rest)| (cmd, rest.trim()))
}

fn rows(height: f32) -> usize {
    ((height - 126.) / 22.).max(1.) as usize
}
fn height(screen: f32) -> f32 {
    (screen * 0.48).max(236.).min(screen)
}

// Split only at UTF-8 boundaries, preferring a space over cutting a command.
fn wrap(line: &str, width: f32, advance: impl Fn(&str) -> f32) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut remaining = line;
    while !remaining.is_empty() {
        let mut space = 0;
        let mut x = 0.;
        let mut end = remaining.len();
        for (i, c) in remaining.char_indices() {
            x += advance(&remaining[i..i + c.len_utf8()]);
            if x > width && i != 0 {
                end = if space != 0 { space } else { i };
                break;
            }
            if c.is_whitespace() {
                space = i + c.len_utf8();
            }
        }
        parts.push(&remaining[..end]);
        remaining = &remaining[end..];
    }
    parts
}

impl Console {
    fn clear(&mut self) {
        self.lines.clear();
        self.scroll = 0;
    }
    fn page(&mut self, dir: &str, screen: f32) {
        let page = rows(height(screen));
        self.scroll = match dir {
            "up" => self.scroll.saturating_add(page),
            "down" => self.scroll.saturating_sub(page),
            "top" => usize::MAX / 2,
            _ => 0,
        };
    }
    fn dump(&self, remote: bool) -> Result<std::path::PathBuf> {
        use std::{fs, io::Write};
        let dir = demos::directory()?.with_file_name("dumps");
        fs::create_dir_all(&dir)?;
        let stamp = chrono::DateTime::<chrono::Utc>::from(std::time::SystemTime::now());
        let kind = if remote { "remote" } else { "local" };
        let file = dir.join(format!(
            "{kind}_{}.txt",
            stamp.format("%Y-%m-%d_%H-%M-%S_%6f")
        ));
        let mut options = fs::OpenOptions::new();
        options.create_new(true).write(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut out = options.open(&file)?;
        for (line, _) in &self.lines {
            writeln!(out, "{line}")?;
        }
        Ok(file)
    }
    fn push(&mut self, line: String, color: Color) {
        if self.lines.len() == 256 {
            self.lines.pop_front();
        }
        self.lines.push_back((line, color));
        self.scroll = 0;
    }
    pub fn error(&mut self, line: String) {
        self.push(line, Color::from_hex(0xffaf9b));
    }
    pub(super) fn print(&mut self, line: impl Into<String>) {
        self.push(line.into(), WHITE);
    }
    fn replace(&mut self, line: String) {
        self.input = line;
        self.cursor = self.input.len();
        self.selected = false;
    }
    fn recall(&mut self, older: bool) {
        if older && !self.history.is_empty() {
            if self.index.is_none() {
                self.draft.clone_from(&self.input);
            }
            let i = self.index.unwrap_or(self.history.len()).saturating_sub(1);
            self.index = Some(i);
            self.replace(self.history[i].clone());
        } else if !older && let Some(i) = self.index {
            if i + 1 == self.history.len() {
                self.index = None;
                self.replace(self.draft.clone());
            } else {
                self.index = Some(i + 1);
                self.replace(self.history[i + 1].clone());
            }
        }
    }
    fn complete(&mut self) {
        let line = self.input.trim_start();
        let (cmd, rest) = split(line);
        let (prefix, options): (String, Vec<&str>) = if cmd == "bind"
            && !rest.is_empty()
            && line[cmd.len()..].trim_start().contains(char::is_whitespace)
        {
            let (key, action) = split(rest);
            let (verb, query) = split(action);
            if matches!(verb, "toggle" | "+toggle") && action.contains(' ') {
                (
                    format!("bind {key} {verb} "),
                    settings_bind::names()
                        .filter(|n| n.starts_with(query))
                        .collect(),
                )
            } else {
                (
                    format!("bind {key} "),
                    binds::actions().filter(|a| a.starts_with(action)).collect(),
                )
            }
        } else if cmd == "toggle" && line.contains(' ') {
            (
                "toggle ".into(),
                settings_bind::names()
                    .filter(|n| n.starts_with(rest))
                    .collect(),
            )
        } else if cmd == "reset" && line.contains(' ') {
            (
                "reset ".into(),
                defaults::values()
                    .keys()
                    .map(String::as_str)
                    .filter(|n| n.starts_with(rest))
                    .collect(),
            )
        } else {
            (
                String::new(),
                COMMANDS
                    .iter()
                    .chain(hud::NAMES)
                    .chain(hud::PLATES)
                    .chain(hud::PACKED_COLORS)
                    .chain(chat::NAMES)
                    .chain(settings::NAMES)
                    .chain(settings::ASSETS)
                    .chain(browser::NAMES)
                    .chain(camera::NAMES)
                    .chain(rivive::PredictionOptions::NAMES)
                    .chain(export::NAMES)
                    .chain(reports::NAMES)
                    .copied()
                    .filter(|c| c.starts_with(line))
                    .collect(),
            )
        };
        match options.as_slice() {
            [one] => self.replace(format!("{prefix}{one} ")),
            [] => {}
            _ => self.push(options.join("   "), MUTED),
        }
    }
    fn complete_remote(&mut self, remote: &rivive::Rcon) {
        if let Some((command, arg)) = self.input.trim_start().split_once(char::is_whitespace)
            && matches!(command, "sv_map" | "change_map")
            && remote.commands.contains_key(command)
        {
            let prefix = arg.trim().trim_matches('"').to_lowercase();
            let matches: Vec<_> = remote
                .maps
                .iter()
                .filter(|v| v.to_lowercase().starts_with(&prefix))
                .take(32)
                .map(String::as_str)
                .collect();
            match matches.as_slice() {
                [one] => self.replace(format!("{command} \"{one}\"")),
                [] => {}
                _ => self.push(matches.join("   "), MUTED),
            }
            return;
        }
        let cmd = self.input.trim();
        let options: Vec<_> = remote
            .commands
            .keys()
            .filter(|s| s.starts_with(cmd))
            .take(32)
            .collect();
        match options.as_slice() {
            [one] => {
                let (help, params) = &remote.commands[*one];
                self.print(format!("{one}  {params}   ·   {help}"));
                self.replace(format!("{one} "));
            }
            [] => {}
            _ => self.push(
                options
                    .iter()
                    .map(|n| n.as_str())
                    .collect::<Vec<_>>()
                    .join("   "),
                MUTED,
            ),
        }
    }
    fn edit(&mut self, keys: &Keys, remote: Option<&rivive::Rcon>) -> Option<String> {
        let login = matches!(self.prompt, Prompt::Username | Prompt::Password);
        if keys.ctrl_pressed(KeyCode::KeyL) {
            self.clear();
        }
        if keys.ctrl_pressed(KeyCode::Home) || keys.ctrl_pressed(KeyCode::End) {
            self.page(
                if keys.ctrl_pressed(KeyCode::Home) {
                    "top"
                } else {
                    "bottom"
                },
                keys.size.y,
            );
            return None;
        }
        let page = rows(height(keys.size.y));
        if keys.pressed(KeyCode::PageUp) || keys.wheel > 0. {
            self.scroll += if keys.wheel > 0. { 3 } else { page };
        }
        if keys.pressed(KeyCode::PageDown) || keys.wheel < 0. {
            self.scroll = self
                .scroll
                .saturating_sub(if keys.wheel < 0. { 3 } else { page });
        }
        if !login
            && !remote::sensitive(&self.input)
            && (keys.pressed(KeyCode::ArrowUp) || keys.pressed(KeyCode::ArrowDown))
        {
            self.recall(keys.pressed(KeyCode::ArrowUp));
        }
        keys.edit_at(&mut self.input, &mut self.cursor, 512, &mut self.selected);
        if keys.pressed(KeyCode::Tab) && !login && !remote::sensitive(&self.input) {
            if let Some(remote) = remote {
                self.complete_remote(remote);
            } else {
                self.complete();
            }
        }
        if !keys.enter() {
            return None;
        }
        if login {
            let value = std::mem::take(&mut self.input);
            self.replace(String::new());
            self.index = None;
            self.draft.clear();
            return Some(value);
        }
        let command = self.input.trim().to_owned();
        self.replace(String::new());
        self.index = None;
        self.draft.clear();
        if command.is_empty() {
            return None;
        }
        if remote::sensitive(&command) {
            return Some(command);
        }
        if self.history.back() != Some(&command) {
            if self.history.len() == 64 {
                self.history.pop_front();
            }
            self.history.push_back(command.clone());
        }
        self.push(format!("›  {command}"), MINT);
        Some(command)
    }

    pub fn draw(
        &mut self,
        canvas: &Canvas,
        ru: bool,
        online: bool,
        sensitivity: f32,
        options: &settings::Options,
    ) {
        let tr = language(ru);
        let streamer = options.cl_streamer_mode != 0;
        canvas.screen_layout();
        let w = canvas.size.x;
        let h = height(canvas.size.y);
        let panel = Color::from_hex(0x162941);
        canvas.draw_rectangle(0., 0., w, h, INK.with_alpha(0.96));
        canvas.draw_rectangle(0., 0., w, 42., panel);
        canvas.draw_rectangle(0., h - 3., w, 3., MINT);
        text(
            canvas,
            match self.prompt {
                Prompt::Local => tr("LOCAL CONSOLE", "ЛОКАЛЬНАЯ КОНСОЛЬ"),
                Prompt::Username => tr("RCON   ·   User", "RCON   ·   Имя"),
                Prompt::Password => tr("RCON   ·   Password", "RCON   ·   Пароль"),
                Prompt::Remote => tr("RCON   ·   Server", "RCON   ·   Сервер"),
            },
            20.,
            28.,
            17,
            MINT,
        );
        let status = if online {
            tr("In game", "В игре")
        } else {
            tr("Client", "Клиент")
        };
        let status = if self.prompt == Prompt::Local {
            format!("{status}    ·    {:.0}%    ·    F1", sensitivity * 100.)
        } else if self.prompt == Prompt::Remote && w > 570. {
            format!("{}    ·    F2", self.remote_status)
        } else {
            format!("{status}    ·    F2")
        };
        text(
            canvas,
            &status,
            w - canvas.width(&status, 16) - 20.,
            27.,
            16,
            WHITE,
        );
        let count = rows(h);
        let lines: Vec<_> = self
            .lines
            .iter()
            .rev()
            .flat_map(|(line, color)| {
                let display = if streamer && chat::contains_code(line) {
                    "***"
                } else {
                    line.as_str()
                };
                wrap(display, w - 42., |glyph| canvas.width(glyph, 17))
                    .into_iter()
                    .rev()
                    .map(move |part| (part, *color))
            })
            .take(self.scroll + count)
            .collect();
        self.scroll = self.scroll.min(lines.len().saturating_sub(count));
        for (i, (line, color)) in lines.into_iter().skip(self.scroll).enumerate() {
            text(
                canvas,
                line,
                21.,
                h - 89. - i as f32 * 22.,
                17,
                if options.console_enable_colors != 0 {
                    color
                } else {
                    WHITE
                },
            );
        }
        if self.lines.is_empty() && self.prompt == Prompt::Local {
            text(
                canvas,
                tr(
                    "Type help to list commands",
                    "Введите help для списка команд",
                ),
                20.,
                h - 90.,
                18,
                MUTED,
            );
        }
        canvas.draw_rectangle(14., h - 73., w - 28., 38., panel);
        text(canvas, "›", 24., h - 47., 26, MINT);
        let masked;
        let (shown, cursor) = if self.prompt == Prompt::Password
            || remote::sensitive(&self.input)
            || streamer && chat::contains_code(&self.input)
        {
            masked = "*".repeat(self.input.chars().count());
            (masked.as_str(), self.input[..self.cursor].chars().count())
        } else {
            (self.input.as_str(), self.cursor)
        };
        let (line, offset) = canvas.visible_input(shown, cursor, 18, w - 64.);
        if self.selected {
            canvas.draw_rectangle(44., h - 67., canvas.width(line, 18), 26., BLUE);
        } else if canvas.start.elapsed().as_millis() % 1000 < 650 {
            canvas.draw_rectangle(44. + offset, h - 66., 2., 23., MINT);
        }
        text(canvas, line, 44., h - 48., 18, WHITE);
        let prefix = self
            .input
            .trim_start()
            .strip_prefix("toggle ")
            .unwrap_or(self.input.trim_start());
        let hint = if self.prompt == Prompt::Local
            && prefix.len() >= 2
            && !prefix.contains(char::is_whitespace)
            && ("cl_dummy".starts_with(prefix)
                || prefix.starts_with("cl_dummy")
                || "dummy".starts_with(prefix)
                || prefix.starts_with("dummy"))
        {
            let names = COMMANDS
                .iter()
                .copied()
                .filter(|n| n.starts_with(prefix))
                .collect::<Vec<_>>()
                .join("   ");
            ui::fit(canvas, &names, w - 42., 15)
        } else if self.prompt == Prompt::Local
            && self
                .input
                .split_whitespace()
                .next()
                .is_some_and(|s| s.eq_ignore_ascii_case("whisper"))
        {
            tr(
                "whisper <id> <message> · 0.7 · Not saved in console history",
                "whisper <id> <сообщение> · 0.7 · Не сохраняется в истории консоли",
            )
            .into()
        } else if self.prompt == Prompt::Local && remote::server_password(&self.input) {
            tr(
                "Server password · Not saved in history",
                "Пароль сервера · В историю не записывается",
            )
            .into()
        } else if matches!(self.prompt, Prompt::Username | Prompt::Password)
            || remote::sensitive(&self.input)
        {
            tr("Unencrypted RCON. Use a trusted server.  Enter · Send   Esc · Cancel","RCON без шифрования. Только для доверенного сервера.  Enter · Отправить   Esc · Отмена").into()
        } else if self.scroll > 0 {
            format!("↑ {}    ·    Page Down", self.scroll)
        } else if w < 690. {
            "Tab    ·    ↑ ↓    ·    PgUp / PgDn    ·    Esc".into()
        } else {
            tr(
                "Tab  Complete      ↑ ↓  History      PgUp / PgDn  Scroll      Esc  Close",
                "Tab  Дополнить      ↑ ↓  История      PgUp / PgDn  Прокрутка      Esc  Закрыть",
            )
            .into()
        };
        text(canvas, &hint, 21., h - 12., 15, MUTED);
    }
}

impl App {
    pub(super) fn step_benchmark(&mut self, dt: f32) {
        let Some(bench) = &mut self.console.benchmark else {
            return;
        };
        if dt.is_finite() && dt >= 0. {
            bench.frames.push(dt * 1000.);
            bench.elapsed += f64::from(dt);
        }
        if bench.elapsed < bench.limit {
            return;
        }
        let bench = self.console.benchmark.take().unwrap();
        use std::fmt::Write as _;
        let mut out = String::new();
        for ms in &bench.frames {
            let _ = writeln!(out, "{ms:.3}");
        }
        if let Err(e) = std::fs::write(&bench.path, out) {
            self.console.error(format!("benchmark_quit: {e}"));
        }
        self.console.quit = true;
    }

    fn toggle_console(&mut self, remote: bool, close: bool) {
        self.keys.console_open = !close;
        self.remote.open = remote && !close;
        self.remote.dummy = self.dummy.as_ref().is_some_and(|d| d.active);
        if remote::sensitive(&self.console.input) {
            self.console.replace(String::new());
            self.console.index = None;
            self.console.draft.clear();
        }
        self.remote.username = None;
        self.remote.console.replace(String::new());
        self.keys.reset();
        self.controls.release();
    }
    fn remote_lines(&mut self) {
        if let Some(client) = &mut self.client {
            for line in client.rcon.lines.drain(..) {
                self.remote.console.print(line);
            }
        }
        if let Some(dummy) = &mut self.dummy {
            for line in dummy.client.rcon.lines.drain(..) {
                self.remote.console.print(format!("[Dummy] {line}"));
            }
        }
    }
    // Several key events can arrive between two frames. Submit Enter before
    // appending the next line, and preserve the order of cursor edits.
    pub(super) fn console_key_input(&mut self) {
        if (self.keys.console_open
            || self.keys.pressed(KeyCode::F1)
            || self.keys.pressed(KeyCode::F2))
            && !self.keys.other_overlay_open()
            && !self.demo_panel.editing()
            && self.controls.chat.is_none()
        {
            self.console_input();
        }
    }

    pub fn console_input(&mut self) {
        let remote_key = self.keys.pressed(KeyCode::F2)
            && self
                .client
                .as_ref()
                .is_some_and(|c| c.state() == State::Online && c.playback().is_none())
            && self.controls.chat.is_none();
        let local_key = self.keys.pressed(KeyCode::F1);
        let esc = self.keys.console_open && self.keys.pressed(KeyCode::Escape);
        if remote_key || local_key || esc {
            let close = esc || (self.keys.console_open && self.remote.open == remote_key);
            self.toggle_console(remote_key, close);
            if !self.remote.open {
                return;
            }
        }
        if !self.keys.console_open {
            return;
        }
        if self.remote.open {
            self.remote_lines();
            if self.remote.dummy != self.dummy.as_ref().is_some_and(|d| d.active) {
                // Do not carry a half-entered command or password to another connection.
                self.toggle_console(true, true);
                return;
            }
            let Some(client) = (if self.remote.dummy {
                self.dummy.as_mut().map(|d| &mut d.client)
            } else {
                self.client.as_mut()
            }) else {
                return;
            };
            let console = &mut self.remote.console;
            let prompt = if client.rcon.authenticated {
                Prompt::Remote
            } else if !self.config.sixup
                && client.rcon.username_required
                && self.remote.username.is_none()
            {
                Prompt::Username
            } else {
                Prompt::Password
            };
            if prompt == Prompt::Remote {
                let tr = language(self.ru);
                let progress = |count: usize, total: Option<usize>| match total {
                    Some(n) => format!("{count}/{n}"),
                    None => count.to_string(),
                };
                console.remote_status = format!(
                    "{}{} {}    ·    {} {}",
                    if self.remote.dummy { "Dummy  ·  " } else { "" },
                    tr("Commands", "Команды"),
                    progress(client.rcon.commands.len(), client.rcon.expected_commands),
                    tr("Maps", "Карты"),
                    progress(client.rcon.maps.len(), client.rcon.expected_maps)
                );
            }
            if prompt != console.prompt {
                console.replace(String::new());
                console.index = None;
                console.draft.clear();
                console.prompt = prompt;
            }
            if let Some(line) = console.edit(&self.keys, Some(&client.rcon)) {
                let result = match prompt {
                    Prompt::Username => {
                        self.remote.username = Some(line);
                        console.prompt = Prompt::Password;
                        Ok(())
                    }
                    Prompt::Password => {
                        let user = self.remote.username.take().unwrap_or_default();
                        let result = client.rcon_auth(&user, &line);
                        if result.is_ok() && self.dummy.is_some() {
                            self.remote.mirror =
                                Some(remote::Mirror::new(self.remote.dummy, user, line));
                        }
                        result
                    }
                    Prompt::Remote => client.rcon_command(&line),
                    Prompt::Local => unreachable!(),
                };
                if let Err(e) = result {
                    console.error(e.to_string());
                }
            }
        } else if let Some(line) = self.console.edit(&self.keys, None)
            && let Err(e) = self.local_line(&line)
        {
            self.console.error(e.to_string());
        }
        // Consume edits before the menu, chat and gameplay shortcuts see them.
        // Held modifiers stay available for the next console edit.
        self.keys.finish();
    }

    pub(super) fn command(&mut self, line: &str) -> Result<()> {
        let tr = language(self.ru);
        let (cmd, arg) = split(line);
        if self.start_settings {
            self.settings.values = serde_json::Value::Null;
        }
        let name = cmd.to_ascii_lowercase();
        match name.as_str() {
            key if key.starts_with("player7_") || key.starts_with("dummy7_") => {
                let value = self.skin7_command(key, arg)?;
                self.console.print(format!("{key}  {value}"));
            }
            "rcon" | "rcon_auth" | "rcon_login" => self.rcon_line(&name, arg)?,
            "quit" | "exit" | "restart" | "minimize" => {
                ensure!(arg.is_empty(), "{name} takes no arguments");
                if name == "minimize" {
                    self.console.minimize = true;
                } else {
                    self.console.restart = name == "restart";
                    self.console.quit = true;
                }
            }
            "benchmark_quit" => {
                let (secs, file) = split(arg);
                let seconds: i32 = secs
                    .parse()
                    .ok()
                    .filter(|&n| n > 0)
                    .context("benchmark_quit <seconds> <file>")?;
                let file = binds::unquote(file);
                ensure!(
                    !file.is_empty() && !file.chars().any(char::is_control),
                    "benchmark_quit <seconds> <file>"
                );
                self.console.benchmark = Some(Benchmark {
                    limit: f64::from(seconds),
                    elapsed: 0.,
                    path: std::path::PathBuf::from(file),
                    frames: Vec::new(),
                });
                self.console
                    .print(format!("benchmark_quit  {seconds} s  ->  {file}"));
            }
            "leak_ip_address_to_all_servers" => {
                ensure!(arg.is_empty(), "usage: leak_ip_address_to_all_servers");
                let count = self.browser.ping_all();
                self.console.print(format!(
                    "{}  {count}",
                    tr("Pinging servers", "Опрос серверов")
                ));
            }
            "add_favorite_community"
            | "remove_favorite_community"
            | "add_excluded_community"
            | "remove_excluded_community"
            | "add_excluded_country"
            | "remove_excluded_country"
            | "add_excluded_type"
            | "remove_excluded_type" => {
                let args = contacts::fields(arg)?;
                let id = args.first().context("expected community id")?;
                let (op, what) = name.split_once('_').unwrap();
                self.browser
                    .groups
                    .change(op == "add", what, id.clone(), args.get(1).cloned())?;
                self.browser.search();
                self.console.print(format!("{name}  {arg}"));
            }
            "br_demo_sort" | "br_demo_sort_order" | "br_demo_fetch_info" => {
                self.console
                    .print(self.demo_options.command(&name, binds::unquote(arg))?);
            }
            "ui_page" | "ui_toolbox_page" | "br_max_requests" | "br_cached_best_serverinfo_url" => {
                let line = self.browser.page_command(
                    &name,
                    arg,
                    self.browsing && self.client.is_none(),
                )?;
                self.console.print(line);
            }
            "br_location" | "br_sort" | "br_sort_order" => {
                self.console
                    .print(self.browser.order_command(&name, binds::unquote(arg))?);
            }
            "inp_controller_guid" => {
                if !arg.is_empty() {
                    self.keys.controller_guid = controller::guid(binds::unquote(arg))
                        .context("inp_controller_guid <32 hex digits or auto>")?;
                }
                let value = if self.keys.controller_guid.is_empty() {
                    "auto"
                } else {
                    &self.keys.controller_guid
                };
                self.console.print(format!("inp_controller_guid  {value}"));
            }
            "touch_reload" | "touch_default" => {
                let buttons = self.load_touch(name == "touch_default")?;
                self.console.print(format!(
                    "{} · {buttons}",
                    tr("Touch buttons", "Сенсорные кнопки")
                ));
            }
            "controller_list" => {
                if self.keys.controller_names.is_empty() {
                    self.console.print(tr(
                        "No controllers. Check inp_controller_enable 1",
                        "Нет геймпадов. Проверьте inp_controller_enable 1",
                    ));
                }
                for line in &self.keys.controller_names {
                    self.console.print(line.clone());
                }
            }
            "cl_menu_map" => {
                if !arg.is_empty() {
                    self.menu_theme.select(binds::unquote(arg))?;
                }
                self.console
                    .print(format!("cl_menu_map  {}", self.menu_theme.name));
            }
            "gfx_backend" => {
                ensure!(
                    arg.is_empty() || binds::unquote(arg).eq_ignore_ascii_case("vulkan"),
                    "Vulkan only"
                );
                self.console.print("gfx_backend  Vulkan");
            }
            "gfx_gpu_name" => {
                if !arg.is_empty() {
                    let value = binds::unquote(arg);
                    ensure!(
                        value == "auto" || self.display.adapters.iter().any(|a| a == value),
                        "use gfx_list_gpus"
                    );
                    self.display.gpu_name = value.to_owned();
                }
                self.console.print(format!(
                    "gfx_gpu_name  {}   ·   {}  {}",
                    self.display.gpu_name,
                    tr("Active", "Сейчас"),
                    self.display.active_gpu
                ));
            }
            "gfx_list_gpus" => {
                for device in &self.display.adapters {
                    self.console.print(device);
                }
            }
            "gfx_list_modes" => {
                for line in self.display.mode_list() {
                    self.console.print(line);
                }
            }
            "cl_background_entities" => {
                if !arg.is_empty() {
                    self.entity_background.select(binds::unquote(arg))?;
                }
                self.console.print(format!(
                    "cl_background_entities  {}",
                    self.entity_background.name
                ));
            }
            "cl_languagefile" => {
                if !arg.is_empty() {
                    self.ru = match binds::unquote(arg).to_ascii_lowercase().as_str() {
                        "ru" | "russian" | "russian.txt" | "languages/russian.txt" => true,
                        "" | "en" | "english" | "english.txt" | "languages/english.txt" => false,
                        _ => bail!("cl_languagefile english / russian"),
                    };
                }
                self.console.print(if self.ru {
                    "cl_languagefile  languages/russian.txt"
                } else {
                    "cl_languagefile  \"\""
                });
            }
            "password" => {
                if !arg.is_empty() {
                    ensure!(
                        self.client.is_none() && self.pending.is_none() && self.local.is_none(),
                        "disconnect first"
                    );
                    let value = binds::decode_argument(arg);
                    ensure!(
                        value.len() <= 128 && !value.chars().any(char::is_control),
                        "invalid password"
                    );
                    self.config.password = value;
                }
                self.console.print(if self.config.password.is_empty() {
                    tr("Password empty", "Пароль не задан")
                } else {
                    tr("Password set", "Пароль задан")
                });
            }
            "ui_server_address" => {
                if !arg.is_empty() {
                    let address = binds::unquote(arg);
                    ensure!(
                        address.len() <= 160 && !address.chars().any(char::is_control),
                        "invalid server address"
                    );
                    ensure!(
                        self.client.is_none() && self.pending.is_none() && self.local.is_none(),
                        "disconnect first"
                    );
                    if address != self.address {
                        self.config.password.clear();
                    }
                    self.address = address.to_owned();
                }
                self.console
                    .print(format!("ui_server_address  {}", self.address));
            }
            n if reports::NAMES.contains(&n) => self.console.print(self.reports.command(n, arg)?),
            n if export::NAMES.contains(&n) => self.console.print(self.video.command(n, arg)?),
            "cl_map_download_url" => {
                if !arg.is_empty() {
                    self.config
                        .map_download
                        .set_base(&binds::decode_argument(arg))?;
                    self.sync_map_download();
                }
                self.console.print(format!(
                    "cl_map_download_url  {}",
                    self.config.map_download.base()
                ));
            }
            n if settings::NAMES.contains(&n) => {
                self.console.print(self.options.command(n, arg)?);
                if !arg.is_empty() && n.starts_with("cl_map_download_") {
                    self.sync_map_download();
                }
            }
            n if settings::ASSETS.contains(&n) => self.console.print(self.packs.command(n, arg)?),
            "br_indicate_finished" => {
                if !arg.is_empty() {
                    ensure!(matches!(arg, "0" | "1"), "br_indicate_finished 0 / 1");
                    self.browser.indicate_finished(arg == "1");
                }
                self.console.print(format!(
                    "br_indicate_finished  {}   ·   {}",
                    u8::from(self.browser.ranks.enabled),
                    tr(
                        "1 sends your player name to info.ddnet.org",
                        "1 отправляет ник на info.ddnet.org"
                    )
                ));
            }
            n if browser::NAMES.contains(&n) => {
                if n == "br_filter_unfinished_map" && !arg.is_empty() && arg != "0" {
                    ensure!(
                        self.browser.ranks.enabled,
                        "br_indicate_finished 1 required (sends your name to info.ddnet.org)"
                    );
                }
                self.console.print(self.browser.filters.command(n, arg)?);
                if !arg.is_empty() {
                    self.browser.search();
                }
            }
            n if camera::NAMES.contains(&n) => {
                let line = self.keys.camera.command(n, arg)?;
                if n == "cl_default_zoom" && !arg.is_empty() {
                    self.change_zoom("zoom", "")?;
                }
                self.console.print(line)
            }
            n if hud::NAMES.contains(&n)
                || hud::PLATES.contains(&n)
                || hud::PACKED_COLORS.contains(&n) =>
            {
                self.console.print(self.hud.command(n, arg)?)
            }
            "dbg_graphs" | "dbg_lognetwork" | "dbg_tuning" | "net_stats" | "ping" | "tune_dump" => {
                self.diagnostic_command(&name, arg)?
            }
            "help" => {
                for chunk in COMMANDS
                    .chunks(5)
                    .chain(hud::NAMES.chunks(4))
                    .chain(hud::PLATES.chunks(3))
                    .chain(hud::PACKED_COLORS.chunks(2))
                    .chain(chat::NAMES.chunks(4))
                    .chain(settings::NAMES.chunks(3))
                    .chain(settings::ASSETS.chunks(3))
                    .chain(browser::NAMES.chunks(3))
                    .chain(camera::NAMES.chunks(4))
                    .chain(rivive::PredictionOptions::NAMES.chunks(4))
                    .chain(export::NAMES.chunks(4))
                    .chain(reports::NAMES.chunks(3))
                {
                    self.console.print(chunk.join("   "));
                }
                self.console.print(tr("Examples    inp_mousesens 125    ·    bind mouse4 +jump    ·    bind v \"say /rank\"",
                    "Примеры    inp_mousesens 125    ·    bind mouse4 +jump    ·    bind v \"say /rank\""));
            }
            n if chat::NAMES.contains(&n) => self.console.print(self.keys.chat.command(n, arg)?),
            "clear" | "clear_local_console" => self.console.clear(),
            "clear_remote_console" => {
                self.remote_lines();
                self.remote.console.clear();
            }
            "dump_local_console" | "dump_remote_console" => {
                ensure!(arg.is_empty(), "{cmd}");
                let file = if name == "dump_remote_console" {
                    self.remote_lines();
                    self.remote.console.dump(true)?
                } else {
                    self.console.dump(false)?
                };
                self.console.print(file.display().to_string());
            }
            "console_page_top"
            | "console_page_bottom"
            | "console_page_up"
            | "console_page_down" => {
                let console = if self.remote.open {
                    &mut self.remote.console
                } else {
                    &mut self.console
                };
                console.page(&name["console_page_".len()..], self.keys.size.y)
            }
            "toggle_local_console" => {
                self.toggle_console(false, self.keys.console_open && !self.remote.open)
            }
            "toggle_remote_console" => {
                ensure!(
                    self.client
                        .as_ref()
                        .is_some_and(|c| c.state() == State::Online && c.playback().is_none())
                        && self.controls.chat.is_none(),
                    "not online"
                );
                self.toggle_console(true, self.remote.open)
            }
            "chat" => {
                let (mode, msg) = split(arg);
                ensure!(matches!(mode, "team" | "all"), "chat all|team [text]");
                ensure!(
                    self.client
                        .as_ref()
                        .is_some_and(|c| c.state() == State::Online && c.playback().is_none()),
                    "not online"
                );
                let msg = if msg.is_empty() {
                    String::new()
                } else {
                    binds::chat_text(msg)?
                };
                self.toggle_console(false, true);
                self.controls
                    .start_chat(mode == "team", &msg, self.keys.chat.reset);
            }
            "echo" | "echo_config" => {
                let text = if name == "echo" {
                    binds::chat_text(arg)?
                } else {
                    prefs::Preferences::display(self, arg)?
                };
                if let Some(d) = &mut self.dummy
                    && d.active
                {
                    d.client.echo(&text)
                } else if let Some(c) = &mut self.client {
                    c.echo(&text)
                } else {
                    self.console.print(text)
                }
            }
            "clear_chat" => {
                ensure!(arg.is_empty(), "{cmd}");
                if let Some(d) = &mut self.dummy
                    && d.active
                {
                    d.client.messages.clear()
                } else if let Some(c) = &mut self.client {
                    c.messages.clear()
                }
            }
            "add_friend"
            | "remove_friend"
            | "friends"
            | "add_foe"
            | "remove_foe"
            | "foes"
            | "cl_friends_ignore_clan"
            | "begin_favorite_group"
            | "end_favorite_group"
            | "add_favorite"
            | "remove_favorite"
            | "add_favorite_skin"
            | "remove_favorite_skin" => self.contact_command(&name, arg)?,
            "cl_run_on_join"
            | "cl_eye_duration"
            | "cl_eye_wheel"
            | "player_default_eyes"
            | "dummy_default_eyes" => {
                let join = &mut self.config.join;
                let value = match name.as_str() {
                    "cl_run_on_join" => {
                        if !arg.is_empty() {
                            let text = binds::unquote(arg);
                            ensure!(
                                rivive::JoinSettings::valid_command(text),
                                "cl_run_on_join: 99 bytes max"
                            );
                            join.run_on_join = text.to_owned();
                        }
                        join.run_on_join.clone()
                    }
                    "cl_eye_duration" => {
                        if !arg.is_empty() {
                            let n = arg.parse()?;
                            ensure!((1..=999999).contains(&n), "cl_eye_duration 1..999999");
                            join.eye_duration = n;
                        }
                        join.eye_duration.to_string()
                    }
                    "cl_eye_wheel" => {
                        match arg {
                            "" => (),
                            "0" => join.eye_wheel = false,
                            "1" => join.eye_wheel = true,
                            _ => bail!("cl_eye_wheel 0/1"),
                        }
                        u8::from(join.eye_wheel).to_string()
                    }
                    _ => {
                        let eye = &mut join.eyes[usize::from(name == "dummy_default_eyes")];
                        if !arg.is_empty() {
                            let n = arg.parse()?;
                            ensure!(n <= 5, "{name} 0..5");
                            *eye = n;
                        }
                        eye.to_string()
                    }
                };
                if !arg.is_empty() {
                    self.sync_join_settings();
                }
                self.console.print(format!("{name}  {value}"));
            }
            "cl_skin_filter_string" => {
                if !arg.is_empty() {
                    let query = binds::unquote(arg);
                    ensure!(
                        query.len() < 25 && !query.chars().any(char::is_control),
                        "filter too long"
                    );
                    self.skin_filter = query.into();
                    self.skin_picker = None;
                }
                self.console.print(format!("{name}  {}", self.skin_filter));
            }
            "cl_skin_prefix"
            | "cl_skins_loaded_max"
            | "cl_download_skins"
            | "cl_download_community_skins"
            | "cl_vanilla_skins_only"
            | "cl_skin_download_url"
            | "cl_skin_community_download_url" => {
                self.console.print(self.skin_settings.command(&name, arg)?);
            }
            "refresh_skins" => self.reload_skins = true,
            "skins" => {
                let q = arg.to_lowercase();
                let names: Vec<_> = self
                    .skin_names
                    .iter()
                    .filter(|s| s.to_lowercase().contains(&q))
                    .cloned()
                    .collect();
                for group in names.chunks(4) {
                    self.console.print(group.join("    "));
                }
                self.console.print(format!(
                    "{}    {}",
                    names.len(),
                    demos::directory()?.with_file_name("skins").display()
                ));
            }
            "screenshot" => self.screenshot.request(binds::unquote(arg))?,
            "save_stats" => {
                let path = self.save_stats(binds::unquote(arg))?;
                self.console.print(path.display().to_string());
            }
            "server_info" => {
                ensure!(self.client.is_some(), "offline");
                let info = self
                    .active_client()
                    .server_info
                    .as_ref()
                    .context("no server information")?;
                let line = format!(
                    "{}    ·    {}    ·    {}    ·    {}    ·    {} slots",
                    info.name, info.game_type, info.version, info.map, info.max_clients
                );
                let details = info.seven.as_ref().map(|m| {
                    format!(
                        "0.7    host {}    skill {}    score {}",
                        if m.hostname.is_empty() {
                            "—"
                        } else {
                            &m.hostname
                        },
                        m.skill.map_or_else(|| "—".into(), |n| n.to_string()),
                        if m.time_score { "time" } else { "points" }
                    )
                });
                self.console.print(line);
                if let Some(details) = details {
                    self.console.print(details);
                }
                let description = self.active_client().map_description.clone();
                for line in description.lines() {
                    self.console.print(line);
                }
                if let Some(s) = self.active_client().snapshot()
                    && let Some(game) = s.match7()
                {
                    let total = game.players[0] + game.players[1];
                    let count = s
                        .spectator_count_without(self.partner_client().and_then(Client::snapshot))
                        .unwrap_or_default();
                    let mut line = format!(
                        "0.7    {:?}    players {total}    watching {count}",
                        game.phase
                    );
                    if matches!(
                        game.phase,
                        rivive::snapshot::Phase7::Warmup | rivive::snapshot::Phase7::Paused
                    ) && total > 0
                    {
                        line.push_str(&format!("    ready {}/{total}", game.ready));
                    }
                    if game.survival {
                        line.push_str(&format!("    alive {}", game.alive[0] + game.alive[1]));
                    }
                    self.console.print(line);
                }
                if let Some(rules) = self.active_client().server_settings7() {
                    self.console.print(format!(
                        "0.7    player slots {}    team lock {}    auto balance {}",
                        rules.player_slots, rules.team_lock, rules.team_balance
                    ));
                    self.console.print(format!(
                        "Votes    kick {}    minimum {}    spectate {}",
                        rules.kick_vote, rules.kick_min, rules.spec_vote
                    ));
                }
            }
            "status" => {
                if self.client.is_some() {
                    let c = self.active_client();
                    let view = c.snapshot().and_then(|s| {
                        let (id, _) = s.spectator_view()?;
                        Some(match s.spectator_flag() {
                            Some(flag) => super::spectator::flag_label(flag, self.ru).to_owned(),
                            None if id >= 0 => format!("{id}  {}", s.name(id)),
                            None => tr("Free view", "Свободная камера").to_owned(),
                        })
                    });
                    let player = c
                        .snapshot()
                        .and_then(|s| s.local_id().map(|id| s.name(id)))
                        .unwrap_or_default();
                    self.console.print(format!(
                        "{:?}   {}   {}   {}   ·   {} snapshots   ·   {} resyncs",
                        c.state(),
                        self.address,
                        c.map_name,
                        player,
                        c.snapshots,
                        c.resyncs
                    ));
                    if let Some(view) = view {
                        self.console
                            .print(format!("{}    {view}", tr("Spectating", "Наблюдение")));
                    }
                } else {
                    self.console.print(tr("Disconnected", "Нет подключения"));
                }
            }
            "start_video" | "stop_video" | "video_status" => {
                let status = self.video_command(&name, binds::unquote(arg))?;
                self.console.print(status);
            }
            "record"
            | "record6"
            | "stoprecord"
            | "add_demomarker"
            | "demos"
            | "play"
            | "demo_seek"
            | "demo_status"
            | "demo_live"
            | "demo_speed"
            | "demo_play"
            | "demo_slice_start"
            | "cl_demo_slice_begin"
            | "cl_demo_slice_end"
            | "demo_slice_end"
            | "demo_pause"
            | "demo_clip"
            | "demo_clip6"
            | "save_replay"
            | "cl_replays"
            | "cl_replay_length"
            | "cl_auto_race_record"
            | "cl_race_record_server_control"
            | "cl_demo_name"
            | "cl_auto_demo_record"
            | "cl_auto_demo_max"
            | "cl_auto_demo_on_connect" => {
                let result = self.demo_command(&name, binds::unquote(arg))?;
                self.console.print(result);
            }
            "cl_reconnect_timeout" | "cl_reconnect_full" => {
                let setting = if name == "cl_reconnect_full" {
                    &mut self.reconnect_full
                } else {
                    &mut self.reconnect_timeout
                };
                if !arg.is_empty() {
                    *setting = arg.parse().ok().filter(|n| *n <= 600).context("0–600 s")?;
                    if *setting == 0
                        && self.pending.as_ref().is_some_and(|p| {
                            matches!(
                                (name.as_str(), p.reason),
                                ("cl_reconnect_full", rivive::RetryReason::Full)
                                    | ("cl_reconnect_timeout", rivive::RetryReason::Timeout)
                            )
                        })
                    {
                        self.pending = None;
                    }
                }
                self.console.print(format!("{name}  {setting}"));
            }
            "reconnect" => {
                ensure!(self.editor.is_none(), "close editor first");
                if self.pending.is_some() {
                    self.retry_now()?;
                } else {
                    ensure!(
                        self.client.as_ref().is_none_or(|c| c.playback().is_none()),
                        "stop playback first"
                    );
                    let password = std::mem::take(&mut self.config.password);
                    self.disconnect();
                    self.config.password = password;
                    self.connect();
                    ensure!(self.client.is_some(), "{}", self.error);
                }
            }
            "ghosts"
            | "ghost_record"
            | "ghost_stop"
            | "ghost_load"
            | "ghost_add"
            | "ghost_active"
            | "gplay"
            | "ghost_play"
            | "ghost_unload"
            | "cl_race_ghost"
            | "cl_race_show_ghost"
            | "cl_race_save_ghost"
            | "cl_race_ghost_alpha" => {
                let value = self.ghost_command(&name, binds::unquote(arg))?;
                self.console.print(value);
            }
            "cl_editor" => {
                match arg {
                    "1" if self.editor.is_none() => self.editor_command("editor", "")?,
                    "0" if self.editor.is_some() => {
                        ensure!(
                            self.client.is_none() && self.local.is_none(),
                            "stop playtesting first"
                        );
                        ensure!(
                            self.editor.as_mut().unwrap().confirm_close(),
                            "unsaved changes, repeat cl_editor 0 to discard"
                        );
                        self.editor = None;
                        self.keys.reset();
                    }
                    "" | "0" | "1" => {}
                    _ => bail!("cl_editor 0 / 1"),
                }
                self.console
                    .print(format!("cl_editor  {}", u8::from(self.editor.is_some())));
            }
            "editor" | "editor_test" | "editor_new" | "editor_save_as" | "editor_save_copy"
            | "editor_backup" | "editor_backups" | "editor_recover" => {
                self.editor_command(&name, binds::unquote(arg))?;
                self.console.print(name);
            }
            "editor_add_tile_layer"
            | "editor_set_tile"
            | "editor_add_quad_layer"
            | "editor_add_quad"
            | "editor_add_image"
            | "editor_add_sound"
            | "editor_add_env"
            | "editor_add_env_point"
            | "editor_add_sound_layer"
            | "editor_add_sound_source"
            | "editor_tune_zone"
            | "editor_zone_list" => {
                let out = self.editor_art_command(&name, arg)?;
                for line in out.lines() {
                    self.console.print(line);
                }
            }
            "connect" => {
                ensure!(self.editor.is_none(), "close editor first");
                ensure!(self.client.is_none(), "disconnect first");
                let address = if arg.is_empty() {
                    self.address.as_str()
                } else {
                    binds::unquote(arg)
                };
                ensure!(
                    !address.is_empty() && address.len() <= 160,
                    "connect <host[:port]>"
                );
                if address != self.address {
                    self.config.password.clear();
                }
                self.address = address.into();
                self.connect();
                ensure!(self.client.is_some(), "{}", self.error);
                self.console.print(format!(
                    "{}  {}",
                    tr("Connecting", "Подключение"),
                    self.address
                ));
            }
            "disconnect" => {
                ensure!(
                    self.client.is_some() || self.pending.is_some(),
                    "Not connected"
                );
                self.disconnect();
                self.console.print(tr("Disconnected", "Отключено"));
            }
            "player_name"
            | "player_clan"
            | "player_country"
            | "player_skin"
            | "player_use_custom_color"
            | "player_color_body"
            | "player_color_feet"
            | "dummy_clan"
            | "dummy_country"
            | "dummy_name"
            | "dummy_skin"
            | "dummy_use_custom_color"
            | "dummy_color_body"
            | "dummy_color_feet" => {
                let mut cfg = self.config.clone();
                let dummy = name.starts_with("dummy_");
                let field = name.split_once('_').unwrap().1;
                let value = binds::unquote(arg);
                let colors = if dummy {
                    &mut cfg.dummy_colors
                } else {
                    &mut cfg.colors
                };
                let display = match field {
                    "color_body" | "color_feet" => {
                        let n = if field == "color_body" {
                            &mut colors.body
                        } else {
                            &mut colors.feet
                        };
                        if !arg.is_empty() {
                            let raw = if let Some(hex) = value.strip_prefix("0x") {
                                i32::from_str_radix(hex, 16)?
                            } else {
                                value.parse()?
                            };
                            ensure!((0..=0xffffff).contains(&raw), "expected 0..16777215");
                            *n = raw;
                        }
                        n.to_string()
                    }
                    "use_custom_color" => {
                        if !arg.is_empty() {
                            ensure!(matches!(value, "0" | "1"), "expected 0 or 1");
                            colors.enabled = value == "1";
                        }
                        i32::from(colors.enabled).to_string()
                    }
                    "country" => {
                        if !arg.is_empty() {
                            let n = value.parse()?;
                            ensure!((-1..=999).contains(&n), "expected -1..999");
                            if dummy {
                                cfg.dummy_country = Some(n)
                            } else {
                                cfg.country = n;
                            }
                        }
                        if dummy {
                            cfg.dummy_country.unwrap_or(cfg.country)
                        } else {
                            cfg.country
                        }
                        .to_string()
                    }
                    "skin" => {
                        let skin = if dummy {
                            &mut cfg.dummy_skin
                        } else {
                            &mut cfg.skin
                        };
                        if !arg.is_empty() {
                            ensure!(
                                skin::online::valid(value) && self.skin_settings.allows(value),
                                "invalid or restricted skin"
                            );
                            ensure!(
                                self.skin_names.iter().any(|s| s == value)
                                    || self.skin_settings.enabled,
                                "unknown skin"
                            );
                            *skin = value.into();
                        }
                        skin.clone()
                    }
                    "clan" => {
                        if !arg.is_empty() {
                            ensure!(
                                value.len() < 12 && !value.chars().any(char::is_control),
                                "clan must be at most 11 UTF-8 bytes"
                            );
                            if dummy {
                                cfg.dummy_clan = Some(value.into())
                            } else {
                                cfg.clan = value.into();
                            }
                        }
                        if dummy {
                            cfg.dummy_clan.clone().unwrap_or_else(|| cfg.clan.clone())
                        } else {
                            cfg.clan.clone()
                        }
                    }
                    _ => {
                        let who = if dummy {
                            &mut cfg.dummy_name
                        } else {
                            &mut cfg.name
                        };
                        if !arg.is_empty() {
                            ensure!(
                                (dummy || !value.trim().is_empty())
                                    && value.len() < 16
                                    && !value.chars().any(char::is_control),
                                "name must be at most 15 UTF-8 bytes"
                            );
                            *who = value.into();
                        }
                        who.clone()
                    }
                };
                if !arg.is_empty() {
                    if let Some(main) = &mut self.client {
                        main.update_profile(&cfg)?;
                    }
                    if let Some(d) = &mut self.dummy {
                        d.client.update_profile(&cfg)?;
                    }
                    self.config = cfg;
                }
                self.console.print(format!("{name}  {display}"));
            }
            "votes" | "motd" => {
                ensure!(self.client.is_some(), "Not connected");
                let c = self.active_client();
                let lines: Vec<String> = if name == "motd" {
                    c.map_description
                        .lines()
                        .chain(c.motd.lines())
                        .map(String::from)
                        .collect()
                } else {
                    let search = arg.to_lowercase();
                    c.vote_options
                        .iter()
                        .enumerate()
                        .filter(|(_, v)| v.to_lowercase().contains(&search))
                        .take(250)
                        .map(|(i, v)| format!("{}   {v}", i + 1))
                        .collect()
                };
                if name == "votes" && c.receiving_vote_options {
                    self.console
                        .print(tr("Loading options…", "Загрузка вариантов…"));
                } else if lines.is_empty() {
                    self.console.print(tr("No entries", "Нет записей"));
                }
                for line in lines {
                    self.console.print(line);
                }
            }
            "ignore" | "unignore" | "ignores" => {
                let c = self.client.as_mut().context("Not connected")?;
                if name == "ignores" {
                    let names = c.chat.ignored().collect::<Vec<_>>().join(", ");
                    self.console.print(if names.is_empty() {
                        tr("No entries", "Нет записей").to_owned()
                    } else {
                        names
                    });
                } else {
                    let player = binds::unquote(arg);
                    c.chat.ignore(player, name == "ignore")?;
                    if let Some(d) = &mut self.dummy {
                        d.client.chat.ignore(player, name == "ignore")?;
                    }
                    self.console.print(format!("{name}  {player}"));
                }
            }
            "set_view" | "set_view_relative" | "goto_switch" | "goto_tele" => {
                let c = match &mut self.dummy {
                    Some(d) if d.active => &mut d.client,
                    _ => self.client.as_mut().context("Not connected")?,
                };
                self.console.print(self.controls.locate(c, &name, arg)?);
            }
            "tp_to_cursor" | "tp_dummy_to_cursor" => {
                ensure!(arg.is_empty(), "{name}");
                self.teleport_to_cursor(name == "tp_dummy_to_cursor")?;
            }
            "spec_lock" => {
                let lock = match arg {
                    "" => !self.controls.spec_lock,
                    "0" => false,
                    "1" => true,
                    _ => bail!("spec_lock 0 / 1"),
                };
                let c = match &mut self.dummy {
                    Some(d) if d.active => &mut d.client,
                    _ => self.client.as_mut().context("Not connected")?,
                };
                self.controls.lock_view(c, lock)?;
                self.console.print(format!("spec_lock  {}", u8::from(lock)));
            }
            "spectate" | "spectate_next" | "spectate_previous" | "spectate_closest"
            | "spectate_multiview" => {
                let c = match &mut self.dummy {
                    Some(d) if d.active => &mut d.client,
                    _ => self.client.as_mut().context("Not connected")?,
                };
                if name == "spectate_multiview" {
                    if arg.eq_ignore_ascii_case("auto") {
                        ensure!(
                            self.controls.auto_multiview(c, &self.keys)?,
                            "No group in view"
                        );
                        return Ok(());
                    }
                    self.controls.toggle_multiview(
                        c,
                        arg.parse().context("spectate_multiview <id|auto>")?,
                    )?;
                    return Ok(());
                }
                let (action, id) = match name.as_str() {
                    "spectate" => (Action::Spectate, Some(super::spectator::parse_target(arg)?)),
                    "spectate_next" => (Action::SpecNext, None),
                    "spectate_previous" => (Action::SpecPrevious, None),
                    _ => (Action::SpecClosest, None),
                };
                ensure!(id.is_some() || arg.is_empty(), "{name}");
                self.controls.spectate(c, action, id)?;
            }
            "team" | "emote" | "say" | "say_team" | "whisper" | "kill" | "ready_change"
            | "vote" | "callvote" => {
                let c = match &mut self.dummy {
                    Some(d) if d.active => &mut d.client,
                    _ => self.client.as_mut().context("Not connected")?,
                };
                ensure!(c.state() == State::Online, "Not online");
                match name.as_str() {
                    "team" => c.set_team(binds::parse_team(arg)?)?,
                    "whisper" => {
                        let (id, text) = split(arg);
                        c.whisper(
                            id.parse().context("whisper <id> <message>")?,
                            &binds::chat_text(text)?,
                        )?;
                    }
                    "emote" => c.emoticon(arg.parse()?)?,
                    "ready_change" => {
                        ensure!(arg.is_empty(), "ready_change");
                        c.ready_change()?;
                    }
                    "kill" => {
                        ensure!(arg.is_empty(), "kill");
                        c.kill()?;
                    }
                    "callvote" => {
                        let (number, reason) = split(arg);
                        let index = number
                            .parse::<usize>()
                            .ok()
                            .and_then(|i| i.checked_sub(1))
                            .context("callvote <number> [reason]")?;
                        c.call_vote(index, reason)?;
                    }
                    "vote" => {
                        ensure!(matches!(arg, "yes" | "no"), "vote yes / no");
                        c.vote(arg == "yes")?;
                    }
                    _ => c.say(&binds::chat_text(arg)?, name == "say_team")?,
                }
            }
            "dummy_reset" => {
                ensure!(arg.is_empty(), "dummy_reset");
                self.dummy_reset();
            }
            n if self.dummy_settings.field(n).is_some() => {
                let field = self.dummy_settings.field(n).unwrap();
                if !arg.is_empty() {
                    let v = arg.parse::<u8>()?;
                    let max = if n == "cl_dummy_resetonswitch" { 2 } else { 1 };
                    ensure!(v <= max, "{n} 0..{max}");
                    *field = v;
                }
                self.console.print(format!("{n}  {field}"));
            }
            "conn_timeout" | "conn_resend_requests_per_second" => {
                if !arg.is_empty() {
                    self.set_connection_value(&name, arg.parse()?)?;
                }
                self.console.print(format!(
                    "{name}  {}",
                    self.config.connection.field(&name).unwrap().0
                ));
            }
            "bindaddr" | "net_reset" | "cl_port" | "cl_contact_port" | "cl_dummy_port" => {
                self.network_command(&name, arg)?
            }
            "dummy_status" => {
                let state = self.dummy.as_ref().map_or_else(
                    || tr("Disconnected", "Нет подключения").to_owned(),
                    |d| {
                        format!(
                            "{:?}   ·   UDP {}",
                            d.client.state(),
                            d.client.local_port().unwrap_or_default()
                        )
                    },
                );
                self.console.print(format!("Dummy   {state}"));
                for &key in COMMANDS.iter().filter(|n| n.starts_with("cl_dummy")) {
                    self.command(key)?;
                }
            }
            "dummy_toggle" | "dummy_connect" | "dummy_disconnect" => {
                ensure!(arg.is_empty(), "{cmd}");
                let connect =
                    name == "dummy_connect" || name == "dummy_toggle" && self.dummy.is_none();
                self.set_dummy_connection(connect)?;
                self.console.print(if connect {
                    tr("Connecting dummy", "Подключение Dummy")
                } else {
                    tr("Dummy disconnected", "Dummy отключён")
                });
            }
            "cl_dummy" | "cl_dummy_copy_moves" | "cl_dummy_hammer" => {
                let action = match name.as_str() {
                    "cl_dummy" => Action::Swap,
                    "cl_dummy_copy_moves" => Action::Copy,
                    _ => Action::Hammer,
                };
                let enable = match arg {
                    "" => None,
                    "1" => Some(true),
                    "0" => Some(false),
                    _ => bail!("{cmd} 0 / 1"),
                };
                let state = self.dummy_setting(action, enable)?;
                if name == "cl_dummy" && arg.is_empty() {
                    self.console.print("dummy_connect   ·   cl_dummy 0 / 1   ·   dummy_status   ·   dummy_disconnect");
                }
                self.console.print(format!("{name}  {}", u8::from(state)));
            }
            n if rivive::PredictionOptions::NAMES.contains(&n) => {
                let opts = &mut self.config.prediction_options;
                if !arg.is_empty() {
                    opts.set(n, arg.parse()?)?;
                    if let Some(c) = &mut self.client {
                        c.set_prediction_options(*opts);
                    }
                    if let Some(d) = &mut self.dummy {
                        d.client.set_prediction_options(*opts);
                    }
                }
                self.console.print(format!("{n}  {}", opts.get(n).unwrap()));
            }
            "cl_antiping_weapons" | "cl_antiping_preinput" => {
                if !arg.is_empty() {
                    ensure!(matches!(arg, "0" | "1"), "{cmd} 0 / 1");
                    self.set_prediction_flag(&name, arg == "1");
                }
                let enabled = if name == "cl_antiping_weapons" {
                    self.config.predict_weapons
                } else {
                    self.config.preinput
                };
                self.console.print(format!("{name}  {}", u8::from(enabled)));
            }
            "inp_mousesens" => {
                if !arg.is_empty() {
                    let n = arg
                        .parse::<i32>()
                        .ok()
                        .filter(|n| (1..=input::MOUSE_SENS_MAX).contains(n))
                        .context("inp_mousesens 1–100000")?;
                    self.keys.sensitivity = n as f32 / 100.;
                }
                self.console.print(format!(
                    "inp_mousesens  {:.0}",
                    self.keys.sensitivity * 100.
                ));
            }
            "zoom" | "zoom+" | "zoom-" => {
                if self.controls.multi.count() > 0 {
                    let level = self.controls.multi.adjust(&name, arg)?;
                    self.console.print(format!("multi-view zoom  {level:.2}"));
                    return Ok(());
                }
                self.change_zoom(&name, arg)?;
                self.console.print(format!(
                    "zoom  {:.2}   ×{:.2}",
                    camera::level(self.zoom),
                    self.zoom
                ));
            }
            "snd_volume"
            | "snd_game_volume"
            | "snd_chat_volume"
            | "snd_ambient_volume"
            | "snd_background_music_volume" => {
                let level = match name.as_str() {
                    "snd_game_volume" => &mut self.levels.game,
                    "snd_ambient_volume" => &mut self.levels.ambient,
                    "snd_background_music_volume" => &mut self.levels.music,
                    "snd_chat_volume" => &mut self.levels.chat,
                    _ => &mut self.levels.master,
                };
                if !arg.is_empty() {
                    *level = arg
                        .parse::<u8>()
                        .ok()
                        .filter(|n| *n <= 100)
                        .with_context(|| format!("{cmd} 0–100"))?;
                }
                self.console.print(format!("{name}  {level}%"));
            }
            "snd_enable" => {
                if !arg.is_empty() {
                    ensure!(matches!(arg, "0" | "1"), "snd_enable 0 / 1");
                    self.muted = arg == "0";
                }
                self.console
                    .print(format!("snd_enable  {}", u8::from(!self.muted)));
            }
            "reset" => {
                let key = binds::unquote(arg).to_ascii_lowercase();
                let value = defaults::values().get(&key).context("reset <setting>")?;
                self.command(&format!("{key} {value}"))?;
            }
            "toggle" => self.toggle_setting(arg)?,
            "bind" | "binds" | "unbind" => {
                let (key, action) = split(arg);
                if key.is_empty() && name == "binds" {
                    for binding in self.keys.bindings.list() {
                        self.console.print(binding);
                    }
                } else {
                    ensure!(!key.is_empty(), "bind <key> [action]");
                    if name == "unbind" {
                        ensure!(action.is_empty(), "unbind <key>");
                        self.keys.bindings.bind(key, "")?;
                    } else if !action.is_empty() {
                        ensure!(name == "bind", "binds [key]");
                        self.keys.bindings.bind(key, action)?;
                    }
                    self.console.print(self.keys.bindings.describe(key)?);
                }
            }
            "unbindall" | "binds_reset" => {
                ensure!(arg.is_empty(), "{cmd}");
                if name == "unbindall" {
                    self.keys.bindings.clear();
                } else {
                    self.keys.bindings = binds::Bindings::default();
                }
                self.console.print(format!(
                    "{}  {}",
                    tr("Bindings", "Привязки"),
                    self.keys.bindings.list().count()
                ));
            }
            "actions" => {
                let names: Vec<_> = binds::actions().collect();
                for chunk in names.chunks(4) {
                    self.console.print(chunk.join("     "));
                }
            }
            _ => bail!(
                "{} '{cmd}'   ·   help",
                tr("Unknown command", "Неизвестная команда")
            ),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    pub(super) fn app() -> App {
        App::new(vec2(1024., 720.), Config::default(), None, true)
    }

    fn key(a: &mut App, code: KeyCode, text: Option<&str>) {
        a.keys.press(code, false, text);
        a.console_key_input();
        a.keys.release_key(code);
    }

    #[test]
    fn console_lines_keep_event_order_between_frames() {
        let mut a = app();
        key(&mut a, KeyCode::F1, None);
        key(&mut a, KeyCode::KeyZ, Some("zoom -28"));
        key(&mut a, KeyCode::Enter, Some("\r"));
        assert!(a.zoom > 230.);
        key(&mut a, KeyCode::KeyC, Some("cl_limit_max_zoom_level 0"));
        key(&mut a, KeyCode::NumpadEnter, None);
        key(&mut a, KeyCode::KeyZ, Some("zoom -42"));
        key(&mut a, KeyCode::Enter, None);
        key(&mut a, KeyCode::KeyA, Some("следующая"));
        a.console_input();
        assert!(a.zoom > 1700.);
        assert_eq!(a.console.history.len(), 3);
        assert_eq!(a.console.input, "следующая");
    }

    #[test]
    fn console_edits_and_dialogs_keep_keyboard_ownership() {
        let mut a = app();
        a.keys.game_menu = true;
        key(&mut a, KeyCode::F1, None);
        assert!(!a.keys.console_open);
        a.keys.reset();
        a.keys.game_menu = false;
        key(&mut a, KeyCode::F1, None);
        key(&mut a, KeyCode::KeyA, Some("тка"));
        key(&mut a, KeyCode::ArrowLeft, None);
        key(&mut a, KeyCode::ArrowLeft, None);
        key(&mut a, KeyCode::KeyB, Some("иш"));
        assert_eq!(a.console.input, "тишка");
        a.keys.confirmation = Some(confirmation::Request::Quit);
        key(&mut a, KeyCode::Enter, None);
        assert!(a.console.history.is_empty());
        assert_eq!(a.console.input, "тишка");
        assert!(a.keys.enter());
    }

    #[test]
    fn eye_options_check_ranges_and_profiles() -> Result<()> {
        let mut a = app();
        a.command("player_default_eyes 3")?;
        a.command("dummy_default_eyes 4")?;
        a.command("cl_eye_duration 42")?;
        a.command("cl_eye_wheel 0")?;
        a.command(r#"cl_run_on_join "showall 1""#)?;
        for bad in [
            "cl_eye_duration 0",
            "cl_eye_duration 1000000",
            "cl_eye_wheel 2",
            "dummy_default_eyes -1",
            "player_default_eyes 6",
        ] {
            assert!(a.command(bad).is_err());
        }
        let j = &a.config.join;
        assert_eq!(j.eyes, [3, 4]);
        assert_eq!(j.run_on_join, "showall 1");
        assert_eq!(j.eye_duration, 42);
        assert!(!j.eye_wheel);
        a.command(r#"cl_run_on_join """#)?;
        assert!(a.config.join.run_on_join.is_empty());
        Ok(())
    }

    #[test]
    #[ignore = "requires DDNET_SERVER and loopback UDP"]
    fn eye_wheel_and_profiles_on_original_server() -> Result<()> {
        use rivive::snapshot::CHARACTER;
        let (_server, addr) = crate::test_server::start_with(&["sv_eye_emote_change_delay 0"])?;
        let mut a = app();
        a.config.cache = None;
        a.keys.focused = true;
        a.command("player_default_eyes 2")?;
        a.command("dummy_default_eyes 4")?;
        a.command("cl_eye_duration 30")?;
        a.command("cl_run_on_join showall 1")?;
        a.command(&format!("connect {addr}"))?;
        let view = View::new(Vec2::ZERO, 1., a.keys.size);
        let step = |a: &mut App| -> Result<()> {
            a.update_players(view)?;
            a.keys.finish();
            std::thread::sleep(Duration::from_millis(2));
            Ok(())
        };
        let start = Instant::now();
        while a.active_client().state() != State::Online {
            ensure!(start.elapsed() < Duration::from_secs(8), "main offline");
            step(&mut a)?;
        }
        a.command("dummy_connect")?;
        while a.dummy.as_ref().unwrap().client.snapshots < 6 {
            ensure!(start.elapsed() < Duration::from_secs(8), "dummy offline");
            step(&mut a)?;
        }
        // The server forces blink on an AFK character until its first input change.
        a.command("cl_dummy 1")?;
        a.keys.swap_aim(&mut vec2(-160., 26.));
        let visible = |a: &App| -> Option<[[i32; 2]; 2]> {
            let main = a.client.as_ref()?.snapshot()?;
            let dummy = a.dummy.as_ref()?.client.snapshot()?;
            let eyes = |s: &rivive::snapshot::Snapshot| {
                Some([
                    s.get(CHARACTER, main.local_id()?)?[20],
                    s.get(CHARACTER, dummy.local_id()?)?[20],
                ])
            };
            Some([eyes(main)?, eyes(dummy)?])
        };
        while visible(&a) != Some([[2, 4]; 2]) {
            ensure!(
                start.elapsed() < Duration::from_secs(10),
                "default eyes mismatch {:?}",
                visible(&a)
            );
            step(&mut a)?;
        }
        for c in [
            a.client.as_ref().unwrap(),
            &a.dummy.as_ref().unwrap().client,
        ] {
            assert!(c.eye_wheel_allowed());
            assert!(c.messages.iter().any(|m| m.contains("now see all tees")));
        }
        a.keys.press(KeyCode::ShiftLeft, false, None);
        step(&mut a)?;
        assert!(a.controls.icons);
        a.keys.emote_cursor = vec2(-80., 0.);
        a.keys.release_key(KeyCode::ShiftLeft);
        step(&mut a)?;
        while visible(&a) != Some([[2, 3]; 2]) {
            ensure!(
                start.elapsed() < Duration::from_secs(12),
                "eye command not visible {:?}",
                visible(&a)
            );
            step(&mut a)?;
        }
        a.keys.press(KeyCode::ShiftLeft, false, None);
        step(&mut a)?;
        a.keys.emote_cursor = vec2(160., 0.);
        a.keys.press(KeyCode::Escape, false, None);
        a.pause_input();
        step(&mut a)?;
        assert!(!a.controls.icons && !a.keys.game_menu);
        a.keys.release_key(KeyCode::Escape);
        a.keys.release_key(KeyCode::ShiftLeft);
        step(&mut a)?;
        a.command("toggle cl_eye_wheel 0 1")?;
        assert!(!a.active_client().eye_wheel_allowed());
        assert!(!a.client.as_ref().unwrap().eye_wheel_allowed());
        eprintln!(
            "Both clients saw [happy, angry] on join and [happy, surprise] after Shift on dummy"
        );
        Ok(())
    }

    #[test]
    fn complete_map_argument_in_remote_console() {
        let mut remote = rivive::Rcon::default();
        remote.commands.insert("sv_map".into(), Default::default());
        remote
            .maps
            .extend(["Sunny Side Up".to_string(), "Tutorial".to_string()]);
        let mut c = Console::default();
        c.replace("sv_map su".to_string());
        c.complete_remote(&remote);
        assert_eq!(c.input, "sv_map \"Sunny Side Up\"");
        c.replace("change_map tut".to_string());
        c.complete_remote(&remote);
        assert_eq!(c.input, "change_map tut");
    }
    #[test]
    fn wrapping_keeps_words_and_multibyte_input() {
        let parts = wrap("bind вбвгде", 4., |_| 1.);
        assert_eq!(parts.concat(), "bind вбвгде");
        assert!(parts.iter().all(|p| p.chars().count() <= 4));
        assert_eq!(wrap("say Привет", 7., |_| 1.), vec!["say ", "Привет"]);
    }

    #[test]
    fn history_preserves_draft_and_completes_actions() {
        let mut c = Console::default();
        c.history.push_back("say Привет".into());
        c.history.push_back("help".into());
        c.replace("inp_m".into());
        c.recall(true);
        assert_eq!(c.input, "help");
        c.recall(true);
        assert_eq!(c.input, "say Привет");
        assert_eq!(c.cursor, c.input.len());
        c.recall(false);
        c.recall(false);
        c.complete();
        assert_eq!(c.input, "inp_mousesens ");
        c.replace("bind mouse4 +ju".into());
        c.complete();
        assert_eq!(c.input, "bind mouse4 +jump ");
    }

    #[test]
    fn native_parts_and_independent_profiles() -> Result<()> {
        let mut app = app();
        app.command("player7_skin fox")?;
        app.command("dummy7_skin beaver")?;
        app.command("player7_skin_marking stripes")?;
        app.command("player7_color_marking 0x88123456")?;
        app.command("player7_use_custom_color_marking 1")?;
        app.command("dummy7_skin_decoration hair")?;
        let skin = app.config.skin7.as_ref().unwrap();
        assert_eq!(skin.colors[1] as u32, 0x88123456);
        assert_eq!(skin.parts[1], "stripes");
        assert_eq!(skin.parts[0], "fox");
        assert_eq!(app.config.skin, "default");
        assert_eq!(app.config.dummy_skin7.as_ref().unwrap().parts[2], "hair");
        let before = app.config.skin7.clone();
        for line in [
            "player7_skin_body ../foo",
            "player7_skin x_ninja",
            "player7_color_body 0xffffffff",
            "player7_use_custom_color_hands 2",
            "player7_skin_feet fox",
        ] {
            assert!(app.command(line).is_err(), "{line}");
        }
        assert_eq!(app.config.skin7, before);
        app.command(r#"player7_skin_marking """#)?;
        assert_eq!(app.config.skin7.as_ref().unwrap().parts[1], "");
        app.command("player7_skin auto")?;
        assert!(app.config.skin7.is_none() && app.config.dummy_skin7.is_some());
        Ok(())
    }

    #[test]
    fn separate_tee_profiles_and_invalid_values() -> Result<()> {
        let mut app = app();
        for cmd in [
            "player_use_custom_color 1",
            "player_color_body 0x55ff00",
            "player_color_feet 65280",
            "player_clan Rivive",
            "dummy_skin default",
            "dummy_name Buddy",
        ] {
            app.command(cmd)?;
        }
        assert_eq!(app.config.colors.packed(), Some([0x55ff00, 65280]));
        assert_eq!(app.config.dummy_colors.packed(), None);
        for cmd in [
            "player_skin ../missing",
            "dummy_skin https://example.org",
            "cl_download_skins 2",
            "cl_skin_download_url file:///tmp/",
            "cl_skin_community_download_url http://example.org/",
            "player_country 1000",
            "player_color_body -2",
            "dummy_name 1234567890123456",
            "player_use_custom_color 2",
        ] {
            assert!(app.command(cmd).is_err());
        }
        app.command("cl_download_skins 0")?;
        assert!(app.command("player_skin missing").is_err());
        app.command("cl_download_skins 1")?;
        app.command("player_skin remote")?;
        assert_eq!(app.config.skin, "remote");
        app.command("cl_vanilla_skins_only 1")?;
        assert!(app.command("player_skin remote").is_err());
        assert_eq!(app.config.dummy_name, "Buddy");
        assert_eq!(app.config.colors.packed(), Some([0x55ff00, 65280]));
        Ok(())
    }
    #[test]
    fn local_window_commands_and_missing_demo() -> Result<()> {
        let mut a = app();
        for cmd in [
            "exit now",
            "minimize 1",
            "demo_play",
            "demo_slice_start",
            "demo_slice_end",
            "gplay",
        ] {
            assert!(a.command(cmd).is_err());
        }
        assert!(!a.console.minimize && !a.console.quit);
        a.command("minimize")?;
        assert!(a.console.minimize && !a.console.quit);
        for cmd in ["exit", "quit"] {
            a.command(cmd)?;
            assert!(std::mem::take(&mut a.console.quit));
        }
        Ok(())
    }

    #[test]
    fn benchmark_quit_validates_args_and_writes_frame_times() -> Result<()> {
        let mut a = app();
        for bad in [
            "benchmark_quit",
            "benchmark_quit 0 out.txt",
            "benchmark_quit -1 out.txt",
            "benchmark_quit abc out.txt",
            "benchmark_quit 5",
            "benchmark_quit 5 \"\"",
            "benchmark_quit 5 bad\nname.txt",
        ] {
            assert!(a.command(bad).is_err(), "{bad}");
        }
        assert!(a.console.benchmark.is_none());
        assert!(!a.console.quit);
        let path = std::env::temp_dir().join(format!("rivive-bench-{}.txt", uuid::Uuid::new_v4()));
        a.command(&format!("benchmark_quit 1 \"{}\"", path.display()))?;
        assert!(a.console.benchmark.is_some());
        assert!(!a.console.quit);
        a.step_benchmark(0.4);
        assert!(!a.console.quit);
        a.step_benchmark(0.6);
        assert!(a.console.quit);
        assert!(a.console.benchmark.is_none());
        let contents = std::fs::read_to_string(&path)?;
        let _ = std::fs::remove_file(&path);
        let lines: Vec<_> = contents.lines().collect();
        assert_eq!(lines, ["400.000", "600.000"]);
        Ok(())
    }

    #[test]
    fn dbg_lognetwork_and_leak_ip_commands() -> Result<()> {
        let mut a = app();
        assert!(a.command("dbg_lognetwork 1").is_err());
        assert!(a.command("leak_ip_address_to_all_servers 1").is_err());
        a.command("leak_ip_address_to_all_servers")?;
        a.command("dbg_lognetwork")?;
        let (sent, recv) = a
            .diagnostics
            .network_log_paths()
            .expect("network log enabled");
        assert!(sent.is_file() && recv.is_file());
        a.command("dbg_lognetwork")?;
        assert!(a.diagnostics.network_log_paths().is_none());
        let _ = std::fs::remove_file(sent);
        let _ = std::fs::remove_file(recv);
        Ok(())
    }
    #[test]
    fn sound_commands_accept_percentages_without_unmuting() -> Result<()> {
        let mut app = app();
        assert_eq!(app.levels.master, 30);
        app.command("snd_volume 17")?;
        app.command("snd_game_volume 100")?;
        app.command("snd_chat_volume 0")?;
        app.command("snd_ambient_volume 13")?;
        app.command("snd_volume")?;
        assert!(app.muted);
        for bad in [
            "snd_volume -1",
            "snd_volume 101",
            "snd_game_volume nan",
            "snd_ambient_volume 101",
            "snd_chat_volume 1.5",
        ] {
            assert!(app.command(bad).is_err());
        }
        app.command("snd_enable 1")?;
        assert!(!app.muted);
        assert_eq!(
            app.levels,
            audio::Levels {
                master: 17,
                game: 100,
                chat: 0,
                music: 0,
                ambient: 13
            }
        );
        Ok(())
    }

    #[test]
    fn console_pages_and_chat_size() -> Result<()> {
        let mut a = app();
        a.command("help")?;
        a.command("console_page_up")?;
        assert_eq!(a.console.scroll, rows(height(a.keys.size.y)));
        a.command("console_page_down")?;
        assert_eq!(a.console.scroll, 0);
        a.command("console_page_top")?;
        assert!(a.console.scroll > a.console.lines.len());
        a.command("console_page_bottom")?;
        assert_eq!(a.console.scroll, 0);
        a.remote.console.print("server line");
        a.command("clear_local_console")?;
        assert!(a.console.lines.is_empty() && !a.remote.console.lines.is_empty());
        a.command("clear_remote_console")?;
        assert!(a.remote.console.lines.is_empty());
        a.command("cl_chat_size 100")?;
        assert_eq!(
            prefs::Preferences::display(&a, "cl_chat_width")?,
            "cl_chat_width  250"
        );
        a.command("cl_chat_width 140")?;
        assert_eq!(
            prefs::Preferences::display(&a, "cl_chat_size")?,
            "cl_chat_size  56"
        );
        for bad in [
            "cl_chat_reset 2",
            "cl_chat_size 9",
            "cl_chat_width 401",
            "chat xxx",
        ] {
            assert!(a.command(bad).is_err());
        }
        Ok(())
    }

    #[test]
    fn browser_console_and_quoted_search() -> Result<()> {
        let mut a = app();
        for name in browser::NAMES {
            a.command(name)?;
        }
        a.command(r#"br_filter_string "\"Tutorial\"; Novice""#)?;
        assert_eq!(a.browser.filters.br_filter_string, r#""Tutorial"; Novice"#);
        a.command("br_filter_country_index 643")?;
        assert_eq!(
            prefs::Preferences::display(&a, "br_filter_country_index")?,
            "br_filter_country_index  643"
        );
        a.command(r#"br_filter_string """#)?;
        assert!(a.browser.filters.br_filter_string.is_empty());
        Ok(())
    }

    #[test]
    fn invalid_commands_leave_preferences_intact() -> Result<()> {
        let mut app = app();
        for name in rivive::PredictionOptions::NAMES {
            app.command(name)?;
            assert!(app.command(&format!("{name} -1")).is_err());
            assert!(app.command(&format!("{name} 501")).is_err());
        }
        app.command("cl_antiping_players 3")?;
        app.command("cl_antiping_percent 55")?;
        app.command("cl_predict_freeze 2")?;
        assert_eq!(
            app.config.prediction_options.get("cl_antiping_percent"),
            Some(55)
        );
        app.command(r#"add_friend "Rust tee" "Clan A""#)?;
        assert!(app.browser.friends.contains("Rust tee", "Other"));
        app.command("cl_friends_ignore_clan 0")?;
        assert!(!app.browser.friends.contains("Rust tee", "Other"));
        app.command(r#"remove_friend "Rust tee" "Clan A""#)?;
        app.command(r#"add_friend "" "Group""#)?;
        assert!(app.browser.friends.contains("Anyone", "Group"));
        app.command("add_foe Ann")?;
        assert!(app.config.foes.player("Ann", ""));
        app.command("remove_foe Ann")?;
        app.command("add_favorite 127.0.0.1")?;
        assert!(app.browser.favorites.contains(&"127.0.0.1:8303".parse()?));
        app.command("remove_favorite 127.0.0.1:8303")?;
        app.command("add_favorite_skin default")?;
        assert!(app.favorite_skins.contains("default"));
        app.command("remove_favorite_skin default")?;
        assert!(app.command("add_favorite example.com").is_err());
        app.command("cl_antiping_preinput 0")?;
        assert!(!app.config.preinput);
        app.command("cl_antiping_preinput 1")?;
        assert!(app.config.preinput);
        app.command("cl_prediction_margin 15")?;
        assert!(app.command("cl_prediction_margin 0").is_err());
        assert!(app.command("bind k cl_prediction_margin 0").is_err());
        assert_eq!(
            app.config.prediction_options.get("cl_prediction_margin"),
            Some(15)
        );
        app.command("inp_mousesens 1")?;
        assert_eq!(app.keys.sensitivity, 0.01);
        app.command("bind mouse4 cl_dummy 1")?;
        app.command("bind mouse5 dummy_connect")?;
        app.command("bind j dummy_disconnect")?;
        app.command("bind f zoom 6")?;
        app.command("inp_mousesens 127")?;
        assert_eq!(app.keys.sensitivity, 1.27);
        for bad in [
            "cl_antiping_preinput 2",
            "inp_mousesens 0",
            "inp_mousesens 100001",
            "inp_mousesens -1",
            "inp_mousesens NaN",
            "zoom inf",
            "bind a missing",
            "bind f1 kill",
            "say offline",
            "cl_dummy 1",
        ] {
            assert!(app.command(bad).is_err(), "{bad}");
        }
        assert_eq!(app.keys.sensitivity, 1.27);
        assert_eq!(app.zoom, 1.);
        assert_eq!(app.key(Action::Left), "A");
        app.command("unbind a")?;
        assert_eq!(app.key(Action::Left), "LEFT");
        app.command("bind j +left")?;
        assert_eq!(app.key(Action::Left), "J");
        app.command("unbindall")?;
        assert_eq!(app.key(Action::Left), "—");
        app.command("binds_reset")?;
        assert_eq!(app.key(Action::Left), "A");
        Ok(())
    }

    #[cfg(target_os = "linux")]
    #[test]
    #[ignore = "requires DDNET_SERVER and loopback UDP"]
    fn dummy_stays_on_shared_map_after_change_and_reload() -> Result<()> {
        for sixup in [false, true] {
            check_map_reload(sixup)?;
        }
        Ok(())
    }
    #[cfg(target_os = "linux")]
    fn check_map_reload(sixup: bool) -> Result<()> {
        let (server, addr) = crate::test_server::start_with(&["sv_sixup 1"])?;
        let mut app = app();
        app.config.maps = None;
        app.config.cache = None;
        app.config.visuals = true;
        app.keys.focused = true;
        let prefix = if sixup { "tw-0.7+udp://" } else { "" };
        app.command(&format!("connect {prefix}{addr}"))?;
        let view = View::new(Vec2::ZERO, 1., app.keys.size);
        let poll = |app: &mut App, epoch: u64, both: bool| -> Result<()> {
            let start = Instant::now();
            loop {
                app.update_players(view)?;
                let main = app.client.as_mut().unwrap();
                main.map_data.take();
                let ready = main.state() == State::Online && main.map_generation() == epoch;
                if both {
                    let d = app.dummy.as_ref().context("lost dummy")?;
                    ensure!(
                        d.client.state() != State::Downloading && d.client.map_data.is_none(),
                        "duplicate map"
                    );
                    if ready
                        && d.client.state() == State::Online
                        && d.client.map_generation() == epoch
                    {
                        ensure!(
                            std::sync::Arc::ptr_eq(
                                main.map.as_ref().unwrap(),
                                d.client.map.as_ref().unwrap()
                            ),
                            "different worlds"
                        );
                        return Ok(());
                    }
                } else if ready {
                    return Ok(());
                }
                ensure!(
                    start.elapsed() < Duration::from_secs(12),
                    "map generation {epoch} timed out, main {:?}, dummy {:?}",
                    main.state(),
                    app.dummy.as_ref().map(|d| d.client.state())
                );
                std::thread::sleep(Duration::from_millis(2));
            }
        };
        poll(&mut app, 1, false)?;
        app.command("dummy_connect")?;
        poll(&mut app, 1, true)?;
        app.command("cl_dummy 1")?;
        for (epoch, command) in [(2, "sv_map LearnToPlay\n"), (3, "reload\n")] {
            std::fs::write(server.1.join("test.fifo"), command)?;
            poll(&mut app, epoch, true)?;
            assert_eq!(app.active_client().map_name, "LearnToPlay");
            assert!(app.dummy.as_ref().unwrap().active);
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires DDNET_SERVER and loopback UDP"]
    fn console_on_original_server() -> Result<()> {
        let (_server, addr) = crate::test_server::start()?;
        let mut app = app();
        app.config.cache = None;
        app.keys.focused = true;
        app.keys.console_open = true;
        app.command(&format!("connect {addr}"))?;
        let view = View::new(Vec2::ZERO, 1., app.keys.size);
        let until = |app: &mut App, done: fn(&App) -> bool| -> Result<()> {
            let start = Instant::now();
            while !done(app) {
                ensure!(
                    start.elapsed() < Duration::from_secs(8),
                    "Timed out waiting for server"
                );
                app.update_players(view)?;
                std::thread::sleep(Duration::from_millis(2));
            }
            Ok(())
        };
        until(&mut app, |a| a.active_client().state() == State::Online)?;
        let port = std::net::UdpSocket::bind("0.0.0.0:0")?.local_addr()?.port();
        app.command(&format!("cl_dummy_port {port}"))?;
        app.command("dummy_clan Echo")?;
        app.command("dummy_country 643")?;
        app.command("dummy_connect")?;
        until(&mut app, |a| {
            a.dummy
                .as_ref()
                .is_some_and(|d| d.client.state() == State::Online)
        })?;
        app.command("toggle cl_dummy 0 1")?;
        assert!(app.dummy.as_ref().unwrap().active);
        assert_eq!(app.active_client().local_port(), Some(port));
        let snap = app.active_client().snapshot().unwrap();
        let id = snap.local_id().unwrap();
        assert_eq!(snap.clan(id), "Echo");
        assert_eq!(snap.country(id), Some(643));
        app.command("toggle cl_dummy 1 0")?;
        assert!(!app.dummy.as_ref().unwrap().active);
        app.command("dummy_status")?;
        app.command("cl_dummy 1")?;
        app.command("cl_dummy_copy_moves 1")?;
        app.command("cl_dummy_hammer 1")?;
        assert!(!app.dummy_setting(Action::Copy, None)?);
        app.command("say testing console")?;
        until(&mut app, |a| {
            a.client
                .as_ref()
                .unwrap()
                .messages
                .iter()
                .any(|m| m.contains("Rust tee (2): testing console"))
        })?;
        assert!(app.command("spectate 0").is_err());
        app.command("clear_chat")?;
        assert!(app.active_client().messages.is_empty());
        app.command("echo Приватная заметка")?;
        app.command("echo Приватная заметка")?;
        let msg = app.active_client().messages.back().unwrap();
        assert_eq!(msg.count, 2);
        assert_eq!(msg.sender, -2);
        assert_eq!(&**msg, "Приватная заметка");
        app.command("echo_config snd_volume")?;
        assert_eq!(
            &**app.active_client().messages.back().unwrap(),
            "snd_volume  30"
        );
        assert!(app.command("echo_config favorites").is_err());
        assert!(app.command("team 2").is_err());
        assert!(app.command("emote 16").is_err());
        app.command("emote 12")?;
        until(&mut app, |a| {
            a.client
                .as_ref()
                .unwrap()
                .emoticons
                .values()
                .any(|e| e.0 == 12)
        })?;
        assert!(
            !app.client
                .as_ref()
                .unwrap()
                .messages
                .iter()
                .any(|m| m.contains("Приватная заметка"))
        );
        app.command("team -1")?;
        until(&mut app, |a| {
            a.active_client()
                .snapshot()
                .is_some_and(|s| s.spectating() && s.spectator_view().is_some())
        })?;
        for invalid in [
            "spectate -2",
            "spectate 1",
            "spectate 128",
            "spectate foo",
            "spectate_next bad",
        ] {
            assert!(app.command(invalid).is_err(), "{invalid}");
        }
        app.command("spectate_closest")?;
        until(&mut app, |a| {
            a.active_client()
                .snapshot()
                .and_then(|s| s.spectator_view())
                .is_some_and(|v| v.0 == 0)
        })?;
        app.command("spectate -1")?;
        until(&mut app, |a| {
            a.active_client()
                .snapshot()
                .and_then(|s| s.spectator_view())
                .is_some_and(|v| v.0 == -1)
        })?;
        app.command("set_view 13 70")?;
        assert_eq!(app.controls.camera, Some(vec2(416., 2240.)));
        app.command("set_view_relative 4 -1")?;
        assert_eq!(app.controls.camera, Some(vec2(544., 2208.)));
        app.command("spectate_multiview 0")?;
        assert_eq!(app.controls.multi.count(), 1);
        assert!(app.command("spectate_multiview 1").is_err());
        app.command("spectate_multiview -1")?;
        assert_eq!(app.controls.multi.count(), 0);
        app.command("spectate_previous")?;
        until(&mut app, |a| {
            a.active_client()
                .snapshot()
                .and_then(|s| s.spectator_view())
                .is_some_and(|v| v.0 == 0)
        })?;
        app.command("dummy_disconnect")?;
        assert!(app.dummy.is_none());
        assert_eq!(app.active_client().state(), State::Online);
        app.command("disconnect")?;
        assert!(app.client.is_none());
        Ok(())
    }
}
