//! Upload gameplay tile layers once to the GPU and keep sparse indices for
//! arrows and tile labels. A weak reference distinguishes map changes without
//! retaining the old map.
use super::*;
use std::sync::{Arc, Weak};

struct Layer {
    binding: wgpu::BindGroup,
    occupied: [i32; 4],
}

#[derive(Default)]
pub(super) struct Grid {
    map: Weak<Map>,
    layers: Option<Vec<Layer>>,
    arrows: Vec<usize>,
    labels: Vec<usize>,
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

fn layer_cell(m: &Map, layer: usize, i: usize) -> [u8; 2] {
    match layer {
        0 => [m.tiles[i], m.flags.get(i).copied().unwrap_or_default()],
        1 => m.front.get(i).map_or([0, 0], |v| [v[0], v[1]]),
        2 => m.switch.get(i).map_or([0, 0], |v| [v[1], v[2]]),
        3 => [m.tele.get(i).map_or(0, |v| v[1]), 0],
        _ => [m.tune.get(i).map_or(0, |v| v[1]), 0],
    }
}

fn has_label(map: &Map, i: usize) -> bool {
    map.tele.get(i).is_some_and(|v| v[1] != 0 && v[0] > 0)
        || map
            .switch
            .get(i)
            .is_some_and(|v| v[1] != 0 && (v[0] > 0 || v[3] > 0))
        || map.tune.get(i).is_some_and(|v| v[1] != 0 && v[0] > 0)
        || map.speedup.get(i).is_some_and(|v| v[0] > 0)
}

fn visible_indices(indices: &[usize], width: usize, [x, y, w, h]: [i32; 4]) -> &[usize] {
    if indices.is_empty() || w <= 0 || h <= 0 || width == 0 {
        return &[];
    }
    let x0 = x.max(0) as usize;
    let y0 = y.max(0) as usize;
    let x1 = (x + w - 1).max(0) as usize;
    let y1 = (y + h - 1).max(0) as usize;
    let lo = y0 * width + x0;
    let hi = y1 * width + x1;
    let start = indices.partition_point(|&i| i < lo);
    let end = start + indices[start..].partition_point(|&i| i <= hi);
    &indices[start..end]
}

fn format_u8(n: u8, buf: &mut [u8; 3]) -> &str {
    let len = if n >= 100 {
        buf[0] = b'0' + n / 100;
        buf[1] = b'0' + (n / 10) % 10;
        buf[2] = b'0' + n % 10;
        3
    } else if n >= 10 {
        buf[0] = b'0' + n / 10;
        buf[1] = b'0' + n % 10;
        2
    } else {
        buf[0] = b'0' + n;
        1
    };
    std::str::from_utf8(&buf[..len]).unwrap()
}

impl Grid {
    pub(super) fn release_unused(&mut self) {
        if self.layers.is_some() && self.map.strong_count() == 0 {
            *self = Self::default();
        }
    }

    fn load(canvas: &Canvas, texture: &Texture, map: &Arc<Map>) -> Self {
        let width = map.width;
        let height = map.height;
        let count = width.saturating_mul(height);
        if count == 0 || map.tiles.len() < count {
            return Self {
                map: Arc::downgrade(map),
                layers: Some(Vec::new()),
                arrows: Vec::new(),
                labels: Vec::new(),
            };
        }
        let dims = glam::uvec2(width as u32, height as u32);
        let mut layers = Vec::new();
        let mut data = vec![[0u8; 2]; count];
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
            let mut occupied = [width as i32, height as i32, -1, -1];
            for y in 0..height {
                let row = y * width;
                for x in 0..width {
                    let i = row + x;
                    let [id, flags] = layer_cell(map, layer, i);
                    if (1..190).contains(&id) {
                        occupied = [
                            occupied[0].min(x as i32),
                            occupied[1].min(y as i32),
                            occupied[2].max(x as i32),
                            occupied[3].max(y as i32),
                        ];
                        data[i] = [id, flags];
                    } else {
                        data[i] = [0, 0];
                    }
                }
            }
            if occupied[2] >= 0 {
                let Some(binding) = canvas.gpu.tile_map(texture, dims, &data) else {
                    return Self {
                        map: Arc::downgrade(map),
                        ..Default::default()
                    };
                };
                layers.push(Layer { binding, occupied });
            }
        }
        let arrows = map
            .speedup
            .iter()
            .take(count)
            .enumerate()
            .filter_map(|(i, t)| (t[0] != 0).then_some(i))
            .collect();
        let labels = if map.tele.is_empty()
            && map.switch.is_empty()
            && map.tune.is_empty()
            && map.speedup.is_empty()
        {
            Vec::new()
        } else {
            (0..count).filter(|&i| has_label(map, i)).collect()
        };
        Self {
            map: Arc::downgrade(map),
            layers: Some(layers),
            arrows,
            labels,
        }
    }
}

impl Renderer {
    pub(in crate::desktop) fn invalidate_entity_grid(&mut self) {
        self.entity_grid = Grid::default();
    }

    pub(super) fn entity_tile_labels(
        &self,
        map: &Map,
        i: usize,
        p: Vec2,
        size: f32,
        font: u16,
        alpha: f32,
    ) {
        let mut buf = [0u8; 3];
        let mut label = |n: u8, dy: f32, tint: Color| {
            if n > 0 {
                let s = format_u8(n, &mut buf);
                let px = if n >= 100 { font * 2 / 3 } else { font };
                center(
                    &self.canvas,
                    s,
                    p.x,
                    p.y + dy * size + px as f32 * 0.34,
                    px,
                    tint.with_alpha(alpha),
                );
            }
        };
        if let Some(&tele) = map.tele.get(i)
            && tele[1] != 0
        {
            label(
                tele[0],
                0.,
                if matches!(tele[1], 27 | 30) {
                    MINT
                } else {
                    PINK
                },
            );
        }
        if let Some(&sw) = map.switch.get(i)
            && sw[1] != 0
        {
            label(sw[0], -0.23, WHITE);
            label(sw[3], 0.23, MINT);
        }
        if let Some(&tune) = map.tune.get(i)
            && tune[1] != 0
        {
            label(tune[0], 0., WHITE);
        }
        if let Some(t) = map.speedup.get(i)
            && t[0] > 0
        {
            label(t[0], -0.23, WHITE);
            label(t[1], 0.23, WHITE);
        }
    }

    pub(super) fn draw_entity_grid(
        &mut self,
        view: View,
        map: &Arc<Map>,
        alpha: f32,
        rect: [i32; 4],
        label_font: Option<u16>,
    ) -> bool {
        if self.entity_grid.map.strong_count() == 0
            || !std::ptr::eq(self.entity_grid.map.as_ptr(), Arc::as_ptr(map))
        {
            self.entity_grid = Grid::load(&self.canvas, &self.entities, map);
        }
        let Some(layers) = &self.entity_grid.layers else {
            return false;
        };
        let [x, y, w, h] = rect;
        let mut visible = [(0usize, [0i32; 4]); 5];
        let mut count = 0;
        for (index, layer) in layers.iter().enumerate() {
            let lx0 = x.max(layer.occupied[0]);
            let ly0 = y.max(layer.occupied[1]);
            let lx1 = (x + w - 1).min(layer.occupied[2]);
            let ly1 = (y + h - 1).min(layer.occupied[3]);
            if lx0 <= lx1 && ly0 <= ly1 {
                visible[count] = (index, [lx0, ly0, lx1 - lx0 + 1, ly1 - ly0 + 1]);
                count += 1;
            }
        }
        if self.canvas.frame.borrow().tiles.len() + count > 8192 {
            return false;
        }
        let clip = glam::vec4(0., 0., self.canvas.size.x, self.canvas.size.y);
        let tint = WHITE.with_alpha(alpha);
        for &(index, bounds) in &visible[..count] {
            self.canvas
                .tile_layer(&layers[index].binding, view, clip, tint, bounds);
        }
        let size = view.scale * 32.;
        if size >= 1. {
            for &i in visible_indices(&self.entity_grid.arrows, map.width, rect) {
                let tx = (i % map.width) as i32;
                if (x..x + w).contains(&tx) {
                    let ty = (i / map.width) as i32;
                    let p = view.screen(vec2(tx as f32, ty as f32) * 32. + Vec2::splat(16.));
                    self.speedup_arrow(p, view.scale, &map.speedup[i], alpha);
                }
            }
        }
        if let Some(font) = label_font {
            for &i in visible_indices(&self.entity_grid.labels, map.width, rect) {
                let tx = (i % map.width) as i32;
                if (x..x + w).contains(&tx) {
                    let ty = (i / map.width) as i32;
                    let p = view.screen(vec2(tx as f32, ty as f32) * 32. + Vec2::splat(16.));
                    self.entity_tile_labels(map, i, p, size, font, alpha);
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
                assert!(r.draw_entity_grid(view, &map, 0.8, [0, 0, 32, 16], None));
                assert_eq!(r.canvas.frame.borrow().tiles.len(), 5);
            } else {
                r.entity_view_cpu(view, &map, 0.8, [0, 0, 31, 15], None);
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
        assert!(r.draw_entity_grid(view, &blank, 0.8, [0, 0, 32, 16], Some(12)));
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
        for layer in 0..5 {
            assert_eq!(layer_cell(&map, layer, 0), cells(&map, 0)[layer]);
            assert_eq!(layer_cell(&map, layer, 1), cells(&map, 1)[layer]);
        }
        assert!(has_label(&map, 0));
        assert!(!has_label(&map, 1));
    }

    #[test]
    fn sparse_index_slice_and_u8_formatting() {
        let indices = [0, 5, 12, 23, 25, 31, 46, 47, 99];
        assert_eq!(
            visible_indices(&indices, 10, [3, 2, 4, 3]),
            &[23, 25, 31, 46]
        );
        assert_eq!(visible_indices(&indices, 10, [0, 0, 1, 1]), &[0]);
        assert!(visible_indices(&indices, 10, [0, 5, 2, 1]).is_empty());
        assert!(visible_indices(&[], 10, [0, 0, 10, 10]).is_empty());

        let mut buf = [0u8; 3];
        assert_eq!(format_u8(0, &mut buf), "0");
        assert_eq!(format_u8(7, &mut buf), "7");
        assert_eq!(format_u8(42, &mut buf), "42");
        assert_eq!(format_u8(255, &mut buf), "255");
    }
}
