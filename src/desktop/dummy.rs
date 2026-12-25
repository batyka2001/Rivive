use super::*;

#[derive(Clone, Copy)]
pub(super) struct Settings {
    pub control: u8,
    pub hook: u8,
    pub jump: u8,
    pub fire: u8,
    pub reset: u8,
    pub restore: u8,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            control: 0,
            hook: 0,
            jump: 0,
            fire: 0,
            reset: 0,
            restore: 1,
        }
    }
}
impl Settings {
    pub fn release(&mut self) {
        self.hook = 0;
        self.jump = 0;
        self.fire = 0;
    }
    pub fn field(&mut self, name: &str) -> Option<&mut u8> {
        Some(match name {
            "cl_dummy_control" => &mut self.control,
            "cl_dummy_jump" => &mut self.jump,
            "cl_dummy_hook" => &mut self.hook,
            "cl_dummy_fire" => &mut self.fire,
            "cl_dummy_resetonswitch" => &mut self.reset,
            "cl_dummy_restore_weapon" => &mut self.restore,
            _ => return None,
        })
    }
    pub(super) fn apply(self, input: &mut Input) {
        input.hook = self.hook != 0;
        input.jump = self.jump != 0;
        input.set_fire(self.fire != 0);
    }
}

/// Continuous controls belong to a tee. A release while controlling the
/// other tee must not change this saved state or the owner's fire counter.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub(super) struct Holds {
    pub dir: i32,
    pub hook: bool,
    pub jump: bool,
    pub fire: bool,
}
impl Holds {
    pub(super) fn read(keys: &Keys) -> Self {
        Self {
            dir: i32::from(keys.held(Action::Right)) - i32::from(keys.held(Action::Left)),
            jump: keys.held(Action::Jump),
            hook: keys.held(Action::Hook),
            fire: keys.held(Action::Fire),
        }
    }
    pub(super) fn combine(self, physical: Self) -> Self {
        Self {
            dir: if physical.dir == 0 {
                self.dir
            } else {
                physical.dir
            },
            hook: self.hook || physical.hook,
            jump: self.jump || physical.jump,
            fire: self.fire || physical.fire,
        }
    }
    pub(super) fn apply(self, input: &mut Input) {
        input.direction = self.dir;
        input.hook = self.hook;
        input.jump = self.jump;
        input.set_fire(self.fire);
    }
    pub(super) fn release(&mut self, action: &Action) {
        match action {
            Action::Left | Action::Right => self.dir = 0,
            Action::Fire => self.fire = false,
            Action::Hook => self.hook = false,
            Action::Jump => self.jump = false,
            _ => {}
        }
    }
}

#[derive(Clone, Copy, PartialEq, Default)]
enum Mode {
    #[default]
    Idle,
    Held,
    Copy,
    Hammer,
}

pub(super) struct Dummy {
    pub client: Client,
    pub active: bool,
    // App.controls always belongs to the player under direct control.
    pub(super) other: Controls,
    pub(super) aim: Vec2,
    mode: Mode,
    settings: Settings,
    last_hit: Option<i32>,
    restore_weapon: Option<i32>,
}

impl Dummy {
    fn new(client: Client) -> Self {
        Self {
            client,
            active: false,
            other: Controls {
                input: Input {
                    target: [100, 0],
                    ..Default::default()
                },
                ..Default::default()
            },
            aim: vec2(100., 0.),
            mode: Mode::Idle,
            settings: Settings::default(),
            last_hit: None,
            restore_weapon: None,
        }
    }

    pub fn actions(&self) -> [bool; 2] {
        [self.mode == Mode::Hammer, self.mode == Mode::Copy]
    }

    pub fn status(&self, app: &App, name: &str) -> String {
        let tr = language(app.ru);
        if self.client.state() != State::Online {
            return format!(
                "{}   {}  {}",
                tr("Connecting dummy…", "Вход Dummy…"),
                app.key(Action::Dummy),
                tr("Cancel", "Отмена")
            );
        }
        let role = if self.active {
            "Dummy"
        } else {
            tr("Main", "Основной")
        };
        let mode = match self.mode {
            Mode::Idle if self.settings.control != 0 => {
                tr("Dual control", "Двойное управление").into()
            }
            Mode::Idle => app.key(Action::Swap),
            Mode::Held if !self.other.latched.hook => tr("Holding input", "Удержание ввода").into(),
            Mode::Held => format!(
                "{}  {}",
                app.key(Action::Swap),
                tr("Hook held", "Крюк зажат")
            ),
            Mode::Copy => format!("{}  {}", app.key(Action::Copy), tr("Copy", "Повтор")),
            Mode::Hammer => format!("{}  {}", app.key(Action::Hammer), tr("Hammer", "Молоток")),
        };
        format!("{role}   ·   {name}   ·   {mode}")
    }

    pub(super) fn reset_after_transition(&mut self) {
        self.other = Controls::default();
        self.active = false;
        self.last_hit = None;
        self.restore_weapon = None;
        self.mode = Mode::Idle;
    }

    fn stop_hammer(&mut self) {
        if let Some(weapon) = self.restore_weapon.take()
            && self.settings.restore != 0
        {
            self.other.select_weapon(weapon);
        }
        self.last_hit = None;
    }

    fn swap(&mut self, current: &mut Controls, keys: &mut Keys) {
        self.stop_hammer();
        let manual = matches!(self.mode, Mode::Idle | Mode::Held);
        if manual {
            // Capture the keys at the switch event, even when a release and
            // the switch arrive in the same frame. Keep the two aims separate.
            let physical = keys.swap_input.unwrap_or_else(|| Holds::read(keys));
            current.latched = if self.settings.reset == 1 || !keys.focused {
                Holds::default()
            } else if keys.overlay_open() {
                current.latched
            } else {
                current.latched.combine(physical)
            };
            current.input.target = keys
                .sampled_target(current.action_target)
                .unwrap_or_else(|| keys.target())
                .round()
                .as_ivec2()
                .to_array();
            current.latched.apply(&mut current.input);
            current.input.scoreboard = false;
            current.action_target = None;
            self.mode = if current.latched == Holds::default() {
                Mode::Idle
            } else {
                Mode::Held
            };
            if self.settings.reset == 2 {
                self.other.latched = Holds::default();
            } else if self.settings.control != 0 {
                self.other.latched.hook = self.settings.hook != 0;
                self.other.latched.jump = self.settings.jump != 0;
                self.other.latched.fire = self.settings.fire != 0;
            }
            self.other.latched.apply(&mut self.other.input);
        } else {
            current.latched = Holds::default();
            self.other.latched = Holds::default();
            current.release();
            self.other.release();
        }
        std::mem::swap(current, &mut self.other);
        keys.swap_aim(&mut self.aim);
        self.active = !self.active;
    }

    fn prepare(&mut self, main: &Client, current: &Controls, keys: &Keys, frame: bool) {
        self.other.input.show_hook = false;
        let (active, other) = if self.active {
            (&self.client, main)
        } else {
            (main, &self.client)
        };
        if !keys.focused
            || keys.released
            || other
                .snapshot()
                .is_none_or(|s| s.spectating() || s.spectator_view().is_some())
        {
            if self.mode == Mode::Held {
                self.mode = Mode::Idle;
            }
            self.other.latched = Holds::default();
            self.other.release();
            return;
        }
        if self.mode == Mode::Held {
            self.other.latched.apply(&mut self.other.input);
            if self.settings.control != 0 {
                self.settings.apply(&mut self.other.input);
            }
            return;
        }
        if keys.overlay_open()
            || current.chat.is_some()
            || active
                .snapshot()
                .is_none_or(|s| s.spectating() || s.spectator_view().is_some())
        {
            self.other.release();
            return;
        }
        match self.mode {
            Mode::Idle if self.settings.control != 0 => {
                self.other.input.direction = 0;
                self.settings.apply(&mut self.other.input);
            }
            Mode::Idle | Mode::Held => self.other.release(),
            Mode::Copy => {
                // Both sockets keep independent counters. Manual secondary
                // actions replace their copied counterparts before edge detection.
                if frame {
                    self.other.copy_movement(keys, self.settings);
                } else if self.settings.control != 0 {
                    self.settings.apply(&mut self.other.input);
                }
            }
            Mode::Hammer => {
                // Aim at positions in one simulation, not two independently
                // received snapshots of an accelerating pair.
                let pair = active
                    .snapshot()
                    .and_then(|s| s.local_id())
                    .zip(other.snapshot().and_then(|s| s.local_id()));
                let Some((a, b)) = pair.and_then(|(a, b)| {
                    active
                        .character_position(a)
                        .zip(active.character_position(b))
                }) else {
                    self.other.release();
                    return;
                };
                let Some(weapon) = weapon_in_hand(other) else {
                    return;
                };
                self.restore_weapon.get_or_insert(weapon);
                let tick = other.last_input_tick().unwrap_or_default();
                if weapon != 1 {
                    self.other.select_weapon(1);
                    self.other.input.set_fire(false);
                    return;
                }
                self.other.input.target = [a[0].saturating_sub(b[0]), a[1].saturating_sub(b[1])];
                if self
                    .last_hit
                    .is_none_or(|last| tick.saturating_sub(last) >= 25)
                {
                    self.last_hit = Some(tick);
                }
                // A press must survive until the next packet on this socket.
                self.other.input.set_fire(self.last_hit == Some(tick));
            }
        }
    }
}

impl App {
    pub fn active_client(&self) -> &Client {
        match &self.dummy {
            Some(d) if d.active => &d.client,
            _ => self.client.as_ref().unwrap(),
        }
    }

    pub(super) fn partner_client(&self) -> Option<&Client> {
        let d = self.dummy.as_ref()?;
        let other = if d.active {
            self.client.as_ref()?
        } else {
            &d.client
        };
        Some(other)
    }

    pub(super) fn dummy_reset(&mut self) {
        self.dummy_settings.release();
        if let Some(d) = &mut self.dummy {
            d.other.latched = Holds::default();
            d.other.release();
            if matches!(d.mode, Mode::Held) {
                d.mode = Mode::Idle;
            }
        }
    }

    fn remove_dummy(&mut self, message: String) {
        self.restore_dummy = None;
        self.dummy_redirect = None;
        self.remote.forget_pair();
        self.dummy_settings.release();
        if let Some(mut d) = self.dummy.take() {
            if let Some(main) = &mut self.client {
                main.forget_partner_input();
            }
            if d.active {
                d.swap(&mut self.controls, &mut self.keys);
            }
            self.notice = Some((message, Instant::now()));
        }
    }

    pub fn set_dummy_connection(&mut self, connect: bool) -> Result<()> {
        let tr = language(self.ru);
        if !connect {
            self.remove_dummy(tr("Dummy disconnected", "Dummy отключён").into());
            return Ok(());
        }
        let main = self
            .client
            .as_ref()
            .filter(|c| c.state() == State::Online)
            .context("Not online")?;
        anyhow::ensure!(self.dummy.is_none(), "Dummy already connected");
        anyhow::ensure!(
            main.dummy_allowed(),
            "{}",
            tr("Dummy disabled on this server", "Сервер запрещает Dummy")
        );
        anyhow::ensure!(
            !self
                .last_dummy
                .is_some_and(|t| t.elapsed() < Duration::from_secs(5)),
            "{}",
            tr(
                "Wait before reconnecting",
                "Подождите перед повторным входом"
            )
        );
        self.dummy_redirect = None;
        self.last_dummy = Some(Instant::now());
        self.dummy = Some(Dummy::new(
            main.connect_dummy_bound(self.dummy_bind.clone())?,
        ));
        Ok(())
    }

    pub fn dummy_setting(&mut self, action: Action, enable: Option<bool>) -> Result<bool> {
        let Some(d) = self
            .dummy
            .as_mut()
            .filter(|d| d.client.state() == State::Online)
        else {
            anyhow::ensure!(enable != Some(true), "Dummy offline. F7 / dummy_connect");
            return Ok(false);
        };
        d.settings = self.dummy_settings;
        let mode = match action {
            Action::Swap => {
                if enable.is_some_and(|e| e != d.active) {
                    anyhow::ensure!(self.controls.chat.is_none(), "Close chat first");
                    d.swap(&mut self.controls, &mut self.keys);
                }
                return Ok(d.active);
            }
            Action::Hammer => Mode::Hammer,
            Action::Copy => Mode::Copy,
            _ => anyhow::bail!("Invalid dummy action"),
        };
        if let Some(enable) = enable
            && enable != (d.mode == mode)
        {
            d.mode = if enable { mode } else { Mode::Idle };
            d.other.latched = Holds::default();
            d.other.release();
            d.stop_hammer();
        }
        Ok(d.mode == mode)
    }

    fn dummy_keys(&mut self) {
        if self.keys.hit(Action::DummyReset) {
            self.dummy_reset();
        }
        let connect = self.keys.hit(Action::DummyConnect);
        let disconnect = self.keys.hit(Action::DummyDisconnect);
        if connect || disconnect || self.keys.hit(Action::Dummy) {
            if let Err(e) =
                self.set_dummy_connection(!disconnect && (connect || self.dummy.is_none()))
            {
                self.notice = Some((e.to_string(), Instant::now()));
            }
            return;
        }
        for action in [Action::Swap, Action::Copy, Action::Hammer] {
            if self.keys.hit(action.clone())
                && let Ok(active) = self.dummy_setting(action.clone(), None)
            {
                let _ = self.dummy_setting(action, Some(!active));
            }
        }
    }

    pub fn update_players(&mut self, view: View) -> Result<()> {
        self.update_network(Some(view))
    }

    // Only rendered frames consume key edges, text, wheel events and swaps.
    // Between frames both sockets still follow the primary prediction clock.
    pub(super) fn update_network(&mut self, view: Option<View>) -> Result<()> {
        self.update_sockets(view)?;
        self.process_transitions();
        self.retry_dummy();
        Ok(())
    }

    fn update_sockets(&mut self, view: Option<View>) -> Result<()> {
        self.sync_rcon();
        // Apply visibility before event decoding so suppressed lines also
        // suppress their sound. Contacts share storage until edited.
        for c in self
            .client
            .iter_mut()
            .chain(self.dummy.iter_mut().map(|d| &mut d.client))
        {
            c.chat.set_sounds(
                self.options.snd_servermessage != 0,
                self.options.snd_chat != 0,
                self.options.snd_team_chat != 0,
                self.options.snd_highlight != 0,
            );
            c.chat.set_visibility(
                (self.hud.cl_show_chat_friends != 0).then_some(&self.browser.friends),
                self.hud.cl_show_chat_system != 0,
                self.hud.cl_show_chat_team_members_only != 0,
            );
        }
        let enabled = self.keys.focused
            && !self.keys.overlay_open()
            && !self.keys.released
            && self.client.as_ref().unwrap().state() == State::Online
            && self.active_client().state() == State::Online;
        if view.is_some() && enabled && self.controls.chat.is_none() {
            self.dummy_keys();
            if self.controls.picker.is_none() && !self.controls.icons {
                for (action, partner) in
                    [(Action::Teleport, false), (Action::TeleportPartner, true)]
                {
                    if self.keys.hit(action)
                        && let Err(e) = self.teleport_to_cursor(partner)
                    {
                        self.notice = Some((e.to_string(), Instant::now()));
                    }
                }
            }
        }
        let main = self.client.as_mut().unwrap();
        let controlling_dummy = self.dummy.as_ref().is_some_and(|d| d.active);
        // Drain both connections before applying manual weapon keys. A pickup
        // on the idle tee must not change weapons on a later dummy swap.
        let allow = enabled && self.controls.chat.is_none();
        let fire = self.controls.input.fire & 1 != 0;
        let pickup = self.options.cl_autoswitch_weapons != 0;
        let empty = self.options.cl_autoswitch_weapons_out_of_ammo != 0;
        let primary = main.automatic_weapon(fire, pickup, empty);
        let secondary = self
            .dummy
            .as_mut()
            .and_then(|d| d.client.automatic_weapon(fire, pickup, empty));
        if allow
            && let Some(w) = if controlling_dummy {
                secondary
            } else {
                primary
            }
        {
            self.controls.select_weapon(w);
        }
        if !enabled {
            if !self.keys.focused || self.keys.released {
                self.controls.latched = Holds::default();
            }
            if self.controls.latched == Holds::default() {
                self.controls.release();
            } else {
                self.controls.latched.apply(&mut self.controls.input);
                self.controls.input.scoreboard = false;
            }
        } else if !controlling_dummy && let Some(view) = view {
            self.controls.update(main, view, &self.keys)?;
        }
        let Some(d) = &mut self.dummy else {
            return self.controls.send(main);
        };
        let was_online = d.client.state() == State::Online;
        let mut result = if enabled
            && controlling_dummy
            && let Some(view) = view
        {
            self.controls.update(&mut d.client, view, &self.keys)
        } else {
            Ok(())
        };
        if !self.keys.focused || self.keys.released {
            self.dummy_settings.release();
        }
        d.settings = self.dummy_settings;
        d.prepare(main, &self.controls, &self.keys, view.is_some());
        let (primary, secondary) = if controlling_dummy {
            (&mut d.other, &mut self.controls)
        } else {
            (&mut self.controls, &mut d.other)
        };
        let generations = (main.map_generation(), d.client.map_generation());
        primary.send(main)?;
        if main.state() == State::Connecting {
            // A fresh primary owns a different connection ID.
            return Ok(());
        }
        if !main.dummy_allowed() {
            self.remove_dummy(language(self.ru)("Dummy disconnected", "Dummy отключён").into());
            return Ok(());
        }
        result = result
            .and_then(|_| secondary.send_input(&mut d.client, Some(main)))
            .and_then(|_| d.client.sync_dummy_map(main));
        if result.is_ok() {
            main.share_partner_input(&d.client);
            d.client.share_partner_input(main);
        }
        if generations != (main.map_generation(), d.client.map_generation()) {
            self.dummy_settings.release();
            self.controls = Controls::default();
            d.other = Controls::default();
            d.last_hit = None;
            d.restore_weapon = None;
            if matches!(d.mode, Mode::Held) {
                d.mode = Mode::Idle;
            }
            self.keys.reset();
        }
        if let Err(e) = result {
            let redirected = match d.client.take_server_transition() {
                Some(rivive::ServerTransition::Redirect(peer)) => Some((peer, d.active)),
                _ => None,
            };
            eprintln!("Dummy: {e:#}");
            self.remove_dummy(format!("Dummy · {e}"));
            if let Some((peer, active)) = redirected {
                self.dummy_redirect = Some((peer, active, Instant::now()));
            }
        } else {
            if controlling_dummy {
                main.sounds.clear();
                main.stop_map_sounds()
            } else {
                d.client.sounds.clear();
                d.client.stop_map_sounds()
            }
            if !was_online && d.client.state() == State::Online {
                d.client.inherit_slot_mutes(main);
                let tr = language(self.ru);
                self.notice = Some((
                    format!(
                        "{}  {}    {}  {}    {}  {}",
                        self.key(Action::Swap),
                        tr("Switch", "Смена"),
                        self.key(Action::Copy),
                        tr("Copy", "Повтор"),
                        self.key(Action::Hammer),
                        tr("Hammer", "Молоток")
                    ),
                    Instant::now(),
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::ensure;
    use rivive::snapshot::CHARACTER;
    use std::thread::sleep;

    fn mouse(keys: &mut Keys, button: winit::event::MouseButton, down: bool) {
        use winit::event::{DeviceId, ElementState, WindowEvent};
        keys.event(&WindowEvent::MouseInput {
            device_id: DeviceId::dummy(),
            button,
            state: if down {
                ElementState::Pressed
            } else {
                ElementState::Released
            },
        });
    }
    #[test]
    fn hook_release_and_rehook_survive_high_fps() {
        use winit::event::MouseButton::Right;
        let mut keys = Keys::new(vec2(800., 600.));
        keys.focused = true;
        let mut controls = Controls::default();
        let frame = |c: &mut Controls, k: &mut Keys| {
            c.movement(k);
            k.finish();
            c.input.hook
        };
        mouse(&mut keys, Right, true);
        assert!(frame(&mut controls, &mut keys));
        controls.hook_button.commit(true);
        for _ in 0..30 {
            assert!(frame(&mut controls, &mut keys));
        }
        mouse(&mut keys, Right, false);
        assert!(!frame(&mut controls, &mut keys));
        mouse(&mut keys, Right, true);
        assert!(!frame(&mut controls, &mut keys));
        controls.hook_button.commit(false);
        assert!(frame(&mut controls, &mut keys));
        controls.hook_button.commit(true);
        mouse(&mut keys, Right, false);
        mouse(&mut keys, Right, true);
        assert!(!frame(&mut controls, &mut keys));
        controls.hook_button.commit(false);
        assert!(frame(&mut controls, &mut keys));
        controls.release();
        mouse(&mut keys, Right, false);
        keys.finish();
        mouse(&mut keys, Right, true);
        mouse(&mut keys, Right, false);
        assert!(frame(&mut controls, &mut keys));
        assert!(frame(&mut controls, &mut keys));
        controls.hook_button.commit(true);
        assert!(!frame(&mut controls, &mut keys));
    }
    #[test]
    fn between_frames_buttons_distinguish_taps_holds_and_represses() {
        let mut c = Controls::default();
        c.input.hook = c.hook_button.sample(true, true, false);
        c.input.jump = c.jump_button.sample(false, true, true);
        assert!(c.input.hook && c.input.jump);
        for _ in 0..3 {
            c.commit_buttons();
            assert!(c.input.hook && !c.input.jump);
        }
        c.input.hook = c.hook_button.sample(true, true, true);
        assert!(!c.input.hook);
        c.commit_buttons();
        assert!(c.input.hook);
        c.release();
        c.commit_buttons();
        assert!(!c.input.hook);
    }
    #[test]
    fn held_controls_survive_round_trip_on_both_sockets() -> Result<()> {
        use winit::event::MouseButton::{Left, Right};
        let sock = std::net::UdpSocket::bind("127.0.0.1:0")?;
        let mut d = Dummy::new(Client::connect(sock.local_addr()?, Config::default())?);
        let mut keys = Keys::new(vec2(800., 600.));
        keys.focused = true;
        let mut controls = Controls::default();
        keys.press(KeyCode::KeyD, false, None);
        mouse(&mut keys, Right, true);
        mouse(&mut keys, Left, true);
        controls.movement(&keys);
        assert_eq!(controls.input.fire, 1);
        keys.press(KeyCode::KeyX, false, None);
        // All three releases arrive before redraw, but after X.
        keys.release_key(KeyCode::KeyD);
        mouse(&mut keys, Right, false);
        mouse(&mut keys, Left, false);
        d.swap(&mut controls, &mut keys);
        controls.movement(&keys);
        assert_eq!(
            (
                controls.input.direction,
                controls.input.hook,
                controls.input.fire
            ),
            (0, false, 0)
        );
        assert_eq!(
            (
                d.other.input.direction,
                d.other.input.hook,
                d.other.input.fire
            ),
            (1, true, 1)
        );
        keys.finish();
        keys.press(KeyCode::KeyA, false, None);
        d.swap(&mut controls, &mut keys);
        for _ in 0..10 {
            controls.commit_buttons();
            controls.movement(&keys);
            assert_eq!(
                (
                    controls.input.direction,
                    controls.input.hook,
                    controls.input.fire
                ),
                (1, true, 1)
            );
        }
        assert_eq!(d.other.input.direction, -1);
        keys.finish();
        keys.press(KeyCode::KeyD, false, None);
        mouse(&mut keys, Right, true);
        mouse(&mut keys, Left, true);
        controls.movement(&keys);
        assert_eq!(controls.input.fire, 1);
        keys.finish();
        keys.release_key(KeyCode::KeyD);
        mouse(&mut keys, Right, false);
        mouse(&mut keys, Left, false);
        controls.commit_buttons();
        controls.movement(&keys);
        assert_eq!(
            (
                controls.input.direction,
                controls.input.hook,
                controls.input.fire
            ),
            (0, false, 2)
        );
        d.swap(&mut controls, &mut keys);
        controls.movement(&keys);
        assert_eq!(controls.input.direction, -1);
        Ok(())
    }

    #[test]
    #[ignore = "requires DDNET_SERVER and loopback UDP"]
    fn hook_preview_flag_and_owner_on_original_server() -> Result<()> {
        let (_server, addr) = crate::test_server::start()?;
        let mut a = App::new(
            vec2(1024., 720.),
            Config {
                cache: None,
                ..Config::default()
            },
            None,
            true,
        );
        a.keys.focused = true;
        a.command(&format!("connect {addr}"))?;
        let view = View::new(Vec2::ZERO, 1., a.keys.size);
        let start = Instant::now();
        let step = |a: &mut App| -> Result<()> {
            ensure!(
                start.elapsed() < Duration::from_secs(8),
                "timeout waiting for aim flags"
            );
            a.update_players(view)?;
            a.keys.finish();
            sleep(Duration::from_millis(2));
            Ok(())
        };
        while a.active_client().snapshots < 5 {
            step(&mut a)?;
        }
        a.command("dummy_connect")?;
        while a.dummy.as_ref().unwrap().client.snapshots < 5 {
            step(&mut a)?;
        }
        let main = a
            .client
            .as_ref()
            .unwrap()
            .snapshot()
            .unwrap()
            .local_id()
            .unwrap();
        let dummy = a
            .dummy
            .as_ref()
            .unwrap()
            .client
            .snapshot()
            .unwrap()
            .local_id()
            .unwrap();
        let observed = |c: &Client| -> Option<[bool; 2]> {
            let s = c.snapshot()?;
            Some([
                s.get(CHARACTER, main)?[15] & 16 != 0,
                s.get(CHARACTER, dummy)?[15] & 16 != 0,
            ])
        };
        let wait_flags = |a: &mut App, expected: [bool; 2]| -> Result<()> {
            while observed(a.client.as_ref().unwrap()) != Some(expected)
                || observed(&a.dummy.as_ref().unwrap().client) != Some(expected)
            {
                step(a)?;
            }
            Ok(())
        };
        assert!(a.active_client().hook_preview_allowed());
        a.keys.press(KeyCode::KeyS, false, None);
        wait_flags(&mut a, [true, false])?;
        for id in [main, dummy] {
            let client = a.active_client();
            let position = client.character_position(id).unwrap();
            let path = client
                .hook_path_for(id, position, [0, -1])
                .context("no path")?;
            assert_eq!(path.segments[0][0], position.map(|v| v as f32));
            assert_ne!(path.player, Some(id));
        }
        a.command("cl_dummy 1")?;
        wait_flags(&mut a, [false, true])?;
        a.keys.release_key(KeyCode::KeyS);
        wait_flags(&mut a, [false, false])?;
        eprintln!("Both DDNet sockets confirmed aim flag on main, then dummy, then neither");
        Ok(())
    }

    #[test]
    #[ignore = "requires DDNET_SERVER and loopback UDP"]
    fn attached_hook_and_hammer_through_real_swaps() -> Result<()> {
        real_swaps(false)
    }

    #[test]
    #[ignore = "requires DDNET_SERVER with maps7 and loopback UDP"]
    fn seven_swaps_with_network_ticks_between_frames() -> Result<()> {
        real_swaps(true)
    }

    fn real_swaps(seven: bool) -> Result<()> {
        use winit::event::MouseButton::{Left, Right};
        let (_server, addr) = crate::test_server::start_with(&["sv_sixup 1"])?;
        let mut app = App::new(
            vec2(1024., 720.),
            Config {
                cache: None,
                ..Config::default()
            },
            None,
            true,
        );
        app.keys.focused = true;
        let prefix = if seven { "tw-0.7+udp://" } else { "" };
        app.command(&format!("connect {prefix}{addr}"))?;
        let view = View::new(Vec2::ZERO, 1., app.keys.size);
        let step = |app: &mut App| -> Result<()> {
            app.settings_input(true);
            app.update_players(view)?;
            app.keys.finish();
            if seven {
                for _ in 0..8 {
                    sleep(Duration::from_millis(4));
                    app.update_network(None)?;
                }
            } else {
                sleep(Duration::from_millis(2));
            }
            Ok(())
        };
        let start = Instant::now();
        while app.active_client().state() != State::Online {
            ensure!(start.elapsed() < Duration::from_secs(8), "main offline");
            step(&mut app)?;
        }
        app.command("dummy_connect")?;
        while app.dummy.as_ref().unwrap().client.snapshots < 6 {
            ensure!(start.elapsed() < Duration::from_secs(12), "dummy offline");
            step(&mut app)?;
        }
        app.keys.swap_aim(&mut vec2(0., 100.));
        app.keys.press(KeyCode::Digit1, false, None);
        mouse(&mut app.keys, Right, true);
        let state = |c: &Client| -> Option<(i32, i32, i32, i32)> {
            let s = c.snapshot()?;
            let ch = s.get(CHARACTER, s.local_id()?)?;
            Some((ch[9], ch[6], ch[19], ch[21]))
        };
        let main = |app: &App| state(app.client.as_ref().unwrap()).unwrap();
        let start = Instant::now();
        while main(&app).0 != 5 || main(&app).2 != 0 {
            ensure!(
                start.elapsed() < Duration::from_secs(2),
                "hook or hammer not ready {:?}",
                main(&app)
            );
            step(&mut app)?;
        }
        app.keys.release_key(KeyCode::Digit1);
        let before = main(&app).3;
        app.keys.press(KeyCode::KeyD, false, None);
        mouse(&mut app.keys, Left, true);
        for round in 0..2 {
            app.keys.press(KeyCode::KeyX, false, None);
            step(&mut app)?;
            app.keys.release_key(KeyCode::KeyX);
            assert_eq!(app.dummy.as_ref().unwrap().active, round == 0);
            if round == 0 {
                app.keys.release_key(KeyCode::KeyD);
                mouse(&mut app.keys, Right, false);
                mouse(&mut app.keys, Left, false);
            }
            let start = Instant::now();
            while start.elapsed() < Duration::from_millis(190) {
                step(&mut app)?;
                let (hook, dir, weapon, attack) = main(&app);
                ensure!(hook == 5, "hook released during switch {round}");
                if start.elapsed() > Duration::from_millis(130) {
                    ensure!(
                        dir == 1 && weapon == 0 && attack > before,
                        "main input lost {:?}",
                        main(&app)
                    );
                    let other = state(&app.dummy.as_ref().unwrap().client).unwrap();
                    ensure!(
                        other.0 <= 0 && other.1 == 0,
                        "input leaked to other tee {other:?}"
                    );
                }
            }
        }
        mouse(&mut app.keys, Right, true);
        step(&mut app)?;
        mouse(&mut app.keys, Right, false);
        let start = Instant::now();
        while main(&app).0 > 0 {
            ensure!(
                start.elapsed() < Duration::from_secs(1),
                "couldn't release held hook"
            );
            step(&mut app)?;
        }
        println!(
            "Server confirmed attached hook, held direction, hammer and independent release after two swaps"
        );
        Ok(())
    }

    #[test]
    fn swapping_keeps_aim_and_counters_with_their_owner() -> Result<()> {
        use winit::event::{DeviceId, ElementState, MouseButton, WindowEvent};
        let socket = std::net::UdpSocket::bind("127.0.0.1:0")?;
        let mut d = Dummy::new(Client::connect(socket.local_addr()?, Config::default())?);
        d.aim = vec2(-80., 30.);
        let mut keys = Keys::new(vec2(800., 600.));
        keys.focused = true;
        let mut current = Controls::default();
        current.input.fire = 63;
        current.input.next_weapon = 6;
        keys.event(&WindowEvent::MouseInput {
            device_id: DeviceId::dummy(),
            state: ElementState::Pressed,
            button: MouseButton::Right,
        });
        d.swap(&mut current, &mut keys);
        assert!(d.mode == Mode::Held && d.active && d.other.latched.hook);
        assert_eq!(keys.target(), vec2(-80., 30.));
        assert_eq!(d.other.input.target, [100, 0]);
        assert!(!keys.held(Action::Hook));
        assert!(!keys.button_pressed(MouseButton::Right));
        assert_eq!(current.input.next_weapon, 0);
        d.swap(&mut current, &mut keys);
        assert!(d.mode == Mode::Idle && !d.active);
        assert_eq!(keys.target(), vec2(100., 0.));
        assert!(current.input.hook);
        assert_eq!(current.input.fire, 0);
        assert_eq!(current.input.next_weapon, 6);
        Ok(())
    }

    #[test]
    fn switch_release_options_and_disabling_restoration() -> Result<()> {
        use winit::event::{DeviceId, ElementState, MouseButton, WindowEvent};
        let socket = std::net::UdpSocket::bind("127.0.0.1:0")?;
        let mut d = Dummy::new(Client::connect(socket.local_addr()?, Config::default())?);
        let mut keys = Keys::new(vec2(800., 600.));
        keys.focused = true;
        let mut current = Controls::default();
        for policy in [1, 2] {
            d.settings.reset = policy;
            keys.event(&WindowEvent::MouseInput {
                device_id: DeviceId::dummy(),
                state: ElementState::Pressed,
                button: MouseButton::Right,
            });
            d.swap(&mut current, &mut keys);
            assert_eq!(matches!(d.mode, Mode::Held), policy == 2);
            assert!(!keys.held(Action::Hook));
        }
        d.settings.restore = 0;
        d.restore_weapon = Some(2);
        d.stop_hammer();
        assert_eq!(d.other.input.wanted_weapon, 0);
        assert!(d.restore_weapon.is_none());
        Ok(())
    }

    #[test]
    #[ignore = "requires DDNET_SERVER and loopback UDP"]
    fn secondary_actions_reach_only_the_other_player() -> Result<()> {
        let (_server, addr) = crate::test_server::start()?;
        let mut main = Client::connect(
            addr,
            Config {
                cache: None,
                ..Config::default()
            },
        )?;
        let mut controls = Controls::default();
        let mut keys = Keys::new(vec2(1280., 800.));
        keys.focused = true;
        let start = Instant::now();
        while main.state() != State::Online {
            ensure!(start.elapsed() < Duration::from_secs(8), "main offline");
            controls.send(&mut main)?;
            sleep(Duration::from_millis(2));
        }
        let mut d = Dummy::new(main.connect_dummy()?);
        let mut began = None;
        let mut seen = [false; 3];
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(8) {
            d.prepare(&main, &controls, &keys, true);
            controls.send(&mut main)?;
            d.other.send(&mut d.client)?;
            d.client.sync_dummy_map(&main)?;
            sleep(Duration::from_millis(2));
            let local = |client: &Client| {
                let s = client.snapshot()?;
                let ch = s.get(CHARACTER, s.local_id()?)?;
                Some((ch[2], ch[9], ch[21]))
            };
            let (Some((y, hook, attack)), Some((_, main_hook, main_attack))) =
                (local(&d.client), local(&main))
            else {
                continue;
            };
            let Some((origin, old_atk, primary)) = began else {
                if d.client.snapshots < 8 {
                    continue;
                }
                began = Some((y, attack, main_attack));
                d.mode = Mode::Copy;
                d.settings = Settings {
                    control: 1,
                    fire: 1,
                    jump: 1,
                    hook: 1,
                    ..Default::default()
                };
                continue;
            };
            ensure!(
                main_attack == primary && main_hook <= 0,
                "main input changed"
            );
            seen[0] |= y < origin - 8;
            seen[1] |= hook > 0;
            seen[2] |= attack > old_atk;
            if seen == [true; 3] {
                if d.settings.fire != 0 {
                    d.settings.release();
                } else if hook <= 0 {
                    ensure!(
                        d.other.input.fire == 2 && !d.other.input.jump && !d.other.input.hook,
                        "secondary action still held"
                    );
                    println!(
                        "DDNet confirmed independent jump, hook, pistol and release while copying movement"
                    );
                    return Ok(());
                }
            }
        }
        anyhow::bail!("missing secondary inputs: {seen:?}")
    }

    #[test]
    #[ignore = "requires DDNET_SERVER and loopback UDP"]
    fn hammer_switch_and_restore() -> Result<()> {
        let (_server, addr) = crate::test_server::start()?;
        let mut main = Client::connect(
            addr,
            Config {
                cache: None,
                ..Config::default()
            },
        )?;
        let mut controls = Controls::default();
        let mut keys = Keys::new(vec2(1280., 800.));
        keys.focused = true;
        let start = Instant::now();
        while main.state() != State::Online {
            ensure!(
                start.elapsed() < Duration::from_secs(8),
                "main failed to join"
            );
            controls.send(&mut main)?;
            sleep(Duration::from_millis(2));
        }
        let mut d = Dummy::new(main.connect_dummy()?);
        d.mode = Mode::Hammer;
        let mut hits = Vec::new();
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(6) {
            d.prepare(&main, &controls, &keys, true);
            controls.send(&mut main)?;
            d.other.send(&mut d.client)?;
            sleep(Duration::from_millis(2));
            let Some(ch) = d
                .client
                .snapshot()
                .and_then(|s| s.get(CHARACTER, s.local_id()?))
            else {
                continue;
            };
            if d.mode == Mode::Idle {
                if ch[19] == 1 {
                    println!("Dummy hammer attacks at ticks {hits:?}, pistol restored");
                    d.swap(&mut controls, &mut keys);
                    assert!(d.active);
                    assert_eq!(controls.input.fire & 1, 0);
                    assert_eq!(d.other.input.fire, 0);
                    return Ok(());
                }
            } else if ch[21] > 0 && hits.last() != Some(&ch[21]) {
                ensure!(
                    ch[19] == 0,
                    "fired weapon {} before hammer was ready",
                    ch[19]
                );
                hits.push(ch[21]);
                if hits.len() == 2 {
                    ensure!(hits[1] - hits[0] >= 20, "hammer repeated too soon");
                    d.mode = Mode::Idle;
                    d.stop_hammer();
                }
            }
        }
        anyhow::bail!("hammer or weapon restoration timed out, attacks {hits:?}")
    }
}
