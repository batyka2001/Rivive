use super::*;
use std::sync::Arc;
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::{DeviceEvent, DeviceId, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Window, WindowId},
};

// Shorter than the default 10 ms prediction margin. The prediction clock
// still sends at most one input per tick, independent of this poll interval.
const NETWORK_INTERVAL: Duration = Duration::from_millis(4);

struct Session {
    window: Arc<Window>,
    renderer: Renderer,
    controller: controller::Driver,
    audio: Option<audio::Audio>,
    app: App,
    prefs: Option<prefs::Preferences>,
    last_frame: Instant,
    next_frame: Instant,
    next_network: Instant,
    fps_start: Instant,
    frames: u32,
    hidden: bool,
    restart: bool,
    notifications: notifications::Desktop,

    zero_size: bool,
    demo_cursor_hidden: bool,
}
impl App {
    fn confirm_exit(&mut self) -> bool {
        if self.editor.as_mut().is_none_or(|e| e.confirm_close()) {
            return true;
        }
        self.disconnect();
        self.keys.bind_open = false;
        self.keys.hud_open = false;
        self.keys.sound_open = false;
        self.keys.console_open = false;
        self.keys.reset();
        false
    }
}
impl Session {
    fn new(
        event_loop: &ActiveEventLoop,
        config: Config,
        server: Option<String>,
        muted: bool,
        demo: Option<std::path::PathBuf>,
    ) -> Result<Self> {
        let window = Arc::new(
            event_loop.create_window(
                Window::default_attributes()
                    .with_title("Rivive - DDNet Rust (Vulkan)")
                    .with_inner_size(LogicalSize::new(1280, 800))
                    .with_min_inner_size(LogicalSize::new(480, 320)),
            )?,
        );
        let size = window.inner_size();
        let size = vec2(size.width as f32, size.height as f32).max(Vec2::ONE);
        let prefs = prefs::Preferences::load();
        let gpu =
            vulkan::Gpu::with_adapter(Some(window.clone()), prefs.gpu_name(), prefs.samples())
                .or_else(|e| {
                    if prefs.gpu_name() == "auto" && prefs.samples() <= 1 {
                        return Err(e);
                    }
                    eprintln!(
                        "Vulkan initialization failed for selected GPU ({e:#}), retrying with auto"
                    );
                    vulkan::Gpu::new(Some(window.clone()))
                })?;
        let mut renderer = Renderer::new(Canvas::new(gpu, size)?)?;
        let mut app = App::new(size, config, server.as_deref(), muted);
        app.keys.focused = window.has_focus();
        renderer.load_custom(&mut app);
        prefs.apply(&mut app);
        let audio = audio::Audio::open(
            app.options.snd_rate as u32,
            app.options.snd_buffer_size as u32,
        )
        .map_err(|e| eprintln!("Sound disabled: {e}"))
        .ok();
        app.display
            .adapters
            .clone_from(&renderer.canvas.gpu.adapters);
        app.display
            .active_gpu
            .clone_from(&renderer.canvas.gpu.adapter_name);
        #[cfg(target_os = "linux")]
        {
            use winit::platform::wayland::ActiveEventLoopExtWayland;
            app.display.wayland = event_loop.is_wayland();
        }
        if let Err(e) = app.load_touch(false) {
            app.console.error(format!("touch_controls.json · {e:#}"));
        }
        if let Some(path) = demo {
            app.open_demo(&path)?;
        } else if server.is_some() {
            app.connect();
        } else if app.options.cl_skip_start_menu != 0 {
            app.browsing = true;
            app.browser.refresh();
        }
        let now = Instant::now();
        Ok(Self {
            window,
            renderer,
            controller: Default::default(),
            audio,
            app,
            prefs: Some(prefs),
            last_frame: now,
            next_frame: now,
            next_network: now,
            fps_start: now,
            frames: 0,
            hidden: false,
            restart: false,
            notifications: Default::default(),

            zero_size: false,
            demo_cursor_hidden: false,
        })
    }
    fn live(&self) -> bool {
        self.app
            .client
            .as_ref()
            .is_some_and(|c| c.playback().is_none())
    }
    fn tick(&mut self) -> Result<bool> {
        let now = Instant::now();
        let app = &mut self.app;
        app.poll_replay();
        app.poll_video();
        self.renderer.update_packs(app);
        if app.reload_skins {
            self.renderer.load_custom(app);
        }
        self.renderer.update_skins(app, now);
        if let Err(e) = app.poll_local() {
            app.local = None;
            app.error = e.to_string();
            if let Some(editor) = &mut app.editor {
                editor.status = e.to_string();
            }
        }
        app.keys.dt = now.duration_since(self.last_frame).as_secs_f32();
        app.keys.sub_tick_aiming = app.options.cl_sub_tick_aiming != 0;
        self.last_frame = now;
        app.step_benchmark(app.keys.dt);
        app.sync_network_log();
        let cursor = app.keys.cursor;
        app.update_touch();
        self.controller.poll(app);
        if app.keys.cursor != cursor {
            let p = app.keys.cursor;
            let _ = self
                .window
                .set_cursor_position(winit::dpi::PhysicalPosition::new(p.x as f64, p.y as f64));
        }
        if app.confirm_input() {
            self.restart = std::mem::take(&mut app.console.restart);
            return Ok(false);
        }
        app.keys.demo_keys =
            app.client.as_ref().and_then(Client::playback).is_some() && !app.keys.overlay_open();
        if app.keys.confirmation.is_none() && !app.demo_dialog_input() {
            app.scoreboard_input();
            app.pause_input();
            if !app.keys.game_menu {
                app.controls_input();
                app.hud_input();
                if !app.keys.hud_open && !app.keys.bind_open {
                    app.ghosts_input();
                    app.voting_input();
                    if !app.keys.vote_open && !app.keys.ghost_open {
                        if !app.keys.sound_open {
                            app.console_input();
                        }
                        app.volume_input(self.audio.as_ref());
                    }
                }
            }
        }
        if std::mem::take(&mut app.console.quit) {
            let restart = std::mem::take(&mut app.console.restart);
            if (!restart
                || app.editor.is_some()
                || !app.ask_to_leave(confirmation::Request::Restart))
                && app.confirm_exit()
            {
                self.restart = restart;
                return Ok(false);
            }
        }
        if std::mem::take(&mut app.console.minimize) {
            self.window.set_minimized(true);
        }
        if let Some(audio) = &self.audio {
            let mut levels = app.levels;
            if app.options.snd_game == 0 {
                levels.game = 0;
            }
            if app.options.snd_enable_music == 0 {
                levels.music = 0;
            }
            audio.set_levels(
                levels,
                app.muted || (app.options.snd_nonactive_mute != 0 && !app.keys.focused),
                app.client.is_none(),
            );
        }
        if app.keys.pressed(KeyCode::F8) {
            app.ru = !app.ru;
        }
        if app.keys.pressed(KeyCode::F11) {
            app.toggle_fullscreen();
        }
        app.sync_display(&self.window, now);
        let online = app
            .client
            .as_ref()
            .is_some_and(|c| c.state() == State::Online && c.playback().is_none());
        if app.start_settings && app.keys.overlay_open() && !app.keys.game_menu {
            app.settings.values = serde_json::Value::Null;
        }
        app.settings_input(online);
        if online && app.controls.chat.is_none() && !app.keys.overlay_open() {
            if app.keys.hit(Action::SaveReplay) {
                let message = app
                    .demo_command("save_replay", "")
                    .unwrap_or_else(|e| e.to_string());
                app.notice = Some((message, now));
            }
            if app.keys.pressed(KeyCode::F10) || (app.keys.released && app.keys.clicked()) {
                app.keys.released = !app.keys.released;
                app.keys.reset();
            }
            if app.keys.hit(Action::SensDown) || app.keys.hit(Action::SensUp) {
                let step = if app.keys.hit(Action::SensDown) {
                    if app.keys.sensitivity <= 0.101 {
                        -0.01
                    } else {
                        -0.1
                    }
                } else {
                    if app.keys.sensitivity < 0.099 {
                        0.01
                    } else {
                        0.1
                    }
                };
                app.keys.sensitivity = ((app.keys.sensitivity + step) * 100.)
                    .round()
                    .clamp(1., input::MOUSE_SENS_MAX as f32)
                    / 100.;
                app.notice = Some((
                    format!(
                        "{}   {:.0}%",
                        language(app.ru)("Mouse sensitivity", "Чувствительность мыши"),
                        app.keys.sensitivity * 100.
                    ),
                    now,
                ));
            }
        }
        // Winit delivers the physical pixel size to Keys::event before
        // drawing. Avoid two synchronous X11 geometry queries per frame.
        self.renderer.canvas.begin(app.keys.size);
        if app.client.is_some() {
            if let Err(e) = app.play(&mut self.renderer, self.audio.as_ref()) {
                app.connection_failed(e);
            }
        } else if app.editor.is_some() {
            self.renderer.edit_map(app);
        } else if !self.renderer.menu(app) && !app.ask_to_leave(confirmation::Request::Quit) {
            return Ok(false);
        }
        let online = app
            .client
            .as_ref()
            .is_some_and(|c| c.state() == State::Online && c.playback().is_none());
        if let Some(c) = &mut app.client {
            if let Some((addr, latency)) = c.take_server_latency() {
                app.browser
                    .record_ping(addr, browser::Ping::Measured(latency.as_millis()));
            }
            if let Some(reply) = c.take_ping_reply() {
                app.console.print(match reply {
                    Ok(t) => format!(
                        "{}  {:.2} {}",
                        language(app.ru)("Latency", "Задержка"),
                        t.as_secs_f64() * 1000.,
                        language(app.ru)("ms", "мс")
                    ),
                    Err(_) => language(app.ru)("Ping timed out", "Нет ответа на ping").to_owned(),
                });
            }
        }
        if self.notifications.update(app) {
            self.window
                .request_user_attention(Some(winit::window::UserAttentionType::Informational));
        }
        // Capture the world before drawing either console, including RCON prompts.
        if !app.keys.overlay_open()
            && app.controls.chat.is_none()
            && app.keys.hit(Action::Screenshot)
            && let Err(e) = app.screenshot.request("")
        {
            app.notice = Some((e.to_string(), now));
        }
        let status = match app.screenshot.tick(&mut self.renderer.canvas) {
            Ok(None) => None,
            Ok(Some(path)) => Some(format!(
                "{}  {}",
                language(app.ru)("Screenshot", "Снимок"),
                path.display()
            )),
            Err(e) => Some(format!(
                "{}  {e:#}",
                language(app.ru)("Screenshot failed", "Ошибка снимка")
            )),
        };
        if let Some(line) = status {
            app.console.print(&line);
            app.notice = Some((line, now));
        }
        if app.keys.confirmation.is_some() {
            app.draw_confirmation(&self.renderer.canvas);
        } else if app.keys.game_menu {
            app.draw_pause(&self.renderer);
        } else if app.keys.bind_open {
            app.draw_controls(&self.renderer.canvas);
        } else if app.keys.hud_open {
            app.draw_hud_panel(&self.renderer.canvas);
        } else if app.keys.ghost_open {
            app.ghosts_menu(&self.renderer.canvas);
        } else if app.keys.vote_open {
            app.voting_menu(&self.renderer.canvas);
        } else if app.keys.sound_open {
            app.draw_sound_panel(&self.renderer.canvas, self.audio.is_some());
        } else if app.keys.console_open {
            let console = if app.remote.open {
                &mut app.remote.console
            } else {
                &mut app.console
            };
            console.draw(
                &self.renderer.canvas,
                app.ru,
                online,
                app.keys.sensitivity,
                &app.options,
            );
        }
        app.draw_back(&self.renderer.canvas);
        let hidden = app.demo_panel.hidden && app.keys.focused && !app.keys.overlay_open();
        if hidden != self.demo_cursor_hidden {
            self.window.set_cursor_visible(!hidden);
            self.demo_cursor_hidden = hidden;
        }
        app.keys.capture(
            &self.window,
            online && !app.keys.overlay_open() && app.controls.chat.is_none() && !self.hidden,
        );
        app.keys.finish();
        if !self.hidden
            && !self.zero_size
            && (app.keys.focused || app.options.gfx_backgroundrender != 0)
        {
            self.renderer
                .canvas
                .gpu
                .set_vsync(app.keys.camera.gfx_vsync != 0);
            self.renderer.canvas.present()?;
            self.frames += 1;
            let elapsed = now - self.fps_start;
            if elapsed >= Duration::from_millis(500) {
                self.renderer.canvas.fps =
                    (self.frames as f32 / elapsed.as_secs_f32()).round() as u32;
                self.fps_start = now;
                self.frames = 0;
            }
        }
        let rate = app.options.rate(
            !self.hidden && !self.zero_size && app.keys.focused,
            app.client.is_some(),
            app.keys.camera.gfx_refresh_rate,
        );
        self.next_frame = if rate == 0 {
            now
        } else {
            now + Duration::from_secs_f64(1. / rate as f64)
        };
        Ok(true)
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        self.app.keys.capture(&self.window, false);
        self.app.settings_input(false);
        if let Some(prefs) = self.prefs.take()
            && let Err(e) = prefs.save(&self.app)
        {
            eprintln!("Cannot save preferences: {e}");
        }
    }
}

struct Runtime {
    startup: Option<(Config, Option<String>, bool, Option<std::path::PathBuf>)>,
    session: Option<Session>,
    error: Option<anyhow::Error>,
}
impl ApplicationHandler for Runtime {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        let Some((config, server, muted, demo)) = self.startup.take() else {
            return;
        };
        match Session::new(el, config, server, muted, demo) {
            Ok(session) => self.session = Some(session),
            Err(e) => {
                self.error = Some(e);
                el.exit();
            }
        }
    }
    fn window_event(&mut self, el: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(s) = self.session.as_mut() else {
            return;
        };
        if s.window.id() != id {
            return;
        }
        if s.app.alert_input(&event) || s.app.welcome_input(&event) || s.app.back_input(&event) {
            return;
        }
        if let WindowEvent::Touch(t) = &event {
            s.app.touch_event(t);
        }
        s.app.keys.keyboard.configure(&s.app.options);
        s.app.keys.event(&event);
        if let WindowEvent::KeyboardInput {
            event,
            is_synthetic: false,
            ..
        } = &event
            && event.state.is_pressed()
            && s.app.keys.focused
        {
            s.app.console_key_input();
        }
        match event {
            WindowEvent::CloseRequested => {
                if (s.app.editor.is_some() || !s.app.ask_to_leave(confirmation::Request::Quit))
                    && s.app.confirm_exit()
                {
                    el.exit();
                }
            }
            WindowEvent::Destroyed => el.exit(),
            WindowEvent::Focused(false) => s.app.keys.capture(&s.window, false),
            WindowEvent::Occluded(hidden) => {
                s.hidden = hidden;
                if hidden {
                    s.app.keys.capture(&s.window, false);
                }
            }
            WindowEvent::Resized(size) => {
                s.zero_size = size.width == 0 || size.height == 0;
                s.next_frame = Instant::now();
            }
            WindowEvent::Focused(true) => s.next_frame = Instant::now(),
            _ => {}
        }
    }
    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, event: DeviceEvent) {
        if let Some(s) = &mut self.session
            && let DeviceEvent::MouseMotion { delta } = event
        {
            s.app.keys.motion(delta);
        }
    }
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        let Some(s) = self.session.as_mut() else {
            return;
        };
        if el.exiting() {
            return;
        }
        let now = Instant::now();
        if now >= s.next_frame {
            s.next_network = now + NETWORK_INTERVAL;
            match s.tick() {
                Ok(true) => {}
                Ok(false) => el.exit(),
                Err(e) => {
                    self.error = Some(e);
                    el.exit();
                }
            }
        } else if now >= s.next_network && s.live() {
            s.next_network = now + NETWORK_INTERVAL;
            if let Err(e) = s.app.update_network(None) {
                s.app.connection_failed(e);
            }
        }
        let wake = if s.live() {
            s.next_frame.min(s.next_network)
        } else {
            s.next_frame
        };
        el.set_control_flow(if wake <= Instant::now() {
            ControlFlow::Poll
        } else {
            ControlFlow::WaitUntil(wake)
        });
    }
}
pub fn run(
    mut config: Config,
    server: Option<String>,
    muted: bool,
    demo: Option<std::path::PathBuf>,
) -> Result<()> {
    config.visuals = true;
    let mut runtime = Runtime {
        startup: Some((config, server, muted, demo)),
        session: None,
        error: None,
    };
    EventLoop::new()?.run_app(&mut runtime)?;
    if let Some(e) = runtime.error {
        return Err(e);
    }
    if runtime.session.as_ref().is_some_and(|s| s.restart) {
        // Drop writes preferences and closes the old connection. Restart in
        // the menu without replaying the original address or CLI arguments.
        drop(runtime.session.take());
        std::process::Command::new(std::env::current_exe()?)
            .env_remove("RIVIVE_PASSWORD")
            .spawn()?;
    }
    Ok(())
}
