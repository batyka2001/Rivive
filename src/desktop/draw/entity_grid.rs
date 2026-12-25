//! Lazily upload the gameplay overlay when the view covers a large area.
//! A weak reference distinguishes map changes without retaining the old map.
use super::*;
use std::sync::{Arc, Weak};

#[derive(Default)]
pub(super) struct Grid {
    map: Weak<Map>,
    layers: Option<Vec<wgpu::BindGroup>>,
    arrows: Vec<usize>,
}

pub(super) fn cells(m: &Map, i: usize) -> [[u8; 2]; 5] {
    let front = m.front.get(i).copied().unwrap_or_default();
    let sw = m.switch.get(i).copied().unwrap_or_default();
    [
        [m.tiles[i], m.flags.get(i).copied().unwrap_or_default()],
        [front[0], front[1]],
        [sw[1], sw[2]],
        [m.tele.get(i).map_or(0, |v| v[1]), 0],
        [m.tune.get(i).map_or(0, |v| v[1]), 0],
    ]
}

impl Grid {
    pub(super) fn release_unused(&mut self) {
        if self.layers.is_some() && self.map.strong_count() == 0 {
            *self = Self::default();
        }
    }

    fn load(canvas: &Canvas, texture: &Texture, map: &Arc<Map>) -> Self {
        let dims = glam::uvec2(map.width as u32, map.height as u32);
        let mut layers = Vec::new();
        let mut data = vec![[0, 0]; map.tiles.len()];
        for (layer, len) in [
            map.tiles.len(),
            map.front.len(),
            map.switch.len(),
            map.tele.len(),
            map.tune.len(),
        ]
        .into_iter()
        .enumerate()
        {
            if len == 0 {
                continue;
            }
            let mut occupied = false;
            for (i, cell) in data.iter_mut().enumerate() {
                let [id, flags] = cells(map, i)[layer];
                *cell = if (1..190).contains(&id) {
                    occupied = true;
                    [id, flags]
                } else {
                    [0, 0]
                };
            }
            if occupied {
                let Some(binding) = canvas.gpu.tile_map(texture, dims, &data) else {
                    return Self {
                        map: Arc::downgrade(map),
                        ..Default::default()
                    };
                };
                layers.push(binding);
            }
        }
        let arrows = map
            .speedup
            .iter()
            .enumerate()
            .filter_map(|(i, t)| (t[0] != 0).then_some(i))
            .collect();
        Self {
            map: Arc::downgrade(map),
            layers: Some(layers),
            arrows,
        }
    }
}

impl Renderer {
    pub(super) fn draw_entity_grid(
        &mut self,
        view: View,
        map: &Arc<Map>,
        alpha: f32,
        rect: [i32; 4],
    ) -> bool {
        if !std::ptr::eq(self.entity_grid.map.as_ptr(), Arc::as_ptr(map)) {
            self.entity_grid = Grid::load(&self.canvas, &self.entities, map);
        }
        let Some(layers) = &self.entity_grid.layers else {
            return false;
        };
        let clip = glam::vec4(0., 0., self.canvas.size.x, self.canvas.size.y);
        let [x, y, w, h] = rect;
        for grid in layers {
            self.canvas
                .tile_layer(grid, view, clip, WHITE.with_alpha(alpha), rect);
        }
        if view.scale * 32. >= 1. {
            for &i in &self.entity_grid.arrows {
                let (tx, ty) = ((i % map.width) as i32, (i / map.width) as i32);
                if (x..x + w).contains(&tx) && (y..y + h).contains(&ty) {
                    let p = view.screen(vec2(tx as f32, ty as f32) * 32. + Vec2::splat(16.));
                    self.speedup_arrow(p, view.scale, &map.speedup[i], alpha);
                }
            }
        }
        true
    }

    pub(super) fn speedup_arrow(&self, p: Vec2, z: f32, t: &[u8; 6], alpha: f32) {
        let angle = (i16::from_le_bytes([t[4], t[5]]) as f32).to_radians();
        let d = Vec2::from_angle(angle) * z * 11.;
        self.canvas.draw_triangle(
            p + d,
            p - d + d.perp() * 0.55,
            p - d - d.perp() * 0.55,
            MINT.with_alpha(alpha),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires Vulkan"]
    fn overlay_matches_cpu_and_drops_old_map() -> Result<()> {
        use crate::desktop::vulkan::{Capture, Gpu};
        let size = vec2(256., 128.);
        let mut r = Renderer::new(Canvas::new(Gpu::new(None)?, size)?)?;
        let cap = Capture::new(&r.canvas.gpu, 256, 128)?;
        let mut map = Map {
            width: 32,
            height: 16,
            tiles: vec![0; 512],
            front: vec![[0; 4]; 512],
            switch: vec![[0; 4]; 512],
            tele: vec![[0; 2]; 512],
            tune: vec![[0; 2]; 512],
            speedup: vec![[0; 6]; 512],
            ..Default::default()
        };
        for i in (0..512).step_by(8) {
            map.tiles[i] = 1;
            map.front[i + 1] = [9, 1, 0, 0];
            map.switch[i + 2] = [1, 9, 0, 0];
            map.tele[i + 3] = [1, 26];
            map.tune[i + 4] = [2, 68];
            map.speedup[i + 5] = [10, 2, 0, 0, 45, 0];
        }
        let map = Arc::new(map);
        let view = View {
            center: size * 2.,
            half: size * 0.5,
            scale: 0.25,
        };
        let mut frames = Vec::new();
        for gpu in [false, true] {
            r.canvas.begin(size);
            if gpu {
                assert!(r.draw_entity_grid(view, &map, 0.8, [0, 0, 32, 16]));
                assert_eq!(r.canvas.frame.borrow().tiles.len(), 5);
            } else {
                r.entity_view(view, &map, &Default::default(), 0.8);
                assert!(r.canvas.frame.borrow().tiles.is_empty());
            }
            let mut out = Vec::new();
            cap.render(&mut r.canvas.gpu, r.canvas.frame.get_mut(), &mut out)?;
            frames.push(out);
        }
        let diff = frames[0]
            .iter()
            .zip(&frames[1])
            .map(|(a, b)| a.abs_diff(*b) as usize)
            .sum::<usize>();
        assert!(diff < frames[0].len() / 4, "overlay difference {diff}");
        let old = Arc::downgrade(&map);
        drop(map);
        assert!(old.upgrade().is_none());
        r.entity_grid.release_unused();
        assert!(r.entity_grid.layers.is_none());
        let blank = Arc::new(Map {
            width: 32,
            height: 16,
            tiles: vec![0; 512],
            ..Default::default()
        });
        r.canvas.begin(size);
        let background = r.canvas.frame.borrow().vertices.len();
        assert!(r.draw_entity_grid(view, &blank, 0.8, [0, 0, 32, 16]));
        assert!(r.canvas.frame.borrow().tiles.is_empty());
        assert_eq!(r.canvas.frame.borrow().vertices.len(), background);
        Ok(())
    }

    #[test]
    fn gameplay_layers_preserve_flags_and_draw_order() {
        let map = Map {
            tiles: vec![1, 2],
            flags: vec![8],
            front: vec![[9, 1, 0, 0]],
            switch: vec![[11, 12, 3, 5]],
            tele: vec![[42, 10]],
            tune: vec![[7, 68]],
            ..Default::default()
        };
        assert_eq!(cells(&map, 0), [[1, 8], [9, 1], [12, 3], [10, 0], [68, 0]]);
        assert_eq!(cells(&map, 1), [[2, 0], [0, 0], [0, 0], [0, 0], [0, 0]]);
    }
}
