use super::*;
use crate::snapshot::{CHARACTER, DDNET_CHARACTER, GAME_INFO_EX, Snapshot};
use std::collections::VecDeque;

#[derive(Clone, Copy, Default)]
pub(super) struct Peer {
    pub id: i32,
    pub team: i32,
    pub flags: i32,
    pub pos: [f32; 2],
    pub hooked: i32,
}
impl Peer {
    pub(super) fn interacts(self, other: Self) -> bool {
        self.id != other.id
            && ((self.flags | other.flags) & SUPER != 0
                || (self.team == other.team && (self.flags | other.flags) & SOLO == 0))
    }
    fn collides(self, other: Self, tune: &Tuning) -> bool {
        self.interacts(other)
            && ((self.flags | other.flags) & SUPER != 0
                || (tune.0[31] != 0. && (self.flags | other.flags) & NO_COLLISION == 0))
    }
    pub(super) fn hookable(self, other: Self, tune: &Tuning) -> bool {
        self.interacts(other)
            && ((self.flags | other.flags) & SUPER != 0
                || (tune.0[32] != 0. && self.flags & NO_HOOK == 0))
    }
    // First tee along the unobstructed part of the flying hook.
    pub(super) fn intercept(
        self,
        peers: &[Peer],
        tune: &Tuning,
        start: [f32; 2],
        end: [f32; 2],
    ) -> Option<Peer> {
        let dx = end[0] - start[0];
        let dy = end[1] - start[1];
        let len2 = dx * dx + dy * dy;
        if len2 == 0. {
            return None;
        }
        let mut closest = f32::INFINITY;
        let mut found = None;
        for &peer in peers {
            if !self.hookable(peer, tune) {
                continue;
            }
            let x = peer.pos[0] - start[0];
            let y = peer.pos[1] - start[1];
            let t = ((x * dx + y * dy) / len2).clamp(0., 1.);
            let dist = x * x + y * y;
            if (x - t * dx).hypot(y - t * dy) < 30. && dist < closest {
                closest = dist;
                found = Some(peer);
            }
        }
        found
    }
}

fn saturated(v: f32, change: f32, limit: f32) -> f32 {
    if change < 0. {
        (v + change).max((-limit).min(v))
    } else {
        (v + change).min(limit.max(v))
    }
}

impl Body {
    fn frozen_for_contact(&self) -> bool {
        self.freeze_end < 0 || self.freeze_end > self.tick
    }
    pub(super) fn peer(&self) -> Peer {
        Peer {
            id: self.id,
            team: self.team,
            flags: self.flags,
            pos: [self.x, self.y],
            hooked: self.hook.player,
        }
    }
    pub(super) fn forces(&mut self, peers: &[Peer], tune: &Tuning) {
        self.interactions(peers, tune, None);
    }
    fn interactions(
        &mut self,
        peers: &[Peer],
        tune: &Tuning,
        mut contacts: Option<&mut Contacts>,
    ) -> Option<(usize, [f32; 2])> {
        let me = self.peer();
        let mut pull = None;
        for (index, &other) in peers.iter().enumerate() {
            if !me.interacts(other) {
                continue;
            }
            let dx = self.x - other.pos[0];
            let dy = self.y - other.pos[1];
            let dist = dx.hypot(dy);
            if dist == 0. {
                continue;
            }
            let (dx, dy) = (dx / dist, dy / dist);
            if dist < 35. && me.collides(other, tune) {
                if let Some(state) = contacts.as_deref_mut()
                    && !self.frozen_for_contact()
                {
                    state.hit(me.id, other.id, true);
                }
                let speed = self.vx.hypot(self.vy);
                let scale = if speed > 0.0001 {
                    (1. - (dx * self.vx + dy * self.vy) / speed) * 0.5
                } else {
                    0.5
                };
                let push = (40.6 - dist) * scale * 0.75;
                self.vx = (self.vx + dx * push) * 0.85;
                self.vy = (self.vy + dy * push) * 0.85;
            }
            if dist > 42. && tune.0[8] > 0. {
                let drag = tune.0[10] * (dist / tune.0[8]);
                let limit = tune.0[11];
                if me.hooked == other.id && me.hookable(other, tune) {
                    self.vx = saturated(self.vx, -drag * dx * 0.25, limit);
                    self.vy = saturated(self.vy, -drag * dy * 0.25, limit);
                    pull = Some((index, [drag * dx * 1.5, drag * dy * 1.5]));
                }
                if contacts.is_none() && other.hooked == me.id && other.hookable(me, tune) {
                    self.vx = saturated(self.vx, -drag * dx * 1.5, limit);
                    self.vy = saturated(self.vy, -drag * dy * 1.5, limit);
                }
            }
        }
        pull
    }
    pub(super) fn collide_path(&mut self, from: Peer, peers: &[Peer], tune: &Tuning) {
        let (x, y) = (from.pos[0], from.pos[1]);
        let (dx, dy) = (self.x - x, self.y - y);
        let len = dx.hypot(dy);
        if len == 0. {
            return;
        }
        // Move() checks one-unit intervals along the segment, including
        // the endpoint only when the travel distance is an integer.
        let mut first = None;
        for &p in peers {
            if !from.collides(p, tune) {
                continue;
            }
            let (px, py) = (x - p.pos[0], y - p.pos[1]);
            let initial = px.hypot(py);
            if initial >= len + 28. {
                continue;
            }
            if initial < 28. {
                if (px + dx).hypot(py + dy) <= initial {
                    self.x = x;
                    self.y = y;
                }
                return;
            }
            for step in 1..=first.unwrap_or(len as usize) {
                let t = step as f32 / len;
                if (px + t * dx).hypot(py + t * dy) < 28. {
                    first = Some(step - 1);
                    break;
                }
            }
        }
        if let Some(last) = first {
            let t = last as f32 / len;
            self.x = x + dx * t;
            self.y = y + dy * t;
        }
    }
}

#[derive(Default)]
pub(crate) struct Prediction {
    pub(super) weapon: projectile::LocalWeapon,
    pub(crate) entities: entities::Entities,
    pub(super) ricochets: projectile::Ricochets,
    weapons_enabled: bool,
    peer_weapons: std::collections::BTreeMap<i32, projectile::LocalWeapon>,
    bodies: Vec<Body>,
    order: Vec<usize>,
    deferred: bool,
    previous: Vec<(i32, Pose)>,
    authoritative: Vec<(i32, Pose)>,
    peer_previous: Vec<(i32, Pose)>,
    peer_current: Vec<(i32, Pose)>,
    pub(super) contacts: Contacts,
    local: Option<i32>,
    partner: Option<i32>,
    peers: Vec<Peer>,
    switches: Switches,
    live_zone: u8,
}
fn jump_counts(
    jumps: i32,
    total: i32,
    jumped: i32,
    grounded: bool,
    endless: bool,
    extended: bool,
) -> (u8, u8) {
    let limit = jumps.abs();
    let shown = limit.min(10) as u8;
    if !extended {
        return (shown, shown);
    }
    let used = match jumps {
        -1 => i32::from(!grounded),
        1 => jumped & 2,
        _ if jumps > 1 => total + i32::from(!grounded),
        _ => total,
    };
    let minimum = i32::from(endless || jumped & 2 == 0);
    (
        ((limit - used).max(minimum).clamp(0, shown.into())) as u8,
        shown,
    )
}

impl Prediction {
    pub fn new(
        map: &Map,
        tune: &Tuning,
        s: &Snapshot,
        teams: &[i32; 128],
        inputs: &VecDeque<(i32, Input)>,
        preinputs: &PreInputs,
        options: PredictionOptions,
    ) -> Self {
        let mut result = Self {
            local: s.local_id(),
            partner: preinputs.partner_id(),
            contacts: Contacts::new(s, preinputs, options),
            switches: Switches::from_snapshot(s, map),
            ..Self::default()
        };
        let mut extensions = [&[][..]; 128];
        for (id, data) in s.extended(DDNET_CHARACTER) {
            if let Some(slot) = extensions.get_mut(id as usize) {
                *slot = data;
            }
        }
        if let Some(id) = result.local
            && let Some(data) = extensions.get(id as usize)
            && let Some(c) = s.get(CHARACTER, id)
        {
            result.live_zone = data
                .get(10)
                .and_then(|&v| u8::try_from(v).ok())
                .unwrap_or_else(|| map.zone(c[1] as f32, c[2] as f32));
        }
        result.weapons_enabled =
            options.antiping() && options.weapons && !inputs.is_empty() && result.local.is_some();
        let old_laser = s
            .extended(GAME_INFO_EX)
            .any(|(_, v)| v.get(2).is_some_and(|f| f & (1 << 11) != 0));
        let mut in_flight = if result.weapons_enabled {
            projectile::InFlight::read(s, options.cl_antiping_grenade != 0, &preinputs.flight)
        } else {
            Default::default()
        };
        let mut firing = [false; 128];
        if result.weapons_enabled && options.players() != 0 {
            for id in preinputs
                .owners()
                .chain(in_flight.owners())
                .chain(preinputs.ninja.dashes.keys().copied())
            {
                if let Some(slot) = firing.get_mut(id as usize) {
                    *slot = true;
                }
            }
        }
        for (id, c) in s.objects(CHARACTER) {
            let Some(&ext) = extensions.get(id as usize) else {
                continue;
            };
            let mut b = Body::read(c);
            b.id = id;
            b.team = teams[id as usize];
            let zone = ext
                .get(10)
                .and_then(|&v| u8::try_from(v).ok())
                .unwrap_or_else(|| map.zone(b.x, b.y));
            let tuning = if zone == result.live_zone {
                tune
            } else {
                map.zone_tuning(zone)
            };
            b.reckon(s.tick, c[0], map, tuning);
            b.load_race(ext, s.tick);
            if result.weapons_enabled && (Some(id) == result.local || firing[id as usize]) {
                let mut weapon = projectile::LocalWeapon::from_snapshot(b.weapon, c[21], tuning);
                if b.weapon == 0 && preinputs.hammer_hits.get(&id) == Some(&c[21]) {
                    weapon.hit_delay(c[21], tuning);
                }
                weapon.old_laser = old_laser;
                weapon.skip_grenades = options.cl_antiping_grenade == 0;
                if b.weapon == 5 && b.flags & (1 << 19) != 0 {
                    weapon.dash = preinputs
                        .ninja
                        .dashes
                        .get(&id)
                        .copied()
                        .filter(|d| d.attack == c[21]);
                }
                if Some(id) == result.local {
                    b.before_ninja = preinputs.ninja.last_weapon;
                    weapon.seed_local(&mut b, c[21], inputs);
                } else {
                    weapon.previous_input = preinputs.previous_input(id);
                }
                in_flight.seed(
                    &mut weapon,
                    b.peer(),
                    map,
                    tune,
                    result.live_zone,
                    &result.switches,
                );
                if Some(id) == result.local {
                    result.weapon = weapon;
                } else {
                    result.peer_weapons.insert(id, weapon);
                }
            }
            if options.cl_predict_freeze == 0 {
                b.predict_freeze = false;
                b.freeze_end = 0;
                b.flags &= !LIVE_FREEZE;
            }
            result.bodies.push(b);
        }
        result.order = (0..result.bodies.len()).collect();
        result.order.sort_by_key(|&i| {
            extensions[result.bodies[i].id as usize]
                .get(4)
                .copied()
                .unwrap_or_default()
        });
        result.deferred = s
            .extended(GAME_INFO_EX)
            .any(|(_, v)| v.len() >= 3 && v[1] >= 8 && v[2] & 128 != 0);
        result.refresh();
        if options.enabled()
            && !s.spectating()
            && s.spectator_view().is_none()
            && result
                .local
                .is_some_and(|id| s.get(CHARACTER, id).is_some())
            && !s.get(6, 0).is_some_and(|g| g[1] & 5 != 0)
            && let Some(&(last, _)) = inputs.back()
        {
            let steps = last
                .saturating_sub(s.tick)
                .clamp(0, super::MAX_PREDICTION_TICKS);
            if steps > 0 && result.weapons_enabled {
                result.entities = entities::Entities::read(s, &result.bodies, options);
                if options.cl_antiping_grenade != 0 {
                    result.ricochets = projectile::Ricochets::read(s);
                }
                if options.cl_predict_freeze != 0 {
                    result.entities.lights = preinputs.lights.clone();
                }
            }
            let delay = options.peer_ticks(steps);
            result.authoritative = result.poses();
            for offset in 1..=steps {
                let tick = s.tick + offset;
                let Some(&(_, input)) = inputs.iter().rev().find(|(t, _)| *t <= tick) else {
                    continue;
                };
                if offset == steps {
                    result.previous = result.poses();
                }
                if delay < steps && offset == delay {
                    result.peer_previous = result.poses();
                }
                if options.cl_predict_freeze == 2
                    && tick >= s.tick + steps - 1 - (s.tick + steps) % 2
                    && let Some(local) = result
                        .bodies
                        .iter_mut()
                        .find(|b| Some(b.id) == result.local)
                {
                    local.move_in_freeze = true;
                }
                let local = result.local;
                result.simulate(map, tune, tick, |id| {
                    if Some(id) == local {
                        Some(input)
                    } else {
                        preinputs.get(tick, id)
                    }
                });
                if delay < steps && offset == delay {
                    result.peer_current = result.poses();
                }
            }
        }
        result
    }
    fn poses(&self) -> Vec<(i32, Pose)> {
        self.bodies
            .iter()
            .filter_map(|b| self.pose(b.id).map(|p| (b.id, p)))
            .collect()
    }
    pub fn interacts(&self, id: i32) -> bool {
        self.contacts.predicts(id)
    }
    pub fn authoritative(&self, id: i32) -> Option<Pose> {
        if self.authoritative.is_empty() {
            self.pose(id)
        } else {
            Self::find_pose(&self.authoritative, id)
        }
    }
    fn find_pose(list: &[(i32, Pose)], id: i32) -> Option<Pose> {
        list.iter().find(|(i, _)| *i == id).map(|&(_, p)| p)
    }
    pub fn hooked_player(&self, id: i32) -> Option<i32> {
        let b = self.bodies.iter().find(|b| b.id == id)?;
        (b.hook.state == ATTACHED && b.hook.player >= 0).then_some(b.hook.player)
    }
    pub fn linked_to_local(&self, id: i32) -> bool {
        let Some(local) = self.local else {
            return false;
        };
        if id == local {
            return self.hooked_player(local).is_some()
                || self.bodies.iter().any(|b| b.hook.player == local);
        }
        self.hooked_player(local) == Some(id) || self.hooked_player(id) == Some(local)
    }
    pub fn visual(&self, id: i32) -> Option<Pose> {
        if Some(id) != self.local && Some(id) != self.partner && !self.peer_current.is_empty() {
            Self::find_pose(&self.peer_current, id)
        } else {
            self.pose(id)
        }
    }
    // Keep storage in client-id order for collision lookups. Run character
    // ticks and movement in the separate strong/weak order sent by DDNet.
    fn simulate(
        &mut self,
        map: &Map,
        live: &Tuning,
        tick: i32,
        input: impl Fn(i32) -> Option<Input>,
    ) {
        let live_zone = self.live_zone;
        let tuning = |b: &Body| {
            let zone = b.zone(map);
            if zone == live_zone {
                live
            } else {
                map.zone_tuning(zone)
            }
        };
        // DDNet runs direct weapon input on the previous world tick,
        // advances projectiles, then simulates movement in strong/weak order.
        if self.weapons_enabled {
            for i in 0..self.bodies.len() {
                let b = &mut self.bodies[i];
                let local = Some(b.id) == self.local;
                let weapon = if local {
                    &mut self.weapon
                } else if let Some(state) = self.peer_weapons.get_mut(&b.id) {
                    state
                } else {
                    continue;
                };
                if let Some(control) = input(b.id) {
                    let before = weapon
                        .previous_input
                        .map_or(if local { 0 } else { control.fire & !1 }, |old| old.fire);
                    b.tick = tick - 1;
                    weapon.select(b, control);
                    weapon.fire(b, control, before, tuning(b), map, &self.peers);
                    weapon.previous_input = Some(control);
                }
                weapon.advance(map, live, live_zone, b.peer(), &self.peers, tick);
                let owner = b.id;
                weapon.apply(
                    &mut self.bodies,
                    map,
                    &self.switches,
                    owner,
                    &mut self.contacts,
                );
            }
        }
        self.ricochets
            .step(map, &self.switches, &mut self.bodies, live, live_zone, tick);
        self.entities
            .step(map, &self.switches, tick, &mut self.bodies, tuning);
        self.weapon.cues.append(&mut self.entities.pickup_cues);
        for slot in 0..self.order.len() {
            let i = self.order[slot];
            let b = &mut self.bodies[i];
            b.tick = tick;
            let tune = tuning(b);
            let controls = input(b.id);
            let previous = (b.direction, b.jumped & 1, b.hook.state, b.hook.player);
            let jumps_before = b.total;
            let nohook = b.prepare(map, tune, controls, &self.peers);
            let attached =
                b.hook.state == ATTACHED && (previous.2 != ATTACHED || previous.3 != b.hook.player);
            if self.local == Some(b.id) {
                let mut cue = |sound, effect| {
                    self.weapon.cues.push(WeaponCue {
                        tick,
                        sound,
                        effect,
                        position: [b.x, b.y],
                    })
                };
                if b.total > jumps_before {
                    cue(14, Some(crate::Effect::AIR_JUMP));
                } else if b.jumped & 1 != 0 && previous.1 == 0 {
                    cue(15, None);
                }
                if attached {
                    cue(if b.hook.player < 0 { 21 } else { 22 }, None);
                } else if nohook {
                    cue(23, None);
                }
            }
            // DDRaceTick still suppresses movement on this tick but calls
            // Unfreeze at one tick remaining, before HandleWeapons.
            if b.freeze_end > 0 && b.freeze_end == tick.saturating_add(1) {
                b.unfreeze();
            }
            if self.contacts.enabled {
                if attached && b.hook.player >= 0 && !b.frozen_for_contact() {
                    self.contacts.hit(b.id, b.hook.player, false);
                }
                if b.direction != previous.0
                    || b.jumped & 1 != previous.1
                    || (attached && b.hook.player == -1)
                {
                    self.contacts.reset(b.id);
                }
            }
            if !self.deferred {
                Self::resolve(
                    &mut self.bodies,
                    i,
                    &self.peers,
                    tune,
                    map,
                    &self.switches,
                    &mut self.contacts,
                );
                self.ninja_hits(i, map, tick);
                self.thaw_fire(i, map, tune, controls);
            }
        }
        if self.deferred {
            for slot in 0..self.order.len() {
                let i = self.order[slot];
                let tune = tuning(&self.bodies[i]);
                Self::resolve(
                    &mut self.bodies,
                    i,
                    &self.peers,
                    tune,
                    map,
                    &self.switches,
                    &mut self.contacts,
                );
                self.ninja_hits(i, map, tick);
                self.thaw_fire(i, map, tune, input(self.bodies[i].id));
            }
        }
        for &i in &self.order {
            let b = &mut self.bodies[i];
            let weapon = if Some(b.id) == self.local {
                Some(&mut self.weapon)
            } else {
                self.peer_weapons.get_mut(&b.id)
            };
            // DDRacePostCoreTick teleports before deferred movement. Do not
            // sweep other players or race tiles between the two positions.
            let dash = weapon.and_then(|w| {
                w.teleport(b);
                w.dash
            });
            b.move_body(
                map,
                tuning(b),
                input(b.id),
                &self.peers,
                &mut self.switches,
                dash,
            );
            self.peers[i] = b.peer();
        }
        self.switches.expire(tick);
    }
    fn thaw_fire(&mut self, i: usize, map: &Map, tune: &Tuning, control: Option<Input>) {
        let b = &mut self.bodies[i];
        if !b.just_thawed {
            return;
        }
        let owner = b.id;
        if self.weapons_enabled
            && let Some(input) = control.filter(|c| c.fire & 1 != 0)
        {
            let weapon = if self.local == Some(owner) {
                Some(&mut self.weapon)
            } else {
                self.peer_weapons.get_mut(&owner)
            };
            if let Some(w) = weapon {
                // No new press is needed. The reload and freeze checks in
                // fire still apply, including for the hammer and pistol.
                w.fire(b, input, input.fire, tune, map, &self.peers);
                w.apply(
                    &mut self.bodies,
                    map,
                    &self.switches,
                    owner,
                    &mut self.contacts,
                );
            }
        }
        self.bodies[i].just_thawed = false;
    }
    fn ninja_hits(&mut self, i: usize, map: &Map, tick: i32) {
        let b = &mut self.bodies[i];
        if !self.weapons_enabled || b.weapon != 5 {
            return;
        }
        b.expire_ninja();
        if b.weapon != 5 || b.flags & (1 << 19) == 0 {
            return;
        }
        let owner = b.peer();
        let local = Some(owner.id) == self.local;
        let weapon = if local {
            &mut self.weapon
        } else if let Some(w) = self.peer_weapons.get_mut(&owner.id) {
            w
        } else {
            return;
        };
        let Some(dash) = weapon.dash.as_mut() else {
            return;
        };
        if !(1..=9).contains(&tick.saturating_sub(dash.attack)) {
            return;
        }
        for target in &mut self.bodies {
            if dash.strike(owner, target, map, &self.switches) {
                self.contacts.hit(owner.id, target.id, false);
                if local {
                    weapon.cues.push(WeaponCue {
                        tick,
                        sound: 7,
                        effect: None,
                        position: [target.x, target.y],
                    });
                }
            }
        }
    }
    fn resolve(
        bodies: &mut [Body],
        i: usize,
        peers: &[Peer],
        tune: &Tuning,
        map: &Map,
        switches: &Switches,
        contacts: &mut Contacts,
    ) {
        if let Some((j, [dx, dy])) = bodies[i].interactions(peers, tune, Some(contacts)) {
            let hit = &mut bodies[j];
            hit.vx = saturated(hit.vx, dx, tune.0[11]);
            hit.vy = saturated(hit.vy, dy, tune.0[11]);
            hit.restrict(map, switches);
        }
    }
    pub fn weapon_cues(&self) -> &[WeaponCue] {
        &self.weapon.cues
    }
    pub fn local_weapons(&self) -> Option<(i32, u8)> {
        if !self.weapons_enabled || self.authoritative.is_empty() {
            return None;
        }
        let b = self.bodies.iter().find(|b| Some(b.id) == self.local)?;
        let owned = ((b.flags >> 14) & 63) as u8;
        (owned != 0 && (0..=5).contains(&b.weapon)).then_some((b.weapon, owned))
    }
    pub fn local_freeze(&self) -> Option<(i32, i32, i32)> {
        let b = self.bodies.iter().find(|b| Some(b.id) == self.local)?;
        (b.predict_freeze && !self.authoritative.is_empty()).then_some((
            b.freeze_start,
            b.freeze_end,
            b.tick,
        ))
    }
    pub fn predicted_attack(&self) -> Option<i32> {
        self.weapon
            .attack
            .or_else(|| self.weapon.dash.map(|d| d.attack))
    }
    pub(super) fn weapon_for(&self, owner: Option<i32>) -> Option<&projectile::LocalWeapon> {
        if self.local == owner {
            Some(&self.weapon)
        } else {
            self.peer_weapons.get(&owner?)
        }
    }
    pub fn beam_replaced(&self, id: i32) -> bool {
        self.weapon.replaced_beam(id)
    }
    pub(crate) fn live_zone(&self) -> u8 {
        self.live_zone
    }
    pub fn switch_active(&self, team: i32, n: u8) -> bool {
        self.switches.active(team, n)
    }
    fn refresh(&mut self) {
        self.peers.clear();
        self.peers.extend(self.bodies.iter().map(Body::peer));
    }
    pub fn previous(&self, id: i32) -> Option<Pose> {
        if Some(id) != self.local && Some(id) != self.partner && !self.peer_current.is_empty() {
            Self::find_pose(&self.peer_previous, id)
        } else {
            Self::find_pose(&self.previous, id)
        }
    }
    pub(crate) fn jumps(&self, id: i32, map: &Map, extended: bool) -> Option<(u8, u8)> {
        let body = self.bodies.iter().find(|b| b.id == id)?;
        let grounded =
            solid(map, body.x - 14., body.y + 19.) || solid(map, body.x + 14., body.y + 19.);
        Some(jump_counts(
            body.jumps,
            body.total,
            body.jumped,
            grounded,
            body.flags & ENDLESS_JUMP != 0,
            extended,
        ))
    }
    pub fn pose(&self, id: i32) -> Option<Pose> {
        let b = self.bodies.iter().find(|b| b.id == id)?;
        let mut pose = b.pose();
        if b.hook.state == ATTACHED
            && let Some(p) = self.peers.iter().find(|p| p.id == b.hook.player)
        {
            pose.hook = Some(p.pos);
        }
        Some(pose)
    }
    pub fn preview(
        &self,
        map: &Map,
        tune: &Tuning,
        id: i32,
        origin: [i32; 2],
        target: [i32; 2],
    ) -> Option<HookPath> {
        let me = self.peers.iter().find(|p| p.id == id)?;
        let zone = self.bodies.iter().find(|b| b.id == me.id)?.zone(map);
        let tuning = if zone == self.live_zone {
            tune
        } else {
            map.zone_tuning(zone)
        };
        tuning.hook_path(map, origin, target, *me, &self.peers)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn hud_jumps_distinguish_ground_air_and_endless() {
        let count = super::jump_counts;
        assert_eq!(count(2, 0, 0, true, false, true), (2, 2));
        assert_eq!(count(2, 0, 1, false, false, true), (1, 2));
        assert_eq!(count(2, 1, 3, false, false, true), (0, 2));
        assert_eq!(count(2, 1, 3, false, true, true), (1, 2));
        assert_eq!(count(-1, 0, 2, false, false, true), (0, 1));
        assert_eq!(count(1, 0, 0, false, false, true), (1, 1));
        assert_eq!(count(0, 0, 0, true, true, true), (0, 0));
        assert_eq!(count(50, 49, 2, false, false, false), (10, 10));
    }

    use super::*;
    #[test]
    fn two_players_in_both_hook_modes() {
        let mut map = Map {
            width: 32,
            height: 20,
            tiles: vec![0; 640],
            ..Default::default()
        };
        for (i, tile) in map.tiles.iter_mut().enumerate() {
            let (x, y) = (i % 32, i / 32);
            *tile = u8::from(x == 0 || x == 31 || y == 0 || y >= 17 || (x == 21 && y > 9));
        }
        let tune = Tuning::default();
        let mut world = Prediction::default();
        let mut counts = [0usize; 6];
        let mut failures = [0; 6];
        for line in include_str!("../../tests/fixtures/ddnet_pair_81a2cb137.txt").lines() {
            let row: Vec<i32> = line
                .split_ascii_whitespace()
                .map(|s| s.parse().unwrap())
                .collect();
            let case = row[0] as usize;
            assert_eq!(row[1] as usize, counts[case]);
            counts[case] += 1;
            if row[1] == 0 {
                world = Prediction {
                    deferred: case % 2 == 1,
                    order: vec![0, 1],
                    ..Default::default()
                };
                for id in 0..2 {
                    let mut start = [0; 22];
                    start[1] = 260 + 210 * id;
                    start[2] = 529;
                    start[8] = -1;
                    let mut b = Body::read(&start);
                    b.id = id;
                    world.bodies.push(b);
                }
                world.refresh();
            }
            world.simulate(&map, &tune, row[1], |id| {
                let i = 2 + 10 * id as usize;
                Some(Input {
                    direction: row[i],
                    jump: row[i + 1] != 0,
                    hook: row[i + 2] != 0,
                    target: [100 - 200 * id, 0],
                    ..Default::default()
                })
            });
            for (id, b) in world.bodies.iter().enumerate() {
                let i = 5 + 10 * id;
                let actual = [
                    b.x as i32,
                    b.y as i32,
                    (b.vx * 256.).round() as i32,
                    (b.vy * 256.).round() as i32,
                    b.jumped,
                    b.hook.state,
                    b.hook.player,
                ];
                if actual != row[i..i + 7] {
                    if failures[case] < 2 {
                        eprintln!(
                            "case {case} player {id} tick {}: {actual:?} expected {:?}",
                            row[1],
                            &row[i..i + 7]
                        );
                    }
                    failures[case] += 1;
                }
            }
        }
        assert_eq!(counts, [80; 6]);
        assert_eq!(failures, [0; 6]);
    }
}
