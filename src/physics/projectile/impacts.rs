//! Client prediction counterparts of CCharacter::FireWeapon, CLaser::DoBounce
//! and CGameWorld::CreateExplosion. Only the replay world is mutated.
use super::*;

pub(super) const NO_HAMMER: i32 = 1 << 6;
pub(super) const NO_SHOTGUN: i32 = 1 << 7;
pub(super) const NO_GRENADE: i32 = 1 << 8;
const NO_LASER: i32 = 1 << 9;

type Point = [f32; 2];
fn diff(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}
fn length([x, y]: Point) -> f32 {
    x.hypot(y)
}
fn unit(d: Point, fallback: Point) -> Point {
    let l = length(d);
    if l > 0. { d.map(|v| v / l) } else { fallback }
}

pub(super) struct Hit {
    id: i32,
    force: Point,
    unfreeze: bool,
    hammer: Option<f32>,
}
impl Hit {
    pub(super) fn hammer_point(&self, muzzle: Point, peers: &[Peer]) -> Option<Point> {
        let pos = peers.iter().find(|p| p.id == self.id)?.pos;
        let [x, y] = unit(diff(pos, muzzle), [0., 0.]);
        Some([pos[0] - 14. * x, pos[1] - 14. * y])
    }
    pub(super) fn apply(self, bodies: &mut [Body], map: &Map, switches: &Switches) -> i32 {
        if let Some(b) = bodies.iter_mut().find(|b| b.id == self.id) {
            let (vx, vy) = (b.vx, b.vy);
            b.vx += self.force[0];
            b.vy += self.force[1];
            b.restrict(map, switches);
            if let Some(strength) = self.hammer {
                b.vx = vx + (b.vx - vx) * strength;
                b.vy = vy + (b.vy - vy - 1.) * strength;
                b.restrict(map, switches);
            }
            if self.unfreeze {
                b.unfreeze();
            }
        }
        self.id
    }
}

pub(super) fn hammer(
    owner: Peer,
    muzzle: Point,
    peers: &[Peer],
    strength: f32,
    hits: &mut Vec<Hit>,
) -> bool {
    if owner.flags & NO_HAMMER != 0 {
        return false;
    }
    let before = hits.len();
    for &p in peers {
        if !owner.interacts(p) || length(diff(p.pos, muzzle)) >= 42. {
            continue;
        }
        let [x, y] = unit(diff(p.pos, owner.pos), [0., -1.]);
        let force = unit([x, y - 1.1], [0., -1.]).map(|v| v * 10.);
        hits.push(Hit {
            id: p.id,
            force,
            unfreeze: true,
            hammer: Some(strength),
        });
    }
    hits.len() != before
}
pub(in crate::physics) fn explosion_force(pos: Point, at: Point, strength: f32) -> Option<Point> {
    let d = diff(pos, at);
    let damage = strength * (1. - ((length(d) - 48.) / 87.).clamp(0., 1.));
    (damage.abs() >= 1.).then(|| unit(d, [0., 1.]).map(|v| v * damage * 2.))
}
pub(super) fn explosion(
    owner: Peer,
    at: Point,
    peers: &[Peer],
    strength: f32,
    hits: &mut Vec<Hit>,
) {
    for &p in peers {
        if p.id != owner.id && (owner.flags & NO_GRENADE != 0 || !owner.interacts(p)) {
            continue;
        }
        let Some(force) = explosion_force(p.pos, at, strength) else {
            continue;
        };
        hits.push(Hit {
            id: p.id,
            force,
            unfreeze: false,
            hammer: None,
        });
    }
}

// Projectiles explode at the first solid sample. Lasers start their next
// segment at the last free sample, just like IntersectLineTeleWeapon.
pub(super) fn weapon_portal(map: &Map, p: Point) -> Option<u8> {
    if map.tele.is_empty() {
        return None;
    }
    match map.tele.get(index(map, p[0], p[1])) {
        Some(&[n, 14]) if n > 0 => Some(n),
        _ => None,
    }
}
struct Block {
    hit: Point,
    last: Point,
    portal: Option<u8>,
}
pub(super) fn wall(map: &Map, from: Point, to: Point) -> Option<(Point, Point)> {
    trace(map, from, to, false).map(|block| (block.hit, block.last))
}
fn trace(map: &Map, from: Point, to: Point, laser: bool) -> Option<Block> {
    let delta = diff(to, from);
    let len = length(delta);
    if !len.is_finite() || len > 4096.1 {
        return Some(Block {
            hit: from,
            last: from,
            portal: None,
        });
    }
    let steps = len as usize + 1;
    let mut last = from;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let p = [from[0] + delta[0] * t, from[1] + delta[1] * t];
        let portal = if laser { weapon_portal(map, p) } else { None };
        if portal.is_some() || solid(map, p[0], p[1]) {
            return Some(Block {
                hit: p,
                last,
                portal,
            });
        }
        last = p;
    }
    None
}
pub(super) fn intersect(
    owner: Peer,
    peers: &[Peer],
    from: Point,
    to: Point,
    radius: f32,
    allow_self: bool,
    disabled: i32,
) -> Option<(Peer, Point)> {
    let [dx, dy] = diff(to, from);
    let denom = dx * dx + dy * dy;
    if denom == 0. {
        return None;
    }
    let mut closest = 1.01;
    let mut found = None;
    for &peer in peers {
        let eligible = if peer.id == owner.id {
            allow_self
        } else {
            owner.flags & disabled == 0 && owner.interacts(peer)
        };
        if !eligible {
            continue;
        }
        let [x, y] = diff(peer.pos, from);
        let t = ((x * dx + y * dy) / denom).clamp(0., 1.);
        if t >= closest {
            continue;
        }
        let at = [from[0] + dx * t, from[1] + dy * t];
        if length(diff(peer.pos, at)) < radius {
            closest = t;
            found = Some((peer, at));
        }
    }
    found
}

fn reflect(map: &Map, at: &mut Point, dir: &mut Point) -> bool {
    let [x, y] = *at;
    let [dx, dy] = dir.map(|v| v * 4.);
    if !solid(map, x + dx, y + dy) {
        *at = [x + dx, y + dy];
        return false;
    }
    let h = solid(map, x + dx, y);
    let v = solid(map, x, y + dy);
    if h || !v {
        dir[0] *= -1.;
    }
    if v || !h {
        dir[1] *= -1.;
    }
    true
}

#[derive(Clone, Copy)]
pub(super) struct Beam {
    pos: Point,
    next_exit: Option<Point>,
    tele_permission: Option<bool>,
    pub(super) destination: Option<telegun::Destination>,
    dir: Point,
    energy: f32,
    bounces: i32,
    eval: i32,
    pub(super) shotgun: bool,
    zero: bool,
    bounced: bool,
    zone: u8,
}
impl Beam {
    pub(super) fn new(pos: Point, dir: Point, shotgun: bool, zone: u8, tune: &Tuning) -> Self {
        Self {
            pos,
            next_exit: None,
            tele_permission: Some(false),
            destination: None,
            dir,
            energy: tune.0[26].clamp(0., 4096.),
            bounces: 0,
            eval: 0,
            shotgun,
            zero: false,
            bounced: false,
            zone,
        }
    }
    pub(super) fn from_snapshot(
        v: &[i32],
        map: &Map,
        tune: &Tuning,
        zone: u8,
        path: Option<&history::Path>,
    ) -> Option<Self> {
        let &[x, y, fx, fy, eval, _, kind, ..] = v else {
            return None;
        };
        if !matches!(kind, 0 | 1) || v.get(9).is_some_and(|flags| flags & 1 != 0) {
            return None;
        }
        let mut pos = [x as f32, y as f32];
        let from = [fx as f32, fy as f32];
        let delta = diff(pos, from);
        if length(delta) < 1. {
            return None;
        }
        let mut dir = unit(delta, [0., 0.]);
        // A character hit or a beam at maximum reach has no next segment.
        let portal = weapon_portal(map, pos);
        let beyond = [pos[0] + dir[0] * 4., pos[1] + dir[1] * 4.];
        let next_exit = if let Some(number) = portal {
            match map.exits.get(&(number, 27)) {
                Some(Some(dest)) => Some(*dest),
                Some(None) => return None,
                None => None,
            }
        } else {
            if !reflect(map, &mut pos, &mut dir) {
                return None;
            }
            None
        };
        let mut beam = Self::new(pos, dir, kind == 1, zone, tune);
        beam.eval = eval;
        beam.next_exit = next_exit;
        if portal.is_none() {
            beam.tele_permission = trace(map, pos, beyond, false)
                .and_then(|block| telegun::permission(map, block.hit, 4));
        }
        beam.bounces = i32::from(next_exit.is_none());
        beam.energy -= length(delta) + tune.0[29];
        if let Some(path) = path {
            beam.energy -= path.distance + path.segments as f32 * tune.0[29];
            beam.bounces = beam.bounces.saturating_add(path.walls);
        }
        (beam.energy > 0. && beam.bounces <= tune.0[28] as i32).then_some(beam)
    }
    pub(super) fn tuning<'a>(&self, map: &'a Map, live: &'a Tuning, zone: u8) -> &'a Tuning {
        if self.zone == zone {
            live
        } else {
            map.zone_tuning(self.zone)
        }
    }
    pub(super) fn due(&self, tick: i32, tune: &Tuning) -> bool {
        tick.saturating_sub(self.eval) as f32 > tune.0[27] * 0.05
    }
    pub(super) fn bounced(&self, tick: i32) -> bool {
        self.bounced && tick == self.eval
    }
    pub(super) fn alive(&self) -> bool {
        self.energy >= 0.
    }
    pub(super) fn cast(&mut self, world: &Trace<'_>, tick: i32, hits: &mut Vec<Hit>) -> [Point; 2] {
        let Trace {
            map,
            owner,
            peers,
            tune,
            old_laser,
        } = *world;
        self.eval = tick;
        self.bounced = false;
        let allow_tele = self
            .tele_permission
            .filter(|_| !self.shotgun && owner.flags & (1 << 13) != 0);
        let exit = self.next_exit.take();
        let from = exit.unwrap_or(self.pos);
        let to = [
            from[0] + self.dir[0] * self.energy,
            from[1] + self.dir[1] * self.energy,
        ];
        let block = trace(map, from, to, true);
        let end = block.as_ref().map_or(to, |b| b.last);
        let disabled = if self.shotgun { NO_SHOTGUN } else { NO_LASER };
        if let Some((peer, at)) = intersect(
            owner,
            peers,
            from,
            end,
            28.,
            (exit.is_some() || self.bounces > 0) && !old_laser,
            disabled,
        ) {
            let origin = if old_laser { owner.pos } else { from };
            let force = if self.shotgun {
                unit(diff(origin, peer.pos), [0., 0.]).map(|v| v * tune.0[34])
            } else {
                [0.; 2]
            };
            hits.push(Hit {
                id: peer.id,
                force,
                unfreeze: !self.shotgun,
                hammer: None,
            });
            self.energy = -1.;
            self.destination = allow_tele.and_then(|blue| telegun::at_player(map, peer.pos, blue));
            return [from, at];
        }
        self.pos = end;
        if let Some(block) = block {
            reflect(map, &mut self.pos, &mut self.dir);
            let d = length(diff(from, self.pos));
            self.energy = (self.energy - d - tune.0[29]).min(4096.);
            match block.portal.and_then(|n| map.exits.get(&(n, 27))) {
                Some(Some(dest)) => self.next_exit = Some(*dest),
                Some(None) => {
                    self.energy = -1.;
                    return [from, self.pos];
                }
                None => self.bounces = self.bounces.saturating_add(1),
            }
            self.bounced = true;
            if self.bounces > tune.0[28] as i32 || self.zero && d == 0. {
                self.energy = -1.;
            }
            self.zero = d == 0.;
            if block.portal.is_none() {
                self.tele_permission = telegun::permission(map, block.hit, 4);
            }
        } else {
            self.energy = -1.;
        }
        if self.energy <= 0. {
            self.destination =
                allow_tele.and_then(|blue| telegun::at_wall(map, self.pos, from, blue));
        }
        [from, self.pos]
    }
}
pub(super) struct Trace<'a> {
    pub map: &'a Map,
    pub owner: Peer,
    pub peers: &'a [Peer],
    pub tune: &'a Tuning,
    pub old_laser: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    fn player(id: i32, x: f32) -> Peer {
        Peer {
            id,
            pos: [x, 80.],
            ..Default::default()
        }
    }
    fn map() -> Map {
        Map {
            width: 12,
            height: 8,
            tiles: vec![0; 96],
            ..Default::default()
        }
    }
    #[test]
    fn hammer_range_flags_teams_and_thaw() {
        let owner = player(0, 40.);
        let targets = [
            owner,
            player(1, 102.),
            player(2, 103.),
            Peer {
                team: 1,
                ..player(3, 62.)
            },
            Peer {
                flags: SOLO,
                ..player(4, 64.)
            },
        ];
        let mut hits = Vec::new();
        let muzzle = [61., 80.];
        assert!(!hammer(
            Peer {
                flags: NO_HAMMER,
                ..owner
            },
            muzzle,
            &targets,
            1.,
            &mut hits
        ));
        assert!(hammer(owner, muzzle, &targets, 1., &mut hits));
        assert_eq!(hits.len(), 1);
        let mut target = Body::read(&[0; 22]);
        target.id = 1;
        target.x = 102.;
        target.y = 80.;
        target.freeze_end = 150;
        hits.pop().unwrap().apply(
            std::slice::from_mut(&mut target),
            &map(),
            &Switches::default(),
        );
        assert_eq!(target.freeze_end, 0);
        assert!(target.vx > 6.7 && target.vy < -8.3);
    }
    #[test]
    fn blast_falloff_and_owner_immunity_to_hit_disable() {
        let owner = player(0, 40.);
        let peers = [
            owner,
            player(1, 88.),
            player(2, 131.5),
            player(3, 162.),
            Peer {
                team: 2,
                ..player(4, 66.)
            },
        ];
        let mut hits = Vec::new();
        explosion(owner, owner.pos, &peers, 6., &mut hits);
        assert_eq!(hits.len(), 3);
        assert_eq!(hits[0].force, [0., 12.]);
        assert_eq!(hits[1].force, [12., 0.]);
        assert_eq!(hits[2].force, [6., 0.]);
        hits.clear();
        explosion(
            Peer {
                flags: NO_GRENADE,
                ..owner
            },
            owner.pos,
            &peers,
            6.,
            &mut hits,
        );
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].id, 0);
    }
    #[test]
    fn laser_exits_without_spending_a_bounce_and_thaws_owner() {
        let mut map = map();
        map.tele = vec![[0; 2]; 96];
        map.tele[28] = [1, 14];
        map.tele[25] = [1, 27];
        map.index_exits();
        let owner = player(0, 80.);
        let mut tune = Tuning::default();
        tune.0[28] = 0.;
        let mut beam = Beam::new(owner.pos, [1., 0.], false, 0, &tune);
        let world = Trace {
            map: &map,
            owner,
            peers: &[owner],
            tune: &tune,
            old_laser: false,
        };
        let mut hits = Vec::new();
        let [_, end] = beam.cast(&world, 10, &mut hits);
        assert!((128. ..132.).contains(&end[0]) && beam.alive() && hits.is_empty());
        let mut restored =
            Beam::from_snapshot(&[end[0] as i32, 80, 80, 80, 10, 0, 0], &map, &tune, 0, None)
                .unwrap();
        for b in [&mut beam, &mut restored] {
            assert_eq!(b.bounces, 0);
            assert!(!b.due(17, &tune) && b.due(18, &tune));
            assert_eq!(b.cast(&world, 18, &mut hits), [[48., 80.], owner.pos]);
            let hit = hits.pop().unwrap();
            assert!(hit.id == owner.id && hit.unfreeze && !b.alive());
        }
    }

    #[test]
    fn shotgun_delay_old_laser_and_bounce_limit() {
        let mut map = map();
        map.tiles[2 * 12 + 4] = 1;
        let mut tune = Tuning::default();
        let owner = player(0, 80.);
        let mut hits = Vec::new();
        for (old_laser, limit, expected_hits) in [(false, 1., 1), (true, 1., 0), (false, 0., 0)] {
            tune.0[28] = limit;
            let mut beam = Beam::new(owner.pos, [1., 0.], true, 0, &tune);
            let world = Trace {
                owner,
                peers: &[owner],
                map: &map,
                tune: &tune,
                old_laser,
            };
            beam.cast(&world, 10, &mut hits);
            assert!(hits.is_empty() && !beam.due(17, &tune) && beam.due(18, &tune));
            if beam.alive() {
                beam.cast(&world, 18, &mut hits);
            }
            assert_eq!(hits.len(), expected_hits);
            if let Some(hit) = hits.pop() {
                assert_eq!(hit.force, [10., 0.]);
            }
        }
    }
}
