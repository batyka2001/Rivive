//! Telegun moves the shooter. A weapon portal moves only the projectile.
use super::*;

type Point = [f32; 2];

#[derive(Clone, Copy)]
pub(super) struct Destination {
    pos: Point,
    blue: bool,
}
impl Destination {
    pub(super) fn apply(self, body: &mut Body) {
        [body.x, body.y] = self.pos;
        if !self.blue {
            body.vx = 0.;
            body.vy = 0.;
        }
    }
}

// Switch delay selects a weapon here, not a duration. Blue retains velocity.
pub(super) fn permission(map: &Map, point: Point, weapon: i32) -> Option<bool> {
    let i = index(map, point[0], point[1]);
    let front = map.front.get(i).map_or(0, |v| v[0]);
    let switch = map.switch.get(i).map_or(0, |&[_, kind, _, delay]| {
        if matches!((delay, weapon), (1, 1) | (2, 3) | (3, 4)) || delay == 0 {
            kind
        } else {
            0
        }
    });
    if front == 99 || switch == 99 {
        Some(true)
    } else if front == 98 || switch == 98 {
        Some(false)
    } else {
        None
    }
}

pub(super) fn at_player(map: &Map, [x, y]: Point, blue: bool) -> Option<Destination> {
    (-1..=5).rev().find_map(|offset| {
        let y = y - offset as f32;
        (!hits(map, x, y)).then_some(Destination { pos: [x, y], blue })
    })
}

pub(super) fn at_wall(map: &Map, mut p: Point, previous: Point, blue: bool) -> Option<Destination> {
    // CEntity::GetNearestAirPos tries X, then Y, then both coordinates.
    for _ in 0..16 {
        if !solid(map, p[0], p[1]) {
            break;
        }
        let [x, y] = [p[0] - previous[0], p[1] - previous[1]];
        let d = x.hypot(y);
        if d == 0. {
            break;
        }
        p[0] += x / d;
        p[1] += y / d;
    }
    let [x, y] = p.map(|v| {
        let v = v.round();
        let offset = v % 32.;
        v - offset + if offset < 16. { 14. } else { 17. }
    });
    [[x, p[1]], [p[0], y], [x, y]]
        .into_iter()
        .find(|&[x, y]| !hits(map, x, y))
        .map(|pos| Destination { pos, blue })
}

pub(super) fn impact(
    map: &Map,
    owner: Peer,
    weapon: i32,
    obstacle: Option<(Point, Point)>,
    to: Point,
    player: Option<Peer>,
) -> Option<Destination> {
    let bit = if weapon == 1 { 11 } else { 12 };
    if owner.flags & (1 << bit) == 0 {
        return None;
    }
    let target = player
        .map(|p| p.pos)
        .or_else(|| obstacle.map(|(hit, _)| hit))?;
    let blue = permission(map, target, weapon).or_else(|| player.map(|_| false))?;
    if let Some((_, last)) = obstacle {
        at_wall(map, last, to, blue)
    } else {
        at_player(map, target, blue)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn room() -> Map {
        Map {
            width: 8,
            height: 6,
            tiles: vec![0; 48],
            switch: vec![[0; 4]; 48],
            front: vec![[0; 4]; 48],
            ..Default::default()
        }
    }
    #[test]
    fn switch_weapon_filter_and_blue_velocity() {
        let mut map = room();
        let point = [80., 80.];
        let mut body = Body::read(&[0; 22]);
        for (tile, weapon, bit) in [(96, 1, 11), (112, 3, 12), (128, 4, 13)] {
            body.tile_effect(tile);
            assert_ne!(body.flags & (1 << bit), 0);
            for delay in 0..=3 {
                map.switch[18] = [7, 99, 0, delay];
                assert_eq!(
                    permission(&map, point, weapon),
                    (delay == 0 || delay == bit - 10).then_some(true)
                );
            }
            body.tile_effect(tile + 1);
            assert_eq!(body.flags & (1 << bit), 0);
        }
        for blue in [true, false] {
            body.vx = 5.;
            body.vy = -8.;
            at_player(&map, point, blue).unwrap().apply(&mut body);
            assert_eq!([body.x, body.y], [80., 75.]);
            assert_eq!([body.vx, body.vy], if blue { [5., -8.] } else { [0., 0.] });
        }
    }
    #[test]
    fn player_target_needs_no_wall_permission_but_must_fit() {
        let mut map = room();
        let mut owner = Peer::default();
        let target = Peer {
            id: 1,
            pos: [80., 80.],
            ..Default::default()
        };
        assert!(impact(&map, owner, 1, None, target.pos, Some(target)).is_none());
        owner.flags = 1 << 11;
        assert!(impact(&map, owner, 1, None, target.pos, Some(target)).is_some());
        map.tiles.fill(1);
        assert!(impact(&map, owner, 1, None, target.pos, Some(target)).is_none());
        assert!(at_wall(&map, [80., 80.], [130., 80.], true).is_none());
    }
}
