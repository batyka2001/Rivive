//! Interactive DDNet demo controls. The simulation and video export clocks
//! stay independent of the selected skip interval and mouse capture.
use super::*;
use rivive::PlaybackInfo;
use winit::event::MouseButton;

const STEPS: [f64; 9] = [0.1, 0.5, 1., 5., 10., 30., 60., 300., 600.];
const SPEEDS: [f64; 22] = [
    0.1, 0.25, 0.5, 0.75, 1., 1.25, 1.5, 2., 3., 4., 6., 8., 12., 16., 20., 24., 28., 32., 40.,
    48., 56., 64.,
];

fn speed(current: f64, faster: bool) -> f64 {
    let i = if faster {
        SPEEDS
            .partition_point(|&v| v <= current)
            .min(SPEEDS.len() - 1)
    } else {
        SPEEDS.partition_point(|&v| v < current).saturating_sub(1)
    };
    SPEEDS[i]
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Command {
    Toggle,
    Frame(bool),
    Marker(bool),
    Skip(bool),
    Interval(bool),
    Speed(bool),
    Percent(u8),
}

fn shortcut(k: &Keys) -> Option<Command> {
    use KeyCode::*;
    if k.pressed(Space) || k.enter() || k.pressed(KeyK) {
        return Some(Command::Toggle);
    }
    for (key, forward) in [
        (ArrowLeft, false),
        (KeyJ, false),
        (ArrowRight, true),
        (KeyL, true),
    ] {
        if k.pressed(key) {
            return Some(if k.ctrl_pressed(key) {
                Command::Marker(forward)
            } else if k.shift_pressed(key) {
                Command::Interval(forward)
            } else {
                Command::Skip(forward)
            });
        }
    }
    for (key, cmd) in [
        (Home, Command::Percent(0)),
        (End, Command::Percent(100)),
        (Comma, Command::Frame(false)),
        (Period, Command::Frame(true)),
        (ArrowUp, Command::Speed(true)),
        (ArrowDown, Command::Speed(false)),
    ] {
        if k.pressed(key) {
            return Some(cmd);
        }
    }
    [
        Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9,
    ]
    .into_iter()
    .position(|key| k.pressed(key))
    .map(|i| Command::Percent(i as u8 * 10))
}

fn buttons(area: Rect) -> impl Iterator<Item = (Rect, Command, &'static str)> {
    let mut x = area.x + area.w - 424.;
    [
        (Command::Marker(false), "|<"),
        (Command::Frame(false), "<|"),
        (Command::Skip(false), "<<"),
        (Command::Interval(true), ""),
        (Command::Skip(true), ">>"),
        (Command::Frame(true), "|>"),
        (Command::Marker(true), ">|"),
        (Command::Speed(false), "−"),
        (Command::Speed(true), "+"),
    ]
    .into_iter()
    .take(if area.w >= 730. { 9 } else { 0 })
    .map(move |(cmd, label)| {
        let w = if label.is_empty() { 60. } else { 28. };
        let b = Rect::new(x, area.y + 31., w, 29.);
        x += w + 4.;
        (b, cmd, label)
    })
}

struct Drag {
    resume: bool,
    last_tick: Option<i32>,
}

pub(in super::super) struct Navigation {
    pub(super) hidden: bool,
    pub(super) shortcuts: bool,
    interval: usize,
    drag: Option<Drag>,
}

impl Default for Navigation {
    fn default() -> Self {
        Self {
            hidden: false,
            shortcuts: true,
            interval: 3,
            drag: None,
        }
    }
}

fn max_interval(duration: f64) -> usize {
    STEPS.partition_point(|&s| s < duration).saturating_sub(1)
}

fn fraction(x: f32, area: Rect, live: bool) -> f64 {
    f64::from(((x - area.x - 15.) / track_width(area, live)).clamp(0., 1.))
}

impl Navigation {
    pub(super) fn interval_seconds(&self, duration: f64) -> f64 {
        STEPS[self.interval.min(max_interval(duration))]
    }

    pub(super) fn interrupt(&mut self, c: &mut Client, info: PlaybackInfo) -> Result<()> {
        if let Some(drag) = self.drag.take()
            && drag.resume
            && (info.live || info.seconds < info.duration)
        {
            c.pause_demo(false)?;
        }
        Ok(())
    }

    pub(super) fn update(&mut self, c: &mut Client, k: &Keys, info: PlaybackInfo) -> Result<()> {
        let area = timeline(k.size);
        if self.hidden && self.drag.is_some() {
            return self.interrupt(c, info);
        }
        let inside = !self.hidden && area.contains(k.cursor);
        let click = inside && k.clicked();
        let right = inside && k.button_pressed(MouseButton::Right);
        let max = max_interval(info.duration);
        self.interval = self.interval.min(max);
        if click && info.live && live_button(area).contains(k.cursor) {
            self.drag = None;
            return c.demo_live();
        }
        if click && k.cursor.y < area.y + 29. {
            self.drag = Some(Drag {
                resume: !info.paused,
                last_tick: None,
            });
            c.pause_demo(true)?;
        }
        if let Some(drag) = &mut self.drag {
            let tick = (fraction(k.cursor.x, area, info.live) * info.duration * 50.).round() as i32;
            if drag.last_tick != Some(tick) {
                c.seek_demo(f64::from(tick) / 50.)?;
                drag.last_tick = Some(tick);
            }
            if !k.left_down() {
                self.interrupt(c, c.playback().unwrap())?;
            }
            return Ok(());
        }
        if area.w >= 440. && (click || right) {
            for (i, b) in slice_buttons(area).into_iter().enumerate() {
                if b.contains(k.cursor) {
                    return c.mark_demo_slice(i == 1, right);
                }
            }
        }
        let mut command = if self.shortcuts { shortcut(k) } else { None };
        let modified = [
            KeyCode::ShiftLeft,
            KeyCode::ShiftRight,
            KeyCode::ControlLeft,
            KeyCode::ControlRight,
            KeyCode::AltLeft,
            KeyCode::AltRight,
        ]
        .iter()
        .any(|&key| k.down(key));
        if matches!(command, Some(Command::Speed(_)))
            && (modified
                || [KeyCode::ArrowUp, KeyCode::ArrowDown]
                    .iter()
                    .any(|&key| k.shift_pressed(key) || k.ctrl_pressed(key)))
        {
            command = None;
        }
        if click && Rect::new(area.x + 14., area.y + 31., 88., 29.).contains(k.cursor) {
            command = Some(Command::Toggle);
        } else if self.shortcuts && !modified && inside && k.wheel != 0. {
            command = Some(Command::Speed(k.wheel > 0.));
        } else if click || right {
            for (b, cmd, _) in buttons(area) {
                if b.contains(k.cursor) {
                    if matches!(cmd, Command::Interval(_)) {
                        self.interval = if right {
                            (self.interval + max) % (max + 1)
                        } else {
                            (self.interval + 1) % (max + 1)
                        };
                        return Ok(());
                    }
                    if click {
                        command = Some(cmd);
                    }
                }
            }
        }
        match command {
            Some(Command::Toggle) => c.pause_demo(!info.paused)?,
            Some(Command::Frame(forward)) => c.seek_demo_frame(forward)?,
            Some(Command::Marker(forward)) => c.seek_demo_marker(forward)?,
            Some(Command::Interval(forward)) => {
                self.interval = if forward {
                    (self.interval + 1).min(max)
                } else {
                    self.interval.saturating_sub(1)
                };
            }
            Some(Command::Skip(forward)) => {
                let skip = STEPS[self.interval];
                c.seek_demo(if forward {
                    info.seconds + skip
                } else {
                    info.seconds - skip
                })?;
            }
            Some(Command::Percent(p)) => c.seek_demo(info.duration * (f64::from(p) / 100.))?,
            Some(Command::Speed(up)) => c.demo_speed(speed(info.speed, up))?,
            None => {}
        }
        Ok(())
    }

    pub(super) fn draw(
        &self,
        canvas: &Canvas,
        area: Rect,
        mouse: Vec2,
        info: PlaybackInfo,
        ru: bool,
    ) {
        let tr = language(ru);
        let seconds = self.interval_seconds(info.duration);
        let label = if seconds >= 60. {
            format!("{} {}", seconds / 60., tr("min", "мин"))
        } else {
            format!("{} {}", seconds, tr("s", "с"))
        };
        let mut hint = None;
        let mut anchor = mouse.x;
        for (b, cmd, name) in buttons(area) {
            let hover = b.contains(mouse);
            canvas.rounded(
                b,
                4.,
                if hover {
                    MINT
                } else {
                    Color::from_hex(0x30455a)
                },
            );
            center(
                canvas,
                if name.is_empty() { &label } else { name },
                b.x + b.w / 2.,
                b.y + 20.,
                14,
                if hover { INK } else { WHITE },
            );
            if hover {
                anchor = b.x + b.w / 2.;
                hint = Some(
                    match cmd {
                        Command::Marker(false) => {
                            tr("Previous marker · Ctrl+J", "Предыдущая метка · Ctrl+J")
                        }
                        Command::Marker(true) => {
                            tr("Next marker · Ctrl+L", "Следующая метка · Ctrl+L")
                        }
                        Command::Frame(false) => tr("Previous frame · ,", "Предыдущий кадр · ,"),
                        Command::Frame(true) => tr("Next frame · .", "Следующий кадр · ."),
                        Command::Skip(false) => tr("Rewind · J", "Назад · J"),
                        Command::Skip(true) => tr("Forward · L", "Вперёд · L"),
                        Command::Interval(_) => {
                            tr("Skip interval · Shift+J / L", "Шаг перемотки · Shift+J / L")
                        }
                        Command::Speed(false) => tr("Slower · ↓", "Медленнее · ↓"),
                        Command::Speed(true) => tr("Faster · ↑", "Быстрее · ↑"),
                        _ => unreachable!(),
                    }
                    .to_owned(),
                );
            }
        }
        if info.live && live_button(area).contains(mouse) && self.drag.is_none() {
            hint = Some(
                if info.near_live {
                    tr("Live playback", "Прямой просмотр")
                } else {
                    tr("Go to live", "Вернуться в эфир")
                }
                .to_owned(),
            );
        } else if self.drag.is_some() || (area.contains(mouse) && mouse.y < area.y + 29.) {
            let t = (fraction(mouse.x, area, info.live) * info.duration * 50.).round() as u32;
            hint = Some(format!(
                "{:02}:{:02}.{:02}",
                t / 3000,
                t / 50 % 60,
                t % 50 * 2
            ));
        }
        if let Some(hint) = hint {
            let w = canvas.width(&hint, 15) + 20.;
            let x = (anchor - w / 2.).clamp(area.x, (area.x + area.w - w).max(area.x));
            canvas.rounded(Rect::new(x, area.y - 68., w, 28.), 5., INK);
            center(canvas, &hint, x + w / 2., area.y - 48., 15, WHITE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use KeyCode::*;
    use winit::event::{DeviceId, ElementState, WindowEvent};

    fn keys() -> Keys {
        let mut k = Keys::new(vec2(1280., 800.));
        k.demo_keys = true;
        k.focused = true;
        k
    }

    #[test]
    fn shortcuts_respect_press_time_modifiers_and_live_binds() {
        let mut k = keys();
        for (modifier, key, cmd) in [
            (ControlLeft, ArrowRight, Command::Marker(true)),
            (ControlRight, KeyJ, Command::Marker(false)),
            (ShiftLeft, ArrowLeft, Command::Interval(false)),
            (ShiftLeft, KeyL, Command::Interval(true)),
        ] {
            k.press(modifier, false, None);
            k.press(key, false, None);
            k.release_key(key);
            k.release_key(modifier);
            assert_eq!(shortcut(&k), Some(cmd));
            k.finish();
        }
        for (key, action, cmd) in [
            (ArrowRight, Action::SpecNext, Command::Skip(true)),
            (ArrowLeft, Action::SpecPrevious, Command::Skip(false)),
            (Period, Action::Louder, Command::Frame(true)),
            (Comma, Action::Quieter, Command::Frame(false)),
            (Digit0, Action::ZoomReset, Command::Percent(0)),
            (KeyK, Action::Kill, Command::Toggle),
        ] {
            k.demo_keys = true;
            k.press(key, false, None);
            assert_eq!(shortcut(&k), Some(cmd));
            assert!(!k.hit(action.clone()));
            k.demo_keys = false;
            assert!(k.hit(action));
            k.reset();
        }
    }

    #[test]
    fn speed_steps_and_duration_limits() {
        assert_eq!(speed(1., true), 1.25);
        assert_eq!(speed(1., false), 0.75);
        assert_eq!(speed(1.17, true), 1.25);
        assert_eq!(speed(0., false), 0.1);
        assert_eq!(speed(64., true), 64.);
        for w in SPEEDS.windows(2) {
            assert_eq!(speed(w[0], true), w[1]);
            assert_eq!(speed(w[1], false), w[0]);
        }
        assert_eq!(max_interval(0.), 0);
        assert_eq!(max_interval(5.), 2);
        assert_eq!(max_interval(5.02), 3);
        assert_eq!(max_interval(601.), 8);
    }

    fn sample() -> Result<Client> {
        Client::open_demo(
            Path::new("tests/fixtures/ddnet7_81a2cb137.demo"),
            Config {
                maps: Some("tests/fixtures".into()),
                cache: None,
                visuals: true,
                ..Default::default()
            },
        )
    }

    #[test]
    fn drag_resumes_only_when_previously_playing_and_not_at_end() -> Result<()> {
        let mut c = sample()?;
        let mut k = keys();
        let mut nav = Navigation::default();
        let area = timeline(k.size);
        let motion = |n: &mut Navigation,
                      c: &mut Client,
                      k: &mut Keys,
                      pos: f32,
                      state: Option<ElementState>| {
            k.finish();
            k.cursor = vec2(area.x + 15. + pos * (area.w - 30.), area.y + 17.);
            if let Some(state) = state {
                k.event(&WindowEvent::MouseInput {
                    device_id: DeviceId::dummy(),
                    state,
                    button: MouseButton::Left,
                });
            }
            n.update(c, k, c.playback().unwrap())
        };
        for (paused, end) in [(false, 0.5), (true, 0.75), (false, 1.3)] {
            c.pause_demo(paused)?;
            motion(&mut nav, &mut c, &mut k, 0.25, Some(ElementState::Pressed))?;
            assert!(c.playback().unwrap().paused);
            motion(&mut nav, &mut c, &mut k, -0.1, None)?;
            assert_eq!(c.playback().unwrap().seconds, 0.);
            motion(&mut nav, &mut c, &mut k, end, Some(ElementState::Released))?;
            let info = c.playback().unwrap();
            assert_eq!(info.paused, paused || end >= 1.);
            assert!((info.seconds - info.duration * f64::from(end.min(1.))).abs() < 1e-6);
        }
        Ok(())
    }

    #[test]
    fn keyboard_seek_and_button_layout() -> Result<()> {
        let mut k = keys();
        let mut c = sample()?;
        let mut n = Navigation::default();
        c.pause_demo(true)?;
        for (key, t) in [
            (Digit5, 3.48),
            (KeyJ, 0.),
            (KeyL, 5.),
            (End, 6.96),
            (Digit0, 0.),
        ] {
            k.reset();
            k.press(key, false, None);
            let info = c.playback().unwrap();
            n.update(&mut c, &k, info)?;
            assert_eq!(c.playback().unwrap().seconds, t);
        }
        let area = timeline(k.size);
        let buttons = buttons(area).collect::<Vec<_>>();
        assert_eq!(buttons.len(), 9);
        for w in buttons.windows(2) {
            assert!(w[0].0.x + w[0].0.w < w[1].0.x);
        }
        let last = buttons.last().unwrap().0;
        assert!(last.x + last.w < slice_buttons(area)[0].x);
        Ok(())
    }
}
