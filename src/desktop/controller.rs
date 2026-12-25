//! Native gamepad events. Keep the original DDNet physical button vocabulary,
//! independent of gamepad brand and of desktop keyboard layout.
use super::*;
use gilrs_core::{EventType, Gamepad, Gilrs};

pub(super) fn guid(value: &str) -> Option<String> {
    if value.is_empty() || value.eq_ignore_ascii_case("auto") {
        return Some(String::new());
    }
    (value.len() == 32 && value.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| value.to_ascii_lowercase())
}
fn device_id(device: &Gamepad) -> String {
    uuid::Uuid::from_bytes(device.uuid()).simple().to_string()
}
fn normalize(value: i32, min: i32, max: i32) -> f32 {
    if max <= min {
        return 0.;
    }
    let scale = if min < 0 && max > 0 {
        value as f64 / if value < 0 { -(min as f64) } else { max as f64 }
    } else {
        2. * (value as f64 - min as f64) / (max as f64 - min as f64) - 1.
    };
    scale.clamp(-1., 1.) as f32
}
fn movement(raw: Vec2, dead: f32, dt: f32) -> Option<Vec2> {
    let len = raw.length();
    if len <= dead || !len.is_finite() || dt <= 0. {
        return None;
    }
    let travel = 2500. * dt.min(0.1) * ((len - dead) / (1. - dead)).max(0.001);
    Some(raw * (travel / len))
}
fn hat(code: u32) -> Option<u8> {
    // Linux EV_ABS, ABS_HAT0X..ABS_HAT1Y. Each pair of axes is one hat.
    if cfg!(target_os = "linux") && (0x30010..=0x30013).contains(&code) {
        Some((code - 0x30010) as u8)
    } else {
        None
    }
}
#[derive(Default)]
struct State {
    axes: [f32; 13],
    held: u64,
    menu: bool,
}
impl State {
    fn edge(&mut self, keys: &mut Keys, button: u8, down: bool) {
        let mask = 1u64 << button;
        if (self.held & mask != 0) == down {
            return;
        }
        self.held ^= mask;
        if self.menu && !keys.bind_open {
            keys.pad_menu(button, down);
            if down {
                return;
            }
        }
        keys.pad_button(button, down);
    }
    fn pair(&mut self, keys: &mut Keys, start: u8, value: f32, threshold: f32) {
        let left = value < 0. && -value >= threshold;
        let right = value > 0. && value >= threshold;
        // Release before pressing when a stick crosses the centre in one event.
        if !left {
            self.edge(keys, start, false);
        }
        if !right {
            self.edge(keys, start + 1, false);
        }
        if left {
            self.edge(keys, start, true);
        }
        if right {
            self.edge(keys, start + 1, true);
        }
    }
    fn axis(&mut self, keys: &mut Keys, index: usize, value: f32) {
        if let Some(v) = self.axes.get_mut(index) {
            *v = value;
        }
        if index < 12 {
            self.pair(keys, 32 + 2 * index as u8, value, deadzone(keys));
        }
    }
    fn dpad(&mut self, keys: &mut Keys, index: u8, value: i32) {
        let offset = 24 + (index / 2) * 4 + if index.is_multiple_of(2) { 2 } else { 0 };
        self.pair(keys, offset, value.signum() as f32, 0.5);
    }
    fn aim(&self, keys: &mut Keys, playing: bool, spec: bool) {
        let raw = vec2(
            self.axes[keys.camera.inp_controller_x as usize],
            self.axes[keys.camera.inp_controller_y as usize],
        );
        if let Some(delta) = movement(raw, deadzone(keys), keys.dt) {
            keys.stick(raw, delta, playing, spec);
        }
    }
}
fn deadzone(keys: &Keys) -> f32 {
    (keys.camera.inp_controller_tolerance as f32 / 50.).min(0.995)
}

#[derive(Default)]
pub(super) struct Driver {
    input: Option<Gilrs>,
    state: State,
    selected: Option<usize>,
    requested: String,
    failed: bool,
    was_focused: bool,
}
impl Driver {
    fn select(&mut self, keys: &mut Keys) {
        let Some(input) = &self.input else { return };
        let devices = (0..input.last_gamepad_hint())
            .filter_map(|id| {
                let pad = input.gamepad(id)?;
                pad.is_connected().then(|| (id, device_id(pad), pad.name()))
            })
            .collect::<Vec<_>>();
        self.requested.clone_from(&keys.controller_guid);
        let active = devices
            .iter()
            .find(|(_, guid, _)| guid == &self.requested)
            .or_else(|| devices.first())
            .map(|v| v.0);
        keys.controller_names = devices
            .iter()
            .map(|(id, guid, name)| {
                let mark = if Some(*id) == active { "*" } else { " " };
                format!("{mark} {guid}  {name}")
            })
            .collect();
        if self.selected != active {
            keys.release_pad();
            self.state = State::default();
            self.selected = active;
        }
    }
    pub(super) fn poll(&mut self, app: &mut App) {
        let keys = &mut app.keys;
        if keys.camera.inp_controller_enable == 0 {
            if self.input.is_some() || self.failed {
                keys.release_pad();
                keys.controller_names.clear();
                *self = Self::default();
            }
            return;
        }
        if self.failed {
            return;
        }
        if self.input.is_none() {
            match Gilrs::new() {
                Ok(input) => {
                    self.input = Some(input);
                    self.select(keys);
                }
                Err(e) => {
                    self.failed = true;
                    app.console.error(format!("Controller · {e}"));
                    return;
                }
            }
        }
        if self.requested != keys.controller_guid {
            self.select(keys);
        }
        if self.was_focused != keys.focused {
            keys.release_pad();
            self.state = State::default();
            self.was_focused = keys.focused;
        }
        let playing = app.client.is_some() && app.controls.chat.is_none() && !keys.overlay_open();
        if self.state.menu == playing {
            keys.release_pad();
            self.state.menu = !playing;
        }
        for _ in 0..256 {
            let Some(e) = self.input.as_mut().and_then(Gilrs::next_event) else {
                break;
            };
            if matches!(e.event, EventType::Connected | EventType::Disconnected) {
                self.select(keys);
                self.state.menu = !playing;
                continue;
            }
            if Some(e.id) != self.selected || !keys.focused {
                continue;
            }
            let Some(pad) = self.input.as_ref().and_then(|i| i.gamepad(e.id)) else {
                continue;
            };
            match e.event {
                EventType::ButtonPressed(code) | EventType::ButtonReleased(code) => {
                    if let Some(i) = pad.buttons().iter().take(24).position(|&c| c == code) {
                        self.state.edge(
                            keys,
                            i as u8,
                            matches!(e.event, EventType::ButtonPressed(_)),
                        );
                    }
                }
                EventType::AxisValueChanged(value, code) => {
                    if let Some(index) = hat(code.into_u32()) {
                        self.state.dpad(keys, index, value);
                    } else if let Some(i) = pad
                        .axes()
                        .iter()
                        .filter(|c| hat(c.into_u32()).is_none())
                        .take(13)
                        .position(|&c| c == code)
                        && let Some(info) = pad.axis_info(code)
                    {
                        self.state
                            .axis(keys, i, normalize(value, info.min, info.max));
                    }
                }
                _ => {}
            }
        }
        if self.selected.is_none() || !keys.focused {
            return;
        }

        let spec = playing
            && app
                .active_client()
                .snapshot()
                .is_some_and(|s| s.spectating() || s.spectator_view().is_some());
        self.state.aim(&mut app.keys, playing, spec);
        if playing {
            app.keys.sample_pad_aim();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::binds::{Bindings, Button};
    use super::*;
    fn keys() -> Keys {
        let mut k = Keys::new(vec2(1280., 800.));
        k.focused = true;
        k.dt = 0.02;
        k
    }
    #[test]
    fn gamepad_bind_names_roundtrip() -> Result<()> {
        let mut b = Bindings::default();
        for i in 0..56 {
            let key = Bindings::key_name(Button::Pad(i), 0)?;
            b.bind(&key, "+jump")?;
        }
        let mut saved = Bindings::default();
        saved.load(&b.save());
        for i in 0..56 {
            assert_eq!(saved.get(Button::Pad(i), 0), &[Action::Jump]);
        }
        for invalid in ["joystick24", "joy_hat2_right", "joy_axis12_left"] {
            assert!(b.bind(invalid, "+hook").is_err());
        }
        assert_eq!(
            guid("030000005E0400008E02000020200000").as_deref(),
            Some("030000005e0400008e02000020200000")
        );
        assert!(guid("../").is_none());
        Ok(())
    }
    #[test]
    fn stick_deadzone_relative_absolute_and_ui() {
        assert_eq!(normalize(-32768, -32768, 32767), -1.);
        assert_eq!(normalize(32767, -32768, 32767), 1.);
        assert_eq!(normalize(128, 0, 256), 0.);
        assert_eq!(normalize(100, 42, 42), 0.);
        let mut state = State::default();
        let mut k = keys();
        let start = k.target();
        state.axis(&mut k, 0, 0.09);
        state.aim(&mut k, true, false);
        assert_eq!(k.target(), start);
        state.axis(&mut k, 0, 1.);
        state.aim(&mut k, true, false);
        assert_eq!(k.target(), start + vec2(50., 0.));
        k.camera.inp_controller_absolute = 1;
        k.camera.inp_controller_x = 2;
        k.camera.inp_controller_y = 3;
        state.axis(&mut k, 2, 0.5);
        state.axis(&mut k, 3, -0.5);
        state.aim(&mut k, true, false);
        assert_eq!(k.target(), vec2(200., -200.));
        let cursor = k.cursor;
        state.aim(&mut k, false, false);
        assert!(k.cursor.x > cursor.x && k.cursor.y < cursor.y);
        assert_eq!(k.target(), vec2(200., -200.));
        assert!(movement(Vec2::ZERO, 0., 0.1).is_none());
    }
    #[test]
    fn button_hat_and_axis_edges_survive_one_frame() -> Result<()> {
        let mut k = keys();
        let mut state = State::default();
        for (name, action) in [
            ("joystick0", "+jump"),
            ("joy_hat0_up", "+hook"),
            ("joy_hat0_left", "+fire"),
            ("joy_axis0_left", "+left"),
            ("joy_axis0_right", "+right"),
        ] {
            k.bindings.bind(name, action)?;
        }
        state.edge(&mut k, 0, true);
        state.edge(&mut k, 0, false);
        assert!(k.hit(Action::Jump) && !k.held(Action::Jump));
        k.finish();
        state.dpad(&mut k, 0, -1);
        state.dpad(&mut k, 1, -1);
        assert!(k.held(Action::Hook) && k.held(Action::Fire));
        state.axis(&mut k, 0, -0.9);
        assert!(k.held(Action::Left));
        k.finish();
        state.axis(&mut k, 0, 1.);
        assert!(k.held(Action::Right) && !k.held(Action::Left));
        k.swap_aim(&mut Vec2::default());
        state.axis(&mut k, 0, 0.9);
        assert!(!k.held(Action::Right) && !k.held(Action::Hook));
        state.axis(&mut k, 0, 0.);
        state.axis(&mut k, 0, 1.);
        assert!(k.held(Action::Right));
        k.release_pad();
        assert!(!k.held(Action::Right));
        Ok(())
    }
    #[test]
    fn button_capture_menu_click_and_console_settings() -> Result<()> {
        let mut app = App::new(vec2(1280., 800.), Config::default(), None, true);
        app.command("inp_controller_enable 1")?;
        app.command("inp_controller_sens 5")?;
        app.command("inp_controller_guid 030000005e0400008e02000020200000")?;
        assert!(app.command("inp_controller_x 13").is_err());
        assert!(app.command("inp_controller_tolerance 51").is_err());
        let k = &mut app.keys;
        k.focused = true;
        let mut state = State {
            menu: true,
            ..Default::default()
        };
        state.edge(k, 0, true);
        assert!(k.clicked() && k.left_down());
        k.finish();
        assert!(!k.clicked() && k.left_down());
        state.edge(k, 0, false);
        assert!(!k.left_down());
        k.bind_open = true;
        state.edge(k, 5, true);
        assert_eq!(k.captured, Some((Button::Pad(5), 0)));
        let mut data = serde_json::json!({});
        k.camera.save(&mut data);
        let mut settings = camera::Settings::default();
        settings.load(&data);
        assert_eq!(settings.inp_controller_sens, 5);
        assert_eq!(settings.inp_controller_enable, 1);
        Ok(())
    }

    #[test]
    #[ignore = "requires DDNET_SERVER and loopback UDP"]
    fn controller_input_on_original_server() -> Result<()> {
        use rivive::{map::Document, snapshot::CHARACTER};
        use std::{thread::sleep, time::Duration};
        let bytes = Document::new(30, 16)?.playtest()?;
        let (_server, addr) = crate::test_server::start_map(&[], Some(("Controller", &bytes)))?;
        let mut client = Client::connect(
            addr,
            Config {
                maps: None,
                cache: None,
                ..Default::default()
            },
        )?;
        let mut k = keys();
        let mut state = State::default();
        let mut controls = Controls::default();
        k.camera.inp_controller_absolute = 1;
        k.camera.inp_controller_x = 2;
        k.camera.inp_controller_y = 3;
        k.bindings.bind("joy_axis0_right", "+right")?;
        k.bindings.bind("joystick0", "+jump")?;
        k.bindings.bind("joy_hat0_down", "+hook")?;
        let start = Instant::now();
        let mut online = None;
        let mut jumped = false;
        let mut attached = false;
        while start.elapsed() < Duration::from_secs(9) {
            if client.snapshots >= 5 {
                let ms = online
                    .get_or_insert_with(Instant::now)
                    .elapsed()
                    .as_millis();
                state.axis(&mut k, 3, 1.);
                state.dpad(&mut k, 1, i32::from((160..430).contains(&ms)));
                state.edge(&mut k, 0, (620..780).contains(&ms));
                state.axis(&mut k, 0, if ms > 500 { 1. } else { 0. });
                state.aim(&mut k, true, false);
                k.sample_pad_aim();
            }
            controls.movement(&k);
            controls.send(&mut client)?;
            k.finish();
            if let Some(s) = client.snapshot()
                && let Some(id) = s.local_id()
                && let Some(ch) = s.get(CHARACTER, id)
            {
                attached |= ch[9] == 5;
                jumped |= ch[4] < -500;
                if client.stats(id).is_some_and(|st| st.finishes > 0) {
                    anyhow::ensure!(attached && jumped, "missing controller hook or jump");
                    return Ok(());
                }
            }
            sleep(Duration::from_millis(2));
        }
        anyhow::bail!("controller run did not finish, attached={attached}, jumped={jumped}")
    }
}
