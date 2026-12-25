//! Inventory hints are per connection. Only the active weapon's ammo is
//! transmitted, so a pickup provisionally counts as loaded until first use.
use super::*;
use crate::snapshot::{CHARACTER, GAME_INFO_EX};

#[derive(Default)]
pub(super) struct Inventory {
    picked: Option<i32>,
    loaded: [bool; 6],
}
impl Inventory {
    pub(super) fn pickup(&mut self, weapon: i32) {
        if let Some(slot) = self.loaded.get_mut(weapon as usize) {
            *slot = true;
            self.picked = Some(weapon);
        }
    }

    fn choose(
        &mut self,
        weapon: i32,
        ammo: i32,
        firing: bool,
        pickup: bool,
        empty: bool,
    ) -> Option<i32> {
        let picked = self.picked.take();
        if let Some(slot) = self.loaded.get_mut(weapon as usize) {
            *slot = ammo > 0;
        }
        if pickup && let Some(n) = picked {
            return Some(n + 1);
        }
        if !empty || !firing || ammo != 0 || !(1..=4).contains(&weapon) {
            return None;
        }
        let next = (2..=4)
            .rev()
            .find(|&n| n != weapon && self.loaded[n as usize])
            .unwrap_or(1);
        (weapon != next).then_some(next + 1)
    }
}
impl Client {
    /// Returns a one-based input weapon, never a zero-based snapshot index.
    pub fn automatic_weapon(&mut self, firing: bool, pickup: bool, empty: bool) -> Option<i32> {
        let s = self.snapshot()?;
        let Some(ch) = s.local_id().and_then(|id| s.get(CHARACTER, id)) else {
            self.inventory = Inventory::default();
            return None;
        };
        let (weapon, ammo) = (ch[19], ch[18]);
        let unlimited = empty
            && match s.extended(GAME_INFO_EX).next().map(|(_, data)| data) {
                Some([flags, version, ..]) if *version >= 2 => flags & (1 << 11) != 0,
                Some([flags, ..]) => flags & ((1 << 1) | (1 << 4) | (1 << 5) | (1 << 10)) != 0,
                _ => {
                    self.supports_timeout
                        || self.server_info.as_ref().is_some_and(|info| {
                            let mode = info.game_type.to_ascii_lowercase();
                            mode.contains("race") || mode.contains("ddnet")
                        })
                }
            };
        self.inventory
            .choose(weapon, ammo, firing, pickup, empty && !unlimited)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn switch_once_on_pickup_and_prefer_loaded_weapons() {
        let mut inv = Inventory::default();
        inv.pickup(3);
        assert_eq!(inv.choose(1, 8, false, true, false), Some(4));
        assert_eq!(inv.choose(1, 8, false, true, false), None);
        inv.pickup(4);
        assert_eq!(inv.choose(1, 8, false, false, true), None);
        assert_eq!(inv.choose(1, 0, true, true, true), Some(5));
        assert_eq!(inv.choose(4, 0, true, true, true), Some(4));
        assert_eq!(inv.choose(3, 0, true, true, true), Some(2));
        for w in [0, 1, 5, 99] {
            assert_eq!(inv.choose(w, 0, true, true, true), None);
        }
        inv.pickup(-1);
        inv.pickup(44);
        assert_eq!(inv.choose(2, 0, false, true, true), None);
        assert_eq!(inv.choose(2, 0, true, true, false), None);
    }
}
