use super::*;
use crate::desktop::{binds, settings};
use winit::{
    event::KeyEvent,
    keyboard::{Key, KeyLocation},
    platform::modifier_supplement::KeyEventExtModifierSupplement,
};

// Keep the routing decision until key-up, even if the layout or the
// modifier mask changes. Suppressed presses still count as modifiers.
#[derive(Default)]
pub(in crate::desktop) struct Keyboard {
    ignored: i32,
    translated: bool,
    active: HashMap<KeyCode, Option<KeyCode>>,
}

fn modifier_bit(key: KeyCode) -> i32 {
    use KeyCode::*;
    match key {
        ShiftLeft => 1,
        ShiftRight => 2,
        ControlLeft => 64,
        ControlRight => 128,
        AltLeft => 256,
        AltRight => 512,
        SuperLeft => 1024,
        SuperRight => 2048,
        _ => 0,
    }
}

impl Keyboard {
    pub(in crate::desktop) fn configure(&mut self, o: &settings::Options) {
        self.ignored = o.inp_ignored_modifiers;
        self.translated = o.inp_translated_keys != 0;
    }
    pub(super) fn clear(&mut self) {
        self.active.clear();
    }
    pub(super) fn route(&mut self, physical: KeyCode, event: &KeyEvent) -> Option<KeyCode> {
        if !event.state.is_pressed() {
            let code = self.active.remove(&physical)??;
            return (!self.active.values().any(|&v| v == Some(code))).then_some(code);
        }
        if event.repeat || self.active.contains_key(&physical) {
            return self.active.get(&physical).copied().flatten();
        }
        let suppressed = self.ignored != 0
            && self
                .active
                .keys()
                .copied()
                .chain(std::iter::once(physical))
                .any(|k| modifier_bit(k) & self.ignored != 0);
        let code = if suppressed {
            None
        } else if self.translated
            && event.location != KeyLocation::Numpad
            && let Key::Character(s) = event.key_without_modifiers()
        {
            Some(binds::translated_key(&s).unwrap_or(physical))
        } else {
            Some(physical)
        };
        self.active.insert(physical, code);
        code
    }
}
