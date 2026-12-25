//! World pickups use different sprites from the health and armor HUD.
use super::{Rect, Vec2, game_rect, vec2, weapon};
use rivive::snapshot::{DDNET_PICKUP, Snapshot};
use std::f32::consts::FRAC_PI_2;

const HEALTH: i32 = 0;
const FREEZE: i32 = 8;
const X_FLIP: i32 = 1;
const Y_FLIP: i32 = 2;
const ROTATE: i32 = 4;

pub(super) struct Sprite {
    pub source: Rect,
    pub position: Vec2,
    pub size: Vec2,
    pub angle: f32,
    pub ninja: bool,
    pub switch: i32,
}

pub(super) fn sprites(s: &Snapshot, freeze_hearts: bool) -> impl Iterator<Item = (i32, Sprite)> {
    s.objects(4)
        .chain(s.extended(DDNET_PICKUP))
        .filter_map(move |(id, obj)| {
            let mut item = sprite(obj, freeze_hearts)?;
            if obj.len() == 4 {
                item.switch = s
                    .extended_get(rivive::snapshot::ENTITY_EX, id)
                    .and_then(|e| e.first())
                    .copied()
                    .unwrap_or(0);
            }
            Some((id, item))
        })
}

fn sprite(obj: &[i32], freeze_hearts: bool) -> Option<Sprite> {
    // Both Pickup and DDNetPickup start with x, y, type and subtype.
    // DDNet 20.1 split freeze pickups from the legacy health type.
    let &[x, y, kind, subtype, ..] = obj else {
        return None;
    };
    let (source, diagonal) = match kind {
        HEALTH => (game_rect(10, 2, 2, 2), 64.),
        FREEZE => (game_rect(if freeze_hearts { 10 } else { 6 }, 2, 2, 2), 64.),
        1 => (game_rect(12, 2, 2, 2), 64.),
        2 => {
            let id = subtype.clamp(0, 5);
            (weapon(id), super::weapon::size(id))
        }
        3 => (weapon(5), 128.),
        4 => (game_rect(15, 2, 2, 2), 64.),
        5 => (game_rect(17, 2, 2, 2), 64.),
        6 => (game_rect(10, 10, 2, 2), 64.),
        7 => (game_rect(19, 2, 2, 2), 64.),
        _ => return None,
    };
    let flags = obj.get(5).copied().unwrap_or(0);
    let mut position = vec2(x as f32, y as f32);
    let rotate = flags & ROTATE != 0;
    // Rotation swaps the world axes to which the flip flags apply.
    let (horizontal, vertical) = if rotate {
        (Y_FLIP, X_FLIP)
    } else {
        (X_FLIP, Y_FLIP)
    };
    let sign = |mask| if flags & mask == 0 { 1. } else { -1. };
    let size =
        vec2(source.w, source.h).normalize() * diagonal * vec2(sign(horizontal), sign(vertical));
    if kind == 3 {
        let offset = if flags & X_FLIP != 0 { 10. } else { -10. };
        position += if rotate { Vec2::Y } else { Vec2::X } * offset;
    }
    Some(Sprite {
        ninja: kind == 3,
        switch: obj.get(4).copied().unwrap_or(0),
        source,
        position,
        size,
        angle: if rotate { FRAC_PI_2 } else { 0. },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_health_and_ddnet_freeze_use_world_hearts() {
        for obj in [
            &[64, 80, HEALTH, 0][..],
            &[64, 80, FREEZE, 0, 0],
            &[64, 80, FREEZE, 0, 0, 0],
        ] {
            let icon = sprite(obj, true).unwrap();
            let src = icon.source;
            assert_eq!([src.x, src.y, src.w, src.h], [320., 64., 64., 64.]);
            assert_eq!(icon.position, vec2(64., 80.));
            assert!((icon.size.length() - 64.).abs() < 0.001);
        }
        assert_eq!(sprite(&[0, 0, HEALTH, 0], false).unwrap().source.x, 320.);
        assert_eq!(
            sprite(&[0, 0, FREEZE, 0, 0, 0], false).unwrap().source.x,
            192.
        );
    }

    #[test]
    fn pickup_types_and_orientation() {
        for kind in 0..=8 {
            assert!(sprite(&[0, 0, kind, 0], true).is_some());
        }
        let rotated = sprite(&[0, 0, FREEZE, 0, 0, ROTATE | X_FLIP], true).unwrap();
        assert_eq!(rotated.angle, FRAC_PI_2);
        assert!(rotated.size.x > 0. && rotated.size.y < 0.);
        assert!(sprite(&[0, 0, FREEZE], true).is_none());
        assert!(sprite(&[0, 0, 99, 0], true).is_none());
    }

    #[test]
    #[ignore = "requires DDNET_SERVER and loopback UDP"]
    fn freeze_heart_visible_before_contact() -> anyhow::Result<()> {
        use crate::desktop::{App, Config, Input, local::Local};
        use rivive::{map::Document, snapshot::DDNET_CHARACTER};
        use std::{
            thread,
            time::{Duration, Instant},
        };

        let mut map = Document::new(32, 16)?;
        map.set(12 * 32 + 7, [198, 0])?;
        let mut app = App::new(vec2(1200., 760.), Config::default(), None, true);
        app.local = Some(Local::launch(
            &map.playtest()?,
            "Hearts",
            Default::default(),
        )?);
        let start = Instant::now();
        let mut visible = false;
        while start.elapsed() < Duration::from_secs(10) {
            thread::sleep(Duration::from_millis(5));
            app.poll_local()?;
            let Some(c) = &mut app.client else { continue };
            c.update(&Input {
                direction: i32::from(visible),
                ..Default::default()
            })?;
            let Some(s) = c.snapshot() else { continue };
            let Some(id) = s.local_id() else { continue };
            let Some((_, ch)) = s.extended(DDNET_CHARACTER).find(|(cid, _)| *cid == id) else {
                continue;
            };
            let (_, heart) = sprites(s, app.hud.cl_freeze_hearts != 0)
                .find(|(_, icon)| icon.position == vec2(240., 400.))
                .expect("missing freeze pickup");
            assert_eq!((heart.source.x, heart.source.y), (320., 64.));
            if ch[1] > s.tick {
                assert!(visible);
                return Ok(());
            }
            visible = true;
        }
        anyhow::bail!("no freeze after approaching the heart")
    }
}
