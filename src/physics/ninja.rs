//! A ninja dash has no velocity in the transmitted core. Keep the attack's
//! original aim and speed while the server sends new positions mid-dash.
use super::*;
use crate::snapshot::{CHARACTER, DDNET_CHARACTER, Snapshot};
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
pub(super) struct Dash {
    pub attack: i32,
    pub dir: [f32; 2],
    pub speed: f32,
    pub hit: u128,
}

impl Dash {
    // HandleNinja checks m_Pos (before deferred movement), even though
    // MoveBox has already advanced m_Core.m_Pos. Both tees have radius 28.
    pub fn strike(
        &mut self,
        owner: Peer,
        target: &mut Body,
        map: &Map,
        switches: &Switches,
    ) -> bool {
        let Some(bit) = 1u128.checked_shl(target.id as u32) else {
            return false;
        };
        if owner.id == target.id
            || owner.team != target.team
            || (owner.flags | target.flags) & SOLO != 0
            || self.hit & bit != 0
        {
            return false;
        }
        let dx = target.x - owner.pos[0];
        let dy = target.y - owner.pos[1];
        if dx * dx + dy * dy > 56. * 56. {
            return false;
        }
        self.hit |= bit;
        target.vy -= 10.;
        target.restrict(map, switches);
        true
    }
}

impl Body {
    pub(super) fn expire_ninja(&mut self) {
        if self.weapon == 5
            && self.flags & (1 << 19) != 0
            && self
                .ninja_start
                .is_some_and(|at| self.tick.saturating_sub(at) > 750)
            && let Some(last) = self.before_ninja
        {
            self.flags &= !(1 << 19);
            self.weapon = last;
            self.ninja_start = None;
        }
    }

    pub(super) fn dash(&mut self, dash: Dash, map: &Map, tune: &Tuning) {
        if self.weapon != 5 || self.flags & (1 << 19) == 0 {
            return;
        }
        let [dx, dy] = dash.dir;
        match self.tick.saturating_sub(dash.attack) {
            // HandleNinja decrements its 10-tick timer before moving.
            1..=9 => {
                self.vx = dx * 50.;
                self.vy = dy * 50.;
                self.move_box(map, tune);
                self.vx = 0.;
                self.vy = 0.;
            }
            10 => {
                self.vx = dx * dash.speed;
                self.vy = dy * dash.speed;
            }
            _ => {}
        }
    }
}

#[derive(Default)]
pub(super) struct NinjaHistory {
    owner: Option<i32>,
    pub last_weapon: Option<i32>,
    pub dashes: BTreeMap<i32, Dash>,
    owned: i32,
}
impl NinjaHistory {
    // Only replay up to the accepted snapshot can commit hits. Rendering
    // often runs several ticks ahead, including hits that may still miss.
    pub fn confirm(&mut self, s: &Snapshot, world: &Prediction) {
        for (id, ch) in s.objects(CHARACTER) {
            if ch[19] == 5
                && ch[21] > 0
                && (0..10).contains(&(s.tick - ch[21]))
                && let Some(dash) = world.weapon_for(Some(id)).and_then(|w| w.dash)
                && dash.attack.abs_diff(ch[21]) <= 4
            {
                self.dashes.insert(
                    id,
                    Dash {
                        attack: ch[21],
                        ..dash
                    },
                );
            }
        }
    }

    pub fn observe(&mut self, s: &Snapshot, previous: Option<&Prediction>) {
        let local = s.local_id().and_then(|id| {
            Some((
                id,
                s.get(CHARACTER, id)?,
                s.extended_get(DDNET_CHARACTER, id)?.first().copied()?,
            ))
        });
        let Some((id, ch, flags)) = local else {
            *self = Self::default();
            return;
        };
        if self.owner != Some(id) {
            *self = Self {
                owner: Some(id),
                ..Default::default()
            };
        }
        let owned = (flags >> 14) & 63;
        self.dashes.retain(|&id, d| {
            s.get(CHARACTER, id).is_some_and(|c| {
                c[19] == 5
                    && c[21] == d.attack
                    && (0..10).contains(&s.tick.saturating_sub(d.attack))
            })
        });
        // A direct-input attack can appear on the snapshot immediately
        // before the first movement tick. Recover aim, never future hits.
        if let Some(previous) = previous {
            for (cid, c) in s.objects(CHARACTER) {
                let attack = c[21];
                if c[19] == 5
                    && attack > 0
                    && (0..10).contains(&s.tick.saturating_sub(attack))
                    && !self.dashes.contains_key(&cid)
                    && let Some(d) = previous.weapon_for(Some(cid)).and_then(|w| w.dash)
                    && d.attack.abs_diff(attack) <= 4
                {
                    self.dashes.insert(
                        cid,
                        Dash {
                            attack,
                            hit: 0,
                            ..d
                        },
                    );
                }
            }
        }
        if owned & 32 == 0 {
            self.last_weapon = match ch[19] {
                w @ 0..=4 => Some(w),
                5 if flags & JETPACK != 0 => Some(1),
                _ => None,
            };
        } else if self.owned & !owned & 0b11100 != 0 {
            self.last_weapon = Some(1);
        }
        self.owned = owned;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strike_radius_teams_solo_and_one_hit_per_target() {
        let map = Map {
            width: 10,
            height: 10,
            tiles: vec![0; 100],
            ..Default::default()
        };
        let switches = Switches::default();
        let mut d = Dash {
            attack: 1,
            dir: [1., 0.],
            speed: 0.,
            hit: 0,
        };
        let mut owner = Peer {
            id: 3,
            team: 2,
            pos: [100., 100.],
            ..Default::default()
        };
        let mut b = Body::read(&[0; 22]);
        b.id = 127;
        b.x = 156.01;
        b.y = 100.;
        b.team = 2;
        b.vy = 3.;
        assert!(!d.strike(owner, &mut b, &map, &switches));
        b.x = 156.;
        b.team = 1;
        assert!(!d.strike(owner, &mut b, &map, &switches));
        b.team = 2;
        b.flags = SOLO;
        assert!(!d.strike(owner, &mut b, &map, &switches));
        b.flags = 0;
        owner.flags = SOLO;
        assert!(!d.strike(owner, &mut b, &map, &switches));
        owner.flags = 0;
        assert!(d.strike(owner, &mut b, &map, &switches));
        assert!(!d.strike(owner, &mut b, &map, &switches));
        assert_eq!(b.vy, -7.);
        b.id = owner.id;
        assert!(!d.strike(owner, &mut b, &map, &switches));
        b.id = 0;
        assert!(d.strike(owner, &mut b, &map, &switches));
        assert_eq!(d.hit, 1 | (1 << 127));
    }

    #[test]
    fn dash_stops_at_wall_and_restores_initial_speed_along_aim() {
        let mut map = Map {
            width: 24,
            height: 8,
            tiles: vec![0; 192],
            ..Default::default()
        };
        for row in 0..8 {
            map.tiles[row * 24 + 5] = 1;
        }
        let tune = Tuning::default();
        let mut b = Body::read(&[0; 22]);
        b.flags = 1 << 19;
        b.weapon = 5;
        b.x = 48.;
        b.y = 48.;
        let dash = Dash {
            attack: 100,
            dir: [1., 0.],
            speed: 12.,
            hit: 0,
        };
        for tick in 101..=109 {
            b.tick = tick;
            b.dash(dash, &map, &tune);
            assert_eq!((b.vx, b.vy), (0., 0.));
            assert!(!hits(&map, b.x, b.y));
        }
        assert!((144.0..146.0).contains(&b.x));
        b.tick = 110;
        b.dash(dash, &map, &tune);
        assert_eq!((b.vx, b.vy), (12., 0.));
    }
}
