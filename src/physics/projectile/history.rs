//! Snapshot objects retain their id through portals. The wire only contains
//! the latest leg, so keep the fuse and the cost of completed laser segments.
use super::*;
use crate::snapshot::{DDNET_LASER, Snapshot};

#[derive(Default)]
pub(crate) struct FlightHistory {
    shots: BTreeMap<(Format, i32), Shot>,
    beams: BTreeMap<i32, Path>,
}
#[derive(Clone, Copy)]
pub(super) struct Path {
    pub origin: [i32; 2],
    pub distance: f32,
    pub walls: i32,
    pub segments: i32,
    current: [i32; 7],
}
impl Path {
    fn update(current: [i32; 7], previous: Option<&Path>) -> Self {
        let [_, _, fx, fy, tick, owner, kind] = current;
        let mut path = Self {
            origin: [fx, fy],
            distance: 0.,
            walls: 0,
            segments: 0,
            current,
        };
        if let Some(old) = previous {
            let [x, y, px, py, eval, id, weapon] = old.current;
            if (id, weapon) == (owner, kind) && tick >= eval {
                path = Self { current, ..*old };
                if tick > eval && current[..4] != old.current[..4] {
                    path.distance += (x as f32 - px as f32).hypot(y as f32 - py as f32);
                    path.segments = path.segments.saturating_add(1);
                    // A wall continues at its endpoint, a portal at its exit.
                    if [x, y] == [fx, fy] {
                        path.walls = path.walls.saturating_add(1);
                    }
                }
            }
        }
        path
    }
}
impl FlightHistory {
    pub(in crate::physics) fn observe(&mut self, s: &Snapshot) {
        self.shots = tracked_shots(s)
            .map(|(id, format, mut shot)| {
                self.restore(&mut shot, format, id);
                ((format, id), shot)
            })
            .collect();
        self.beams = s
            .extended(DDNET_LASER)
            .filter_map(|(id, v)| {
                let current: [i32; 7] = v.get(..7)?.try_into().ok()?;
                if !(0..128).contains(&current[5])
                    || !matches!(current[6], 0 | 1)
                    || !(0..=s.tick).contains(&current[4])
                    || v.get(9).is_some_and(|f| f & 1 != 0)
                {
                    return None;
                }
                Some((id, Path::update(current, self.beams.get(&id))))
            })
            .collect();
    }
    pub(super) fn restore(&self, shot: &mut Shot, format: Format, id: i32) {
        if let Some(old) = self.shots.get(&(format, id))
            && old.owner == shot.owner
            && old.weapon == shot.weapon
            && old.start <= shot.start
            && old.velocity == shot.velocity
        {
            // Paused servers advance the start tick without moving the origin.
            shot.born = if old.origin == shot.origin {
                old.born.saturating_add(shot.start - old.start)
            } else {
                old.born
            };
        }
    }
    pub(super) fn beam(&self, id: i32, v: &[i32]) -> Option<&Path> {
        self.beams.get(&id).filter(|p| v.starts_with(&p.current))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn laser_cost_survives_multiple_snapshots_and_portals() {
        let first = Path::update([160, 80, 80, 80, 100, 1, 0], None);
        let second = Path::update([600, 80, 500, 80, 108, 1, 0], Some(&first));
        let repeated = Path::update(second.current, Some(&second));
        let third = Path::update([520, 80, 600, 80, 116, 1, 0], Some(&repeated));
        assert_eq!((third.distance, third.walls, third.segments), (180., 1, 2));
        assert_eq!(third.origin, [80, 80]);
        let reused = Path::update([100, 80, 200, 80, 124, 2, 0], Some(&third));
        assert_eq!((reused.distance, reused.walls, reused.segments), (0., 0, 0));
    }
    #[test]
    fn fuse_survives_snapshot_rebase_and_pause() {
        let mut history = FlightHistory::default();
        let shot = |x, tick| {
            Shot::unpack(
                &[x, 8000, 1000000, 0, 3, tick, 1, 0, 0, 20],
                Format::Extended,
                0,
            )
            .unwrap()
        };
        let key = (Format::Extended, 9);
        history.shots.insert(key, shot(4000, 100));
        let mut exit = shot(65000, 110);
        history.restore(&mut exit, key.0, key.1);
        assert_eq!(exit.born, 100);
        history.shots.insert(key, exit);
        let mut paused = shot(65000, 115);
        history.restore(&mut paused, key.0, key.1);
        assert_eq!(paused.born, 105);
        let mut different = shot(24000, 125);
        different.owner = Some(2);
        history.restore(&mut different, key.0, key.1);
        assert_eq!(different.born, 125);
    }
}
