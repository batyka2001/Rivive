//! CLight snapshots contain the pivot and the clipped tip, but neither
//! angular speed nor phase. Keep confirmed motion separate from replay.
use super::*;
use std::f32::consts::{FRAC_PI_4, PI, TAU};

#[derive(Default, Clone)]
pub(in crate::physics) struct Lights {
    tick: i32,
    beams: Vec<Light>,
}
#[derive(Clone)]
struct Light {
    id: i32,
    base: Mover,
    tip: Point,
    angle: f32,
    turn: f32,
    radius: f32,
    limit: f32,
    speed: f32,
    carry: f32,
    prev: [Point; 2],
}

fn marker(map: &Map, i: usize, layer: usize) -> u8 {
    match layer {
        0 => map.tiles[i],
        1 => map.front.get(i).map_or(0, |v| v[0]),
        _ => map.switch.get(i).map_or(0, |v| v[1]),
    }
}

impl Light {
    fn new(map: &Map, id: i32, switch: u8, pivot: Point, tip: Point) -> Self {
        let d = delta(tip, pivot);
        let len = length(d);
        let measured = d[0].atan2(d[1]);
        let mut light = Self {
            id,
            base: Mover {
                pos: pivot,
                switch,
                ..Default::default()
            },
            tip,
            angle: measured,
            turn: 0.,
            radius: len,
            limit: len,
            speed: 0.,
            carry: 0.,
            prev: [pivot, tip],
        };
        let i = index(map, pivot[0], pivot[1]);
        let (x, y) = ((i % map.width) as i32, (i / map.width) as i32);
        // The next tile sets maximum length. The tile beyond it selects
        // opening/closing motion. One pivot can have several arms.
        let mut best = f32::INFINITY;
        for layer in 0..3 {
            if switch != 0 && layer != 2 {
                continue;
            }
            let tile = marker(map, i, layer);
            if !(203..=209).contains(&tile) {
                continue;
            }
            let index = 206 - i32::from(tile);
            let turn = 7. * PI / 360.
                * index.signum() as f32
                * [0., 1., 2., 4.][index.unsigned_abs() as usize];
            for (j, [dx, dy]) in [
                [0, 1],
                [1, 1],
                [1, 0],
                [1, -1],
                [0, -1],
                [-1, -1],
                [-1, 0],
                [-1, 1],
            ]
            .into_iter()
            .enumerate()
            {
                let cell = |n| {
                    map.index(x + dx * n, y + dy * n)
                        .map_or(0, |at| marker(map, at, layer))
                };
                let kind = cell(1);
                if !(210..=212).contains(&kind) {
                    continue;
                }
                let limit = f32::from(kind - 209) * 96.;
                if len > limit + 1. {
                    continue;
                }
                let motion = cell(2);
                let speed = match motion {
                    213..=215 => -7. * f32::from(1 + 2 * (motion - 213)),
                    216..=218 => 7. * f32::from(1 + 2 * (motion - 216)),
                    _ => 0.,
                };
                let angle = j as f32 * FRAC_PI_4;
                let diff = (angle - measured).cos();
                let score = if turn == 0. { (1. - diff) * 1000. } else { 0. }
                    + if speed == 0. { (limit - len).abs() } else { 0. };
                if score >= best {
                    continue;
                }
                best = score;
                light.turn = turn;
                light.limit = limit;
                light.speed = speed;
                light.radius = if speed == 0. {
                    limit
                } else {
                    len.round().min(limit)
                };
                light.angle = if len < 1. || turn == 0. {
                    angle
                } else {
                    measured
                };
            }
        }
        light
    }
    fn move_arm(&mut self, map: &Map) {
        self.base.step(map);
        self.angle = (self.angle + self.turn).rem_euclid(TAU);
        if self.speed != 0. {
            if self.radius >= self.limit && self.speed > 0. || self.radius <= 0. && self.speed < 0.
            {
                self.speed = -self.speed;
            }
            let next = self.radius + self.speed + self.carry;
            self.radius = next.clamp(0., self.limit);
            self.carry = next - self.radius;
        }
    }
    fn trace(&mut self, map: &Map, budget: &mut usize) {
        let (dx, dy) = self.angle.sin_cos();
        let end = advance(self.base.pos, [dx * self.radius, dy * self.radius]);
        self.tip = laser_block(map, self.base.pos, end, false, budget).unwrap_or(end);
    }
    fn hit(&self, b: &mut Body, tick: i32) {
        let [dx, dy] = delta(self.tip, self.base.pos);
        let den = dx * dx + dy * dy;
        if den == 0. {
            return;
        }
        let [x, y] = delta([b.x, b.y], self.base.pos);
        let t = ((x * dx + y * dy) / den).clamp(0., 1.);
        if (x - dx * t).hypot(y - dy * t) < 28. {
            b.tick = tick;
            b.tile_effect(9);
        }
    }
}

impl Lights {
    pub(in crate::physics) fn observe(&mut self, s: &Snapshot, map: &Map) {
        let steps = s.tick / 7 - self.tick / 7;
        let mut beams = Vec::new();
        for (id, v) in s.extended(DDNET_LASER) {
            let &[x, y, tx, ty, _, _, 3, n, _, ..] = v else {
                continue;
            };
            let Ok(switch) = u8::try_from(n) else {
                continue;
            };
            if v.get(9).is_some_and(|f| f & 1 != 0) {
                continue;
            }
            let pivot = [x as f32, y as f32];
            let tip = [tx as f32, ty as f32];
            let d = delta(tip, pivot);
            let len = length(d);
            if len > 290. {
                continue;
            }
            let old = self
                .beams
                .binary_search_by_key(&id, |b| b.id)
                .ok()
                .map(|i| &self.beams[i])
                .filter(|b| {
                    b.base.switch == switch
                        && (0..=4).contains(&steps)
                        && length(delta(pivot, b.base.pos)) <= steps as f32 * 16.
                });
            let mut light = if let Some(old) = old {
                let mut light = old.clone();
                for _ in 0..steps {
                    light.move_arm(map);
                }
                if steps == 1 && pivot != old.base.pos {
                    light.base.speed = delta(pivot, old.base.pos);
                }
                light.base.pos = pivot;
                if len > 1. && light.turn != 0. {
                    // Quantized short segments are less accurate than the
                    // angle carried from the preceding long segment.
                    let angle = d[0].atan2(d[1]);
                    if (angle - light.angle).sin().abs() * len > 1.
                        || (angle - light.angle).cos() < 0.
                    {
                        light.angle = angle;
                    }
                }
                if light.speed != 0.
                    && steps > 0
                    && (len - light.radius).abs() > 1.
                    && (len > 0. || switch == 0)
                {
                    let prior = length(delta(old.tip, old.base.pos));
                    // Distinguish a clipped tip from a change in length.
                    if !solid(map, tip[0], tip[1])
                        && !matches!(map.tiles[index(map, tip[0], tip[1])], 4)
                        && !map
                            .front
                            .get(index(map, tip[0], tip[1]))
                            .is_some_and(|f| f[0] == 4)
                    {
                        if (len - prior).abs() > 1. {
                            light.speed = light.speed.abs() * (len - prior).signum();
                        }
                        light.radius = len.round().min(light.limit);
                        light.carry = 0.;
                    }
                }
                light.tip = tip;
                light
            } else {
                Light::new(map, id, switch, pivot, tip)
            };
            light.prev = [pivot, tip];
            beams.push(light);
        }
        self.tick = s.tick;
        self.beams = beams;
    }
    pub(super) fn step(
        &mut self,
        map: &Map,
        switches: &Switches,
        tick: i32,
        bodies: &mut [Body],
        budget: &mut usize,
    ) {
        for light in &mut self.beams {
            light.prev = [light.base.pos, light.tip];
            if tick % 7 == 0 {
                light.move_arm(map);
                light.trace(map, budget);
            } else if light.base.switch != 0
                && light.tip == light.base.pos
                && light.radius > 0.
                && bodies
                    .iter()
                    .any(|b| switches.active(b.team, light.base.switch))
            {
                // An inactive switch hides the tip on the wire. A predicted
                // open tile may enable the beam before its next movement.
                light.trace(map, budget);
            }
            for b in &mut *bodies {
                if switches.active(b.team, light.base.switch) {
                    light.hit(b, tick);
                }
            }
        }
    }
    pub(crate) fn segment(&self, id: i32, t: f32) -> Option<[Point; 2]> {
        let l = &self.beams[self.beams.binary_search_by_key(&id, |b| b.id).ok()?];
        let now = [l.base.pos, l.tip];
        Some(std::array::from_fn(|i| {
            std::array::from_fn(|j| l.prev[i][j] + (now[i][j] - l.prev[i][j]) * t)
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{map as room, tee};
    use super::*;
    #[test]
    fn no_laser_barriers_and_order_of_arms() {
        let mut map = room();
        let at = 2 * map.width + 2;
        map.tiles[at] = 206;
        map.tiles[at + map.width] = 210;
        map.tiles[at + 1] = 211;
        let mut beam = Light::new(&map, 4, 0, [80., 80.], [272., 80.]);
        assert_eq!(beam.limit, 192.);
        let mut budget = 1024;
        for tile in [1, 3, 4, 0] {
            map.tiles[at + 3] = tile;
            map.front[at + 3][0] = if tile == 0 { 4 } else { 0 };
            beam.trace(&map, &mut budget);
            assert!((beam.tip[0] - 160.).abs() < 1.);
        }
        beam.trace(&map, &mut 0);
        assert_eq!(beam.tip, beam.base.pos);
    }
    #[test]
    fn closed_channel_reopens_before_mover_tick() {
        let mut map = room();
        let at = 2 * map.width + 2;
        map.switch = vec![[0; 4]; map.tiles.len()];
        map.switch[at] = [4, 206, 0, 0];
        map.switch[at + 1] = [4, 210, 0, 0];
        let mut lights = Lights {
            tick: 100,
            beams: vec![Light::new(&map, 3, 4, [80., 80.], [80., 80.])],
        };
        let mut switches = Switches::default();
        switches.set(0, 4, 25, 0, 100);
        let mut bodies = [tee(0, 120.), tee(1, 135.), tee(2, 150.)];
        for b in &mut bodies {
            b.y = 80.;
        }
        bodies[1].flags = SUPER;
        bodies[2].predict_freeze = false;
        let mut budget = 4096;
        lights.step(&map, &switches, 101, &mut bodies, &mut budget);
        assert_eq!(bodies[0].freeze_end, 0);
        switches.set(0, 4, 24, 0, 101);
        lights.step(&map, &switches, 102, &mut bodies, &mut budget);
        assert_eq!(bodies.map(|b| b.freeze_end), [252, 0, 0]);
    }
    #[test]
    fn pulse_carries_excess_and_mover_keeps_speed() {
        let mut map = room();
        map.tiles[50] = 64;
        map.flags = vec![0; map.tiles.len()];
        map.flags[50] = 8;
        let mut light = Light::new(&map, 4, 0, [80., 80.], [170., 80.]);
        light.limit = 96.;
        light.speed = 21.;
        light.move_arm(&map);
        assert_eq!((light.radius, light.carry), (96., 15.));
        map.tiles[50] = 0;
        light.move_arm(&map);
        assert_eq!(light.base.pos, [88., 80.]);
        assert_eq!((light.radius, light.carry), (90., 0.));
    }
}
