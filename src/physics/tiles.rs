use super::*;
use std::f32::consts::{PI, TAU};

pub(super) const SOLO: i32 = 1;
pub(super) const JETPACK: i32 = 2;
pub(super) const NO_COLLISION: i32 = 4;
pub(super) const ENDLESS_HOOK: i32 = 8;
pub(super) const ENDLESS_JUMP: i32 = 16;
pub(super) const SUPER: i32 = 32;
pub(super) const NO_HOOK: i32 = 1 << 10;
pub(super) const LIVE_FREEZE: i32 = 1 << 20;
const INVINCIBLE: i32 = 1 << 25;
const LEFT: u8 = 1;
const RIGHT: u8 = 2;
const UP: u8 = 4;
const DOWN: u8 = 8;

pub(super) fn index(map: &Map, x: f32, y: f32) -> usize {
    let tx = (x.round() as i32 / 32).clamp(0, map.width as i32 - 1);
    let ty = (y.round() as i32 / 32).clamp(0, map.height as i32 - 1);
    ty as usize * map.width + tx as usize
}
fn layers(map: &Map, i: usize) -> [(u8, u8); 2] {
    let [tile, flags, ..] = map.front.get(i).copied().unwrap_or_default();
    [
        (map.tiles[i], map.flags.get(i).copied().unwrap_or_default()),
        (tile, flags),
    ]
}
fn stopper(tile: u8, flags: u8, side: u8) -> u8 {
    if side == 0 && tile != 60 {
        return 0;
    }
    let mask = match tile {
        60 => match flags & 11 {
            0 | 1 => DOWN,
            8 | 9 => LEFT,
            2 | 3 => UP,
            _ => RIGHT,
        },
        61 if flags & 8 == 0 => UP | DOWN,
        61 => LEFT | RIGHT,
        62 => LEFT | RIGHT | UP | DOWN,
        _ => 0,
    };
    if side == 0 { mask } else { mask & side }
}
fn legacy_angle(x: f32, y: f32) -> f32 {
    let a = if x > 1e-7 {
        -(y / x).atan()
    } else if x < 1e-7 {
        (y / x).atan() + PI
    } else {
        y.signum() * PI * 0.5
    };
    if a < 0. { a + TAU } else { a }
}
impl Body {
    pub(super) fn load_race(&mut self, data: &[i32], tick: i32) {
        self.tick = tick;
        self.zone_override = data.get(10).and_then(|&v| u8::try_from(v).ok());
        self.flags = data.first().copied().unwrap_or_default();
        // /ninjajetpack sends the sword sprite while the gun stays active.
        if self.weapon == 5 && self.flags & (JETPACK | (1 << 15) | (1 << 19)) == JETPACK | (1 << 15)
        {
            self.weapon = 1;
        }
        self.ninja_start = data.get(6).copied().filter(|&t| t >= 0);
        self.freeze_end = data.get(1).copied().unwrap_or_default();
        self.jumps = data.get(2).copied().unwrap_or(2).clamp(-1, 255);
        self.checkpoint = data.get(3).copied().unwrap_or(0).clamp(0, 255) as u8;
        self.total = data
            .get(5)
            .copied()
            .filter(|&v| (0..=255).contains(&v))
            .unwrap_or((self.jumped >> 1) & 1);
        self.freeze_start = data.get(7).copied().filter(|&v| v > 0).unwrap_or(i32::MIN);
    }
    pub(super) fn filter_input(&self, mut i: Input) -> Input {
        if self.flags & (INVINCIBLE | SUPER) == 0 {
            let frozen = self.freeze_end < 0 || self.freeze_end > self.tick;
            if !self.move_in_freeze && (frozen || self.flags & LIVE_FREEZE != 0) {
                i.jump = false;
                i.direction = 0;
            }
            if frozen {
                if !self.move_in_freeze {
                    i.hook = false;
                }
                i.fire = 0;
            }
        }
        i
    }
    pub(super) fn jumps_after_tick(&mut self) {
        if self.jumps <= 0 || (self.jumps == 1 && self.jumped > 0) {
            self.jumped |= 2;
        } else if self.total < self.jumps - 1 && self.jumped > 1 {
            self.jumped = 1;
        }
        if self.flags & (ENDLESS_JUMP | SUPER) != 0 && self.jumped > 1 {
            self.jumped = 1;
        }
    }
    pub(super) fn speedup(&mut self, [force, max, kind, _, lo, hi]: [u8; 6], tune: &Tuning) {
        if force == 0 || !matches!(kind, 28 | 29) {
            return;
        }
        let (dy, dx) = (i16::from_le_bytes([lo, hi]) as f32).to_radians().sin_cos();
        if kind == 28 && force == 255 && max != 0 {
            self.vx = dx * f32::from(max / 5);
            self.vy = dy * f32::from(max / 5);
            return;
        }
        let force = f32::from(force);
        let change = if kind == 29 {
            let t = &tune.0;
            let cap = if max == 0 {
                ((t[14] / (50. * t[15].max(1.01).ln())).max(t[13] / 50.) * 5.).trunc()
            } else {
                f32::from(max)
            };
            (cap / 5. - (dx * self.vx + dy * self.vy)).min(force)
        } else if max == 0 {
            force
        } else {
            let speed = self.vx.hypot(self.vy);
            let projected = if speed == 0. {
                0.
            } else {
                (legacy_angle(dx, dy) - legacy_angle(self.vx, self.vy)).cos() * speed
            };
            let left = f32::from(max.max(5)) / 5. - projected;
            if left.trunc().abs() > force {
                left.signum() * force
            } else {
                left
            }
        };
        self.vx += dx * change;
        self.vy += dy * change;
    }
    pub(super) fn restrict(&mut self, map: &Map, switches: &Switches) {
        let mut mask = 0;
        for (dx, dy, side) in [
            (0., 0., 0),
            (18., 0., RIGHT),
            (-18., 0., LEFT),
            (0., 18., DOWN),
            (0., -18., UP),
        ] {
            let i = index(map, self.x + dx, self.y + dy);
            if self.flags & SUPER == 0 && switches.blocked(self.team, i) {
                mask |= side;
            }
            for (tile, flags) in layers(map, i) {
                mask |= stopper(tile, flags, side);
            }
        }
        if self.vy > 0. && mask & DOWN != 0 {
            self.vy = 0.;
            self.jumped = 0;
            self.total = 0;
        }
        if self.vy < 0. && mask & UP != 0 {
            self.vy = 0.;
        }
        if (self.vx < 0. && mask & LEFT != 0) || (self.vx > 0. && mask & RIGHT != 0) {
            self.vx = 0.;
        }
    }
    pub(super) fn unfreeze(&mut self) {
        if self.freeze_end > 0 {
            self.just_thawed = true;
            self.freeze_end = 0;
            self.freeze_start = i32::MIN;
        }
    }

    pub(super) fn tile_effect(&mut self, tile: u8) {
        let can_freeze = self.predict_freeze && self.flags & (SUPER | INVINCIBLE) == 0;
        match tile {
            9 if can_freeze
                && self.freeze_end >= 0
                && self.freeze_end <= self.tick.saturating_add(150)
                && self.tick.saturating_sub(self.freeze_start) > 50 =>
            {
                self.freeze_end = self.tick.saturating_add(150);
                self.freeze_start = self.tick;
            }
            11 => self.unfreeze(),
            12 if can_freeze => self.freeze_end = -1,
            13 if self.freeze_end < 0 => self.freeze_end = 0,
            144 if can_freeze => self.flags |= LIVE_FREEZE,
            145 => self.flags &= !LIVE_FREEZE,
            16 if self.wall && self.vy > 0. => {
                self.jumped = 1;
                self.total = (self.jumps - 2).max(0);
            }
            19 => self.flags &= !(15 << 6),
            20 => self.flags |= 15 << 6,
            17 => self.flags |= ENDLESS_HOOK,
            18 => self.flags &= !ENDLESS_HOOK,
            21 => self.flags |= SOLO,
            22 => self.flags &= !SOLO,
            32 if !self.refill => {
                self.jumped = 0;
                self.total = 0;
            }
            96 => self.flags |= 1 << 11,
            97 => self.flags &= !(1 << 11),
            112 => self.flags |= 1 << 12,
            113 => self.flags &= !(1 << 12),
            128 => self.flags |= 1 << 13,
            129 => self.flags &= !(1 << 13),
            104 => self.flags |= NO_COLLISION,
            88 => self.flags &= !NO_COLLISION,
            105 => self.flags |= ENDLESS_JUMP,
            89 => self.flags &= !ENDLESS_JUMP,
            106 => self.flags |= JETPACK,
            90 => self.flags &= !JETPACK,
            107 => self.flags |= NO_HOOK,
            91 => self.flags &= !NO_HOOK,
            _ => {}
        }
    }
    // Visit crossed cells in travel order, including thin freeze strips.
    pub(super) fn race_tiles(&mut self, map: &Map, from: [f32; 2], switches: &mut Switches) {
        let (dx, dy) = (self.x - from[0], self.y - from[1]);
        let steps = dx.hypot(dy).ceil().clamp(1., 256.) as usize;
        let mut last = None;
        for step in 1..=steps {
            let t = step as f32 / steps as f32;
            let i = index(map, from[0] + dx * t, from[1] + dy * t);
            if Some(i) == last {
                continue;
            }
            last = Some(i);
            let cells = layers(map, i);
            for (tile, _) in cells {
                self.tile_effect(tile);
            }
            self.refill = cells.iter().any(|&(tile, _)| tile == 32);
            if let Some(&[number, kind, _, delay]) = map.switch.get(i) {
                match kind {
                    19 | 20 if delay <= 4 && delay != 1 => {
                        let bit = 1 << if delay == 0 { 6 } else { delay + 5 };
                        if kind == 20 {
                            self.flags |= bit;
                        } else {
                            self.flags &= !bit;
                        }
                    }
                    7 => self.jumps = if delay == 255 { -1 } else { i32::from(delay) },
                    22..=25 if self.flags & SUPER == 0 => {
                        switches.set(self.team, number, kind, delay, self.tick)
                    }
                    9 | 12 | 13 | 144 | 145
                        if self.predict_freeze
                            && self.flags & (SUPER | INVINCIBLE) == 0
                            && switches.active(self.team, number) =>
                    {
                        if kind == 9 {
                            let end = self.tick.saturating_add(50 * i32::from(delay));
                            if delay > 0
                                && self.freeze_end >= 0
                                && self.freeze_end <= end
                                && self.tick.saturating_sub(self.freeze_start) > 50
                            {
                                self.freeze_end = end;
                                self.freeze_start = self.tick;
                            }
                        } else {
                            self.tile_effect(kind);
                        }
                    }
                    _ => {}
                }
            }
            let Some(&[number, kind]) = map.tele.get(i) else {
                continue;
            };
            if kind == 29 {
                self.checkpoint = number;
                continue;
            }
            let dest = match kind {
                26 | 10 => map.exit(number, 27),
                31 | 63 => (1..=self.checkpoint).rev().find_map(|n| map.exit(n, 30)),
                _ => None,
            };
            if let Some([x, y]) = dest {
                self.x = x;
                self.y = y;
                if matches!(kind, 10 | 63) {
                    self.vx = 0.;
                    self.vy = 0.;
                }
                self.hook.state = -1;
                self.hook.player = -1;
                self.hook.pos = [x, y];
                break;
            }
        }
    }
}
