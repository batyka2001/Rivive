//! DDRace's map shotguns fire persistent freeze bullets. Their bounce axis
//! comes from the projectile flags, even when the wall is diagonal.
use super::*;
use crate::snapshot::Snapshot;

struct Bullet {
    shot: Shot,
    axis: usize,
    explosive: bool,
    switch: u8,
    // Rendering may trail the replay tick when peer prediction is limited.
    legs: Vec<Shot>,
    hidden: Option<i32>,
}
#[derive(Default)]
pub(in crate::physics) struct Ricochets(BTreeMap<(Format, i32), Bullet>);

impl Ricochets {
    pub(in crate::physics) fn read(s: &Snapshot) -> Self {
        let mut result = Self::default();
        for (id, v, format) in network_shots(s) {
            if v.get(4) != Some(&2) {
                continue;
            }
            let (flags, number) = match format {
                Format::Extended if v.len() >= 10 && v[6] == -1 => (v[9], v[7]),
                Format::Legacy | Format::Vanilla if v[3] >= 0 && v[3] & 768 == 768 => {
                    let n = s
                        .extended_get(ENTITY_EX, id)
                        .and_then(|v| v.first())
                        .copied()
                        .unwrap_or_default();
                    (v[3] >> 10, n)
                }
                _ => continue,
            };
            let Ok(switch) = u8::try_from(number) else {
                continue;
            };
            let axis = match flags & 11 {
                9 => 0,
                10 => 1,
                _ => continue,
            };
            let Some(shot) = Shot::unpack(v, format, number) else {
                continue;
            };
            if !(0..=s.tick).contains(&shot.start)
                || shot.velocity[0].hypot(shot.velocity[1]) > 1.01
            {
                continue;
            }
            result.0.insert(
                (format, id),
                Bullet {
                    shot,
                    axis,
                    explosive: flags & 4 != 0,
                    switch,
                    legs: Vec::new(),
                    hidden: None,
                },
            );
        }
        result
    }
    pub(super) fn leg(&self, key: (Format, i32), shot: Shot, time: f64) -> Option<Shot> {
        let Some(b) = self.0.get(&key) else {
            return Some(shot);
        };
        if b.hidden.is_some_and(|tick| time >= f64::from(tick)) {
            return None;
        }
        Some(
            b.legs
                .iter()
                .rev()
                .find(|leg| time >= f64::from(leg.start))
                .copied()
                .unwrap_or(shot),
        )
    }
    pub(in crate::physics) fn step(
        &mut self,
        map: &Map,
        switches: &Switches,
        bodies: &mut [Body],
        live: &Tuning,
        live_zone: u8,
        tick: i32,
    ) {
        let mut budget = 131072;
        for bullet in self.0.values_mut() {
            let shot = &mut bullet.shot;
            if bullet.hidden.is_some() || tick <= shot.start {
                continue;
            }
            let tune = shot.tuning(map, live, live_zone);
            let age = tick.saturating_sub(shot.start) as f32;
            let from = shot.position(tune, age - 1.);
            let to = shot.position(tune, age);
            let cost = (to[0] - from[0]).hypot(to[1] - from[1]).ceil() as usize;
            if cost > 4096 || cost + 1 > budget {
                continue;
            }
            budget -= cost + 1;
            let obstacle = wall(map, from, to);
            if let Some((at, _)) = obstacle
                && bullet.explosive
            {
                let strength = if live_zone == 0 {
                    live
                } else {
                    map.zone_tuning(0)
                }
                .0[35];
                blast(map, switches, bodies, at, strength);
            } else {
                // CProjectile freezes at CurPos with a radius of one plus
                // the character radius. A hit does not consume the bullet.
                for b in &mut *bodies {
                    if (b.x - to[0]).hypot(b.y - to[1]) < 29.
                        && switches.active(b.team, bullet.switch)
                    {
                        b.tick = tick;
                        b.tile_effect(9);
                    }
                }
            }
            if let Some((_, last)) = obstacle {
                let old = shot.velocity;
                shot.velocity[bullet.axis] *= -1.;
                shot.velocity = shot.velocity.map(|v| if v.abs() < 1e-6 { 0. } else { v });
                shot.origin = std::array::from_fn(|i| last[i] - 4. * old[i] + shot.velocity[i]);
                shot.start = tick;
            }
            if let Some(exit) =
                weapon_portal(map, from.map(f32::trunc)).and_then(|n| map.exits.get(&(n, 27)))
            {
                let Some(dest) = exit else {
                    bullet.hidden = Some(tick);
                    continue;
                };
                shot.zone.get_or_insert_with(|| map.zone(from[0], from[1]));
                shot.origin = *dest;
                shot.start = tick;
            }
            if shot.start == tick {
                bullet.legs.push(*shot);
            }
        }
    }
}

// Ownerless explosions affect at most one character per DDRace team.
fn blast(map: &Map, switches: &Switches, bodies: &mut [Body], at: [f32; 2], strength: f32) {
    let mut teams = 0u128;
    for b in bodies {
        if b.flags & SUPER != 0 || !(0..128).contains(&b.team) || teams & (1 << b.team) != 0 {
            continue;
        }
        if let Some([x, y]) = explosion_force([b.x, b.y], at, strength) {
            teams |= 1 << b.team;
            b.vx += x;
            b.vy += y;
            b.restrict(map, switches);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ownerless_blast_hits_once_per_team() {
        let map = Map {
            width: 12,
            height: 8,
            tiles: vec![0; 96],
            ..Default::default()
        };
        let mut bodies = std::array::from_fn::<_, 4, _>(|i| {
            let mut b = Body::read(&[0; 22]);
            b.id = i as i32;
            b.team = [0, 0, 1, 2][i];
            b.x = 80.;
            b.y = 80.;
            b
        });
        bodies[3].flags = SUPER;
        blast(&map, &Switches::default(), &mut bodies, [48., 80.], 6.);
        assert_eq!(bodies.map(|b| b.vx), [12., 0., 12., 0.]);
    }
}
