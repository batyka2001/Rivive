mod assets {
    include!(concat!(env!("OUT_DIR"), "/assets.rs"));
}
mod alerts;
mod audio;
mod back_button;
mod binds;
mod browser;
mod camera;
mod canvas;
mod chat;
mod confirmation;
mod console;
mod contacts;
mod controller;
mod controls;
mod country;
mod cursor;
mod demos;
mod diagnostics;
mod draw;
mod dummy;
mod editor;
mod export;
mod server_text;
pub use export::{Options as VideoOptions, render_demo};
mod game_hud;
mod ghosts;
mod hud;
mod input;
#[cfg(test)]
mod interfaces;
mod library;
mod local;
mod network;
mod notifications;
mod pause;
mod practice;
mod prefs;
mod reconnect;
mod reports;
mod runtime;
mod scene;
mod scoreboard;
mod screenshot;
mod settings;
mod settings_bind;
mod skin;
mod spectator;
mod statboard;
mod touch;
mod ui;
mod volume;
mod voting;
mod vulkan;
use anyhow::{Context, Result};
use binds::Action;
use canvas::*;
use draw::Renderer;
use glam::{Vec2, vec2};
use input::Keys;
use rivive::{Client, Config, Input, State, snapshot::PLAYER_INFO};
pub use runtime::run;
use scene::{Scene, View};
use std::time::{Duration, Instant};
use winit::keyboard::KeyCode;

// A quick tap must reach the wire. A held button sampled at high FPS
// must also release immediately, even if pressed again before the next tick.
#[derive(Default)]
struct TickButton {
    held: bool,
    sent: bool,
    press: bool,
    release: bool,
}
impl TickButton {
    fn sample(&mut self, held: bool, pressed: bool, released: bool) -> bool {
        self.held = held;
        self.release |= self.sent && (!held || (released && pressed));
        self.press |= pressed && (!self.sent || self.release);
        self.down()
    }
    fn down(&self) -> bool {
        !self.release && (self.held || self.press)
    }
    fn commit(&mut self, down: bool) {
        self.sent = down;
        self.release = false;
        if down {
            self.press = false;
        }
    }
}

#[derive(Default)]
struct Controls {
    hook_button: TickButton,
    jump_button: TickButton,
    input: Input,
    latched: dummy::Holds,
    displayed_move: (i32, bool),
    team: bool,
    chat: Option<String>,
    editor: chat::Editor,
    stats: bool,
    page: usize,
    camera: Option<Vec2>,
    manual_zoom: bool,
    spec_lock: bool,
    motion: camera::Motion,
    picker: Option<spectator::Picker>,
    multi: spectator::MultiView,
    locations: spectator::Locations,
    transition: camera::Transition,
    zoom: camera::Zoom,
    demo_target: Option<spectator::Target>,
    demo_drag: Option<Vec2>,
    icons: bool,
    action_target: Option<Vec2>,
    weapon_ticks: u8,
}
fn weapon_in_hand(c: &Client) -> Option<i32> {
    let s = c.snapshot()?;
    s.get(rivive::snapshot::CHARACTER, s.local_id()?)?[19].checked_add(1)
}

impl Controls {
    // Use one point for rendering and listening, including spectator mode.
    fn center(&self, c: &Client, now: Instant) -> Vec2 {
        if let Some(f) = self.multi.frame {
            return f.center;
        }
        if let Some(camera) = self.camera {
            return camera;
        }
        let Some(s) = c.snapshot() else {
            return Vec2::ZERO;
        };
        let demo_id = self.demo_id(s);
        let flag = match demo_id {
            Some(id) => spectator::flag_for(id),
            None => s.spectator_flag(),
        };
        if let Some(p) = flag
            .and_then(|flag| spectator::flag_center(c, s, flag, now))
            .or_else(|| demo_id.and_then(|id| spectator::position(c, s, id, now)))
        {
            return p;
        }
        let [x, y] = s
            .local_id()
            .filter(|_| s.spectator_view().is_none())
            .or_else(|| {
                s.spectator_view()
                    .is_none()
                    .then(|| {
                        s.objects(rivive::snapshot::CHARACTER)
                            .next()
                            .map(|(id, _)| id)
                    })
                    .flatten()
            })
            .and_then(|id| c.render_pose(id, now).map(|p| p.position))
            .or_else(|| {
                s.objects(12)
                    .chain(s.objects(rivive::snapshot::CHARACTER))
                    .next()
                    .map(|(_, obj)| [obj[1] as f32, obj[2] as f32])
            })
            .unwrap_or_default();
        vec2(x, y) + self.motion.offset
    }
    fn select_weapon(&mut self, weapon: i32) {
        self.input.wanted_weapon = weapon;
        self.weapon_ticks = 0;
    }
    fn start_chat(&mut self, team: bool, prefill: &str, reset: bool) {
        self.release();
        self.team = team;
        self.chat = Some(self.editor.begin(prefill, reset));
        self.input.chatting = true;
        self.input.wanted_weapon = 0;
    }
    fn update(&mut self, c: &mut Client, view: View, keys: &Keys) -> Result<()> {
        self.stats = false;
        self.input.scoreboard = false;
        if let Some(text) = &mut self.chat {
            self.editor.edit(text, keys, c);
            if keys.enter() || keys.pressed(KeyCode::Escape) {
                if keys.enter() && !text.trim().is_empty() {
                    c.say(text.trim(), self.team)?;
                    self.editor.remember(text.trim());
                }
                self.editor.cancelled = if !keys.enter() && !keys.chat.reset {
                    std::mem::take(text)
                } else {
                    String::new()
                };
                self.chat = None;
                self.input.chatting = false;
            }
            return Ok(());
        }
        if self.select_spectator(c, keys)? {
            self.input.scoreboard = false;
            return Ok(());
        }
        for action in keys.actions() {
            match action {
                Action::Chat | Action::TeamChat | Action::ChatDraft(..) => {
                    let (team, prefill) = match action {
                        Action::ChatDraft(text, team) => (*team, text.as_str()),
                        _ => (*action == Action::TeamChat, ""),
                    };
                    self.start_chat(team, prefill, keys.chat.reset);
                    return Ok(());
                }
                Action::Say(message, team) => c.say(message, *team)?,
                Action::Icon(id) => c.emoticon(*id)?,
                Action::SwitchTeam(id) => c.set_team(*id)?,
                Action::Ready if c.snapshot().is_some_and(|s| s.match7().is_some()) => {
                    c.ready_change()?
                }
                Action::Ready => c.echo("ready_change requires a 0.7 server"),
                Action::Echo(text) => c.echo(text),
                Action::ClearChat => c.messages.clear(),
                _ => {}
            }
        }
        if keys.hit(Action::Kill) {
            c.kill()?;
        }
        if keys.hit(Action::Yes) || keys.hit(Action::No) {
            c.vote(keys.hit(Action::Yes))?;
        }
        self.stats = keys.held(Action::Statboard);
        self.input.scoreboard = self.stats || keys.held(Action::Scoreboard);
        if self.input.scoreboard {
            let count = c.snapshot().map_or(0, |s| s.objects(PLAYER_INFO).count());
            let next = usize::from(keys.pressed(KeyCode::PageDown));
            self.page = (self.page + next)
                .saturating_sub(usize::from(keys.pressed(KeyCode::PageUp)))
                .min(count.saturating_sub(1) / 16);
        }
        let s = c.snapshot().context("missing player state")?;
        let spectator = s.spectating();
        if keys.hit(Action::Spectate) {
            if !spectator && s.spectator_view().is_some() && !c.classic7() {
                c.say("/spec", false)?;
            } else {
                c.set_spectator(!spectator)?;
            }
            return Ok(());
        }
        if spectator || s.spectator_view().is_some() {
            self.latched = Default::default();
            self.hook_button = TickButton::default();
            self.jump_button = TickButton::default();
            self.action_target = None;
            self.icons = false;
            let (following, pos) = s.spectator_view().unwrap_or((-1, [0, 0]));
            // Fire and weapon cycling use wrapping counters even while paused.
            self.input.set_fire(false);
            self.input = Input {
                fire: self.input.fire,
                next_weapon: self.input.next_weapon,
                prev_weapon: self.input.prev_weapon,
                scoreboard: self.input.scoreboard,
                ..Default::default()
            };
            if let Some(f) = self.multi.frame {
                self.camera = Some(f.center);
                self.input.spec_cam = true;
                self.input.target = f.center.round().as_ivec2().to_array();
            } else if (following < 0 && s.spectator_flag().is_none()) || self.spec_lock {
                let camera = self.camera.get_or_insert(Vec2::from(pos.map(|x| x as f32)));
                let axis =
                    |pos, neg| i32::from(keys.held(pos)) as f32 - i32::from(keys.held(neg)) as f32;
                let dir = vec2(
                    axis(Action::Right, Action::Left),
                    axis(Action::Preview, Action::Jump),
                );
                if !self.spec_lock {
                    *camera += keys.motion_delta / view.scale;
                    *camera += dir.normalize_or_zero() * 940. * keys.dt.min(0.1) / view.scale;
                }
                if let Some(map) = &c.map {
                    *camera =
                        camera.clamp(Vec2::ZERO, vec2(map.width as f32, map.height as f32) * 32.);
                }
                self.input.spec_cam = true;
                self.input.target = camera.round().as_ivec2().to_array();
            } else {
                self.camera = None;
            }
            if keys.camera.cl_spectator_mouseclicks != 0
                && !self.spec_lock
                && keys.hit(Action::Fire)
            {
                self.spectate(c, Action::SpecNext, None)?;
            } else if keys.camera.cl_spectator_mouseclicks != 0
                && !self.spec_lock
                && keys.hit(Action::Hook)
            {
                self.spectate(c, Action::Spectate, Some(-1))?;
            }
            return Ok(());
        }
        self.camera = None;
        self.spec_lock = false;
        self.input.spec_cam = false;
        if self.input.scoreboard || c.playback().is_some() {
            self.icons = false;
        } else {
            let open = keys.held(Action::Emote);
            if self.icons && !open {
                if let Some(icon) = keys.selected_icon() {
                    c.emoticon(icon)?;
                } else if let Some(eye) = keys.selected_eye()
                    && c.eye_wheel_allowed()
                {
                    c.eye_emote(eye)?;
                }
            }
            self.icons = open;
        }
        self.movement(keys);
        Ok(())
    }
    fn movement(&mut self, keys: &Keys) {
        self.copy_movement(keys, dummy::Settings::default());
    }
    fn copy_movement(&mut self, keys: &Keys, secondary: dummy::Settings) {
        for action in &keys.released_actions {
            self.latched.release(action);
        }
        let held = self.latched.combine(dummy::Holds::read(keys));
        self.input.show_hook = keys.held(Action::Preview);
        self.input.direction = held.dir;
        if secondary.control != 0 {
            secondary.apply(&mut self.input);
        } else {
            self.input.jump = self.jump_button.sample(
                held.jump,
                keys.hit(Action::Jump),
                keys.released_actions.contains(&Action::Jump),
            );
            self.input.hook = self.hook_button.sample(
                held.hook,
                keys.hit(Action::Hook),
                keys.released_actions.contains(&Action::Hook),
            );
            if keys.hit(Action::Fire) {
                self.input.set_fire(true);
            }
            self.input.set_fire(held.fire);
        }
        // Keep the aim sampled at the click until the next actual input packet.
        self.action_target = keys.sampled_target(self.action_target);
        let target = self.action_target.unwrap_or_else(|| keys.target());
        self.input.target = target.round().as_ivec2().to_array();
        if let Some(i) =
            (1..=5).find(|&i| keys.hit(Action::Weapon(i)) || keys.held(Action::Weapon(i)))
        {
            self.select_weapon(i);
        }
        if keys.hit(Action::Previous) {
            self.select_weapon(0);
            self.input.prev_weapon = (self.input.prev_weapon + 2) & 63;
        }
        if keys.hit(Action::Next) {
            self.select_weapon(0);
            self.input.next_weapon = (self.input.next_weapon + 2) & 63;
        }
    }
    fn release(&mut self) {
        self.hook_button = TickButton::default();
        self.jump_button = TickButton::default();
        self.picker = None;
        self.input.set_fire(false);
        self.input.direction = 0;
        self.input.show_hook = false;
        self.input.jump = false;
        self.input.hook = false;
        self.stats = false;
        self.input.scoreboard = false;
        self.action_target = None;
        self.icons = false;
    }
    fn commit_buttons(&mut self) {
        self.hook_button.commit(self.input.hook);
        self.jump_button.commit(self.input.jump);
        if !self.hook_button.press {
            self.action_target = None;
        }
        // A network tick can precede the next frame. Keep held buttons,
        // consume a tap once and deliver a queued re-press after the release.
        self.input.jump = self.jump_button.down();
        self.input.hook = self.hook_button.down();
    }
    fn send(&mut self, c: &mut Client) -> Result<()> {
        self.send_input(c, None)
    }
    fn send_input(&mut self, c: &mut Client, main: Option<&Client>) -> Result<()> {
        self.displayed_move = (self.input.direction, self.input.jump);
        let previous = c.last_input_tick();
        if let Some(primary) = main {
            c.update_dummy(&self.input, primary)?;
        } else {
            c.update(&self.input)?;
        }
        if previous != c.last_input_tick() {
            self.commit_buttons();
            // Direct input triggers a switch, but DDNet reads the requested
            // weapon from predicted input, which can trail by several ticks.
            if self.input.wanted_weapon != 0 {
                self.weapon_ticks += 1;
                if self.weapon_ticks >= 50 || weapon_in_hand(c) == Some(self.input.wanted_weapon) {
                    self.select_weapon(0);
                }
            }
        }
        Ok(())
    }
}
fn language(ru: bool) -> impl Fn(&'static str, &'static str) -> &'static str {
    move |en, russian| if ru { russian } else { en }
}

struct App {
    skin_filter: String,
    skin_settings: skin::online::Settings,
    skin_names: Vec<String>,
    local_parts7: [Vec<String>; 6],
    reload_skins: bool,
    skin_picker: Option<skin::Picker>,
    flag_picker: Option<country::Picker>,
    favorite_skins: std::collections::BTreeSet<String>,
    screenshot: screenshot::Screenshot,
    reports: reports::Reports,
    practice: Option<practice::Practice>,
    library: Option<library::Library>,
    demo_options: library::Options,
    navigation: demos::Navigation,
    demo_panel: demos::Panel,
    exporting: bool,
    video: export::Settings,
    recorder: export::Recorder,
    editor: Option<editor::Editor>,
    alerts: alerts::Display,
    welcome: server_text::Welcome,
    local: Option<local::Local>,
    show_ghost: bool,
    save_ghost: bool,
    ghost_alpha: u8,
    pending: Option<reconnect::Pending>,
    // Some(active) until the secondary socket has joined the new world.
    restore_dummy: Option<bool>,
    // Remembers a Dummy-first cross-port redirect briefly so a pair redirect
    // still transfers Dummy when Main's redirect arrives on a later tick.
    dummy_redirect: Option<(std::net::SocketAddr, bool, Instant)>,
    reconnect_timeout: u64,
    reconnect_full: u64,
    replay_job: Option<rivive::ReplayJob>,
    notice: Option<(String, Instant)>,
    console: console::Console,
    remote: console::Remote,
    keys: Keys,
    ru: bool,
    address: String,
    config: Config,
    field: Option<usize>,
    edit_dummy: bool,
    start_settings: bool,
    settings: settings::Panel,
    options: settings::Options,
    packs: settings::Packs,
    selected: bool,
    error: String,
    browser: browser::Browser,
    browsing: bool,
    client: Option<Client>,
    dummy: Option<dummy::Dummy>,
    dummy_bind: rivive::UdpBinding,
    dummy_settings: dummy::Settings,
    last_dummy: Option<Instant>,
    hud: hud::Settings,
    pause: pause::Panel,
    hud_row: usize,
    plates_page: bool,
    control_panel: controls::Panel,
    held_settings: Vec<settings_bind::Setting>,
    diagnostics: diagnostics::Overlay,
    controls: Controls,
    map: Option<Scene>,
    zoom: f32,

    levels: audio::Levels,
    voting: voting::Panel,
    ghost_panel: ghosts::Panel,
    sound_panel: volume::Panel,
    muted: bool,
    entity_background: settings::Background,
    back: back_button::BackButton,
    display: settings::Display,
    menu_theme: settings::Theme,
    last_team_save: Option<(Instant, rivive::TeamSave)>,
}
impl App {
    fn new(size: Vec2, config: Config, server: Option<&str>, muted: bool) -> Self {
        let dummy_bind = config.bind.with_port(0);
        let mut browser = browser::Browser::default();
        browser.contact = config.bind.with_port(0);
        if let Some(path) = &config.cache {
            browser.open_ping_cache(path.with_file_name("server-pings.json"));
        }
        browser.groups.cache = config
            .cache
            .as_ref()
            .map(|p| p.with_file_name("ddnet-info.json"));
        Self {
            skin_filter: String::new(),
            skin_settings: Default::default(),
            skin_names: skin::names(),
            local_parts7: Default::default(),
            reload_skins: false,
            skin_picker: None,
            flag_picker: None,
            favorite_skins: Default::default(),
            screenshot: Default::default(),
            reports: Default::default(),
            practice: None,
            library: None,
            demo_options: Default::default(),
            navigation: Default::default(),
            demo_panel: Default::default(),
            exporting: false,
            video: Default::default(),
            recorder: Default::default(),
            editor: None,
            alerts: Default::default(),
            welcome: Default::default(),
            local: None,
            show_ghost: true,
            save_ghost: true,
            ghost_alpha: 40,
            pending: None,
            restore_dummy: None,
            dummy_redirect: None,
            reconnect_full: 5,
            reconnect_timeout: 120,
            replay_job: None,
            notice: None,
            console: console::Console::default(),
            remote: Default::default(),
            keys: Keys::new(size),
            ru: false,
            config,
            address: server.unwrap_or("127.0.0.1:8303").into(),
            field: None,
            edit_dummy: false,
            start_settings: false,
            settings: Default::default(),
            options: Default::default(),
            packs: Default::default(),
            selected: false,
            error: String::new(),
            client: None,
            dummy: None,
            dummy_bind,
            dummy_settings: Default::default(),
            last_dummy: None,
            pause: Default::default(),
            hud: hud::Settings::default(),
            hud_row: 0,
            plates_page: false,
            control_panel: Default::default(),
            held_settings: Vec::new(),
            diagnostics: Default::default(),
            controls: Controls::default(),
            map: None,
            zoom: 1.,

            levels: audio::Levels::default(),
            voting: Default::default(),
            ghost_panel: Default::default(),
            sound_panel: volume::Panel::default(),
            muted,
            entity_background: Default::default(),
            back: Default::default(),
            display: settings::Display::default(),
            menu_theme: settings::Theme::default(),
            last_team_save: None,
            browsing: false,
            browser,
        }
    }
    fn key(&self, action: Action) -> String {
        self.keys.bindings.label(action, self.ru)
    }
    fn connect(&mut self) {
        self.skin_picker = None;
        self.practice = None;
        self.local = None;
        self.library = None;
        self.pending = None;
        self.restore_dummy = None;
        self.dummy_redirect = None;
        self.error.clear();
        self.selected = false;
        self.controls = Controls::default();
        self.notice = None;
        self.browsing = false;
        self.map = None;
        self.config.sixup = self.address.trim().starts_with("tw-0.7+udp://");
        match super::resolve(&self.address, &self.config.bind)
            .and_then(|peer| Client::connect(peer, self.config.clone()))
        {
            Ok(c) => self.client = Some(c),
            Err(e) => self.error = e.to_string(),
        }
    }
    fn disconnect(&mut self) {
        self.stop_active_video();
        self.keys.confirmation = None;
        self.navigation = Default::default();
        self.demo_panel = Default::default();
        self.keys.game_menu = false;
        self.keys.board = Default::default();
        self.pause = Default::default();
        self.start_settings = false;
        self.skin_picker = None;
        self.flag_picker = None;
        self.keys.vote_open = false;
        self.keys.ghost_open = false;
        self.ghost_panel = Default::default();
        self.voting = Default::default();
        self.pending = None;
        self.restore_dummy = None;
        self.dummy_redirect = None;
        if self.remote.open {
            self.keys.console_open = false;
        }
        self.remote = Default::default();
        self.dummy_settings.release();
        self.dummy = None;
        self.last_dummy = None;
        self.client = None;
        self.welcome = Default::default();
        self.diagnostics.reset();
        self.reports.reset();
        self.local = None;
        self.controls = Controls::default();
        self.map = None;
        self.config.password.clear();
        self.keys.released = false;
    }
    fn sync_join_settings(&mut self) {
        if let Some(main) = &mut self.client {
            main.set_join_settings(&self.config.join);
        }
        if let Some(dummy) = &mut self.dummy {
            dummy.client.set_join_settings(&self.config.join);
        }
    }
    fn play(&mut self, renderer: &mut Renderer, sound: Option<&audio::Audio>) -> Result<()> {
        if self.demo_header_input()? {
            return Ok(());
        }
        let keys = &self.keys;
        if !keys.overlay_open()
            && self.active_client().playback().is_none()
            && self.active_client().state() != State::Online
            && keys.pressed(KeyCode::Escape)
            && self.controls.chat.is_none()
            && self.controls.picker.is_none()
        {
            self.disconnect();
            return Ok(());
        }
        if self.controls.chat.is_none() && !keys.overlay_open() && !self.demo_panel.editing() {
            if keys.hit(Action::Entities) {
                self.options.cl_overlay_entities = if self.options.cl_overlay_entities == 0 {
                    100
                } else {
                    0
                };
            }
            if self.controls.picker.is_none() && !keys.held(Action::SpecMenu) {
                for action in keys.actions() {
                    let (name, arg) = match action {
                        Action::ZoomIn => ("zoom+", ""),
                        Action::ZoomOut => ("zoom-", ""),
                        Action::ZoomReset => ("zoom", ""),
                        Action::ZoomValue(cmd, arg) => (cmd.as_str(), arg.as_str()),
                        _ => continue,
                    };
                    let level = if self.controls.multi.count() > 0 {
                        self.controls.multi.adjust(name, arg)?
                    } else {
                        self.zoom = camera::target(self.zoom, &keys.camera, name, arg)?;
                        self.controls.manual_zoom = !(name == "zoom" && arg.is_empty());
                        camera::level(self.zoom)
                    };
                    self.notice = Some((
                        format!("{}  {:.1}", language(self.ru)("Zoom", "Масштаб"), level),
                        Instant::now(),
                    ));
                }
            }
        }
        self.controls.zoom.advance(
            self.zoom_target(),
            self.keys.dt,
            self.keys.camera.cl_smooth_zoom_time,
        );
        if self.client.as_ref().and_then(Client::playback).is_some() {
            self.update_demo()?;
        } else {
            self.keys.clamp_aim();
            if let Some(client) = self.client.as_mut() {
                client.set_ghost_options(
                    self.options.cl_race_ghost_strict_map != 0,
                    self.options.cl_race_ghost_server_control != 0,
                );
            }
            self.update_players(View::new(
                Vec2::ZERO,
                self.view_zoom(),
                renderer.canvas.size,
            ))?;
            self.store_team_saves();
            self.sync_view(renderer.canvas.size)?;
        }
        self.process_server_text();
        self.round_report(Instant::now());
        let c = self.client.as_mut().unwrap();
        if let Some(error) = c.recording_error.take() {
            self.notice = Some((error, Instant::now()));
        }
        let best_only = self.options.cl_race_ghost_save_best != 0;
        if let Some(ghost) = c.take_finished_run(best_only)
            && self.save_ghost
            && let Err(e) = ghosts::save_run(c, &ghost, best_only)
        {
            self.console.error(format!("Ghost: {e:#}"));
        }
        if let Some(data) = c.map_data.take() {
            if self.config.ghosts
                && c.playback().is_none()
                && let Err(e) = ghosts::load_best(c)
            {
                self.console.error(format!("Ghost: {e:#}"));
            }
            self.controls = Controls::default();
            self.keys.board = Default::default();
            self.map = match Scene::load(&renderer.canvas, &data) {
                Ok(scene) => Some(scene),
                Err(e) => {
                    eprintln!("Using entity view: {e}");
                    None
                }
            };
        }
        let c = match &mut self.dummy {
            Some(d) if d.active && c.map_generation() == d.client.map_generation() => &mut d.client,
            _ => c,
        };
        let now = Instant::now();
        c.poll_weapon_feedback(now);
        self.controls.multi.update(c, &self.keys, now)?;
        self.controls
            .motion
            .advance(c, &self.keys, self.controls.icons);
        // Vanilla initially sends the previous aim as a free-view position.
        // Apply the server's view change even with the console or Esc menu open.
        if !self.controls.spec_lock
            && self.controls.multi.frame.is_none()
            && let Some(s) = c.snapshot().filter(|s| s.spectating())
            && let Some((id, _)) = s.spectator_view()
            && c.classic7()
        {
            if id >= 0 || s.spectator_flag().is_some() {
                self.controls.camera = None;
            } else if self.controls.camera.is_none() {
                self.controls.camera = self.controls.transition.last_center();
            }
        }
        let center = self.controls.center(c, now);
        let id = c
            .snapshot()
            .filter(|s| {
                self.controls.multi.frame.is_none()
                    && (c.playback().is_some() || s.spectating() || s.spectator_view().is_some())
            })
            .map(|s| self.controls.current_id(c, s));
        let center = self.controls.transition.advance(
            id,
            center,
            self.keys.dt,
            self.keys.camera.cl_smooth_spectating_time,
        );
        if self.recorder.has_audio() {
            let game = if self.options.snd_game != 0 {
                self.levels.game
            } else {
                0
            };
            let ambient = self
                .map
                .as_mut()
                .map_or_else(scene::Ambient::default, |map| {
                    map.sounds.prepare(false);
                    map.ambient(c, center, now, [self.levels.ambient, game], false)
                });
            self.recorder.mix(
                center,
                c.sounds
                    .iter()
                    .copied()
                    .filter(|s| self.options.sound(s.id)),
                ambient,
            );
        }
        if let Some(audio) = sound
            && !self.muted
            && !(self.options.snd_nonactive_mute != 0 && !self.keys.focused)
        {
            audio.set_listener(center);
            let map_game = if self.options.snd_game != 0 {
                self.levels.game
            } else {
                0
            };
            if map_game == 0 {
                c.stop_map_sounds();
            }
            let ambient = if c.state() == State::Online
                && (self.levels.ambient != 0 || map_game != 0)
                && let Some(scene) = self.map.as_mut()
            {
                scene
                    .sounds
                    .prepare(self.options.cl_threadsoundloading != 0);
                scene.ambient(c, center, now, [self.levels.ambient, map_game], false)
            } else {
                scene::Ambient::default()
            };
            audio.set_ambient(ambient);
            for event in c.sounds.drain(..) {
                if self.options.sound(event.id) {
                    audio.play(event);
                }
            }
        } else {
            c.sounds.clear();
            if !self.recorder.has_audio() {
                c.stop_map_sounds();
            }
        }
        if !self.keys.focused
            && self.options.gfx_backgroundrender == 0
            && !self.recorder.active()
            && !self.screenshot.busy()
            && self.reports.drawing.is_none()
        {
            return Ok(());
        }
        if c.state() == State::Online {
            if self.options.cl_overlay_entities == 100
                && let Err(e) = self
                    .entity_background
                    .prepare(&renderer.canvas, self.config.maps.as_deref())
            {
                self.console.error(e.to_string());
                self.settings.error = e.to_string();
            }
            if let Some(map) = self.map.as_mut() {
                map.configure(&self.options);
            }
            self.exporting = self.recorder.active();
            renderer.world(self, center, now);
            if self.exporting {
                self.exporting = false;
                self.capture_video(&mut renderer.canvas);
                renderer.canvas.screen_layout();
                if let Some(c) = &self.client
                    && let Some(info) = c.playback()
                {
                    demos::draw(&renderer.canvas, c, self, info);
                }
            }
            if self.reports.drawing.is_none() {
                self.render_diagnostics(&renderer.canvas, now);
                if let Some(picker) = &self.controls.picker {
                    picker.draw(self, renderer);
                }
            }
        } else {
            renderer.loading(c, self.ru);
        }
        Ok(())
    }
}
