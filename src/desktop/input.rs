mod keyboard;
use super::binds::{Action, Bindings, Button, modifier};
use glam::{Vec2, vec2};
use std::collections::{HashMap, HashSet};
use winit::{
    event::{MouseButton, MouseScrollDelta, WindowEvent},
    keyboard::{KeyCode, PhysicalKey},
    window::{CursorGrabMode, Window},
};

// DDNet config_variables.h permits numeric input above the slider's 500%.
pub(super) const MOUSE_SENS_MAX: i32 = 100_000;
pub(super) const MOUSE_SENS_DEFAULT: i32 = 200;

pub struct Keys {
    pub(super) keyboard: keyboard::Keyboard,
    pub bindings: Bindings,
    pub(super) board: super::scoreboard::Cursor,
    pub console_open: bool,
    pub demo_keys: bool,
    pub bind_open: bool,
    pub game_menu: bool,
    pub(super) confirmation: Option<super::confirmation::Request>,
    pub captured: Option<(Button, u8)>,
    candidate: Option<(Button, u8)>,
    pub hud_open: bool,
    pub sound_open: bool,
    pub vote_open: bool,
    pub ghost_open: bool,
    // Resolve a chord once, at the press event. Releasing a modifier ends
    // the action until the primary key is pressed again.
    masks: HashMap<Button, u8>,
    ended: HashSet<Button>,
    down: HashSet<KeyCode>,
    pressed: HashSet<KeyCode>,
    ctrl_pressed: HashSet<KeyCode>,
    shift_pressed: HashSet<KeyCode>,
    buttons: HashSet<MouseButton>,
    pad_down: HashSet<u8>,
    pad_click: bool,
    pad_drag: bool,
    pad_pressed: HashSet<u8>,
    pub(super) controller_guid: String,
    pub(super) controller_names: Vec<String>,
    clicks: HashSet<MouseButton>,
    pub(super) ctrl_right_click: bool,
    alt_pressed: HashSet<KeyCode>,
    text: String,
    pub wheel: f32,
    pub dt: f32,
    pub focused: bool,
    pub released: bool,
    grab: CursorGrabMode,
    failed: bool,
    pub size: Vec2,
    pub cursor: Vec2,
    pub(super) aim: Vec2,
    pub(super) touch: super::touch::Panel,
    pub motion_delta: Vec2,
    pub action_target: Option<Vec2>,
    pub sub_tick_aiming: bool,
    pub(super) swap_input: Option<super::dummy::Holds>,
    pub(super) released_actions: Vec<Action>,
    pub sensitivity: f32,
    pub emote_cursor: Vec2,
    pub camera: super::camera::Settings,
    pub chat: super::chat::Settings,
}
impl Keys {
    pub fn new(size: Vec2) -> Self {
        Self {
            bindings: Bindings::default(),
            keyboard: Default::default(),
            board: Default::default(),
            console_open: false,
            demo_keys: false,
            bind_open: false,
            game_menu: false,
            confirmation: None,
            captured: None,
            candidate: None,
            hud_open: false,
            sound_open: false,
            vote_open: false,
            ghost_open: false,
            masks: HashMap::new(),
            ended: HashSet::new(),
            down: HashSet::new(),
            pressed: HashSet::new(),
            ctrl_pressed: HashSet::new(),
            shift_pressed: HashSet::new(),
            buttons: HashSet::new(),
            pad_down: Default::default(),
            pad_click: false,
            pad_drag: false,
            pad_pressed: Default::default(),
            controller_guid: String::new(),
            controller_names: Vec::new(),
            clicks: HashSet::new(),
            ctrl_right_click: false,
            alt_pressed: HashSet::new(),
            text: String::new(),
            wheel: 0.,
            dt: 0.,
            focused: false,
            released: false,
            grab: CursorGrabMode::None,
            failed: false,
            size,
            cursor: size * 0.5,
            aim: vec2(100., 0.),
            touch: Default::default(),
            motion_delta: Vec2::ZERO,
            action_target: None,
            sub_tick_aiming: true,
            swap_input: None,
            released_actions: Vec::new(),
            sensitivity: MOUSE_SENS_DEFAULT as f32 / 100.,
            emote_cursor: Vec2::ZERO,
            camera: Default::default(),
            chat: Default::default(),
        }
    }
    pub fn pressed(&self, k: KeyCode) -> bool {
        self.pressed.contains(&k)
    }
    pub(super) fn touch_menu(&mut self) {
        self.pressed.insert(KeyCode::Escape);
    }
    pub(super) fn take_escape(&mut self) -> bool {
        self.pressed.remove(&KeyCode::Escape)
    }
    pub fn down(&self, k: KeyCode) -> bool {
        self.down.contains(&k)
    }
    pub(super) fn pressed_names(&self) -> Vec<String> {
        let mut names: Vec<_> = self
            .down
            .iter()
            .map(|&code| {
                Bindings::key_name(Button::Key(code), 0)
                    .unwrap_or_else(|_| format!("{code:?}"))
                    .to_uppercase()
            })
            .collect();
        names.sort();
        for (button, label) in [
            (MouseButton::Left, "LMB"),
            (MouseButton::Right, "RMB"),
            (MouseButton::Middle, "MMB"),
        ] {
            if self.button_down(button) || self.button_pressed(button) {
                names.push(label.into());
            }
        }
        if self.wheel != 0. {
            names.push(
                if self.wheel > 0. {
                    "Wheel ↑"
                } else {
                    "Wheel ↓"
                }
                .into(),
            );
        }
        names
    }
    pub fn enter(&self) -> bool {
        self.pressed(KeyCode::Enter) || self.pressed(KeyCode::NumpadEnter)
    }
    pub fn overlay_open(&self) -> bool {
        self.console_open || self.other_overlay_open()
    }
    pub(super) fn other_overlay_open(&self) -> bool {
        self.confirmation.is_some()
            || self.game_menu
            || self.bind_open
            || self.hud_open
            || self.sound_open
            || self.vote_open
            || self.ghost_open
    }
    pub fn left_down(&self) -> bool {
        self.button_down(MouseButton::Left)
    }
    pub fn clicked(&self) -> bool {
        self.button_pressed(MouseButton::Left)
    }
    pub fn button_down(&self, b: MouseButton) -> bool {
        self.buttons.contains(&b)
            || b == MouseButton::Left && (self.pad_drag || self.touch.dragging())
    }
    pub fn button_pressed(&self, b: MouseButton) -> bool {
        self.clicks.contains(&b) || b == MouseButton::Left && (self.pad_click || self.touch.click)
    }
    pub fn held(&self, action: Action) -> bool {
        self.touch.held(&action)
            || self
                .down
                .iter()
                .copied()
                .map(Button::Key)
                .chain(self.buttons.iter().copied().map(Button::Mouse))
                .chain(self.pad_down.iter().copied().map(Button::Pad))
                .any(|b| !self.ended.contains(&b) && self.bound(b).contains(&action))
    }
    pub fn actions(&self) -> impl Iterator<Item = &Action> {
        self.pressed
            .iter()
            .copied()
            // Keep demo shortcuts out of the live-game bind dispatcher.
            // The spectator picker still reads physical keys directly.
            .filter(|key| !self.demo_keys || !super::demos::reserved(*key))
            .map(Button::Key)
            .chain(self.clicks.iter().copied().map(Button::Mouse))
            .chain(self.pad_pressed.iter().copied().map(Button::Pad))
            .chain((self.wheel > 0.).then_some(Button::WheelUp))
            .chain((self.wheel < 0.).then_some(Button::WheelDown))
            .flat_map(|b| self.bound(b))
            .chain(self.touch.pressed.iter())
    }
    pub fn hit(&self, action: Action) -> bool {
        self.actions().any(|a| a == &action)
    }
    fn bound(&self, b: Button) -> &[Action] {
        self.bindings
            .get(b, self.masks.get(&b).copied().unwrap_or_default())
    }
    fn release_button(&mut self, b: Button) {
        let mask = self.masks.get(&b).copied().unwrap_or_default();
        self.released_actions.extend(
            self.bindings
                .get(b, mask)
                .iter()
                .filter(|a| {
                    matches!(
                        a,
                        Action::Left | Action::Right | Action::Hook | Action::Jump | Action::Fire
                    )
                })
                .cloned(),
        );
    }
    pub(super) fn release_key(&mut self, code: KeyCode) {
        self.release_button(Button::Key(code));
        self.down.remove(&code);
        if self.bind_open && self.candidate.is_some_and(|(b, _)| b == Button::Key(code)) {
            self.captured = self.candidate.take();
        }
        let mask = modifier(Button::Key(code));
        if mask != 0 {
            self.ended.extend(
                self.masks
                    .iter()
                    .filter_map(|(&k, &m)| (m & mask != 0).then_some(k)),
            );
        }
    }
    fn board_press(&mut self, b: Button) -> bool {
        if !self.board.active {
            return false;
        }
        let mods = self
            .down
            .iter()
            .fold(0, |mask, &key| mask | modifier(Button::Key(key)));
        let actions = self.bindings.get(b, self.bindings.resolve(b, mods));
        if actions.contains(&Action::ScoreCursor) {
            self.board.toggle = true;
        } else if let Button::Mouse(button) = b {
            if matches!(button, MouseButton::Left | MouseButton::Right) {
                self.board.click = Some(button);
            }
        } else if let Button::Key(code) = b
            && (matches!(code, KeyCode::Escape | KeyCode::PageUp | KeyCode::PageDown)
                || actions.contains(&Action::Screenshot))
        {
            self.pressed.insert(code);
        }
        true
    }
    fn press_button(&mut self, b: Button) {
        let mods = self
            .down
            .iter()
            .fold(0, |mask, &key| mask | modifier(Button::Key(key)));
        if self.bind_open {
            if modifier(b) == 0 {
                self.candidate = None;
                self.captured = Some((b, mods));
            } else {
                self.candidate = Some((b, mods & !modifier(b)));
            }
        }
        self.masks.insert(b, self.bindings.resolve(b, mods));
        self.ended.remove(&b);
        if self.bound(b).iter().any(|a| {
            matches!(a, Action::Swap) || matches!(a,Action::Setting(s) if s.switches_player())
        }) {
            self.swap_input = Some(super::dummy::Holds::read(self));
        }
        if self.bound(b).contains(&Action::Emote) {
            self.emote_cursor = Vec2::ZERO;
        }
        if self.grab != CursorGrabMode::None
            && self
                .bound(b)
                .iter()
                .any(|a| matches!(a, Action::Fire | Action::Hook))
        {
            self.action_target = Some(self.aim);
        }
    }
    pub fn finish(&mut self) {
        self.board.finish();
        self.touch.finish();
        self.masks.retain(|b, _| match b {
            Button::Key(k) => self.down.contains(k),
            Button::Mouse(m) => self.buttons.contains(m),
            Button::Pad(i) => self.pad_down.contains(i),
            _ => false,
        });
        self.ended.retain(|b| self.masks.contains_key(b));
        self.captured = None;
        self.swap_input = None;
        self.released_actions.clear();
        self.pressed.clear();
        self.pad_pressed.clear();
        self.pad_click = false;
        self.ctrl_pressed.clear();
        self.shift_pressed.clear();
        self.ctrl_right_click = false;
        self.alt_pressed.clear();
        self.clicks.clear();
        self.text.clear();
        self.wheel = 0.;
        self.motion_delta = Vec2::ZERO;
        self.action_target = None;
    }
    pub fn reset(&mut self) {
        self.keyboard.clear();
        self.board.close();
        self.touch.clear();
        self.finish();
        self.down.clear();
        self.pad_down.clear();
        self.pad_drag = false;
        self.candidate = None;
        self.masks.clear();
        self.ended.clear();
        self.buttons.clear();
    }
    pub fn swap_aim(&mut self, aim: &mut Vec2) {
        std::mem::swap(&mut self.aim, aim);
        self.touch.clear();
        // A button held through the swap belongs to the previous player.
        self.pad_pressed.clear();
        self.pad_down.clear();
        self.buttons.clear();
        self.clicks.clear();
        self.released_actions.clear();
        self.swap_input = None;
        let keep = |key: &KeyCode| {
            let b = Button::Key(*key);
            !self
                .bindings
                .get(b, self.masks.get(&b).copied().unwrap_or_default())
                .iter()
                .any(|a| {
                    matches!(
                        a,
                        Action::Hook | Action::Fire | Action::Jump | Action::Left | Action::Right
                    )
                })
        };
        self.down.retain(keep);
        self.pressed.retain(keep);
        self.action_target = None;
    }
    pub fn sampled_target(&self, pending: Option<Vec2>) -> Option<Vec2> {
        if self.sub_tick_aiming {
            self.action_target.or(pending)
        } else {
            None
        }
    }
    pub fn target(&self) -> Vec2 {
        if self.failed {
            self.cursor - self.size * 0.5
        } else {
            self.aim
        }
    }
    pub fn pointer_fallback(&self) -> bool {
        self.failed
    }
    pub fn clamp_aim(&mut self) {
        self.aim = self.camera.clamp(self.aim);
    }
    #[cfg(test)]
    pub fn pointer(&self, scale: f32) -> Vec2 {
        self.screen_pointer(scale, Vec2::ZERO)
    }
    pub fn screen_pointer(&self, scale: f32, offset: Vec2) -> Vec2 {
        let v = self.target() - offset;
        let delta = if self.failed { v } else { v * scale };
        let extent = (self.size * 0.5 - Vec2::splat(18.)).max(Vec2::ONE);
        self.size * 0.5 + delta / (delta.abs() / extent).max_element().max(1.)
    }
    fn sector(&self, sectors: i32) -> i32 {
        let turns = self.emote_cursor.to_angle() / std::f32::consts::TAU;
        ((turns * sectors as f32 + 0.5).floor() as i32).rem_euclid(sectors)
    }
    pub fn cancel_emote(&mut self) {
        self.emote_cursor = Vec2::ZERO;
        for (&button, &mask) in &self.masks {
            if self.bindings.get(button, mask).contains(&Action::Emote) {
                self.ended.insert(button);
            }
        }
    }
    pub fn selected_icon(&self) -> Option<i32> {
        (self.emote_cursor.length() > 110.).then(|| self.sector(16))
    }
    pub fn selected_eye(&self) -> Option<u8> {
        let d = self.emote_cursor.length();
        (d > 40. && d <= 110.).then(|| self.sector(6) as u8)
    }
    pub fn wheel_scale(&self) -> f32 {
        (self.size.min_element() / 610.).min(1.7)
    }
    pub fn capture(&mut self, w: &Window, active: bool) {
        let enabled = active && self.focused && !self.released;
        if !enabled {
            self.failed = false;
            if self.grab != CursorGrabMode::None {
                let _ = w.set_cursor_grab(CursorGrabMode::None);
                w.set_cursor_visible(true);
                self.grab = CursorGrabMode::None;
                self.buttons.clear();
                self.clicks.clear();
            }
        } else if self.grab == CursorGrabMode::None && !self.failed {
            // Wayland supports pointer locking, X11 confines while XI2 supplies raw motion.
            for mode in [CursorGrabMode::Locked, CursorGrabMode::Confined] {
                if w.set_cursor_grab(mode).is_ok() {
                    self.grab = mode;
                    w.set_cursor_visible(false);
                    return;
                }
            }
            eprintln!(
                "Mouse grab unavailable, using absolute pointer position. Press F10 twice to retry."
            );
            self.failed = true;
        }
    }
    pub(super) fn pad_menu(&mut self, index: u8, down: bool) {
        if index == 0 {
            self.pad_drag = down;
            self.pad_click |= down;
        }
        if index == 1 && down {
            self.pressed.insert(KeyCode::Escape);
        }
    }
    pub(super) fn pad_button(&mut self, index: u8, down: bool) {
        let b = Button::Pad(index);
        if index == 0 && !down {
            self.pad_drag = false;
        }
        if down {
            if self.focused && !self.pad_down.contains(&index) && !self.board_press(b) {
                self.press_button(b);
                self.pad_down.insert(index);
                self.pad_pressed.insert(index);
            }
        } else if self.pad_down.remove(&index) {
            self.release_button(b);
        }
    }
    pub(super) fn release_pad(&mut self) {
        self.pad_drag = false;
        self.pad_click = false;
        for index in std::mem::take(&mut self.pad_down) {
            self.release_button(Button::Pad(index));
        }
        self.pad_pressed.clear();
    }
    pub(super) fn stick(&mut self, raw: Vec2, delta: Vec2, playing: bool, spec: bool) {
        if !self.focused || self.released {
            return;
        }
        let ui = delta * self.camera.ui_controller_sens as f32 * 0.01;
        if self.board.active {
            self.board
                .move_by(ui / (self.size / vec2(1024., 720.)).min_element().max(0.01));
        } else if !playing || self.overlay_open() {
            self.cursor = (self.cursor + ui).clamp(Vec2::ZERO, self.size);
        } else if self.held(Action::Emote) {
            self.emote_cursor = (self.emote_cursor + delta).clamp_length_max(170.);
        } else if !spec && self.camera.inp_controller_absolute != 0 {
            self.aim = self.camera.absolute_aim(raw);
        } else {
            let movement = delta
                * self
                    .camera
                    .sensitivity(self.camera.inp_controller_sens as f32 * 0.01);
            self.motion_delta += movement;
            self.aim = self.camera.clamp(self.aim + movement);
        }
    }
    pub(super) fn sample_pad_aim(&mut self) {
        if self.pad_pressed.iter().any(|&i| {
            self.bound(Button::Pad(i))
                .iter()
                .any(|a| matches!(a, Action::Fire | Action::Hook))
        }) {
            self.action_target = Some(self.aim);
        }
    }
    pub fn motion(&mut self, delta: (f64, f64)) {
        if self.focused && self.grab != CursorGrabMode::None && !self.released {
            let v = vec2(delta.0 as f32, delta.1 as f32);
            if v.is_finite() {
                if self.board.active {
                    let scale = (self.size / vec2(1024., 720.)).min_element();
                    self.board
                        .move_by(v * self.camera.ui_mousesens as f32 * 0.01 / scale);
                    return;
                }
                let movement = v * self.camera.sensitivity(self.sensitivity);
                if !movement.is_finite() || !movement.length_squared().is_finite() {
                    return;
                }
                if self.held(Action::Emote) {
                    self.emote_cursor = (self.emote_cursor + v).clamp_length_max(170.);
                    return;
                }
                self.motion_delta += movement;
                self.aim = self.camera.clamp(self.aim + movement);
            }
        }
    }
    pub fn event(&mut self, event: &WindowEvent) {
        match event {
            WindowEvent::Focused(f) => {
                self.focused = *f;
                self.reset();
            }
            WindowEvent::Resized(s) => {
                self.size = vec2(s.width as f32, s.height as f32).max(Vec2::ONE);
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = vec2(position.x as f32, position.y as f32)
            }
            _ if !self.focused => {}
            WindowEvent::KeyboardInput {
                event,
                is_synthetic: false,
                ..
            } => {
                if let PhysicalKey::Code(physical) = event.physical_key
                    && let Some(code) = self.keyboard.route(physical, event)
                {
                    if event.state.is_pressed() {
                        self.press(code, event.repeat, event.text.as_deref());
                    } else {
                        self.release_key(code);
                    }
                }
            }
            WindowEvent::MouseInput { button, state, .. } => {
                if state.is_pressed() {
                    if self.board_press(Button::Mouse(*button)) {
                        return;
                    }
                    self.press_button(Button::Mouse(*button));
                    if *button == MouseButton::Right {
                        self.ctrl_right_click =
                            self.down(KeyCode::ControlLeft) || self.down(KeyCode::ControlRight);
                    }
                    self.buttons.insert(*button);
                    self.clicks.insert(*button);
                } else if self.buttons.remove(button) || !self.board.active {
                    self.release_button(Button::Mouse(*button));
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let movement = match delta {
                    MouseScrollDelta::LineDelta(_, y) => *y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / 32.,
                };
                if self.board.active && movement != 0. {
                    self.board.scroll = movement.signum() as isize;
                    return;
                }
                if movement != 0. {
                    self.press_button(if movement > 0. {
                        Button::WheelUp
                    } else {
                        Button::WheelDown
                    });
                    self.wheel += movement;
                }
            }
            _ => {}
        }
    }
    pub(super) fn press(&mut self, code: KeyCode, repeat: bool, text: Option<&str>) {
        if self.board.active {
            if !repeat {
                self.board_press(Button::Key(code));
            }
            return;
        }
        if !repeat {
            self.press_button(Button::Key(code));
            self.down.insert(code);
        }
        let ctrl = self.down(KeyCode::ControlLeft) || self.down(KeyCode::ControlRight);
        if !repeat || code == KeyCode::Backspace {
            self.pressed.insert(code);
            // The modifier can be released before the next rendered frame.
            if ctrl {
                self.ctrl_pressed.insert(code);
            }
            if self.down(KeyCode::AltLeft) || self.down(KeyCode::AltRight) {
                self.alt_pressed.insert(code);
            }
            if self.down(KeyCode::ShiftLeft) || self.down(KeyCode::ShiftRight) {
                self.shift_pressed.insert(code);
            }
        }
        if !ctrl && let Some(text) = text {
            self.text.push_str(text);
        }
    }
    pub fn shift_pressed(&self, code: KeyCode) -> bool {
        self.shift_pressed.contains(&code)
    }
    pub(super) fn alt_pressed(&self, code: KeyCode) -> bool {
        self.alt_pressed.contains(&code)
    }
    pub fn ctrl_pressed(&self, code: KeyCode) -> bool {
        self.ctrl_pressed.contains(&code)
    }
    pub fn edit(&self, text: &mut String, max: usize, selected: &mut bool) {
        let mut end = text.len();
        self.edit_at(text, &mut end, max, selected);
    }
    pub fn edit_at(&self, text: &mut String, cursor: &mut usize, max: usize, selected: &mut bool) {
        if self.pressed(KeyCode::Home) || self.pressed(KeyCode::ArrowLeft) {
            *cursor = if *selected || self.pressed(KeyCode::Home) {
                0
            } else {
                text.floor_char_boundary(cursor.saturating_sub(1))
            };
            *selected = false;
        }
        if self.pressed(KeyCode::End) || self.pressed(KeyCode::ArrowRight) {
            *cursor = if *selected || self.pressed(KeyCode::End) {
                text.len()
            } else {
                text.ceil_char_boundary(*cursor + 1)
            };
            *selected = false;
        }
        if self.ctrl_pressed(KeyCode::KeyA) {
            *selected = !text.is_empty();
        }
        if *selected && (self.pressed(KeyCode::Delete) || self.pressed(KeyCode::Backspace)) {
            text.clear();
            *cursor = 0;
            *selected = false;
        } else if self.pressed(KeyCode::Backspace) && *cursor > 0 {
            *cursor = text.floor_char_boundary(*cursor - 1);
            text.remove(*cursor);
        } else if self.pressed(KeyCode::Delete) && *cursor < text.len() {
            text.remove(*cursor);
        }
        let mut append = |c: char| {
            if c.is_control() {
                return;
            }
            if *selected {
                text.clear();
                *cursor = 0;
                *selected = false;
            }
            if text.len() + c.len_utf8() <= max {
                text.insert(*cursor, c);
                *cursor += c.len_utf8();
            }
        };
        if self.ctrl_pressed(KeyCode::KeyV)
            && let Ok(s) = arboard::Clipboard::new().and_then(|mut c| c.get_text())
        {
            s.chars().take(max).for_each(&mut append);
        }
        self.text.chars().for_each(append);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn left_shift_selects_emote_without_moving_aim_at_low_sensitivity() {
        let mut keys = Keys::new(vec2(1280., 800.));
        keys.focused = true;
        keys.grab = CursorGrabMode::Locked;
        keys.sensitivity = 0.01;
        let aim = keys.target();
        keys.press(KeyCode::ShiftLeft, false, None);
        assert_eq!(keys.selected_icon(), None);
        keys.motion((90., 0.));
        assert_eq!(keys.selected_eye(), Some(0));
        assert_eq!(keys.selected_icon(), None);
        keys.motion((50., 0.));
        assert_eq!(keys.selected_icon(), Some(0));
        assert_eq!(keys.selected_eye(), None);
        assert_eq!(keys.target(), aim);
        assert_eq!(keys.motion_delta, Vec2::ZERO);
    }
    #[test]
    fn wheel_sectors_and_dead_zones() {
        let mut keys = Keys::new(vec2(1024., 720.));
        for n in [6, 16] {
            for i in 0..n {
                let v = Vec2::from_angle(std::f32::consts::TAU * i as f32 / n as f32);
                if n == 6 {
                    keys.emote_cursor = v * 78.;
                    assert_eq!(keys.selected_eye(), Some(i as u8));
                    assert_eq!(keys.selected_icon(), None);
                } else {
                    keys.emote_cursor = v * 152.;
                    assert_eq!(keys.selected_eye(), None);
                    assert_eq!(keys.selected_icon(), Some(i));
                }
            }
        }
        keys.emote_cursor = vec2(0., 40.);
        assert_eq!(keys.selected_eye(), None);
        keys.emote_cursor = vec2(110., 0.);
        assert_eq!(keys.selected_eye(), Some(0));
        assert_eq!(keys.selected_icon(), None);
    }
    #[test]
    fn ctrl_a_and_delete_between_frames() {
        let mut keys = Keys::new(Vec2::ONE);
        let mut text = "bind v".to_string();
        let mut selected = false;
        keys.press(KeyCode::ControlLeft, false, None);
        keys.press(KeyCode::KeyA, false, Some("a"));
        keys.down.clear();
        keys.press(KeyCode::Backspace, false, None);
        keys.edit(&mut text, 512, &mut selected);
        assert!(text.is_empty());
        keys.finish();
        assert!(!keys.ctrl_pressed(KeyCode::KeyA));
    }
    #[test]
    fn edit_multibyte_text_at_cursor() {
        let mut keys = Keys::new(Vec2::ONE);
        let mut line = "абг".to_string();
        let mut cursor = "аб".len();
        let mut selected = false;
        keys.text = "в".into();
        keys.edit_at(&mut line, &mut cursor, 8, &mut selected);
        assert_eq!(line, "абвг");
        keys.finish();
        keys.pressed.insert(KeyCode::Backspace);
        keys.edit_at(&mut line, &mut cursor, 8, &mut selected);
        assert_eq!(line, "абг");
        assert_eq!(cursor, "аб".len());
        keys.finish();
        keys.pressed.insert(KeyCode::Delete);
        keys.edit_at(&mut line, &mut cursor, 8, &mut selected);
        assert_eq!(line, "аб");
    }
    #[test]
    fn releasing_modifiers_ends_chords_without_starting_plain_actions() {
        use KeyCode::*;
        let mut keys = Keys::new(Vec2::ONE);
        keys.bindings.bind("ctrl+d", "+jump; +hook").unwrap();
        keys.press(ControlLeft, false, None);
        keys.press(KeyD, false, None);
        assert!(keys.held(Action::Hook) && keys.held(Action::Jump) && !keys.held(Action::Right));
        keys.release_key(ControlLeft);
        assert!(keys.hit(Action::Jump) && keys.hit(Action::Hook));
        keys.finish();
        assert!(!keys.held(Action::Jump) && !keys.held(Action::Hook) && !keys.held(Action::Right));
        keys.press(ControlRight, false, None);
        assert!(!keys.held(Action::Jump));
        keys.release_key(ControlRight);
        keys.release_key(KeyD);
        keys.press(KeyD, false, None);
        keys.press(ControlLeft, false, None);
        assert!(keys.held(Action::Right) && !keys.held(Action::Hook));
        keys.reset();
        keys.press(ShiftLeft, false, None);
        keys.press(ControlRight, false, None);
        keys.press(KeyD, false, None);
        assert!(!keys.held(Action::Right) && !keys.held(Action::Hook));
    }
    #[test]
    fn modified_mouse_and_wheel_use_the_event_modifiers() {
        use KeyCode::*;
        let mut keys = Keys::new(Vec2::ONE);
        keys.bindings.bind("shift+mouse2", "+jump; +fire").unwrap();
        keys.bindings
            .bind("shift+mousewheelup", "+weapon3")
            .unwrap();
        keys.press(ShiftRight, false, None);
        keys.press_button(Button::Mouse(MouseButton::Right));
        keys.buttons.insert(MouseButton::Right);
        keys.press_button(Button::WheelUp);
        keys.wheel = 1.;
        assert!(keys.held(Action::Jump) && keys.held(Action::Fire) && !keys.held(Action::Hook));
        keys.release_key(ShiftRight);
        assert!(keys.hit(Action::Weapon(3)) && !keys.held(Action::Fire));
        keys.finish();
        assert!(!keys.hit(Action::Weapon(3)) && !keys.held(Action::Hook));
    }
    #[test]
    fn remap_fire_and_jump_with_independent_edges() {
        let mut keys = Keys::new(Vec2::ONE);
        let mut controls = crate::desktop::Controls::default();
        keys.bindings.bind("mouse1", "+jump").unwrap();
        keys.bindings.bind("q", "+fire").unwrap();
        keys.down.insert(KeyCode::KeyQ);
        keys.pressed.insert(KeyCode::KeyQ);
        keys.clicks.insert(MouseButton::Left);
        controls.movement(&keys);
        assert_eq!(controls.input.fire, 1);
        assert!(controls.input.jump);
        keys.finish();
        controls.commit_buttons();
        controls.movement(&keys);
        assert!(!controls.input.jump);
        assert_eq!(controls.input.fire, 1);
        keys.reset();
        controls.movement(&keys);
        assert_eq!(controls.input.fire, 2);
        keys.wheel = 1.;
        keys.bindings.bind("mousewheelup", "+hook").unwrap();
        controls.movement(&keys);
        assert!(controls.input.hook);
        assert_eq!(controls.input.prev_weapon, 0);
    }

    #[test]
    fn click_samples_aim_before_next_network_tick() {
        let mut keys = Keys::new(vec2(1024., 768.));
        keys.focused = true;
        keys.grab = CursorGrabMode::Confined;
        keys.sensitivity = 1.5;
        keys.motion((-40., 20.));
        keys.event(&WindowEvent::MouseInput {
            device_id: winit::event::DeviceId::dummy(),
            state: winit::event::ElementState::Pressed,
            button: MouseButton::Right,
        });
        keys.motion((0., -50.));
        assert_eq!(keys.action_target, Some(vec2(40., 30.)));
        assert_eq!(keys.target(), vec2(40., -45.));
        assert_eq!(keys.pointer(2.), vec2(592., 294.));
        keys.finish();
        assert_eq!(keys.action_target, None);
        assert!(keys.held(Action::Hook));
        keys.event(&WindowEvent::Focused(false));
        assert!(!keys.held(Action::Hook));
    }

    #[test]
    fn relative_aim_and_release() {
        for (sensitivity, expected) in [(1., vec2(772., 250.)), (2., vec2(744., 200.))] {
            let mut keys = Keys::new(vec2(800., 600.));
            keys.sensitivity = sensitivity;
            keys.focused = true;
            keys.motion((100., 5.));
            assert_eq!(keys.pointer(1.), vec2(500., 300.));
            keys.grab = CursorGrabMode::Locked;
            keys.motion((1000., 0.));
            assert_eq!(keys.pointer(1.).x, 782.);
            keys.motion((-28., -50.));
            assert_eq!(keys.pointer(1.), expected);
            keys.event(&WindowEvent::Focused(false));
            keys.motion((-200., -50.));
            assert_eq!(keys.pointer(1.), expected);
            keys.event(&WindowEvent::Resized(winit::dpi::PhysicalSize::new(0, 0)));
            assert!(keys.pointer(1.).is_finite());
        }
    }
}

#[cfg(test)]
mod board_tests {
    use super::*;
    use winit::event::{DeviceId, ElementState};
    #[test]
    fn cursor_clicks_preserve_hook_and_aim_until_physical_release() {
        let mut keys = Keys::new(vec2(1280., 800.));
        keys.focused = true;
        keys.grab = CursorGrabMode::Locked;
        let mouse = |keys: &mut Keys, button, state| {
            keys.event(&WindowEvent::MouseInput {
                device_id: DeviceId::dummy(),
                button,
                state,
            })
        };
        mouse(&mut keys, MouseButton::Right, ElementState::Pressed);
        keys.finish();
        let aim = keys.target();
        keys.board.active = true;
        keys.motion((-42., 80.));
        mouse(&mut keys, MouseButton::Left, ElementState::Pressed);
        mouse(&mut keys, MouseButton::Left, ElementState::Released);
        assert_eq!(keys.board.click, Some(MouseButton::Left));
        assert_eq!(keys.target(), aim);
        assert!(keys.held(Action::Hook));
        assert!(!keys.hit(Action::Fire) && !keys.held(Action::Fire));
        assert!(keys.released_actions.is_empty() && keys.action_target.is_none());
        mouse(&mut keys, MouseButton::Right, ElementState::Released);
        assert_eq!(keys.released_actions, [Action::Hook]);
        assert!(!keys.held(Action::Hook));
        mouse(&mut keys, MouseButton::Middle, ElementState::Pressed);
        assert!(keys.board.toggle && !keys.hit(Action::SpecMenu));
        keys.event(&WindowEvent::Focused(false));
        assert!(!keys.board.active);
    }
}
