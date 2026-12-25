use super::*;
use std::collections::BTreeMap;

// In wire order, matching game/tuning.h.
pub(super) const NAMES: [&str; 47] = [
    "ground_control_speed",
    "ground_control_accel",
    "ground_friction",
    "ground_jump_impulse",
    "air_jump_impulse",
    "air_control_speed",
    "air_control_accel",
    "air_friction",
    "hook_length",
    "hook_fire_speed",
    "hook_drag_accel",
    "hook_drag_speed",
    "gravity",
    "velramp_start",
    "velramp_range",
    "velramp_curvature",
    "gun_curvature",
    "gun_speed",
    "gun_lifetime",
    "shotgun_curvature",
    "shotgun_speed",
    "shotgun_speeddiff",
    "shotgun_lifetime",
    "grenade_curvature",
    "grenade_speed",
    "grenade_lifetime",
    "laser_reach",
    "laser_bounce_delay",
    "laser_bounce_num",
    "laser_bounce_cost",
    "laser_damage",
    "player_collision",
    "player_hooking",
    "jetpack_strength",
    "shotgun_strength",
    "explosion_strength",
    "hammer_strength",
    "hook_duration",
    "hammer_fire_delay",
    "gun_fire_delay",
    "shotgun_fire_delay",
    "grenade_fire_delay",
    "laser_fire_delay",
    "ninja_fire_delay",
    "hammer_hit_fire_delay",
    "ground_elasticity_x",
    "ground_elasticity_y",
];

#[derive(Default)]
pub struct ZoneSettings(BTreeMap<u8, Tuning>);

impl ZoneSettings {
    /// These are data fields only. Never pass map text to the local console.
    pub(crate) fn read(&mut self, data: &[u8]) {
        for line in data.split(|&v| v == 0).take(32768) {
            let Ok(line) = std::str::from_utf8(line) else {
                continue;
            };
            let mut fields = line.split_ascii_whitespace().map(|s| s.trim_matches('"'));
            let zone = match fields.next() {
                Some("tune") => 0,
                Some("tune_zone") => {
                    let Some(n) = fields.next().and_then(|v| v.parse::<u8>().ok()) else {
                        continue;
                    };
                    n
                }
                _ => continue,
            };
            let (Some(key), Some(value)) = (fields.next(), fields.next()) else {
                continue;
            };
            let Some(idx) = NAMES.iter().position(|v| v.eq_ignore_ascii_case(key)) else {
                continue;
            };
            let Ok(value) = value.parse::<f32>() else {
                continue;
            };
            let fixed = value * 100.;
            if !fixed.is_finite() || !(i32::MIN as f32..i32::MAX as f32).contains(&fixed) {
                continue;
            }
            self.0.entry(zone).or_insert_with(Tuning::ddrace).0[idx] = fixed.trunc() / 100.;
        }
    }
}

impl Tuning {
    fn ddrace() -> Self {
        let mut tune = Self::default();
        tune.0[16] = 0.;
        tune.0[17] = 1400.;
        tune.0[19] = 0.;
        tune.0[20] = 500.;
        tune.0[21] = 0.;
        tune
    }
}
impl Map {
    pub(super) fn zone(&self, x: f32, y: f32) -> u8 {
        if self.tune.is_empty() {
            return 0;
        }
        match self.tune.get(index(self, x, y)) {
            Some(&[number, kind]) if kind != 0 => number,
            _ => 0,
        }
    }
    pub(super) fn zone_tuning(&self, zone: u8) -> &Tuning {
        static DEFAULT: std::sync::LazyLock<Tuning> = std::sync::LazyLock::new(Tuning::ddrace);
        self.zone_settings.0.get(&zone).unwrap_or(&DEFAULT)
    }
}
impl Body {
    pub(super) fn zone(&self, map: &Map) -> u8 {
        self.zone_override
            .unwrap_or_else(|| map.zone(self.x, self.y))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn isolated_zones_only_parse_numeric_tuning() {
        let mut map = Map {
            width: 3,
            height: 1,
            tiles: vec![0; 3],
            tune: vec![[0, 0], [7, 68], [8, 68]],
            ..Default::default()
        };
        map.zone_settings.read(b"tune gravity 0.125\0tune_zone 7 gravity -1.5\0tune_zone 8 hook_length 600\0tune_zone 8 gravity NaN\0tune_zone 256 gravity 99\0bind a kill\0");
        assert_eq!(map.zone_tuning(0).0[12], 0.12);
        assert_eq!(map.zone_tuning(7).0[12], -1.5);
        assert_eq!(map.zone_tuning(8).0[12], 0.5);
        assert_eq!(map.zone_tuning(8).0[8], 600.);
        assert_eq!(map.zone(42., 0.), 7);
        let mut c = [0; 22];
        c[1] = 80;
        let mut b = Body::read(&c);
        b.load_race(&[0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 7], 100);
        assert_eq!(b.zone(&map), 7);
        b.step(
            &map,
            map.zone_tuning(b.zone(&map)),
            Some(Input::default()),
            &[],
        );
        assert_eq!(b.vy, -1.5);
    }
}
