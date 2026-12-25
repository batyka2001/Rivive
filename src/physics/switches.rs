//! Shared switch state and door collision for a single predicted snapshot.
use super::*;
use crate::snapshot::{DDNET_LASER, SWITCH_STATE, Snapshot};
use std::collections::BTreeMap;

struct Group {
    status: [u32; 8],
    timers: BTreeMap<u8, i32>,
}
impl Default for Group {
    fn default() -> Self {
        Self {
            status: [u32::MAX; 8],
            timers: BTreeMap::new(),
        }
    }
}
impl Group {
    fn read(data: &[i32]) -> Option<Self> {
        let mut group = Self::default();
        for (dst, src) in group.status.iter_mut().zip(data.get(1..9)?) {
            *dst = *src as u32;
        }
        if data.len() >= 17 {
            for (&number, &until) in data[9..13].iter().zip(&data[13..17]) {
                if (1..=255).contains(&number) && until > 0 {
                    group.timers.insert(number as u8, until);
                }
            }
        }
        Some(group)
    }
    fn bit(&self, n: u8) -> bool {
        self.status[usize::from(n / 32)] & (1 << (n % 32)) != 0
    }
    fn toggle(&mut self, n: u8) {
        self.status[usize::from(n / 32)] ^= 1 << (n % 32);
    }
}

#[derive(Default)]
pub(super) struct Switches {
    groups: BTreeMap<i32, Group>,
    doors: BTreeMap<usize, u8>,
}
impl Switches {
    pub fn from_snapshot(s: &Snapshot, map: &Map) -> Self {
        let mut result = Self::default();
        for (team, raw) in s.extended(SWITCH_STATE) {
            if team <= 128
                && let Some(group) = Group::read(raw)
            {
                result.groups.insert(team, group);
            }
        }
        let mut budget = 262144;
        for (_, l) in s.extended(DDNET_LASER) {
            if l.get(6) == Some(&2) {
                result.door(map, l, &mut budget);
            }
        }
        result
    }
    pub fn active(&self, team: i32, n: u8) -> bool {
        n == 0 || self.groups.get(&team).is_none_or(|group| group.bit(n))
    }
    pub fn blocked(&self, team: i32, i: usize) -> bool {
        self.doors.get(&i).is_some_and(|&n| self.active(team, n))
    }
    pub fn expire(&mut self, tick: i32) {
        for group in self.groups.values_mut() {
            group.timers.retain(|&n, until| {
                if *until > tick {
                    return true;
                }
                group.status[usize::from(n / 32)] ^= 1 << (n % 32);
                false
            });
        }
    }
    pub fn set(&mut self, team: i32, n: u8, kind: u8, delay: u8, tick: i32) {
        if n == 0 {
            return;
        }
        let group = self.groups.entry(team).or_default();
        if group.bit(n) != matches!(kind, 22 | 24) {
            group.toggle(n);
        }
        if matches!(kind, 22 | 23) {
            group
                .timers
                .insert(n, tick.saturating_add(1 + 50 * i32::from(delay)));
        } else {
            group.timers.remove(&n);
        }
    }
    fn door(&mut self, map: &Map, l: &[i32], budget: &mut usize) {
        let x = l[0] as f32;
        let y = l[1] as f32;
        let dx = l[2] as f32 - x;
        let dy = l[3] as f32 - y;
        let len = dx.hypot(dy);
        if len <= 0. || len > ((map.width + map.height) * 32) as f32 || solid(map, x, y) {
            return;
        }
        let number = match l.get(7).copied().unwrap_or(-1) {
            -1 => 0,
            n @ 0..=255 => n as u8,
            _ => return,
        };
        let (mut dx, mut dy) = (dx / len, dy / len);
        let mut length = len.round() as usize;
        let (sx, sy) = (dx.round() as i32, dy.round() as i32);
        // No-laser tiles can shorten the visible beam. The collision length
        // is specified by the marker adjacent to the door on its own layer.
        let (tx, ty) = (l[0] / 32, l[1] / 32);
        if let (Some(a), Some(b)) = (map.index(tx, ty), map.index(tx + sx, ty + sy)) {
            let entities = |i: usize| {
                [
                    map.tiles[i],
                    map.front.get(i).map_or(0, |t| t[0]),
                    map.switch.get(i).map_or(0, |t| t[1]),
                ]
            };
            let mut configured = None;
            for (base, marker) in entities(a).into_iter().zip(entities(b)) {
                if base == 240 && (210..=212).contains(&marker) {
                    let distance = usize::from(marker - 209) * 96;
                    if configured.is_some_and(|n| n != distance) {
                        configured = None;
                        break;
                    }
                    configured = Some(distance);
                }
            }
            if let Some(distance) = configured {
                length = distance;
                let norm = (sx as f32).hypot(sy as f32);
                dx = sx as f32 / norm;
                dy = sy as f32 / norm;
            }
        }
        if length > *budget {
            return;
        }
        *budget -= length;
        let mut last = None;
        for k in 0..length.saturating_sub(1) {
            let (px, py) = (x + dx * k as f32, y + dy * k as f32);
            let i = index(map, px, py);
            if Some(i) == last {
                continue;
            }
            if solid(map, px, py) {
                break;
            }
            self.doors.insert(i, number);
            last = Some(i);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn switch_bits_timers_and_manual_override() {
        let mut data = [0; 17];
        data[0] = 255;
        data[8] = i32::MIN;
        data[9] = 255;
        data[13] = 200;
        let mut switches = Switches::default();
        switches.groups.insert(3, Group::read(&data).unwrap());
        assert!(switches.active(3, 255) && !switches.active(3, 1) && switches.active(3, 0));
        switches.expire(200);
        assert!(!switches.active(3, 255));
        switches.set(3, 1, 22, 1, 200);
        switches.expire(250);
        assert!(switches.active(3, 1));
        switches.expire(251);
        assert!(!switches.active(3, 1));
        switches.set(3, 1, 23, 1, 251);
        switches.set(3, 1, 25, 0, 252);
        switches.expire(999);
        assert!(!switches.active(3, 1) && switches.active(2, 1));
        assert!(Group::read(&data[..8]).is_none());
    }
    #[test]
    fn door_length_switch_and_bounds() {
        let map = Map {
            width: 7,
            height: 1,
            tiles: vec![0, 240, 211, 0, 0, 1, 0],
            ..Default::default()
        };
        let mut state = Switches::default();
        let mut budget = 300;
        state.door(&map, &[48, 16, 70, 16, 0, -1, 2, 7], &mut budget);
        assert!(state.blocked(0, 4) && !state.blocked(0, 5));
        state.set(0, 7, 25, 0, 0);
        assert!(!state.blocked(0, 4) && state.blocked(1, 4));
        state.door(&map, &[48, 16, i32::MAX, 16, 0, -1, 2, 0], &mut budget);
        assert_eq!(budget, 108);
    }
}
