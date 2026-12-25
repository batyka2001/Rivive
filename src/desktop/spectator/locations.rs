use super::*;
use rivive::map::Map;

#[derive(Default)]
pub(in crate::desktop) struct Locations {
    switch: Option<(u8, usize)>,
    tele: Option<(u8, usize, Vec2)>,
}

// Scan on explicit console requests only. Avoid a second allocation as large
// as the map, even on maps filled entirely with one type of tile.
fn switches(map: &Map, number: u8) -> impl Iterator<Item = Vec2> + '_ {
    (0..map.width).flat_map(move |x| {
        (0..map.height).filter_map(move |y| {
            let tile = map.switch.get(y * map.width + x)?;
            (tile[0] == number && tile[1] != 0).then_some(vec2(x as f32, y as f32))
        })
    })
}
fn teles(map: &Map, number: u8) -> impl Iterator<Item = Vec2> + '_ {
    // Match CCollision::TeleAllGet's input, output, checkpoint, other order.
    [26, 27, 30, 0].into_iter().flat_map(move |kind| {
        map.tele.iter().enumerate().filter_map(move |(i, &[n, t])| {
            if n != number || t == 0 || (if matches!(t, 26 | 27 | 30) { t } else { 0 }) != kind {
                return None;
            }
            Some(vec2((i % map.width) as f32, (i / map.width) as f32))
        })
    })
}
impl Locations {
    fn locate(&mut self, map: &Map, cmd: &str, args: &str, origin: Vec2) -> Result<Vec2> {
        ensure!(map.width > 0 && map.height > 0, "empty map");
        let mut args = args.split_whitespace();
        let first = args.next().context("missing coordinate or number")?;
        let second = args.next();
        ensure!(args.next().is_none(), "unexpected argument");
        let point = match cmd {
            "set_view" | "set_view_relative" => {
                let tiles = vec2(
                    first.parse::<i32>()? as f32,
                    second.context("missing Y")?.parse::<i32>()? as f32,
                );
                tiles * 32.
                    + if cmd == "set_view_relative" {
                        origin
                    } else {
                        Vec2::ZERO
                    }
            }
            "goto_switch" | "goto_tele" => {
                let number = first.parse::<u8>()?;
                ensure!(number != 0, "number must be in 1..255");
                let offset = second
                    .filter(|v| *v != "-1")
                    .map(str::parse::<usize>)
                    .transpose()?;
                let (_, point) = if cmd == "goto_switch" {
                    ensure!(!map.switch.is_empty(), "no switch layer");
                    let next = self
                        .switch
                        .filter(|(n, _)| *n == number)
                        .map_or(0, |(_, i)| i + 1);
                    let found = switches(map, number)
                        .enumerate()
                        .nth(offset.unwrap_or(next))
                        .or_else(|| {
                            if offset.is_none() {
                                switches(map, number).enumerate().next()
                            } else {
                                None
                            }
                        })
                        .context("switch or offset not found")?;
                    self.switch = Some((number, found.0));
                    found
                } else {
                    let last = self.tele.filter(|(n, _, _)| *n == number);
                    let found = if let Some(i) = offset {
                        teles(map, number).enumerate().nth(i)
                    } else if let Some((_, prev, old)) = last {
                        let after = teles(map, number).enumerate().skip(prev + 1);
                        let before = teles(map, number).enumerate().take(prev);
                        after
                            .chain(before)
                            .find(|(_, p)| p.distance_squared(old) >= 100.)
                            .or(Some((prev, old)))
                    } else {
                        teles(map, number).enumerate().next()
                    }
                    .context("teleporter or offset not found")?;
                    self.tele = Some((number, found.0, found.1));
                    found
                };
                point * 32.
            }
            _ => anyhow::bail!("unknown camera command"),
        };
        let size = vec2(map.width as f32, map.height as f32) * 32.;
        let margin = Vec2::splat(200.).min(size * 0.5);
        Ok(point.clamp(margin, size - margin))
    }
}
impl Controls {
    pub(in crate::desktop) fn locate(
        &mut self,
        c: &mut Client,
        cmd: &str,
        args: &str,
    ) -> Result<String> {
        let s = c.snapshot().context("missing player state")?;
        let demo = c.playback().is_some();
        ensure!(
            demo || s.spectating() || s.spectator_view().is_some(),
            "Not spectating"
        );
        let map = c.map.as_deref().context("no map")?;
        let current = self.center(c, Instant::now());
        let target = self.locations.locate(map, cmd, args, current)?;
        self.apply_target(
            c,
            Target {
                id: -1,
                name: String::new(),
            },
        )?;
        self.camera = Some(target);
        Ok(format!(
            "view  {:.2}  {:.2}",
            target.x / 32.,
            target.y / 32.
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tile_order_offsets_skipping_clusters_and_invalid_arguments() -> Result<()> {
        let mut m = Map {
            width: 128,
            height: 90,
            tele: vec![[0, 0]; 128 * 90],
            switch: vec![[0; 4]; 128 * 90],
            ..Default::default()
        };
        for (x, y, t) in [
            (12, 8, 27),
            (10, 32, 26),
            (11, 32, 26),
            (70, 10, 30),
            (50, 20, 15),
        ] {
            m.tele[y * 128 + x] = [5, t];
        }
        m.switch[20 * 128 + 11] = [3, 22, 0, 0];
        m.switch[10 * 128 + 30] = [3, 22, 0, 0];
        let mut v = Locations::default();
        for (cmd, arg, x, y) in [
            ("goto_tele", "5", 10., 32.),
            ("goto_tele", "5", 12., 8.),
            ("goto_tele", "5", 70., 10.),
            ("goto_tele", "5", 50., 20.),
            ("goto_tele", "5", 10., 32.),
            ("goto_tele", "5 1", 11., 32.),
            ("goto_switch", "3", 11., 20.),
            ("goto_switch", "3", 30., 10.),
            ("goto_switch", "3", 11., 20.),
            ("goto_switch", "3 1", 30., 10.),
        ] {
            assert_eq!(v.locate(&m, cmd, arg, Vec2::ZERO)?, vec2(x, y) * 32.);
        }
        for arg in ["0", "5 5", "5 -2", "300", "8", "5 0 0"] {
            assert!(v.locate(&m, "goto_tele", arg, Vec2::ZERO).is_err());
        }
        assert_eq!(
            v.locate(&m, "set_view_relative", "-1 4", vec2(352., 320.))?,
            vec2(320., 448.)
        );
        assert_eq!(
            v.locate(&m, "set_view", "-4 500", Vec2::ZERO)?,
            vec2(200., 2680.)
        );
        let tiny = Map {
            width: 5,
            height: 7,
            ..Default::default()
        };
        assert_eq!(
            v.locate(&tiny, "set_view", "10 10", Vec2::ZERO)?,
            vec2(80., 112.)
        );
        Ok(())
    }
}
