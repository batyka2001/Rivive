//! Numeric settings accepted by in-game key bindings. No command strings
//! from the server or map are evaluated here.
use super::*;
use anyhow::{bail, ensure};

const KNOBS: &[(&str, i32, i32)] = &[
    ("cl_eye_wheel", 0, 1),
    ("player_default_eyes", 0, 5),
    ("dummy_default_eyes", 0, 5),
    ("cl_dummy", 0, 1),
    ("cl_port", 0, u16::MAX as i32),
    ("cl_contact_port", 0, u16::MAX as i32),
    ("cl_dummy_port", 0, u16::MAX as i32),
    ("cl_dummy_hammer", 0, 1),
    ("cl_dummy_copy_moves", 0, 1),
    ("cl_dummy_control", 0, 1),
    ("cl_dummy_fire", 0, 1),
    ("cl_dummy_jump", 0, 1),
    ("cl_dummy_hook", 0, 1),
    ("cl_dummy_resetonswitch", 0, 2),
    ("cl_dummy_restore_weapon", 0, 1),
    ("inp_mousesens", 1, input::MOUSE_SENS_MAX),
    ("cl_antiping_weapons", 0, 1),
    ("cl_antiping_preinput", 0, 1),
    ("snd_volume", 0, 100),
    ("snd_game_volume", 0, 100),
    ("snd_chat_volume", 0, 100),
    ("snd_ambient_volume", 0, 100),
    ("snd_background_music_volume", 0, 100),
    ("snd_enable", 0, 1),
    ("dbg_graphs", 0, 1),
    ("dbg_tuning", 0, 2),
];
pub(super) fn names() -> impl Iterator<Item = &'static str> {
    KNOBS
        .iter()
        .map(|v| v.0)
        .chain(hud::PLATES.iter().copied())
        .chain(hud::NAMES.iter().copied())
        .chain(rivive::ConnectionSettings::NAMES.iter().copied())
        .chain(rivive::PredictionOptions::NAMES.iter().copied())
        .chain(camera::NAMES.iter().copied())
        .chain(settings::NAMES.iter().copied())
        .chain(chat::NAMES.iter().copied())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Mode {
    Set,
    Toggle(i32),
    Hold(i32),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Setting {
    name: &'static str,
    first: i32,
    mode: Mode,
}
impl Setting {
    pub(super) fn switches_player(&self) -> bool {
        self.name == "cl_dummy"
    }
    pub fn parse(line: &str) -> Result<Option<Self>> {
        let mut words = line.split_ascii_whitespace();
        let Some(mut name) = words.next() else {
            return Ok(None);
        };
        let toggle = name.eq_ignore_ascii_case("toggle");
        let hold = name.eq_ignore_ascii_case("+toggle");
        if toggle || hold {
            name = words.next().context("missing setting")?;
        }
        let (key, min, max) =
            if let Some(&v) = KNOBS.iter().find(|(k, _, _)| k.eq_ignore_ascii_case(name)) {
                v
            } else if let Some(&key) = hud::PLATES.iter().find(|k| k.eq_ignore_ascii_case(name)) {
                let (_, min, max) = hud::Plates::default().field(key).unwrap();
                (key, min, max)
            } else if let Some(&key) = hud::NAMES.iter().find(|k| k.eq_ignore_ascii_case(name)) {
                (
                    key,
                    0,
                    i32::from(hud::Settings::default().field(key).unwrap().1),
                )
            } else if let Some(&key) = rivive::PredictionOptions::NAMES
                .iter()
                .find(|k| k.eq_ignore_ascii_case(name))
            {
                (
                    key,
                    i32::from(key == "cl_prediction_margin"),
                    i32::from(rivive::PredictionOptions::max(key).unwrap()),
                )
            } else if let Some(&key) = camera::NAMES.iter().find(|k| k.eq_ignore_ascii_case(name)) {
                let (_, min, max) = camera::Settings::default().field(key).unwrap();
                (key, min, max)
            } else if let Some(&key) = settings::NAMES
                .iter()
                .find(|k| k.eq_ignore_ascii_case(name))
            {
                let (_, min, max) = settings::Options::default().field(key).unwrap();
                (key, min, max)
            } else if let Some(&key) = chat::NAMES.iter().find(|k| k.eq_ignore_ascii_case(name)) {
                let (_, min, max) = chat::Settings::default().field(key).unwrap();
                (key, min, max)
            } else if let Some(&key) = rivive::ConnectionSettings::NAMES
                .iter()
                .find(|k| k.eq_ignore_ascii_case(name))
            {
                let (_, min, max) = rivive::ConnectionSettings::default().field(key).unwrap();
                (key, min, max)
            } else if toggle || hold {
                bail!("unsupported toggle '{name}'")
            } else {
                return Ok(None);
            };
        let mut value = || -> Result<i32> {
            let raw = words.next().context("missing value")?;
            let v = if let Some(hex) = raw.strip_prefix("0x").filter(|_| max == 16777215) {
                i32::from_str_radix(hex, 16)?
            } else {
                raw.parse::<i32>()?
            };
            ensure!((min..=max).contains(&v), "{key} {min}..{max}");
            Ok(v)
        };
        let first = value()?;
        let mode = if toggle {
            Mode::Toggle(value()?)
        } else if hold {
            Mode::Hold(value()?)
        } else {
            Mode::Set
        };
        ensure!(words.next().is_none(), "extra setting arguments");
        Ok(Some(Self {
            name: key,
            first,
            mode,
        }))
    }
    pub fn command(self) -> String {
        let (key, v) = (self.name, self.first);
        match self.mode {
            Mode::Hold(off) => format!("+toggle {key} {v} {off}"),
            Mode::Toggle(other) => format!("toggle {key} {v} {other}"),
            Mode::Set => format!("{key} {v}"),
        }
    }
}
impl App {
    pub(super) fn set_prediction_flag(&mut self, name: &str, enabled: bool) {
        let weapons = name == "cl_antiping_weapons";
        if weapons {
            self.config.predict_weapons = enabled;
        } else {
            self.config.preinput = enabled;
        }
        for client in self
            .client
            .iter_mut()
            .chain(self.dummy.iter_mut().map(|d| &mut d.client))
        {
            if weapons {
                client.set_predict_weapons(enabled);
            } else {
                client.set_preinput(enabled);
            }
        }
    }
    fn apply_setting(&mut self, setting: Setting, release: bool) -> i32 {
        let select = |current: i32| match setting.mode {
            Mode::Toggle(other) if current == setting.first => other,
            Mode::Hold(off) if release => off,
            _ => setting.first,
        };
        match setting.name {
            name if rivive::ConnectionSettings::NAMES.contains(&name) => {
                let v = select(self.config.connection.field(name).unwrap().0);
                self.set_connection_value(name, v)
                    .expect("validated connection binding");
                v
            }
            name if hud::PLATES.contains(&name) => {
                let (field, _, _) = self.hud.plates.field(name).unwrap();
                *field = select(*field);
                *field
            }
            "cl_eye_wheel" | "dummy_default_eyes" | "player_default_eyes" => {
                let join = &mut self.config.join;
                let v = if setting.name == "cl_eye_wheel" {
                    let v = select(i32::from(join.eye_wheel));
                    join.eye_wheel = v != 0;
                    v
                } else {
                    let field = &mut join.eyes[usize::from(setting.name == "dummy_default_eyes")];
                    *field = select(i32::from(*field)) as u8;
                    i32::from(*field)
                };
                self.sync_join_settings();
                v
            }
            name @ ("cl_port" | "cl_dummy_port" | "cl_contact_port") => {
                let port = select(i32::from(self.socket_setting(name).port())) as u16;
                i32::from(self.set_port(name, port))
            }
            "cl_dummy" | "cl_dummy_hammer" | "cl_dummy_copy_moves" => {
                let action = match setting.name {
                    "cl_dummy" => Action::Swap,
                    "cl_dummy_hammer" => Action::Hammer,
                    _ => Action::Copy,
                };
                let old = self.dummy_setting(action.clone(), None).unwrap_or(false);
                let next = select(i32::from(old));
                match self.dummy_setting(action, Some(next != 0)) {
                    Ok(value) => i32::from(value),
                    Err(err) => {
                        self.notice = Some((err.to_string(), Instant::now()));
                        i32::from(old)
                    }
                }
            }
            name if camera::NAMES.contains(&name) => {
                let field = self.keys.camera.field(name).unwrap().0;
                let v = select(*field);
                *field = v;
                if name == "cl_default_zoom" {
                    self.change_zoom("zoom", "")
                        .expect("validated default zoom");
                }
                v
            }
            name if settings::NAMES.contains(&name) => {
                let field = self.options.field(name).unwrap().0;
                *field = select(*field);
                let value = *field;
                if name.starts_with("cl_map_download_") {
                    self.sync_map_download();
                }
                value
            }
            name if chat::NAMES.contains(&name) => {
                let v = select(self.keys.chat.field(name).unwrap().0);
                self.keys.chat.set(name, v).expect("validated chat binding");
                v
            }
            "cl_antiping_weapons" | "cl_antiping_preinput" => {
                let old = if setting.name == "cl_antiping_weapons" {
                    self.config.predict_weapons
                } else {
                    self.config.preinput
                };
                let v = select(i32::from(old));
                self.set_prediction_flag(setting.name, v != 0);
                v
            }
            n if rivive::PredictionOptions::NAMES.contains(&n) => {
                let opts = &mut self.config.prediction_options;
                let v = select(opts.get(n).unwrap());
                opts.set(n, v).expect("validated prediction binding");
                if let Some(c) = &mut self.client {
                    c.set_prediction_options(*opts);
                }
                if let Some(d) = &mut self.dummy {
                    d.client.set_prediction_options(*opts);
                }
                v
            }
            "inp_mousesens" => {
                let v = select((self.keys.sensitivity * 100.).round() as i32);
                self.keys.sensitivity = v as f32 / 100.;
                v
            }
            "snd_enable" => {
                let v = select(i32::from(!self.muted));
                self.muted = v == 0;
                v
            }
            name => {
                let field = match name {
                    "snd_volume" => &mut self.levels.master,
                    "snd_game_volume" => &mut self.levels.game,
                    "snd_chat_volume" => &mut self.levels.chat,
                    "snd_ambient_volume" => &mut self.levels.ambient,
                    "snd_background_music_volume" => &mut self.levels.music,
                    "dbg_graphs" => &mut self.diagnostics.graphs,
                    "dbg_tuning" => &mut self.diagnostics.tuning,
                    n if n.starts_with("cl_dummy_") => self.dummy_settings.field(n).unwrap(),
                    _ => self.hud.field(name).unwrap().0,
                };
                let v = select(i32::from(*field));
                *field = v as u8;
                if name == "dbg_graphs" && v == 0 {
                    self.diagnostics.reset();
                }
                v
            }
        }
    }
    pub fn toggle_setting(&mut self, arg: &str) -> Result<()> {
        let setting = Setting::parse(&format!("toggle {arg}"))?.context("unknown setting")?;
        if matches!(
            setting.name,
            "cl_dummy" | "cl_dummy_hammer" | "cl_dummy_copy_moves"
        ) {
            ensure!(
                self.dummy
                    .as_ref()
                    .is_some_and(|d| d.client.state() == State::Online),
                "Dummy offline. F7 / dummy_connect"
            );
        }
        let value = self.apply_setting(setting, false);
        self.console.print(format!("{}  {value}", setting.name));
        Ok(())
    }
    pub fn settings_input(&mut self, online: bool) {
        let enabled = online
            && self.keys.focused
            && !self.keys.overlay_open()
            && self.controls.chat.is_none();
        let mut i = 0;
        while i < self.held_settings.len() {
            let setting = self.held_settings[i];
            if enabled && self.keys.held(Action::Setting(setting)) {
                i += 1;
            } else {
                self.held_settings.remove(i);
                self.apply_setting(setting, true);
            }
        }
        if !enabled {
            return;
        }
        let settings = self
            .keys
            .actions()
            .filter_map(|a| match a {
                Action::Setting(s) => Some(*s),
                _ => None,
            })
            .collect::<Vec<_>>();
        for setting in settings {
            self.apply_setting(setting, false);
            if let Mode::Hold(_) = setting.mode {
                self.held_settings.retain(|s| s.name != setting.name);
                self.held_settings.push(setting);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use winit::event::{DeviceId, ElementState, MouseButton, WindowEvent};
    #[test]
    fn every_new_field_round_trips_and_checks_bounds() -> Result<()> {
        let mut a = App::new(vec2(1024., 720.), Config::default(), None, false);
        let mut seen = std::collections::BTreeSet::new();
        for name in names() {
            assert!(seen.insert(name), "duplicate {name}");
        }
        for &name in camera::NAMES
            .iter()
            .chain(settings::NAMES)
            .chain(chat::NAMES)
        {
            let (_, min, max) = if let Some((field, min, max)) = a.keys.camera.field(name) {
                (*field, min, max)
            } else if let Some((field, min, max)) = a.options.field(name) {
                (*field, min, max)
            } else {
                a.keys.chat.field(name).unwrap()
            };
            let line = format!("+toggle {name} {max} {min}");
            let action = Setting::parse(&line)?.unwrap();
            assert_eq!(action.command(), line);
            assert_eq!(a.apply_setting(action, false), max);
            assert_eq!(a.apply_setting(action, true), min);
            assert!(Setting::parse(&format!("{name} {}", min - 1)).is_err());
            assert!(Setting::parse(&format!("toggle {name} {min} {}", max + 1)).is_err());
        }
        a.command("toggle cl_message_color 0x123456 0xabcdef")?;
        assert_eq!(a.options.cl_message_color, 0x123456);
        a.command("toggle cl_message_color 0x123456 0xabcdef")?;
        assert_eq!(a.options.cl_message_color, 0xabcdef);
        Ok(())
    }

    #[test]
    fn temporary_values_end_on_release_focus_loss_or_overlay() -> Result<()> {
        let mut app = App::new(vec2(1024., 720.), Config::default(), None, false);
        app.keys.focused = true;
        app.keys.bindings.bind(
            "mouse4",
            "+toggle inp_mousesens 50 125; toggle cl_dyncam 0 1; snd_volume 17; +toggle cl_dummy_hook 1 0; +toggle cl_hud_scale 190 135; +toggle cl_default_zoom 13 10; +toggle snd_gun 0 1; +toggle cl_antiping_preinput 0 1; +toggle cl_antiping_weapons 0 1",
        )?;
        let event = |state| WindowEvent::MouseInput {
            device_id: DeviceId::dummy(),
            state,
            button: MouseButton::Back,
        };
        for i in 0..3 {
            app.keys.event(&event(ElementState::Pressed));
            app.settings_input(true);
            app.keys.finish();
            assert_eq!(app.keys.sensitivity, 0.5);
            assert_eq!(app.keys.camera.cl_dyncam, 1 - i % 2);
            assert_eq!(app.levels.master, 17);
            assert_eq!(app.dummy_settings.hook, 1);
            assert_eq!(app.keys.camera.cl_hud_scale, 190);
            assert_ne!(app.zoom, 1.);
            assert_eq!(app.options.snd_gun, 0);
            assert!(!app.config.preinput && !app.config.predict_weapons);
            app.settings_input(true);
            assert_eq!(app.keys.sensitivity, 0.5);
            match i {
                0 => app.keys.event(&event(ElementState::Released)),
                1 => app.keys.event(&WindowEvent::Focused(false)),
                _ => app.keys.console_open = true,
            }
            app.settings_input(true);
            assert_eq!(app.keys.sensitivity, 1.25);
            assert_eq!(app.dummy_settings.hook, 0);
            assert_eq!(app.keys.camera.cl_hud_scale, 135);
            assert_eq!(app.zoom, 1.);
            assert_eq!(app.options.snd_gun, 1);
            assert!(app.config.preinput && app.config.predict_weapons);
            app.keys.event(&WindowEvent::Focused(true));
        }
        Ok(())
    }
}
