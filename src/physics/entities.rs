//! Map entities are reconstructed from DDNetLaser/DDNetPickup. The server
//! decides when a turret fires. Replay only projectiles already on the wire.
mod lights;
use super::*;
use crate::snapshot::{DDNET_LASER, DDNET_PICKUP, ENTITY_EX, GAME_INFO_EX, Snapshot};
pub(super) use lights::Lights;

type Point = [f32; 2];
const RANGE: f32 = 700.;
const ACCEL: f32 = 1.1;

fn delta(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}
fn length([x, y]: Point) -> f32 {
    (x * x + y * y).sqrt()
}
fn advance(p: Point, v: Point) -> Point {
    [p[0] + v[0], p[1] + v[1]]
}

// IntersectNoLaser[NoWalls] samples one world unit at a time. Both modes
// respect no-laser tiles in either layer. Bound the total work per tick.
fn blocked(map: &Map, from: Point, to: Point, through: bool, budget: &mut usize) -> bool {
    laser_block(map, from, to, through, budget).is_some()
}
fn laser_block(
    map: &Map,
    from: Point,
    to: Point,
    through: bool,
    budget: &mut usize,
) -> Option<Point> {
    let d = delta(to, from);
    let len = length(d);
    let samples = len.ceil() as usize;
    if samples > *budget {
        return Some(from);
    }
    *budget -= samples;
    let mut last = usize::MAX;
    for n in 0..samples {
        let t = n as f32 / len;
        let i = index(map, from[0] + d[0] * t, from[1] + d[1] * t);
        if i == last {
            continue;
        }
        last = i;
        if map.tiles[i] == 4
            || (!through && matches!(map.tiles[i], 1 | 3))
            || map.front.get(i).is_some_and(|v| v[0] == 4)
        {
            return Some([from[0] + d[0] * t, from[1] + d[1] * t]);
        }
    }
    None
}

#[derive(Default, Clone)]
struct Mover {
    pos: Point,
    speed: Point,
    switch: u8,
}
impl Mover {
    fn step(&mut self, map: &Map) {
        let i = index(map, self.pos[0], self.pos[1]);
        if matches!(map.tiles[i], 64 | 65) {
            let v = if map.tiles[i] == 65 { 16. } else { 4. };
            self.speed = match map.flags.get(i).copied().unwrap_or(0) {
                0 => [0., -v],
                8 => [v, 0.],
                3 => [0., v],
                11 => [-v, 0.],
                _ => [0.; 2],
            };
        }
        self.pos = advance(self.pos, self.speed);
    }
}

struct Dragger {
    base: Mover,
    target: Option<usize>,
    team: i32,
    solo: Option<i32>,
    strength: f32,
    through: bool,
}
impl Dragger {
    fn step(
        &mut self,
        map: &Map,
        switches: &Switches,
        bodies: &mut [Body],
        scan: bool,
        budget: &mut usize,
    ) {
        let pos = self.base.pos;
        let reachable = |b: &Body, budget: &mut usize| {
            let p = [b.x, b.y];
            let dist = length(delta(pos, p));
            (b.flags & SUPER == 0 && dist < RANGE && !blocked(map, pos, p, self.through, budget))
                .then_some(dist)
        };
        let enabled = !scan || switches.active(self.team, self.base.switch);
        self.target = self
            .target
            .filter(|&i| enabled && reachable(&bodies[i], budget).is_some());
        // Keep a valid lock. Solo beams and each team's main beam have
        // independent targets. Reacquire only at the server's 7-tick cadence.
        if self.target.is_none() && scan && enabled {
            self.target = bodies
                .iter()
                .enumerate()
                .filter(|(_, b)| {
                    b.team == self.team
                        && if let Some(id) = self.solo {
                            b.id == id
                        } else {
                            b.flags & SOLO == 0
                        }
                })
                .filter_map(|(i, b)| reachable(b, budget).map(|d| (i, d as i32)))
                .min_by_key(|&(_, dist)| dist)
                .map(|(i, _)| i);
        }
        if let Some(i) = self.target {
            let b = &mut bodies[i];
            let [x, y] = delta(pos, [b.x, b.y]);
            let len = length([x, y]);
            if len > 28. {
                b.vx += x / len * self.strength;
                b.vy += y / len * self.strength;
                b.restrict(map, switches);
            }
        }
        // Existing beams tick before their parent updates its position.
        if scan {
            self.base.step(map);
        }
    }
}

struct Plasma {
    id: i32,
    target: usize,
    pos: Point,
    prev: Point,
    velocity: Point,
    flags: i32,
    remaining: i32,
}
impl Plasma {
    fn step(
        &mut self,
        map: &Map,
        switches: &Switches,
        bodies: &mut [Body],
        tune: &Tuning,
        tick: i32,
        budget: &mut usize,
    ) {
        if self.remaining == 0 {
            return;
        }
        self.remaining -= 1;
        self.prev = self.pos;
        self.pos = advance(self.pos, self.velocity);
        self.velocity = self.velocity.map(|x| x * ACCEL);
        let end = advance(self.pos, self.velocity);
        let owner = bodies[self.target].peer();
        let [dx, dy] = self.velocity;
        let mut nearest = None;
        let mut best = 2.;
        for (i, b) in bodies.iter().enumerate() {
            if i != self.target && !owner.interacts(b.peer()) {
                continue;
            }
            let [x, y] = delta([b.x, b.y], self.pos);
            let t = ((x * dx + y * dy) / (dx * dx + dy * dy)).clamp(0., 1.);
            if t < best && length([x - t * dx, y - t * dy]) < 28. {
                nearest = Some(i);
                best = t;
            }
        }
        let hit = nearest.filter(|&i| bodies[i].flags & SUPER == 0);
        if let Some(i) = hit {
            let b = &mut bodies[i];
            b.tick = tick;
            b.tile_effect(if self.flags & 2 != 0 { 9 } else { 11 });
        }
        let wall = blocked(map, self.pos, end, false, budget);
        if wall || hit.is_some() {
            self.remaining = 0;
            // An obstacle and a character can both be hit in the same step.
            // Only the turret's designated target receives explosion force.
            if self.flags & 1 != 0
                && let Some([x, y]) = projectile::explosion_force(owner.pos, self.pos, tune.0[35])
            {
                let b = &mut bodies[self.target];
                for _ in 0..(usize::from(wall) + usize::from(hit.is_some())) {
                    b.vx += x;
                    b.vy += y;
                    b.restrict(map, switches);
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pickup {
    Freeze,
    Give(i32),
    Strip(i32),
}
impl Pickup {
    fn decode(kind: i32, subtype: i32, race: bool, freeze: bool) -> Option<Self> {
        // DDNet split POWERUP_FREEZE from ordinary health pickups in 20.1.
        // On vanilla maps armor is protective and never strips weapons.
        match kind {
            8 if race && freeze => Some(Self::Freeze),
            2 if race && (0..=4).contains(&subtype) => Some(Self::Give(subtype)),
            3 if race => Some(Self::Give(5)),
            1 if race => Some(Self::Strip(0b111100)),
            4 if race => Some(Self::Strip(1 << 2)),
            5 if race => Some(Self::Strip(1 << 3)),
            6 if race => Some(Self::Strip(1 << 5)),
            7 if race => Some(Self::Strip(1 << 4)),
            _ => None,
        }
    }

    fn apply(self, b: &mut Body) -> Option<i32> {
        match self {
            Self::Freeze => {
                let before = b.freeze_start;
                b.tile_effect(9);
                (before != b.freeze_start).then_some(24)
            }
            Self::Give(id) => {
                if id == 5 {
                    b.ninja_start = Some(b.tick);
                    if b.weapon != 5 {
                        b.before_ninja = Some(b.weapon);
                    }
                    b.weapon = 5;
                }
                let flag = 1 << (14 + id);
                if b.flags & flag != 0 {
                    return None;
                }
                b.flags |= flag;
                match id {
                    2 | 4 => Some(27),
                    3 => Some(26),
                    _ => None,
                }
            }
            Self::Strip(mask) => {
                if b.flags & SUPER != 0 {
                    return None;
                }
                if mask == 1 << 5 {
                    b.ninja_start = Some(-500);
                    return None;
                }
                let removed = (b.flags >> 14) & mask;
                if removed != 0 {
                    b.before_ninja = Some(1);
                }
                b.flags &= !(mask << 14);
                if (0..6).contains(&b.weapon) && mask & (1 << b.weapon) != 0 {
                    b.weapon = 0;
                }
                (removed != 0).then_some(25)
            }
        }
    }
}

struct WorldPickup {
    id: i32,
    base: Mover,
    prev: Point,
    origin: Point,
    item: Pickup,
}
impl WorldPickup {
    fn new(id: i32, pos: Point, switch: u8, item: Pickup) -> Self {
        Self {
            id,
            base: Mover {
                pos,
                switch,
                ..Default::default()
            },
            prev: pos,
            origin: pos,
            item,
        }
    }
}

#[derive(Default)]
pub(crate) struct Entities {
    pub(super) lights: Lights,
    beams: Vec<Dragger>,
    plasma: Vec<Plasma>,
    pickups: Vec<WorldPickup>,
    local: Option<i32>,
    pub(super) pickup_cues: Vec<WeaponCue>,
}
impl Entities {
    pub(super) fn read(s: &Snapshot, bodies: &[Body], opts: PredictionOptions) -> Self {
        let mut state = Self::default();
        let mut guns = Vec::new();
        let local_id = s.local_id();
        let local = bodies.iter().position(|b| Some(b.id) == local_id);
        for (_, l) in s.extended(DDNET_LASER) {
            if l.get(6) == Some(&5)
                && let Some(&flags) = l.get(8)
            {
                guns.push(([l[2] as f32, l[3] as f32], flags));
            }
        }
        for (id, l) in s.extended(DDNET_LASER) {
            let &[_, _, x, y, start, owner, kind, number, flags, ..] = l else {
                continue;
            };
            if l.get(9).is_some_and(|n| n & 1 != 0) {
                continue;
            }
            let pos = [x as f32, y as f32];
            let target = bodies.iter().position(|b| b.id == owner);
            if owner >= 0 && target.is_none() {
                continue;
            }
            match kind {
                4 if (0..6).contains(&flags) => {
                    let Some(i) = target.or(local) else { continue };
                    let b = &bodies[i];
                    state.beams.push(Dragger {
                        base: Mover {
                            pos,
                            switch: u8::try_from(number).unwrap_or_default(),
                            ..Default::default()
                        },
                        target,
                        team: b.team,
                        solo: (b.flags & SOLO != 0).then_some(b.id),
                        strength: (flags / 2 + 1) as f32,
                        through: flags & 1 != 0,
                    });
                }
                6 if (0..4).contains(&flags) && start >= 0 => {
                    let Some(i) = target else { continue };
                    let age = s.tick.saturating_sub(start);
                    if !(0..75).contains(&age) {
                        continue;
                    }
                    // Plasma starts at unit speed. Recover direction from the
                    // matching muzzle and geometric distance, not the current
                    // aim of a tee that may have moved since launch.
                    let speed = ACCEL.powi(age);
                    let traveled = (speed - 1.) / (ACCEL - 1.);
                    let mut dir = delta([bodies[i].x, bodies[i].y], pos);
                    let mut error = 0.8;
                    for &(gun, subtype) in &guns {
                        if subtype != flags {
                            continue;
                        }
                        let d = delta(pos, gun);
                        let e = (length(d) - traveled).abs();
                        if e < error && length(d) > 0. {
                            dir = d;
                            error = e;
                        }
                    }
                    let len = length(dir);
                    if len > 0. {
                        state.plasma.push(Plasma {
                            id,
                            target: i,
                            pos,
                            prev: pos,
                            velocity: dir.map(|v| v / len * speed),
                            flags,
                            remaining: 75 - age,
                        });
                    }
                }
                _ => {}
            }
        }
        state.local = local_id;
        let race = match s.extended(GAME_INFO_EX).next().map(|(_, data)| data) {
            Some([flags, version, ..]) if *version >= 2 => flags & (1 << 22) != 0,
            Some([flags, ..]) => flags & ((1 << 4) | (1 << 5)) != 0,
            _ => s
                .extended(crate::snapshot::DDNET_CHARACTER)
                .next()
                .is_some(),
        };
        let modern = s
            .extended(DDNET_PICKUP)
            .filter(|(_, p)| p.len() >= 5 && p.get(5).is_none_or(|f| f & 8 == 0))
            .map(|(id, p)| (id, p, p[4]));
        let legacy = s.objects(4).map(|(id, p)| {
            let number = s
                .extended_get(ENTITY_EX, id)
                .and_then(|v| v.first())
                .copied()
                .unwrap_or_default();
            (id, p, number)
        });
        for (id, p, number) in modern.chain(legacy) {
            let &[x, y, kind, subtype, ..] = p else {
                continue;
            };
            let Ok(switch) = u8::try_from(number) else {
                continue;
            };
            if let Some(item) = Pickup::decode(kind, subtype, race, opts.cl_predict_freeze != 0) {
                state
                    .pickups
                    .push(WorldPickup::new(id, [x as f32, y as f32], switch, item));
            }
        }
        state.pickups.sort_by_key(|p| p.id);
        state
    }
    pub(super) fn step<'a>(
        &mut self,
        map: &Map,
        switches: &Switches,
        tick: i32,
        bodies: &mut [Body],
        tuning: impl Fn(&Body) -> &'a Tuning,
    ) {
        let scan = tick % 7 == 0;
        let mut budget = 131072;
        self.lights.step(map, switches, tick, bodies, &mut budget);
        for d in &mut self.beams {
            d.step(map, switches, bodies, scan, &mut budget);
        }
        for p in &mut self.plasma {
            let tune = tuning(&bodies[p.target]);
            p.step(map, switches, bodies, tune, tick, &mut budget);
        }
        for pickup in &mut self.pickups {
            let h = &mut pickup.base;
            pickup.prev = h.pos;
            if scan {
                h.step(map);
            }
            for b in &mut *bodies {
                let [dx, dy] = delta(h.pos, [b.x, b.y]);
                if dx * dx + dy * dy >= 48. * 48. || !switches.active(b.team, h.switch) {
                    continue;
                }
                b.tick = tick;
                if let Some(sound) = pickup.item.apply(b)
                    && self.local == Some(b.id)
                {
                    self.pickup_cues.push(WeaponCue {
                        tick,
                        sound,
                        effect: None,
                        position: h.pos,
                    });
                }
            }
        }
    }
    pub(crate) fn light_segment(&self, id: i32, t: f32) -> Option<[Point; 2]> {
        self.lights.segment(id, t)
    }
    pub(crate) fn pickup_offset(&self, id: i32, t: f32) -> Point {
        let Ok(i) = self.pickups.binary_search_by_key(&id, |p| p.id) else {
            return [0.; 2];
        };
        let p = &self.pickups[i];
        std::array::from_fn(|i| p.prev[i] - p.origin[i] + (p.base.pos[i] - p.prev[i]) * t)
    }
    pub(crate) fn plasma(&self, id: i32, t: f32) -> Option<Option<Point>> {
        let p = &self.plasma[self.plasma.binary_search_by_key(&id, |p| p.id).ok()?];
        Some(
            (p.remaining > 0)
                .then(|| std::array::from_fn(|i| p.prev[i] + (p.pos[i] - p.prev[i]) * t)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    pub(super) fn map() -> Map {
        Map {
            width: 24,
            height: 8,
            tiles: vec![0; 192],
            front: vec![[0; 4]; 192],
            flags: vec![0; 192],
            ..Default::default()
        }
    }
    pub(super) fn tee(id: i32, x: f32) -> Body {
        let mut b = Body::read(&[0; 22]);
        b.id = id;
        b.x = x;
        b.y = 48.;
        b
    }
    #[test]
    fn dragger_sight_switch_range_and_centre() {
        let mut map = map();
        let mut switches = Switches::default();
        let mut d = Dragger {
            base: Mover {
                pos: [48., 48.],
                switch: 4,
                ..Default::default()
            },
            team: 0,
            solo: None,
            target: None,
            strength: 2.,
            through: false,
        };
        let mut bodies = [tee(0, 200.), tee(1, 130.), tee(2, 80.)];
        bodies[2].team = 1;
        let mut budget = 10000;
        map.tiles[27] = 1;
        d.step(&map, &switches, &mut bodies, true, &mut budget);
        assert!(d.target.is_none());
        d.through = true;
        d.step(&map, &switches, &mut bodies, true, &mut budget);
        assert_eq!(d.target, Some(1));
        assert_eq!(bodies[1].vx, -2.);
        bodies[0].x = 110.;
        d.step(&map, &switches, &mut bodies, true, &mut budget);
        assert_eq!(bodies[1].vx, -4.);
        map.front[27][0] = 4;
        d.step(&map, &switches, &mut bodies, false, &mut budget);
        assert!(d.target.is_none());
        map.front[27][0] = 0;
        switches.set(0, 4, 25, 0, 14);
        d.step(&map, &switches, &mut bodies, true, &mut budget);
        assert!(d.target.is_none());
        switches.set(0, 4, 24, 0, 21);
        bodies[1].x = 748.;
        bodies[0].x = 76.;
        d.step(&map, &switches, &mut bodies, true, &mut budget);
        assert_eq!(d.target, Some(0));
        assert_eq!(bodies[0].vx, 0.);
        bodies[0].flags = SUPER;
        d.step(&map, &switches, &mut bodies, true, &mut budget);
        assert!(d.target.is_none());
    }
    #[test]
    fn plasma_impact_freeze_and_expiry() {
        let mut map = map();
        let switches = Switches::default();
        let mut bodies = [tee(0, 110.), tee(1, 80.)];
        let shot = |flags| Plasma {
            id: 3,
            target: 0,
            prev: [38., 48.],
            pos: [38., 48.],
            velocity: [10., 0.],
            flags,
            remaining: 70,
        };
        let mut p = shot(3);
        let tune = Tuning::default();
        let mut budget = 1024;
        p.step(&map, &switches, &mut bodies, &tune, 8, &mut budget);
        assert_eq!(p.remaining, 0);
        assert_eq!(bodies[1].freeze_end, 158);
        assert_eq!(bodies[1].vx, 0.);
        assert!(bodies[0].vx > 0.);
        let first = bodies[0].vx;
        p.step(&map, &switches, &mut bodies, &tune, 9, &mut budget);
        assert_eq!(bodies[0].vx, first);
        map.tiles[25] = 4;
        shot(1).step(&map, &switches, &mut bodies, &tune, 10, &mut budget);
        assert_eq!(bodies[1].freeze_end, 0);
        assert!((bodies[0].vx - 3. * first).abs() < 0.0001);
    }
    #[test]
    fn pickup_range_switch_ownership_and_local_sound() {
        let map = map();
        let tune = Tuning::default();
        let mut switches = Switches::default();
        let mut entities = Entities {
            local: Some(0),
            ..Default::default()
        };
        entities
            .pickups
            .push(WorldPickup::new(3, [48., 48.], 4, Pickup::Give(4)));
        let mut bodies = [tee(0, 95.), tee(1, 95.), tee(2, 96.)];
        bodies[1].team = 1;
        switches.set(0, 4, 25, 0, 14);
        entities.step(&map, &switches, 14, &mut bodies, |_| &tune);
        assert!(entities.pickup_cues.is_empty());
        assert_eq!(bodies[0].flags, 0);
        assert_eq!(bodies[1].flags, 1 << 18);
        switches.set(0, 4, 24, 0, 21);
        for tick in 21..=25 {
            entities.step(&map, &switches, tick, &mut bodies, |_| &tune);
        }
        assert_eq!(bodies[2].flags, 0);
        assert_eq!(bodies[0].flags, 1 << 18);
        assert_eq!(entities.pickup_cues.len(), 1);
        assert_eq!(entities.pickup_cues[0].sound, 27);
        assert_eq!(entities.pickup_cues[0].tick, 21);
    }
    #[test]
    fn ninja_refresh_expiry_and_selective_removal() {
        let mut b = tee(0, 0.);
        b.flags = 15 << 14;
        b.weapon = 3;
        let sword = Pickup::Give(5);
        b.tick = 300;
        sword.apply(&mut b);
        b.tick = 320;
        sword.apply(&mut b);
        assert_eq!(b.before_ninja, Some(3));
        b.tick = 1070;
        b.expire_ninja();
        assert_eq!(b.weapon, 5);
        b.tick += 1;
        b.expire_ninja();
        assert_eq!(b.weapon, 3);
        assert_eq!(b.flags, 15 << 14);
        sword.apply(&mut b);
        Pickup::decode(6, 0, true, true).unwrap().apply(&mut b);
        b.expire_ninja();
        assert_eq!(b.weapon, 3);
        sword.apply(&mut b);
        Pickup::decode(1, 0, true, true).unwrap().apply(&mut b);
        assert_eq!(b.weapon, 0);
        assert_eq!(b.flags, 3 << 14);
    }
    #[test]
    fn ddnet_shields_and_freeze_respect_mode_and_flags() {
        assert_eq!(Pickup::decode(1, 0, false, true), None);
        assert_eq!(Pickup::decode(8, 0, true, false), None);
        assert_eq!(Pickup::decode(0, 0, true, true), None);
        assert_eq!(Pickup::decode(2, 99, true, true), None);
        for (kind, w) in [(4, 2), (5, 3), (7, 4)] {
            let mut b = tee(0, 0.);
            let shield = Pickup::decode(kind, 0, true, true).unwrap();
            b.weapon = w;
            b.flags = SUPER | (31 << 14);
            assert_eq!(shield.apply(&mut b), None);
            assert_eq!(b.weapon, w);
            b.flags &= !SUPER;
            assert_eq!(shield.apply(&mut b), Some(25));
            assert_eq!(b.weapon, 0);
            assert_eq!(b.flags >> 14, 31 ^ (1 << w));
            assert_eq!(shield.apply(&mut b), None);
            assert_eq!(
                Pickup::decode(1, 0, true, true).unwrap().apply(&mut b),
                Some(25)
            );
            assert_eq!(b.flags >> 14, 3);
        }
    }
    #[test]
    fn heart_respects_freeze_option_and_moves_every_seven_ticks() {
        let mut map = map();
        map.tiles[25] = 65;
        map.flags[25] = 8;
        let tune = Tuning::default();
        let mut entities = Entities::default();
        entities
            .pickups
            .push(WorldPickup::new(77, [48., 48.], 0, Pickup::Freeze));
        let mut bodies = [tee(0, 100.), tee(1, 100.)];
        bodies[1].predict_freeze = false;
        for tick in 1..=7 {
            entities.step(&map, &Switches::default(), tick, &mut bodies, |_| &tune);
            assert_eq!(
                entities.pickup_offset(77, 0.5),
                if tick < 7 { [0., 0.] } else { [8., 0.] }
            );
            assert_eq!(entities.pickup_offset(78, 1.), [0., 0.]);
            assert_eq!(bodies[0].freeze_end, if tick < 7 { 0 } else { 157 });
            assert_eq!(bodies[1].freeze_end, 0);
        }
    }
}
