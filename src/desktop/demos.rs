mod navigation;
mod panel;
use super::{
    ui::{INK, MINT, MUTED, center, fit, text},
    *,
};
use anyhow::ensure;
pub(super) use navigation::Navigation;
pub(super) use panel::Panel;
use std::{
    env, fs,
    path::{Path, PathBuf},
};

pub(super) fn reserved(key: KeyCode) -> bool {
    use KeyCode::*;
    matches!(
        key,
        ArrowLeft
            | ArrowRight
            | ArrowUp
            | ArrowDown
            | KeyJ
            | KeyK
            | KeyL
            | KeyC
            | Space
            | Enter
            | NumpadEnter
            | Home
            | End
            | Comma
            | Period
            | Digit0
            | Digit1
            | Digit2
            | Digit3
            | Digit4
            | Digit5
            | Digit6
            | Digit7
            | Digit8
            | Digit9
    )
}
pub(super) fn directory() -> Result<PathBuf> {
    let dir = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| {
            if cfg!(windows) {
                std::env::var_os("APPDATA")
                    .map(PathBuf::from)
                    .filter(|p| p.is_absolute())
            } else {
                None
            }
        })
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
        .context("missing user data directory")?;
    Ok(dir.join("rivive/demos"))
}
fn demo_path(name: &str) -> Result<PathBuf> {
    let stem = name.strip_suffix(".demo").unwrap_or(name);
    ensure!(
        !stem.trim().is_empty()
            && stem.len() <= 128
            && !stem.contains(['/', '\\'])
            && !stem.chars().any(char::is_control),
        "invalid demo name"
    );
    Ok(directory()?.join(format!("{stem}.demo")))
}
fn live_button(area: Rect) -> Rect {
    Rect::new(area.x + area.w - 69., area.y + 5., 58., 23.)
}
fn track_width(area: Rect, live: bool) -> f32 {
    area.w - 30. - if live { 68. } else { 0. }
}
fn slice_buttons(area: Rect) -> [Rect; 2] {
    [0., 1.].map(|i| Rect::new(area.x + area.w - 96. + i * 43., area.y + 31., 38., 29.))
}
pub(super) fn timeline(size: Vec2) -> Rect {
    let w = (size.x - 36.).clamp(280., 740.);
    Rect::new((size.x - w) * 0.5, size.y - 84., w, 69.)
}
impl App {
    pub(super) fn poll_replay(&mut self) {
        if self
            .replay_job
            .as_ref()
            .is_some_and(|job| job.is_finished())
        {
            let tr = language(self.ru);
            let line = match self.replay_job.take().unwrap().finish() {
                Ok(path) => format!(
                    "{}  {}",
                    tr("Replay saved", "Повтор сохранён"),
                    path.file_name().unwrap_or_default().to_string_lossy()
                ),
                Err(e) => format!("{}  {e:#}", tr("Replay failed", "Ошибка сохранения")),
            };
            self.console.print(&line);
            self.notice = Some((line, Instant::now()));
        }
    }
    pub(super) fn demo_command(&mut self, cmd: &str, arg: &str) -> Result<String> {
        let tr = language(self.ru);
        if matches!(
            cmd,
            "cl_auto_race_record" | "cl_demo_name" | "cl_race_record_server_control"
        ) {
            let cfg = &mut self.config;
            if !arg.is_empty() {
                ensure!(matches!(arg, "0" | "1"), "{cmd} 0 / 1");
                match cmd {
                    "cl_auto_race_record" => {
                        cfg.race_demo_dir = if arg == "1" {
                            Some(directory()?.join("auto/race"))
                        } else {
                            None
                        }
                    }
                    "cl_demo_name" => cfg.demo_name = arg == "1",
                    _ => cfg.race_server_control = arg == "1",
                }
                if let Some(c) = &mut self.client {
                    c.set_race_demo(
                        cfg.race_demo_dir.clone(),
                        cfg.race_server_control,
                        cfg.demo_name,
                    )?;
                }
            }
            let on = match cmd {
                "cl_auto_race_record" => cfg.race_demo_dir.is_some(),
                "cl_demo_name" => cfg.demo_name,
                _ => cfg.race_server_control,
            };
            return Ok(format!("{cmd}  {}", u8::from(on)));
        }
        if matches!(
            cmd,
            "cl_auto_demo_record" | "cl_auto_demo_max" | "cl_auto_demo_on_connect"
        ) {
            let cfg = &mut self.config;
            if !arg.is_empty() {
                match cmd {
                    "cl_auto_demo_max" => {
                        cfg.auto_demo_max = arg
                            .parse()
                            .ok()
                            .filter(|n| *n <= 1000)
                            .context("cl_auto_demo_max 0–1000")?
                    }
                    _ => {
                        ensure!(matches!(arg, "0" | "1"), "{cmd} 0 / 1");
                        if cmd == "cl_auto_demo_record" {
                            cfg.auto_demo_dir = if arg == "1" {
                                Some(directory()?.join("auto"))
                            } else {
                                None
                            };
                        } else {
                            cfg.auto_demo_on_connect = arg == "1";
                        }
                    }
                }
                if let Some(c) = &mut self.client {
                    c.set_auto_demo(
                        cfg.auto_demo_dir.clone(),
                        cfg.auto_demo_max,
                        cfg.auto_demo_on_connect,
                    )?;
                }
            }
            let value = match cmd {
                "cl_auto_demo_record" => u32::from(cfg.auto_demo_dir.is_some()),
                "cl_auto_demo_max" => cfg.auto_demo_max,
                _ => u32::from(cfg.auto_demo_on_connect),
            };
            return Ok(format!("{cmd}  {value}"));
        }
        if matches!(cmd, "cl_replays" | "cl_replay_length") {
            if !arg.is_empty() {
                if cmd == "cl_replays" {
                    self.config.replays = match arg {
                        "0" => false,
                        "1" => true,
                        _ => anyhow::bail!("cl_replays 0 / 1"),
                    };
                } else {
                    self.config.replay_length = arg
                        .parse()
                        .ok()
                        .filter(|n| (10..=600).contains(n))
                        .context("cl_replay_length 10–600")?;
                }
                if let Some(c) = &mut self.client {
                    c.set_replay(self.config.replays, self.config.replay_length);
                }
            }
            let value = if cmd == "cl_replays" {
                u32::from(self.config.replays)
            } else {
                self.config.replay_length
            };
            return Ok(format!("{cmd}  {value}"));
        }
        if cmd == "play" {
            ensure!(
                self.client.is_none() && self.editor.is_none(),
                "disconnect and close editor first"
            );
            let path = if let Some(name) = arg.strip_prefix("auto/") {
                let (folder, name) = name
                    .strip_prefix("race/")
                    .map_or(("auto", name), |n| ("auto/race", n));
                let path = demo_path(name)?;
                directory()?
                    .join(folder)
                    .join(path.file_name().context("missing name")?)
            } else {
                demo_path(arg)?
            };
            self.open_demo(&path)?;
            return Ok(format!("{}  {}", tr("Playing", "Просмотр"), path.display()));
        }
        if cmd == "demos" {
            ensure!(
                matches!(arg, "" | "auto" | "auto/race"),
                "demos [auto|auto/race]"
            );
            let path = directory()?.join(arg);
            let mut names = vec![];
            if path.is_dir() {
                for file in fs::read_dir(&path)?.flatten().take(10000) {
                    if file.path().extension().is_some_and(|s| s == "demo")
                        && file.file_type().is_ok_and(|t| t.is_file())
                    {
                        names.push(file.file_name().to_string_lossy().to_string());
                    }
                }
            }
            names.sort();
            for name in &names {
                self.console.print(name);
            }
            return Ok(format!("{}   ·   {}", path.display(), names.len()));
        }
        let c = self.client.as_mut().context("not connected")?;
        match cmd {
            "save_replay" => {
                ensure!(
                    self.config.replays,
                    "{}",
                    tr("Enable cl_replays 1 first", "Сначала включите cl_replays 1")
                );
                ensure!(self.replay_job.is_none(), "replay already saving");
                let (seconds, name) = arg.split_once(char::is_whitespace).unwrap_or((arg, ""));
                let length = if seconds.is_empty() {
                    self.config.replay_length
                } else {
                    seconds.parse()?
                };
                let path = if name.is_empty() {
                    let utc = chrono::DateTime::<chrono::Utc>::from(std::time::SystemTime::now());
                    demo_path(&utc.format("replay_%Y-%m-%d_%H-%M-%S_%3f").to_string())?
                } else {
                    demo_path(binds::unquote(name.trim()))?
                };
                fs::create_dir_all(directory()?)?;
                self.replay_job = Some(c.save_replay(&path, length)?);
                Ok(tr("Saving replay…", "Сохранение повтора…").into())
            }
            "record" | "record6" => {
                let name = if arg.is_empty() {
                    chrono::DateTime::<chrono::Utc>::from(std::time::SystemTime::now())
                        .format("%Y-%m-%d_%H-%M-%S")
                        .to_string()
                } else {
                    arg.to_owned()
                };
                let path = demo_path(&name)?;
                fs::create_dir_all(directory()?)?;
                if cmd == "record6" {
                    c.start_recording_legacy(&path)?;
                } else {
                    c.start_recording(&path)?;
                }
                Ok(format!(
                    "{}   {}",
                    tr("Recording", "Запись"),
                    path.display()
                ))
            }
            "stoprecord" => {
                c.stop_recording()?;
                Ok(tr("Demo saved", "Демо сохранено").into())
            }
            "add_demomarker" => {
                c.add_marker()?;
                Ok(tr("Marker added", "Метка добавлена").into())
            }
            "cl_demo_slice_begin" | "cl_demo_slice_end" => {
                let end = cmd == "cl_demo_slice_end";
                if !arg.is_empty() {
                    let tick = arg.parse::<i32>()?;
                    c.set_demo_slice_tick(end, (tick != -1).then_some(tick))?;
                }
                Ok(format!(
                    "{cmd}  {}",
                    c.demo_slice_ticks()[usize::from(end)].unwrap_or(-1)
                ))
            }
            "demo_slice_start" | "demo_slice_end" => {
                ensure!(arg.is_empty() || arg == "clear", "{cmd} [clear]");
                let end = cmd == "demo_slice_end";
                c.mark_demo_slice(end, !arg.is_empty())?;
                Ok(match c.demo_slice()[usize::from(end)] {
                    Some(t) => format!("{cmd}  {t:.2} s"),
                    None => format!("{cmd}  —"),
                })
            }
            "demo_clip" | "demo_clip6" => {
                let mut args: Vec<_> = arg.split_whitespace().collect();
                let chat = !(matches!(args.len(), 2 | 4) && args.last() == Some(&"nochat"));
                if !chat {
                    args.pop();
                }
                let (name, range) = match args.as_slice() {
                    [name] => (*name, None),
                    [from, to, name] => (*name, Some((from.parse()?, to.parse()?))),
                    _ => anyhow::bail!("{cmd} [start end] name [nochat]"),
                };
                let path = demo_path(name)?;
                fs::create_dir_all(directory()?)?;
                if cmd == "demo_clip6" {
                    let [a, b] = c.demo_slice();
                    let duration = c.playback().context("no demo")?.duration;
                    let marked = (a.is_some() || b.is_some())
                        .then(|| (a.unwrap_or(0.), b.unwrap_or(duration)));
                    c.export_demo6(&path, range.or(marked), chat)?;
                } else if let Some((start, end)) = range {
                    c.clip_demo(&path, start, end, chat)?;
                } else {
                    c.clip_marked_demo(&path, chat)?;
                }
                Ok(format!(
                    "{}   {}",
                    tr("Clip saved", "Фрагмент сохранён"),
                    path.display()
                ))
            }
            "demo_live" => {
                ensure!(arg.is_empty(), "demo_live takes no arguments");
                c.demo_live()?;
                Ok(tr("Live playback", "Прямой просмотр").into())
            }
            "demo_status" => {
                ensure!(arg.is_empty(), "demo_status takes no arguments");
                let info = c.playback().context("no demo")?;
                Ok(format!(
                    "demo {:.2}/{:.2} s  tick {}  {}x  skip {} s  {}{}",
                    info.seconds,
                    info.duration,
                    c.snapshot().context("no snapshot")?.tick,
                    info.speed,
                    self.navigation.interval_seconds(info.duration),
                    if info.paused { "paused" } else { "playing" },
                    if info.near_live {
                        "  live"
                    } else if info.live {
                        "  delayed"
                    } else {
                        ""
                    }
                ))
            }
            "demo_seek" => {
                c.seek_demo(arg.parse()?)?;
                Ok(format!("{} s", arg))
            }
            "demo_speed" => {
                c.demo_speed(arg.parse()?)?;
                Ok(format!("{arg}×"))
            }
            "demo_pause" | "demo_play" => {
                ensure!(arg.is_empty(), "{cmd} takes no arguments");
                c.pause_demo(!c.playback().context("no demo")?.paused)?;
                Ok(cmd.to_owned())
            }
            _ => anyhow::bail!("unknown demo command"),
        }
    }
    pub(super) fn open_demo(&mut self, path: &Path) -> Result<()> {
        let mut cfg = self.config.clone();
        cfg.password.clear();
        cfg.visuals = true;
        let c = if self.exporting {
            Client::open_demo(path, cfg)?
        } else {
            Client::watch_demo(path, cfg)?
        };
        self.disconnect();
        self.client = Some(c);
        self.demo_panel.name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        self.error.clear();
        self.notice = None;
        self.browsing = false;
        self.keys.reset();
        Ok(())
    }
    pub(super) fn update_demo(&mut self) -> Result<()> {
        let zoom = self.view_zoom();
        let c = self.client.as_mut().unwrap();
        let info = c.playback().context("missing playback")?;
        self.demo_panel.observe(info);
        self.navigation.hidden = self.demo_panel.hidden;
        self.navigation.shortcuts = self.options.cl_demo_keyboard_shortcuts != 0;
        let keys = &self.keys;
        let picker = self.controls.picker.take();
        self.controls.release();
        if keys.focused && !keys.overlay_open() && !self.demo_panel.editing() {
            self.controls.picker = picker;
            if self.controls.select_spectator(c, keys)? {
                self.controls.demo_drag = None;
                self.navigation.interrupt(c, info)?;
                return self
                    .recorder
                    .advance(c, self.options.cl_video_pausewithdemo != 0);
            }
            self.controls.stats = keys.held(Action::Statboard);
            self.controls.input.scoreboard = self.controls.stats || keys.held(Action::Scoreboard);
            if !self.controls.spec_lock
                && !self.controls.input.scoreboard
                && let Some(camera) = &mut self.controls.camera
            {
                // Demo navigation owns the arrows, space and the timeline.
                let scale = View::new(*camera, zoom, keys.size.max(Vec2::ONE)).scale;
                let axis =
                    |pos, neg| i32::from(keys.down(pos)) as f32 - i32::from(keys.down(neg)) as f32;
                let dir = vec2(
                    axis(KeyCode::KeyD, KeyCode::KeyA),
                    axis(KeyCode::KeyS, KeyCode::KeyW),
                );
                *camera += dir.normalize_or_zero() * 940. * keys.dt.clamp(0., 0.1) / scale;
                let right = winit::event::MouseButton::Right;
                let area = timeline(keys.size);
                let panel = Rect::new(area.x, area.y - 36., area.w, area.h + 36.);
                if keys.button_pressed(right)
                    && (self.demo_panel.hidden || !panel.contains(keys.cursor))
                {
                    self.controls.demo_drag = Some(keys.cursor);
                }
                if !keys.button_down(right) {
                    self.controls.demo_drag = None;
                }
                if let Some(last) = &mut self.controls.demo_drag {
                    *camera += (*last - keys.cursor) / scale;
                    *last = keys.cursor;
                }
                if let Some(map) = &c.map {
                    *camera =
                        camera.clamp(Vec2::ZERO, vec2(map.width as f32, map.height as f32) * 32.);
                }
            } else {
                self.controls.demo_drag = None;
            }
            if self.controls.input.scoreboard {
                let count = c.snapshot().map_or(0, |s| s.objects(PLAYER_INFO).count());
                self.controls.page = (self.controls.page
                    + usize::from(keys.pressed(KeyCode::PageDown)))
                .saturating_sub(usize::from(keys.pressed(KeyCode::PageUp)))
                .min(count.saturating_sub(1) / 16);
            }
            self.navigation.update(c, keys, info)?;
        } else {
            self.controls.demo_drag = None;
            self.navigation.interrupt(c, info)?;
        }
        self.recorder
            .advance(c, self.options.cl_video_pausewithdemo != 0)
    }
}
pub(super) fn draw(canvas: &Canvas, client: &Client, app: &App, info: rivive::PlaybackInfo) {
    let ru = app.ru;
    let tr = language(ru);
    if app.demo_panel.hidden {
        app.demo_panel.draw_indicators(canvas, app, info);
        return;
    }
    let area = timeline(canvas.size);
    app.demo_panel.draw_header(canvas, app, area);
    let (x, y, w) = (area.x, area.y, area.w);
    canvas.draw_rectangle(x, y, w, area.h, INK.with_alpha(0.96));
    let fraction = if info.duration > 0. {
        (info.seconds / info.duration) as f32
    } else {
        0.
    };
    let width = track_width(area, info.live);
    if info.live {
        let b = live_button(area);
        let hover = !app.keys.overlay_open() && b.contains(app.keys.cursor);
        canvas.rounded(
            b,
            5.,
            if hover {
                Color::from_hex(0x40516a)
            } else {
                Color::from_hex(0x28374b)
            },
        );
        canvas.draw_circle(
            b.x + 11.,
            b.y + 11.5,
            4.,
            if info.near_live {
                Color::from_hex(0xff5656)
            } else {
                MUTED
            },
        );
        center(canvas, tr("LIVE", "ЭФИР"), b.x + 35., b.y + 16., 13, WHITE);
    }
    canvas.draw_rectangle(x + 15., y + 15., width, 5., Color::from_hex(0x40516a));
    canvas.draw_rectangle(x + 15., y + 15., width * fraction, 5., MINT);
    let slice = client.demo_slice();
    let sx = |t: f64| x + 15. + width * (t / info.duration.max(0.02)).clamp(0., 1.) as f32;
    let gold = Color::from_hex(0xffcd70);
    if let [Some(a), Some(b)] = slice {
        canvas.draw_rectangle(sx(a), y + 12., sx(b) - sx(a), 11., gold.with_alpha(0.48));
    }
    for t in slice.into_iter().flatten() {
        canvas.draw_rectangle(sx(t) - 1.5, y + 7., 3., 21., gold);
    }
    for marker in client.demo_markers() {
        let mx = x + 15. + width * marker;
        canvas.draw_rectangle(mx - 1., y + 11., 2., 13., WHITE);
    }
    canvas.draw_circle(x + 15. + width * fraction, y + 17.5, 6., MINT);
    let status = if info.paused {
        tr("Play", "Играть")
    } else {
        tr("Pause", "Пауза")
    };
    canvas.draw_rectangle(x + 14., y + 31., 88., 29., MINT);
    center(canvas, status, x + 58., y + 52., 17, INK);
    let clock = |s: f64| {
        let t = (s * 100.).floor() as u64;
        if t >= 360000 {
            format!("{}:{:02}:{:02}", t / 360000, t / 6000 % 60, t / 100 % 60)
        } else {
            format!("{:02}:{:02}.{:02}", t / 6000, t / 100 % 60, t % 100)
        }
    };
    let end = if w >= 730. {
        w - 430.
    } else if w >= 440. {
        w - 106.
    } else {
        w - 10.
    };
    let label = format!("{} / {}", clock(info.seconds), clock(info.duration));
    text(
        canvas,
        &fit(canvas, &label, end - 114., 14),
        x + 114.,
        y + 43.,
        14,
        WHITE,
    );
    let step = app.navigation.interval_seconds(info.duration);
    let sub = if w >= 730. {
        format!("{}×", info.speed)
    } else {
        format!("{}×    ±{} {}", info.speed, step, tr("s", "с"))
    };
    text(
        canvas,
        &fit(canvas, &sub, end - 114., 14),
        x + 114.,
        y + 60.,
        14,
        MINT,
    );
    if w >= 440. {
        for (i, b) in slice_buttons(area).into_iter().enumerate() {
            canvas.rounded(b, 4., if slice[i].is_some() { gold } else { MUTED });
            center(
                canvas,
                if i == 0 { "[ A" } else { "B ]" },
                b.x + b.w * 0.5,
                b.y + 20.,
                16,
                INK,
            );
        }
    }
    let mouse = if app.keys.overlay_open() || !app.keys.focused {
        Vec2::splat(-1.)
    } else {
        app.keys.cursor
    };
    app.navigation.draw(canvas, area, mouse, info, ru);
    app.demo_panel.draw_cut(canvas, app);
}
