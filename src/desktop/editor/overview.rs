//! At overview scale cache the tile ids in GPU chunks. Painting dirties
//! only the chunk containing that cell. Detailed symbols return on zoom-in.
use super::*;
use std::collections::HashMap;

const SIDE: usize = 384;
#[derive(Default)]
pub(super) struct Cache {
    chunks: HashMap<(usize, usize), Vec<(wgpu::BindGroup, f32)>>,
}

impl Cache {
    pub(super) fn invalidate(&mut self, i: usize, width: usize) {
        if !self.chunks.is_empty() {
            self.chunks.remove(&(i % width / SIDE, i / width / SIDE));
        }
    }

    pub(super) fn clear(&mut self) {
        self.chunks.clear();
    }

    pub(super) fn draw(
        &mut self,
        renderer: &Renderer,
        doc: &Document,
        layer: PhysicsLayer,
        v: View,
    ) {
        let map = doc.map();
        let c = &renderer.canvas;
        let clip = glam::vec4(0., 0., c.size.x, c.size.y);
        let (cols, rows) = v.tiles();
        let chunks = |range: std::ops::RangeInclusive<i32>, len: usize| {
            (*range.start()).max(0) as usize / SIDE
                ..=((*range.end()).max(0) as usize).min(len - 1) / SIDE
        };
        for cy in chunks(rows, map.height) {
            for cx in chunks(cols.clone(), map.width) {
                let (x, y) = (cx * SIDE, cy * SIDE);
                let (w, h) = (SIDE.min(map.width - x), SIDE.min(map.height - y));
                let grids = self.chunks.entry((cx, cy)).or_insert_with(|| {
                    let mut grids = Vec::new();
                    let mut cells = vec![[0, 0]; w * h];
                    let background =
                        (layer != PhysicsLayer::Game).then_some((PhysicsLayer::Game, 0.38));
                    for (l, opacity) in background.into_iter().chain([(layer, 1.)]) {
                        let mut occupied = false;
                        for (i, tile) in cells.iter_mut().enumerate() {
                            let at = (y + i / w) * map.width + x + i % w;
                            let cell = doc.layer_cell(l, at).unwrap();
                            let flags = match l {
                                PhysicsLayer::Switch => cell[2],
                                PhysicsLayer::Game | PhysicsLayer::Front => cell[1],
                                _ => 0,
                            };
                            occupied |= cell[0] != 0;
                            *tile = [cell[0], flags];
                        }
                        if occupied
                            && let Some(grid) = c.gpu.tile_map(
                                renderer.editor_atlas(),
                                glam::uvec2(w as u32, h as u32),
                                &cells,
                            )
                        {
                            grids.push((grid, opacity));
                        }
                    }
                    grids
                });
                let view = View {
                    center: v.center - vec2(x as f32, y as f32) * 32.,
                    ..v
                };
                for (grid, opacity) in grids {
                    c.tile_layer(
                        grid,
                        view,
                        clip,
                        WHITE.with_alpha(*opacity),
                        [0, 0, w as i32, h as i32],
                    );
                }
            }
        }
    }
}
