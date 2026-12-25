//! Projectile formats from game/client/projectile_data.cpp. In old demos even
//! a vanilla projectile can contain an angle and packed DDRace flags.
mod history;
mod impacts;
mod ricochet;
mod telegun;
use super::*;
use crate::{
    Client,
    snapshot::{DDNET_PROJECTILE, DDRACE_PROJECTILE, ENTITY_EX},
};
pub(super) use history::FlightHistory;
pub(super) use impacts::explosion_force;
use impacts::*;
pub(super) use ricochet::Ricochets;
use std::{collections::BTreeMap, time::Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Format {
    Vanilla,
    Legacy,
    Extended,
}
#[derive(Clone, Copy, Debug)]
struct Shot {
    owner: Option<i32>,
    origin: [f32; 2],
    velocity: [f32; 2],
    weapon: i32,
    // Server restarts the ballistic arc at every exit, not the fuse.
    born: i32,
    start: i32,
    switch: i32,
    zone: Option<u8>,
    network: Option<(Format, i32)>,
}
impl Shot {
    fn unpack(raw: &[i32], format: Format, switch: i32) -> Option<Self> {
        let &[x, y, vx, vy, weapon, start, ..] = raw else {
            return None;
        };
        if !(1..=3).contains(&weapon) {
            return None;
        }
        let format = if format == Format::Vanilla && vy >= 0 && vy & 512 != 0 {
            Format::Legacy
        } else {
            format
        };
        let mut shot = Self {
            owner: None,
            origin: [x as f32, y as f32],
            velocity: [vx as f32, vy as f32],
            weapon,
            born: start,
            start,
            switch,
            zone: None,
            network: None,
        };
        if format != Format::Vanilla {
            shot.origin = shot.origin.map(|v| v / 100.);
        }
        match format {
            Format::Vanilla => shot.velocity = shot.velocity.map(|v| v / 100.),
            Format::Legacy => {
                shot.owner = (vy & 256 == 0 && (vy & 255) < 128).then_some(vy & 255);
                let angle = -(vx as f32) / 1e6;
                shot.velocity = [angle.sin(), angle.cos()];
            }
            Format::Extended => {
                let &[owner, n, zone, flags, ..] = &raw[6..] else {
                    return None;
                };
                shot.zone = Some(u8::try_from(zone).ok()?);
                shot.switch = n;
                shot.owner = (0..128).contains(&owner).then_some(owner);
                if owner < 0 {
                    shot.velocity = shot.velocity.map(|v| v / 1e6);
                }
                if flags & 16 != 0 {
                    let norm = shot.velocity[0].hypot(shot.velocity[1]);
                    if norm > 0. {
                        shot.velocity = shot.velocity.map(|v| v / norm);
                    }
                }
            }
        }
        Some(shot)
    }
    fn position(self, tune: &Tuning, age: f32) -> [f32; 2] {
        let i = match self.weapon {
            1 => 16,
            2 => 19,
            _ => 23,
        };
        let speed = tune.0[i + 1];
        let curve = tune.0[i] / 10000.;
        let [vx, vy] = self.velocity;
        // Map shotgun rounds have no lifetime and may cross long corridors.
        let age = if self.weapon == 2 && self.owner.is_none() {
            age.max(0.)
        } else {
            age.clamp(0., 500.)
        };
        let d = age / 50. * speed;
        [
            self.origin[0] + vx * d,
            self.origin[1] + vy * d + curve * d * d,
        ]
    }
    fn sample(self, tune: &Tuning, tick: f64) -> Option<Projectile> {
        let age = (tick - f64::from(self.start)) as f32;
        if age < 0. {
            return None;
        }
        let pos = |age: f32| self.position(tune, age);
        let position = pos(age);
        let prev = pos(age - 0.05);
        let angle = if self.weapon == 3 {
            (age * 0.08).rem_euclid(std::f32::consts::TAU)
        } else {
            (position[1] - prev[1]).atan2(position[0] - prev[0])
        };
        let spacing = if self.weapon == 3 { 1.5 } else { 0.35 };
        let trail = std::array::from_fn(|i| {
            let a = age - spacing * (i + 1) as f32;
            (a >= 0.).then(|| pos(a))
        });
        Some(Projectile {
            predicted: false,
            owner: self.owner,
            weapon: self.weapon,
            position,
            angle,
            trail,
        })
    }
}
pub struct Projectile {
    pub owner: Option<i32>,
    pub predicted: bool,
    pub weapon: i32,
    pub position: [f32; 2],
    pub angle: f32,
    pub trail: [Option<[f32; 2]>; 6],
}
#[derive(Clone, Copy)]
pub(crate) struct WeaponCue {
    pub tick: i32,
    pub sound: i32,
    pub effect: Option<i32>,
    pub position: [f32; 2],
}
/// Recreated on each snapshot. Impacts are applied exactly once per replay
/// and never written back to the snapshot used for delta decoding.
#[derive(Default)]
pub(super) struct LocalWeapon {
    pub attack: Option<i32>,
    pub(super) dash: Option<ninja::Dash>,
    shots: Vec<Shot>,
    transits: Vec<(Shot, Shot)>,
    pub beam: Option<[[f32; 2]; 2]>,
    beam_style: (bool, f32),
    cooldown: i32,
    pub(super) hammer_hit: Option<i32>,
    pub(super) previous_input: Option<Input>,
    queued_weapon: Option<i32>,
    pub(super) old_laser: bool,
    pub(super) skip_grenades: bool,
    pub(super) beam_tick: Option<i32>,
    beam_id: Option<i32>,
    laser: Option<Beam>,
    destination: Option<telegun::Destination>,
    hits: Vec<Hit>,
    pub(super) cues: Vec<WeaponCue>,
    ended: Vec<(Format, i32, i32)>,
}
impl LocalWeapon {
    pub fn from_snapshot(weapon: i32, attack: i32, tune: &Tuning) -> Self {
        let mut state = Self::default();
        if (0..=5).contains(&weapon) && attack > 0 {
            state.cooldown = attack.saturating_add(delay(tune, weapon));
        }
        state
    }
    pub(super) fn hit_delay(&mut self, tick: i32, tune: &Tuning) {
        self.hammer_hit = Some(tick);
        self.cooldown = tick.saturating_add(((tune.0[44] * 0.05) as i32).max(1));
    }
    pub fn fire(
        &mut self,
        body: &Body,
        input: Input,
        previous: i32,
        tune: &Tuning,
        map: &Map,
        peers: &[Peer],
    ) {
        let weapon = body.weapon;
        let tick = body.tick;
        if !(0..=5).contains(&weapon)
            || (weapon == 5 && body.flags & (1 << 19) == 0)
            || tick < self.cooldown
            || input.chatting
            || (weapon != 5 && input.wanted_weapon != 0 && input.wanted_weapon != weapon + 1)
            || body.filter_input(Input { fire: 1, ..input }).fire == 0
        {
            return;
        }
        // Fire is a wrapping transition counter. A press and a release
        // can arrive together in one tick, including across 63 -> 0.
        let transitions = input.fire.wrapping_sub(previous) & 63;
        let pressed = transitions > (previous & 1);
        let automatic = body.just_thawed
            || matches!(weapon, 2..=4)
            || (weapon == 1 && body.flags & JETPACK != 0);
        if !(pressed || automatic && input.fire & 1 != 0) {
            return;
        }
        let [dx, dy] = input.target.map(|v| v as f32);
        let length = dx.hypot(dy);
        let dir = if length > 0. {
            [dx / length, dy / length]
        } else {
            [0., -1.]
        };
        if let Some(sound) = match weapon {
            0 if body.flags & NO_HAMMER == 0 => Some(3),
            2 => Some(1),
            3 if !self.skip_grenades => Some(2),
            4 => Some(8),
            5 => Some(5),
            _ => None,
        } {
            self.cues.push(WeaponCue {
                tick,
                sound,
                effect: None,
                position: [body.x, body.y],
            });
        }
        self.attack = Some(tick);
        self.cooldown = tick.saturating_add(delay(tune, weapon));
        match weapon {
            0 => {
                let muzzle = [body.x + 21. * dir[0], body.y + 21. * dir[1]];
                let first = self.hits.len();
                if hammer(body.peer(), muzzle, peers, tune.0[36], &mut self.hits) {
                    for hit in &self.hits[first..] {
                        if let Some(position) = hit.hammer_point(muzzle, peers) {
                            self.cues.push(WeaponCue {
                                tick,
                                sound: 4,
                                effect: Some(16),
                                position,
                            });
                        }
                    }
                    self.hit_delay(tick, tune);
                }
            }
            5 => {
                self.dash = Some(ninja::Dash {
                    attack: tick,
                    hit: 0,
                    dir,
                    speed: body.vx.hypot(body.vy).min(6000.),
                })
            }
            3 if self.skip_grenades => {}
            1 if body.flags & JETPACK != 0 && body.flags & (1 << 11) == 0 => {}
            1 | 3 => self.shots.push(Shot {
                owner: Some(body.id),
                origin: [body.x + 21. * dir[0], body.y + 21. * dir[1]],
                velocity: dir,
                weapon,
                born: tick,
                start: tick,
                switch: 0,
                zone: Some(body.zone(map)),
                network: None,
            }),
            2 | 4 => {
                let mut laser = Beam::new([body.x, body.y], dir, weapon == 2, body.zone(map), tune);
                let world = Trace {
                    map,
                    owner: body.peer(),
                    peers,
                    tune,
                    old_laser: self.old_laser,
                };
                let segment = laser.cast(&world, tick, &mut self.hits);
                if let Some(dest) = laser.destination.take() {
                    self.destination = Some(dest);
                }
                if laser.bounced(tick) {
                    self.cues.push(WeaponCue {
                        tick,
                        sound: 9,
                        effect: None,
                        position: segment[1],
                    });
                }
                self.beam = Some(segment);
                self.beam_tick = Some(tick);
                self.beam_style = (laser.shotgun, tune.0[27]);
                self.beam_id = None;
                self.laser = laser.alive().then_some(laser);
            }
            _ => {}
        }
    }
    pub fn advance(
        &mut self,
        map: &Map,
        live: &Tuning,
        live_zone: u8,
        shooter: Peer,
        peers: &[Peer],
        tick: i32,
    ) {
        if let Some(laser) = &mut self.laser {
            let tune = laser.tuning(map, live, live_zone);
            if laser.due(tick, tune) {
                let world = Trace {
                    map,
                    owner: shooter,
                    peers,
                    tune,
                    old_laser: self.old_laser,
                };
                let segment = laser.cast(&world, tick, &mut self.hits);
                if let Some(dest) = laser.destination.take() {
                    self.destination = Some(dest);
                }
                if laser.bounced(tick) {
                    self.cues.push(WeaponCue {
                        tick,
                        sound: 9,
                        effect: None,
                        position: segment[1],
                    });
                }
                self.beam = Some(segment);
                self.beam_tick = Some(tick);
                self.beam_style = (laser.shotgun, tune.0[27]);
                if !laser.alive() {
                    self.laser = None;
                }
            }
        }
        self.shots.retain_mut(|shot| {
            if tick <= shot.start {
                return true;
            }
            let tune = shot.tuning(map, live, live_zone);
            let lifetime = if shot.weapon == 1 {
                tune.0[18]
            } else {
                tune.0[25]
            };
            let expired = tick.saturating_sub(shot.born) as f32 > lifetime * 50.;
            let from = shot.position(tune, (tick - shot.start - 1) as f32);
            let to = shot.position(tune, (tick - shot.start) as f32);
            let obstacle = wall(map, from, to);
            let end = obstacle.map_or(to, |(pos, _)| pos);
            let player = intersect(shooter, peers, from, end, 34., false, NO_GRENADE);
            if !expired && obstacle.is_none() && player.is_none() {
                // CProjectile::Tick calls GetIndex(PrevPos, CurPos) after
                // collision. Its first sample truncates the coordinates.
                if let Some(exit) =
                    weapon_portal(map, from.map(f32::trunc)).and_then(|n| map.exits.get(&(n, 27)))
                {
                    let Some(&dest) = exit.as_ref() else {
                        // Only the server knows which random exit was used.
                        if let Some((format, id)) = shot.network {
                            self.ended.push((format, id, tick));
                        }
                        return false;
                    };
                    let before = *shot;
                    shot.zone
                        .get_or_insert_with(|| map.zone(before.origin[0], before.origin[1]));
                    shot.start = tick;
                    shot.origin = dest;
                    self.transits.push((before, *shot));
                }
                return true;
            }
            if let Some(dest) = telegun::impact(
                map,
                shooter,
                shot.weapon,
                obstacle,
                to,
                player.map(|(peer, _)| peer),
            ) {
                self.destination = Some(dest);
            }
            if shot.weapon == 3 {
                let zone = map.zone(shooter.pos[0], shooter.pos[1]);
                let owner_tune = if zone == live_zone {
                    live
                } else {
                    map.zone_tuning(zone)
                };
                let position = player.map_or(end, |(_, pos)| pos);
                self.cues.push(WeaponCue {
                    tick,
                    sound: 6,
                    effect: Some(14),
                    position,
                });
                explosion(shooter, position, peers, owner_tune.0[35], &mut self.hits);
            }
            if let Some((format, id)) = shot.network {
                self.ended.push((format, id, tick));
            }
            false
        });
    }
    pub(super) fn teleport(&mut self, body: &mut Body) {
        if let Some(dest) = self.destination.take() {
            dest.apply(body);
        }
    }
    pub(super) fn apply(
        &mut self,
        bodies: &mut [Body],
        map: &Map,
        switches: &Switches,
        owner: i32,
        contacts: &mut Contacts,
    ) {
        for hit in self.hits.drain(..) {
            let id = hit.apply(bodies, map, switches);
            contacts.hit(owner, id, false);
        }
    }
    fn network_leg(&self, key: (Format, i32), original: Shot, time: f64) -> Option<Shot> {
        if self
            .ended
            .iter()
            .any(|&(f, id, tick)| (f, id) == key && time >= f64::from(tick))
        {
            return None;
        }
        Some(
            self.transits
                .iter()
                .rev()
                .find_map(|&(_, leg)| {
                    (leg.network == Some(key) && time >= f64::from(leg.start)).then_some(leg)
                })
                .unwrap_or(original),
        )
    }
    fn local_leg(&self, shot: Shot, time: f64) -> Shot {
        if time < f64::from(shot.start) {
            for &(before, after) in &self.transits {
                if before.network.is_none()
                    && before.born == shot.born
                    && time < f64::from(after.start)
                {
                    return before;
                }
            }
        }
        shot
    }
    pub(super) fn replaced_beam(&self, id: i32) -> bool {
        self.beam_id == Some(id) && self.beam_tick.is_some()
    }
    // A snapshot gives us the current weapon and last shot, but omits the
    // pending switch. Recover wheel presses still waiting for the reload.
    pub(super) fn seed_local(
        &mut self,
        body: &mut Body,
        attack: i32,
        inputs: &std::collections::VecDeque<(i32, Input)>,
    ) {
        let base = body.tick;
        if base >= self.cooldown {
            self.previous_input = inputs
                .iter()
                .rev()
                .find(|(t, _)| *t <= base)
                .map(|(_, i)| *i);
            return;
        }
        let start = inputs.partition_point(|(tick, _)| *tick <= attack);
        for &(tick, input) in inputs
            .iter()
            .skip(start.saturating_sub(1))
            .take_while(|(tick, _)| *tick <= base)
        {
            if tick > attack {
                self.select(body, input);
            }
            self.previous_input = Some(input);
        }
    }
    pub(super) fn select(&mut self, body: &mut Body, input: Input) {
        let owns = |w: i32| (0..6).contains(&w) && body.flags & (1 << (14 + w)) != 0;
        self.queued_weapon = self.queued_weapon.filter(|&w| owns(w));
        if body.weapon == 5 || owns(5) || input.chatting || !(0..5).any(owns) {
            return;
        }
        let mut wanted = self.queued_weapon.unwrap_or(body.weapon.clamp(0, 5));
        // The wire carries six-bit edge counters. Odd increments are presses.
        // On the first relayed packet the previous wheel position is unknown.
        if let Some(old) = self.previous_input {
            for (prev, now, step) in [
                (old.next_weapon, input.next_weapon, 1),
                (old.prev_weapon, input.prev_weapon, -1),
            ] {
                let presses = ((now.wrapping_sub(prev) & 63) + 1 - (prev & 1)) / 2;
                for _ in 0..presses {
                    for _ in 0..6 {
                        wanted = (wanted + step).rem_euclid(6);
                        if owns(wanted) {
                            break;
                        }
                    }
                }
            }
        }
        if input.wanted_weapon != 0 {
            wanted = input.wanted_weapon.saturating_sub(1);
        }
        if wanted != body.weapon && owns(wanted) {
            self.queued_weapon = Some(wanted);
        }
        if body.tick >= self.cooldown
            && let Some(next) = self.queued_weapon.take()
        {
            body.weapon = next;
        }
    }
}

fn network_shots(s: &crate::snapshot::Snapshot) -> impl Iterator<Item = (i32, &[i32], Format)> {
    let extended = s
        .extended(DDNET_PROJECTILE)
        .map(|(id, v)| (id, v, Format::Extended));
    let legacy = s
        .extended(DDRACE_PROJECTILE)
        .map(|(id, v)| (id, v, Format::Legacy));
    let vanilla = s.objects(2).map(|(id, v)| (id, v, Format::Vanilla));
    extended.chain(legacy).chain(vanilla)
}
fn tracked_shots(s: &crate::snapshot::Snapshot) -> impl Iterator<Item = (i32, Format, Shot)> {
    network_shots(s).filter_map(|(id, v, format)| {
        let flags = match format {
            Format::Extended => *v.get(9)? & 15,
            _ => (*v.get(3)? >> 10) & 15,
        };
        if !matches!((*v.get(4)?, flags), (3, 4) | (1, 0)) {
            return None;
        }
        let shot = Shot::unpack(v, format, 0)?;
        shot.owner?;
        ((0..=s.tick).contains(&shot.start)).then_some((id, format, shot))
    })
}

/// Index network entities once per snapshot, even with many players.
#[derive(Default)]
pub(super) struct InFlight<'a> {
    shots: BTreeMap<i32, Vec<Shot>>,
    beams: BTreeMap<i32, (i32, &'a [i32])>,
    history: Option<&'a FlightHistory>,
}
impl<'a> InFlight<'a> {
    pub fn read(
        s: &'a crate::snapshot::Snapshot,
        grenades: bool,
        history: &'a FlightHistory,
    ) -> Self {
        use crate::snapshot::DDNET_LASER;
        let mut result = Self {
            history: Some(history),
            ..Self::default()
        };
        if grenades {
            for (id, format, mut shot) in tracked_shots(s) {
                history.restore(&mut shot, format, id);
                let Some(owner) = shot.owner else { continue };
                let shots = result.shots.entry(owner).or_default();
                if shots.len() < 32 {
                    shot.network = Some((format, id));
                    shots.push(shot);
                }
            }
        }
        for (id, v) in s.extended(DDNET_LASER) {
            let &[_, _, _, _, eval, owner, kind, ..] = v else {
                continue;
            };
            if !(0..128).contains(&owner)
                || !(0..=s.tick).contains(&eval)
                || !matches!(kind, 0 | 1)
                || v.get(9).is_some_and(|f| f & 1 != 0)
            {
                continue;
            }
            if result
                .beams
                .get(&owner)
                .is_none_or(|(_, old)| old[4] < eval)
            {
                result.beams.insert(owner, (id, v));
            }
        }
        result
    }
    pub fn owners(&self) -> impl Iterator<Item = i32> + '_ {
        self.shots.keys().chain(self.beams.keys()).copied()
    }
    pub fn seed(
        &mut self,
        weapon: &mut LocalWeapon,
        owner: Peer,
        map: &Map,
        tune: &Tuning,
        live_zone: u8,
        switches: &Switches,
    ) {
        if let Some(mut shots) = self.shots.remove(&owner.id) {
            shots.retain(|shot| {
                shot.switch <= 0
                    || u8::try_from(shot.switch).is_ok_and(|n| switches.active(owner.team, n))
            });
            weapon.shots = shots;
        }
        if let Some((id, v)) = self.beams.remove(&owner.id) {
            let path = self.history.and_then(|h| h.beam(id, v));
            let [x, y] = path.map_or([v[2], v[3]], |p| p.origin);
            let zone = map.zone(x as f32, y as f32);
            let tune = if zone == live_zone {
                tune
            } else {
                map.zone_tuning(zone)
            };
            if let Some(beam) = Beam::from_snapshot(v, map, tune, zone, path) {
                weapon.laser = Some(beam);
                weapon.beam_id = Some(id);
            }
        }
    }
}
fn delay(tune: &Tuning, weapon: i32) -> i32 {
    ((tune.0[38 + weapon as usize] * 0.05) as i32).max(1)
}
impl Shot {
    fn tuning<'a>(&self, map: &'a Map, live: &'a Tuning, live_zone: u8) -> &'a Tuning {
        let zone = self
            .zone
            .unwrap_or_else(|| map.zone(self.origin[0], self.origin[1]));
        if zone == live_zone {
            live
        } else {
            map.zone_tuning(zone)
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct BeamFrame {
    pub segment: [[f32; 2]; 2],
    pub shotgun: bool,
    pub width: f32,
}
fn beam_width(age: f64, delay_ms: f32) -> f32 {
    if delay_ms <= 0. {
        return if age <= 0. { 1. } else { 0. };
    }
    1. - (age as f32 * 20. / delay_ms).clamp(0., 1.)
}
impl Client {
    pub fn laser_width(&self, from: [f32; 2], age: f64) -> f32 {
        let tuning = self
            .map
            .as_ref()
            .and_then(|map| {
                let zone = map.zone(from[0], from[1]);
                (zone != self.tuning_zone().unwrap_or(0)).then(|| map.zone_tuning(zone))
            })
            .unwrap_or(&self.tuning);
        beam_width(age, tuning.0[27])
    }
    pub fn predicted_laser(&self, now: Instant) -> Option<BeamFrame> {
        let tick = self.weapon_tick(now)?;
        let weapon = &self.prediction()?.weapon;
        let age = tick - f64::from(weapon.beam_tick?);
        let (shotgun, delay) = weapon.beam_style;
        let width = beam_width(age, delay);
        (width > 0.).then_some(BeamFrame {
            segment: weapon.beam?,
            shotgun,
            width,
        })
    }
    pub fn render_projectiles(&self, now: Instant) -> impl Iterator<Item = Projectile> {
        let tick = self.render_tick(now);
        let extra = self
            .weapon_tick(now)
            .and_then(|time| Some((time, self.prediction()?, self.map.as_ref()?)));
        let predicted = extra.into_iter().flat_map(move |(time, world, map)| {
            world
                .weapon
                .shots
                .iter()
                .filter(|shot| shot.network.is_none())
                .filter_map(move |shot| {
                    let shot = world.weapon.local_leg(*shot, time);
                    let mut p = shot.sample(
                        shot.tuning(map, &self.tuning, world.live_zone()),
                        time.max(f64::from(shot.start)),
                    )?;
                    p.predicted = true;
                    Some(p)
                })
        });
        let options = self.prediction_options();
        let ahead = (|| {
            let s = self.snapshot()?;
            if self.playback().is_some()
                || !options.antiping()
                || options.cl_antiping_grenade == 0
                || s.spectating()
                || s.spectator_view().is_some()
                || s.get(6, 0).is_some_and(|g| g[1] & 5 != 0)
            {
                return None;
            }
            s.get(crate::snapshot::CHARACTER, s.local_id()?)?;
            let steps = (self.last_input_tick()? - s.tick).clamp(0, super::MAX_PREDICTION_TICKS);
            if steps == 0 {
                return None;
            }
            let end = s.tick + options.peer_ticks(steps);
            let f = self.input_fraction(now)?;
            Some(f64::from(end - 1) + f)
        })();
        self.shots(tick, ahead, true).chain(predicted)
    }
    pub(crate) fn shots(
        &self,
        tick: f64,
        ahead: Option<f64>,
        render: bool,
    ) -> impl Iterator<Item = Projectile> {
        self.snapshot().into_iter().flat_map(move |s| {
            let switches: BTreeMap<_, _> = s
                .extended(ENTITY_EX)
                .filter_map(|(id, v)| Some((id, *v.first()?)))
                .collect();
            let vanilla = s.objects(2).map(|(id, v)| (id, v, Format::Vanilla));
            let legacy = s
                .extended(DDRACE_PROJECTILE)
                .map(|(id, v)| (id, v, Format::Legacy));
            let extended = s
                .extended(DDNET_PROJECTILE)
                .map(|(id, v)| (id, v, Format::Extended));
            vanilla
                .chain(legacy)
                .chain(extended)
                .filter_map(move |(id, v, format)| {
                    let shot =
                        Shot::unpack(v, format, switches.get(&id).copied().unwrap_or_default())?;
                    if shot.switch > 0 && !self.switch_active(shot.switch) {
                        let explosive = if format == Format::Extended {
                            v[9] & 4 != 0
                        } else {
                            v[3] >= 0 && v[3] & 512 != 0 && v[3] & (1 << 12) != 0
                        };
                        if !render
                            || !self.super_mode()
                                && s.tick.rem_euclid(50) % (if explosive { 6 } else { 20 }) < 2
                        {
                            return None;
                        }
                    }
                    let ahead =
                        ahead.filter(|_| !shot.owner.is_some_and(|owner| self.other_team(owner)));
                    let time = ahead.unwrap_or(tick);
                    let shot = if let Some(world) = self.prediction()
                        && ahead.is_some()
                    {
                        if shot.weapon == 2 && shot.owner.is_none() {
                            world.ricochets.leg((format, id), shot, time)?
                        } else if let Some(weapon) = world.weapon_for(shot.owner) {
                            weapon.network_leg((format, id), shot, time)?
                        } else {
                            shot
                        }
                    } else {
                        shot
                    };
                    let tune = match (&self.map, self.prediction()) {
                        (Some(map), Some(world)) => {
                            shot.tuning(map, &self.tuning, world.live_zone())
                        }
                        _ => &self.tuning,
                    };
                    shot.sample(tune, time)
                })
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn laser_width_uses_local_bounce_delay() {
        assert_eq!(beam_width(-0.5, 150.), 1.);
        assert_eq!(beam_width(3.75, 150.), 0.5);
        assert_eq!(beam_width(7.5, 150.), 0.);
        assert_eq!(beam_width(7.5, 300.), 0.5);
        assert_eq!(beam_width(1., 0.), 0.);
        assert_eq!(beam_width(0., 0.), 1.);
    }
    #[test]
    fn wheel_wrap_and_queued_switch_survive_snapshot() {
        let mut b = Body::read(&[0; 22]);
        b.flags = 0b1011 << 14;
        b.weapon = 1;
        b.tick = 104;
        let old = Input {
            next_weapon: 62,
            ..Default::default()
        };
        let scroll = Input::default();
        let history = [
            (100, old),
            (101, scroll),
            (104, scroll),
            (
                106,
                Input {
                    prev_weapon: 2,
                    ..scroll
                },
            ),
        ]
        .into();
        let mut w = LocalWeapon::from_snapshot(1, 100, &Tuning::default());
        w.seed_local(&mut b, 100, &history);
        assert_eq!(b.weapon, 1);
        assert_eq!(w.queued_weapon, Some(3));
        b.tick = w.cooldown;
        w.select(&mut b, scroll);
        assert_eq!(b.weapon, 3);
        let back = Input {
            prev_weapon: 2,
            ..scroll
        };
        w.select(&mut b, back);
        assert_eq!(b.weapon, 1);
        w.previous_input = Some(back);
        w.select(&mut b, back);
        assert_eq!(b.weapon, 1);
        w.select(
            &mut b,
            Input {
                next_weapon: 2,
                wanted_weapon: 1,
                ..back
            },
        );
        assert_eq!(b.weapon, 0);
        w.select(
            &mut b,
            Input {
                wanted_weapon: 3,
                ..back
            },
        );
        assert_eq!(b.weapon, 0);
        w.queued_weapon = Some(3);
        b.flags &= !(1 << 17);
        w.select(&mut b, back);
        assert_eq!(w.queued_weapon, None);
        assert_eq!(b.weapon, 0);
    }
    #[test]
    fn local_counter_wrap_reload_freeze_and_wall() {
        let mut map = Map {
            width: 24,
            height: 8,
            tiles: vec![0; 192],
            ..Default::default()
        };
        map.tiles[2 * 24 + 3] = 1;
        let mut ch = [0; 22];
        ch[1] = 48;
        ch[2] = 80;
        ch[19] = 1;
        let mut b = Body::read(&ch);
        let tune = Tuning::default();
        let mut w = LocalWeapon::from_snapshot(ch[19], ch[21], &tune);
        let mut input = Input {
            fire: 0,
            target: [100, 0],
            ..Default::default()
        };
        b.tick = 100;
        w.fire(&b, input, 63, &tune, &map, &[]);
        assert!(w.shots.is_empty());
        w.fire(&b, input, 62, &tune, &map, &[]);
        assert_eq!(w.shots.len(), 1);
        assert_eq!(w.shots[0].origin, [69., 80.]);
        assert_eq!(w.cooldown, 106);
        b.tick = 101;
        w.advance(&map, &tune, 0, b.peer(), &[], 101);
        assert!(w.shots.is_empty());
        input.fire = 1;
        w.fire(&b, input, 0, &tune, &map, &[]);
        assert_eq!(w.attack, Some(100));
        b.tick = 107;
        b.freeze_end = 111;
        w.fire(&b, input, 0, &tune, &map, &[]);
        assert!(w.shots.is_empty());
        b.tick = 112;
        b.weapon = 4;
        w.fire(&b, input, 1, &tune, &map, &[]);
        let [a, z] = w.beam.unwrap();
        assert_eq!(a, [48., 80.]);
        assert!((94.5..95.5).contains(&z[0]) && z[1] == 80.);
        map.tiles.fill(0);
        let friend = Peer {
            id: 1,
            pos: [225., 80.],
            ..Default::default()
        };
        let other = Peer {
            id: 2,
            pos: [115., 80.],
            team: 1,
            ..Default::default()
        };
        b.tick = 160;
        w.fire(&b, input, 1, &tune, &map, &[friend, other]);
        assert_eq!(w.beam.unwrap()[1], friend.pos);
        b.tick = 211;
        b.weapon = 3;
        w.fire(&b, input, 1, &tune, &map, &[]);
        assert_eq!(w.cooldown, 236);
        assert_eq!(w.shots[0].weapon, 3);
    }
    #[test]
    fn portal_fuse_trail_and_uncertain_exit() {
        let mut map = Map {
            width: 32,
            height: 8,
            tiles: vec![0; 256],
            tele: vec![[0; 2]; 256],
            ..Default::default()
        };
        let mut tune = Tuning::default();
        tune.0[25] = 0.04;
        tune.0[24] = 1000.;
        let owner = Peer {
            pos: [48., 80.],
            ..Default::default()
        };
        let key = (Format::Extended, 7);
        let mut shot =
            Shot::unpack(&[8000, 8000, 1000000, 0, 3, 10, 0, 0, 0, 20], key.0, 0).unwrap();
        shot.network = Some(key);
        map.tele[66] = [1, 14];
        map.tele[80] = [1, 27];
        map.index_exits();
        let mut w = LocalWeapon::default();
        w.shots.push(shot);
        for tick in 11..=13 {
            w.advance(&map, &tune, 0, owner, &[], tick);
        }
        let before = w.network_leg(key, shot, 10.9).unwrap();
        let exit = w.network_leg(key, shot, 11.).unwrap();
        assert_eq!(before.origin, [80., 80.]);
        assert_eq!(exit.origin, [528., 80.]);
        assert_eq!(exit.sample(&tune, 11.).unwrap().trail, [None; 6]);
        assert!(w.network_leg(key, shot, 13.).is_none());
        assert_eq!(w.cues.len(), 1);
        assert_eq!(w.cues[0].tick, 13);
        assert!((w.cues[0].position[0] - 568.).abs() < 0.01);
        map.tele[81] = [1, 27];
        map.index_exits();
        let mut w = LocalWeapon::default();
        w.shots.push(shot);
        w.advance(&map, &tune, 0, owner, &[], 11);
        assert!(w.network_leg(key, shot, 11.).is_none());
        assert!(w.cues.is_empty() && w.hits.is_empty());
    }

    #[test]
    fn projectile_formats_and_half_tick() {
        let tune = Tuning::default();
        for (f, data) in [
            (Format::Vanilla, vec![12, 35, 100, 0, 1, 5]),
            (Format::Vanilla, vec![1200, 3500, -1570796, 512, 1, 5]),
            (Format::Legacy, vec![1200, 3500, -1570796, 0, 1, 5]),
            (
                Format::Extended,
                vec![1200, 3500, 1000000, 0, 1, 5, -1, 0, 0, 0],
            ),
            (
                Format::Extended,
                vec![1200, 3500, 1000, 0, 1, 5, 1, 0, 0, 16],
            ),
        ] {
            let shot = Shot::unpack(&data, f, 0).unwrap();
            assert!(shot.sample(&tune, 4.99).is_none());
            let frame = shot.sample(&tune, 5.5).unwrap();
            assert!((frame.position[0] - 34.).abs() < 0.001);
            assert!((frame.position[1] - 35.0605).abs() < 0.001);
            assert_eq!(frame.trail.iter().flatten().count(), 1);
        }
        assert!(Shot::unpack(&[0; 5], Format::Legacy, 0).is_none());
        assert!(Shot::unpack(&[0, 0, 10, 10, 1, 5], Format::Extended, 0).is_none());
    }
}
