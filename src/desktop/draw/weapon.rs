//! Keyframes and dimensions from datasrc/content.py, sampled at the
//! fractional attack tick so the swing does not advance in 20 ms steps.
use super::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
const HAMMER: &[(f32, f32)] = &[(0., -0.1), (0.3, 0.25), (0.4, 0.3), (0.5, 0.25), (1., -0.1)];
const NINJA: &[(f32, f32)] = &[
    (0., -0.25),
    (0.1, -0.05),
    (0.15, 0.35),
    (0.42, 0.4),
    (0.5, 0.35),
    (1., -0.25),
];

fn swing(id: i32, age: f32) -> f32 {
    let (keys, period) = if id == 0 { (HAMMER, 10.) } else { (NINJA, 25.) };
    let t = (age / period).clamp(0., 1.);
    for pair in keys.windows(2) {
        let [(t0, a), (t1, b)] = [pair[0], pair[1]];
        if t <= t1 {
            return a + (b - a) * ((t - t0) / (t1 - t0));
        }
    }
    keys[0].1
}

pub(super) fn size(id: i32) -> f32 {
    [96., 64., 96., 96., 92., 96.][id.clamp(0, 5) as usize]
}

fn trail_geometry(motion: Vec2, age: f32) -> (Rect, Vec2, f32) {
    // Use tick time for a stable frame during pauses and demo scrubbing.
    let dir = motion.try_normalize().unwrap_or(Vec2::X);
    (
        game_rect(25, (age as i32 % 3) * 4, 7, 4),
        -40. * dir,
        dir.to_angle(),
    )
}

impl Renderer {
    pub(super) fn ninja_trail(&self, p: Vec2, z: f32, motion: Vec2, age: f32, tint: Color) {
        let (source, offset, angle) = trail_geometry(motion, age);
        self.canvas.sprite(
            &self.game,
            source,
            p + offset * z,
            vec2(7., 4.).normalize() * 160. * z,
            angle,
            false,
            tint,
        );
    }
    pub(super) fn player_weapon(
        &self,
        p: Vec2,
        z: f32,
        angle: f32,
        id: i32,
        age: f32,
        tint: Color,
    ) -> Option<Vec2> {
        if !(0..6).contains(&id) {
            return None;
        }
        let dir = Vec2::from_angle(angle);
        let left = dir.x < 0.;
        let sign = if left { -1. } else { 1. };
        let rect = weapon(id);
        let (offset, rotation) = if matches!(id, 0 | 5) {
            let at = if id == 0 {
                vec2(if left { -4. } else { 0. }, -20.)
            } else {
                Vec2::ZERO
            };
            (at, -FRAC_PI_2 + sign * swing(id, age) * TAU)
        } else {
            let recoil = if (0. ..5.).contains(&age) {
                (age * PI / 5.).sin() * 10.
            } else {
                0.
            };
            let (x, y) = if id == 1 { (32., 4.) } else { (24., -2.) };
            (dir * (x - recoil) + vec2(0., y), angle)
        };
        let pos = p + offset * z;
        self.canvas.sprite(
            &self.game,
            rect,
            pos,
            vec2(rect.w, rect.h).normalize() * size(id) * z,
            rotation,
            left,
            tint,
        );
        if matches!(id, 1 | 2) && (0. ..5.).contains(&age) {
            let (u, v, x) = if id == 1 {
                (8, 4, 58.8752)
            } else {
                (12, 6, 83.3128)
            };
            let muzzle = pos + (dir * x - dir.perp() * sign * 6.) * z;
            let scale = vec2(3., 2.).normalize() * vec2(4. / 3., 1.);
            self.canvas.sprite(
                &self.game,
                game_rect(u + (age as i32 % 3) * 4, v, 4, 2),
                muzzle,
                scale * size(id) * z,
                angle,
                left,
                tint,
            );
        }
        Some(pos)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ninja_trail_uses_movement_and_stays_in_atlas() {
        for (motion, offset) in [
            (Vec2::ZERO, vec2(-40., 0.)),
            (vec2(0., -50.), vec2(0., 40.)),
            (vec2(-50., 0.), vec2(40., 0.)),
        ] {
            for age in 0..=8 {
                let (source, pos, angle) = trail_geometry(motion, age as f32);
                assert_eq!(offset, pos);
                assert!((Vec2::from_angle(angle) * 40. + pos).length() < 0.001);
                assert_eq!(source.x + source.w, 1024.);
                assert_eq!(source.y, (age % 3) as f32 * 128.);
                assert!(source.y + source.h <= 512.);
            }
        }
    }
    #[test]
    fn melee_swing_keyframes() {
        for (weapon, duration, keys) in [(0, 10., HAMMER), (5, 25., NINJA)] {
            for &(t, angle) in keys {
                assert!((swing(weapon, t * duration) - angle).abs() < 0.00001);
            }
            assert!((swing(weapon, 100.) - keys[0].1).abs() < 0.00001);
        }
        assert!((swing(0, 1.5) - 0.075).abs() < 0.00001);
    }
}
