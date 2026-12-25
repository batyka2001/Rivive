//! Interactive demo controls. The cut dialog owns keyboard input while open.
use super::*;
use rivive::PlaybackInfo;

#[derive(Default)]
pub(in crate::desktop) struct Panel {
    pub(in crate::desktop) hidden: bool,
    pub(super) name: String,
    cut: Option<Cut>,
    previous: Option<PlaybackInfo>,
    paused_at: Option<Instant>,
    speed_at: Option<Instant>,
}
struct Cut {
    name: String,
    cursor: usize,
    selected: bool,
    remove_chat: bool,
    legacy: Option<bool>,
    video: bool,
    resume: bool,
    marked: bool,
    begin: f64,
    end: f64,
    error: String,
}
fn header(area: Rect) -> [Rect; 3] {
    let x = area.x + area.w;
    let y = area.y - 30.;
    [
        Rect::new(x - 261., y, 103., 26.),
        Rect::new(x - 153., y, 105., 26.),
        Rect::new(x - 43., y, 32., 26.),
    ]
}
fn video_button(area: Rect) -> Option<Rect> {
    (area.w >= 355.).then_some(Rect::new(area.x + area.w - 345., area.y - 30., 79., 26.))
}
struct Dialog {
    outer: Rect,
    input: Rect,
    filter: Rect,
    legacy: Rect,
    movie: Rect,
    cancel: Rect,
    save: Rect,
}
impl Dialog {
    fn new(size: Vec2, seven: bool) -> Self {
        let w = (size.x - 28.).clamp(260., 480.);
        let x = (size.x - w) / 2.;
        let y = (size.y - 300.) / 2.;
        Self {
            outer: Rect::new(x, y, w, 300.),
            input: Rect::new(x + 20., y + 82., w - 40., 38.),
            filter: Rect::new(
                x + 20.,
                y + 132.,
                if seven { w / 2. - 20. } else { w - 40. },
                32.,
            ),
            legacy: Rect::new(x + w / 2., y + 132., w / 2. - 20., 32.),
            movie: Rect::new(x + 20., y + 167., w - 40., 32.),
            cancel: Rect::new(x + 20., y + 240., w / 2. - 25., 40.),
            save: Rect::new(x + w / 2. + 5., y + 240., w / 2. - 25., 40.),
        }
    }
}

impl App {
    pub(in crate::desktop) fn demo_dialog_input(&mut self) -> bool {
        let Some(mut cut) = self.demo_panel.cut.take() else {
            return false;
        };
        let Some(c) = &mut self.client else {
            return false;
        };
        let keys = &self.keys;
        let d = Dialog::new(keys.size, cut.legacy.is_some());
        let click = |r: Rect| keys.focused && keys.clicked() && r.contains(keys.cursor);
        let mut done = keys.pressed(KeyCode::Escape) || click(d.cancel);
        let mut video = None;
        if !done && keys.focused {
            keys.edit_at(&mut cut.name, &mut cut.cursor, 128, &mut cut.selected);
            if click(d.filter) {
                cut.remove_chat ^= true;
            }
            if click(d.legacy)
                && let Some(legacy) = &mut cut.legacy
            {
                *legacy ^= true;
            }
            if click(d.movie) {
                cut.video ^= true;
            }
            if click(d.input) {
                cut.selected = true;
            }
            if keys.enter() || click(d.save) {
                let path = (|| -> Result<PathBuf> {
                    let name = cut.name.trim();
                    let path = demo_path(name)?;
                    fs::create_dir_all(directory()?)?;
                    if cut.legacy == Some(true) {
                        let range = cut.marked.then_some((cut.begin, cut.end));
                        c.export_demo6(&path, range, !cut.remove_chat)?;
                    } else {
                        c.clip_demo(&path, cut.begin, cut.end, !cut.remove_chat)?;
                    }
                    Ok(path)
                })();
                match path {
                    Err(e) => cut.error = format!("{e:#}"),
                    Ok(path) => {
                        let msg = format!(
                            "{}  {}",
                            language(self.ru)("Clip saved", "Фрагмент сохранён"),
                            path.display()
                        );
                        self.console.print(&msg);
                        self.notice = Some((msg, Instant::now()));
                        done = true;
                        if cut.video {
                            video = Some(path);
                        }
                    }
                }
            }
        }
        if !done {
            self.demo_panel.cut = Some(cut);
        } else if let Some(path) = video {
            self.disconnect();
            self.library = Some(library::Library::render_cut(self, path));
        } else if cut.resume
            && let Err(err) = c.pause_demo(false)
        {
            self.notice = Some((err.to_string(), Instant::now()));
        }
        // Keep modifier key state across frames for Ctrl+A and Ctrl+V.
        if done {
            self.keys.reset();
        } else {
            self.keys.finish();
        }
        true
    }

    pub(in crate::desktop) fn demo_header_input(&mut self) -> Result<bool> {
        let Some(info) = self.client.as_ref().and_then(Client::playback) else {
            return Ok(false);
        };
        if self.exporting
            || !self.keys.focused
            || self.keys.overlay_open()
            || self.controls.picker.is_some()
            || self.controls.chat.is_some()
        {
            return Ok(false);
        }
        let k = &self.keys;
        let [shortcuts, save, close] = header(timeline(k.size));
        let click = |b: Rect| !self.demo_panel.hidden && k.clicked() && b.contains(k.cursor);
        if k.pressed(KeyCode::KeyC) || click(close) {
            self.disconnect();
            self.keys.reset();
            return Ok(true);
        }
        if k.pressed(KeyCode::Escape) {
            self.demo_panel.hidden ^= true;
            self.keys.reset();
        } else if click(shortcuts) {
            self.options.cl_demo_keyboard_shortcuts ^= 1;
        } else if video_button(timeline(k.size)).is_some_and(click) {
            let cmd = if self.recorder.active() {
                "stop_video"
            } else {
                "start_video"
            };
            let message = self
                .video_command(cmd, "")
                .unwrap_or_else(|e| format!("Video · {e:#}"));
            self.console.print(&message);
            self.notice = Some((message, Instant::now()));
        } else if click(save) {
            let c = self.client.as_mut().unwrap();
            let [a, b] = c.demo_slice();
            let marked = a.is_some() || b.is_some();
            let begin = a.unwrap_or(0.);
            let end = b.unwrap_or(info.duration);
            if end <= begin && !(!marked && info.seven) {
                self.notice = Some((
                    language(self.ru)("Empty interval", "Пустой интервал").into(),
                    Instant::now(),
                ));
                return Ok(false);
            }
            let stem = Path::new(&self.demo_panel.name)
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy();
            let name = format!("{}-cut", &stem[..stem.floor_char_boundary(124)]);
            self.demo_panel.cut = Some(Cut {
                name: name.clone(),
                cursor: name.len(),
                selected: true,
                remove_chat: false,
                legacy: info.seven.then_some(false),
                video: false,
                resume: !info.paused,
                marked,
                begin,
                end,
                error: String::new(),
            });
            c.pause_demo(true)?;
            self.keys.reset();
        }
        Ok(false)
    }
}
impl Panel {
    pub(in crate::desktop) fn editing(&self) -> bool {
        self.cut.is_some()
    }
    pub(super) fn observe(&mut self, info: PlaybackInfo) {
        if let Some(previous) = self.previous.replace(info) {
            if previous.paused != info.paused {
                self.paused_at = Some(Instant::now());
            }
            if previous.speed != info.speed {
                self.speed_at = Some(Instant::now());
            }
        }
    }
    pub(super) fn draw_indicators(&self, c: &Canvas, app: &App, info: PlaybackInfo) {
        if app.options.cl_demo_show_pause != 0
            && let Some(at) = self.paused_at
        {
            let t = at.elapsed().as_secs_f32() * 2.;
            if t < 1. {
                let p = c.size * 0.5;
                let r = 22. + t * 7.;
                let color = WHITE.with_alpha((1. - (2. * t - 1.).abs()).max(0.));
                c.draw_circle(p.x, p.y, r * 1.55, INK.with_alpha(color.0[3] * 0.65));
                if info.paused {
                    for dx in [-0.66, 0.23] {
                        c.draw_rectangle(p.x + dx * r, p.y - r, r * 0.43, 2. * r, color);
                    }
                } else {
                    c.draw_triangle(
                        p + vec2(-0.65, -1.) * r,
                        p + vec2(1.1, 0.) * r,
                        p + vec2(-0.65, 1.) * r,
                        color,
                    );
                }
            }
        }
        if app.options.cl_demo_show_speed != 0
            && self
                .speed_at
                .is_some_and(|t| t.elapsed() < Duration::from_secs(1))
        {
            c.outlined(
                &format!("×{:.2}", info.speed),
                c.size.x * 0.10,
                c.size.y * 0.75,
                38,
                WHITE,
            );
        }
    }
    pub(super) fn draw_header(&self, c: &Canvas, app: &App, area: Rect) {
        let tr = language(app.ru);
        let m = app.keys.cursor;
        let [keys, save, close] = header(area);
        c.rounded(
            Rect::new(area.x, area.y - 36., area.w, 43.),
            7.,
            INK.with_alpha(0.96),
        );
        if let Some(b) = video_button(area) {
            let recording = app.recorder.active();
            let hover = !app.keys.overlay_open() && self.cut.is_none() && b.contains(m);
            c.rounded(
                b,
                4.,
                if recording {
                    Color::from_hex(0xaf3247)
                } else if hover {
                    Color::from_hex(0x456685)
                } else {
                    Color::from_hex(0x30455a)
                },
            );
            center(
                c,
                if recording {
                    tr("Stop", "Стоп")
                } else {
                    tr("Record", "Запись")
                },
                b.x + b.w / 2.,
                b.y + 18.,
                15,
                WHITE,
            );
        }
        if area.w > 395. {
            let label = if app.controls.multi.count() > 0 {
                format!(
                    "{}  {}/{}   ·   {}  {}",
                    tr("Multi-view", "В группе"),
                    app.controls.multi.visible_count(),
                    app.controls.multi.count(),
                    app.key(Action::SpecMenu),
                    tr("select", "выбор")
                )
            } else if app.controls.spec_lock {
                format!(
                    "{}   ·   {}  {}",
                    tr("Camera locked", "Камера закреплена"),
                    app.key(Action::SpecLock),
                    tr("unlock", "отпустить")
                )
            } else if app.controls.camera.is_some() {
                format!(
                    "{}   ·   {}  {}",
                    tr("Free view   WASD / drag RMB", "Обзор   WASD / тянуть ПКМ"),
                    app.key(Action::SpecMenu),
                    tr("select", "выбор")
                )
            } else if let Some(flag) =
                app.active_client()
                    .snapshot()
                    .and_then(|s| match app.controls.demo_id(s) {
                        Some(id) => spectator::flag_for(id),
                        None => s.spectator_flag(),
                    })
            {
                format!(
                    "{}   ·   {}",
                    spectator::flag_label(flag, app.ru),
                    self.name
                )
            } else {
                self.name.clone()
            };
            text(
                c,
                &fit(c, &label, area.w - 370., 15),
                area.x + 15.,
                area.y - 12.,
                15,
                MUTED,
            );
        }
        for (b, label, on) in [
            (
                keys,
                tr("Shortcuts", "Клавиши"),
                app.options.cl_demo_keyboard_shortcuts != 0,
            ),
            (save, tr("Save clip", "Сохранить"), false),
            (close, "×", false),
        ] {
            let hover = !app.keys.overlay_open() && self.cut.is_none() && b.contains(m);
            c.rounded(
                b,
                4.,
                if hover {
                    MINT
                } else if on {
                    Color::from_hex(0x29615c)
                } else {
                    Color::from_hex(0x30455a)
                },
            );
            center(
                c,
                label,
                b.x + b.w / 2.,
                b.y + 18.,
                15,
                if hover { INK } else { WHITE },
            );
        }
    }
    pub(super) fn draw_cut(&self, c: &Canvas, app: &App) {
        let Some(cut) = &self.cut else { return };
        let d = Dialog::new(c.size, cut.legacy.is_some());
        let tr = language(app.ru);
        let m = app.keys.cursor;
        let (x, y, w) = (d.outer.x, d.outer.y, d.outer.w);
        c.draw_rectangle(0., 0., c.size.x, c.size.y, BLACK.with_alpha(0.5));
        c.rounded(d.outer, 12., INK);
        text(
            c,
            tr("Save a demo clip", "Сохранить фрагмент"),
            x + 20.,
            y + 34.,
            21,
            WHITE,
        );
        let range = format!(
            "{:.2} – {:.2}   ·   {:.2} {}",
            cut.begin,
            cut.end,
            cut.end - cut.begin,
            tr("s", "с")
        );
        text(c, &fit(c, &range, w - 40., 16), x + 20., y + 63., 16, MUTED);
        c.rounded(d.input, 6., Color::from_hex(0x28374b));
        let (shown, offset) = c.visible_input(&cut.name, cut.cursor, 17, d.input.w - 22.);
        if cut.selected {
            c.draw_rectangle(
                d.input.x + 10.,
                d.input.y + 7.,
                c.width(shown, 17),
                24.,
                Color::from_hex(0x326699),
            );
        } else if c.start.elapsed().as_millis() % 1000 < 650 {
            c.draw_rectangle(d.input.x + 10. + offset, d.input.y + 7., 2., 24., MINT);
        }
        text(c, shown, d.input.x + 10., d.input.y + 25., 17, WHITE);
        let legacy = cut
            .legacy
            .map(|on| (d.legacy, tr("Save as 0.6", "В формате 0.6"), on));
        for (r, name, on) in [
            (d.filter, tr("Remove chat", "Убрать чат"), cut.remove_chat),
            (
                d.movie,
                tr(
                    "Open MP4 export after saving",
                    "После сохранения открыть экспорт MP4",
                ),
                cut.video,
            ),
        ]
        .into_iter()
        .chain(legacy)
        {
            ui::checkbox(c, vec2(r.x + 11., r.y + 16.), 9., on);
            text(
                c,
                &fit(c, name, r.w - 32., 16),
                r.x + 31.,
                r.y + 22.,
                16,
                WHITE,
            );
        }
        text(
            c,
            &fit(c, &cut.error, w - 40., 15),
            x + 20.,
            y + 222.,
            15,
            Color::from_hex(0xffac96),
        );
        for (r, s, active) in [
            (d.cancel, tr("Cancel", "Отмена"), false),
            (d.save, tr("Save", "Сохранить"), true),
        ] {
            let hot = r.contains(m) || active;
            c.rounded(r, 6., if hot { MINT } else { Color::from_hex(0x30455a) });
            center(
                c,
                s,
                r.x + r.w / 2.,
                r.y + 26.,
                17,
                if hot { INK } else { WHITE },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> Result<App> {
        let mut app = App::new(
            vec2(1280., 800.),
            Config {
                cache: None,
                maps: Some("tests/fixtures".into()),
                ..Default::default()
            },
            None,
            true,
        );
        app.keys.focused = true;
        app.open_demo(Path::new("tests/fixtures/ddnet7_81a2cb137.demo"))?;
        Ok(app)
    }

    #[test]
    fn escape_toggles_panel_and_shortcuts_can_be_disabled() -> Result<()> {
        let mut a = app()?;
        a.client.as_mut().unwrap().pause_demo(true)?;
        a.keys.press(KeyCode::Escape, false, None);
        assert!(!a.demo_header_input()? && a.demo_panel.hidden);
        a.command("cl_demo_keyboard_shortcuts 0")?;
        a.keys.press(KeyCode::Digit5, false, None);
        a.update_demo()?;
        assert_eq!(a.active_client().playback().unwrap().seconds, 0.);
        a.keys.reset();
        a.command("cl_demo_keyboard_shortcuts 1")?;
        a.keys.press(KeyCode::Digit5, false, None);
        a.update_demo()?;
        assert_eq!(a.active_client().playback().unwrap().seconds, 3.48);
        a.keys.reset();
        a.keys.press(KeyCode::Escape, false, None);
        assert!(!a.demo_header_input()? && !a.demo_panel.hidden);
        a.keys.press(KeyCode::KeyC, false, None);
        assert!(a.demo_header_input()? && a.client.is_none());
        Ok(())
    }

    #[test]
    fn cancel_cut_keeps_original_pause_and_does_not_dispatch_text() -> Result<()> {
        use winit::event::{DeviceId, ElementState, MouseButton, WindowEvent};
        for paused in [true, false] {
            let mut a = app()?;
            a.client.as_mut().unwrap().pause_demo(paused)?;
            let save = header(timeline(a.keys.size))[1];
            a.keys.cursor = vec2(save.x + 5., save.y + 5.);
            a.keys.event(&WindowEvent::MouseInput {
                device_id: DeviceId::dummy(),
                state: ElementState::Pressed,
                button: MouseButton::Left,
            });
            a.demo_header_input()?;
            assert!(a.demo_panel.editing() && a.active_client().playback().unwrap().paused);
            a.keys.press(KeyCode::KeyC, false, Some("c"));
            assert!(a.demo_dialog_input());
            assert_eq!(a.demo_panel.cut.as_ref().unwrap().name, "c");
            assert!(!a.demo_header_input()?);
            a.keys.press(KeyCode::ControlLeft, false, None);
            a.demo_dialog_input();
            a.keys.press(KeyCode::KeyA, false, None);
            a.demo_dialog_input();
            assert!(a.demo_panel.cut.as_ref().unwrap().selected);
            a.keys.press(KeyCode::Escape, false, None);
            assert!(a.demo_dialog_input());
            assert!(!a.demo_panel.editing());
            assert_eq!(a.active_client().playback().unwrap().paused, paused);
        }
        Ok(())
    }

    #[test]
    fn preferences_and_feedback_timers_match_demo_changes() -> Result<()> {
        let mut a = app()?;
        assert_eq!(a.options.cl_demo_show_pause, 1);
        assert_eq!(a.options.cl_demo_show_speed, 0);
        a.command("cl_demo_show_speed 1")?;
        a.command("cl_demo_show_pause 0")?;
        a.command("cl_demo_keyboard_shortcuts 0")?;
        let panel = prefs::Preferences::panel(&a);
        assert_eq!(panel["cl_demo_show_speed"], 1);
        assert_eq!(panel["cl_demo_show_pause"], 0);
        assert_eq!(panel["cl_demo_keyboard_shortcuts"], 0);
        a.update_demo()?;
        assert!(a.demo_panel.paused_at.is_none() && a.demo_panel.speed_at.is_none());
        a.command("demo_play")?;
        a.command("demo_speed 1.25")?;
        a.update_demo()?;
        assert!(a.demo_panel.paused_at.is_some() && a.demo_panel.speed_at.is_some());
        Ok(())
    }
}
