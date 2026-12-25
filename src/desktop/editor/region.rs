//! Rectangular selection and repeated tile brushes. Coordinates are inclusive.
//! A drag is a preview until the mouse button is released.
use super::*;
use PhysicsLayer::*;
use glam::IVec2;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Copy,
    Fill,
    Erase,
}

#[derive(Clone, Copy)]
pub(super) struct Drag {
    mode: Mode,
    start: IVec2,
    end: IVec2,
}
impl Drag {
    fn bounds(self) -> (IVec2, IVec2) {
        (self.start.min(self.end), self.start.max(self.end))
    }
}

pub(super) struct Stamp {
    size: IVec2,
    cells: Vec<Cell>,
}
#[derive(Clone, Copy)]
enum Transform {
    Rotate,
    RotateLeft,
    FlipX,
    FlipY,
}

impl Transform {
    fn tile(self, layer: PhysicsLayer, b: &mut Cell) {
        if b[0] == 0 {
            return;
        }
        if layer == Speedup {
            let a = i16::from_le_bytes([b[4], b[5]]) as i32;
            let angle = match self {
                Self::Rotate => a + 90,
                Self::RotateLeft => a - 90,
                Self::FlipX => 180 - a,
                Self::FlipY => -a,
            }
            .rem_euclid(360);
            b[4..].copy_from_slice(&(angle as i16).to_le_bytes());
        } else if matches!(layer, Game | Front | Switch)
            && matches!(b[0], 60 | 61 | 64 | 65 | 67 | 190 | 191 | 197..=202 | 224..=229)
        {
            // IsRotatableTile and CLayerTiles::BrushRotate / BrushFlipX/Y.
            let flags = &mut b[if layer == Switch { 2 } else { 1 }];
            let rotated = *flags & 8 != 0;
            *flags ^= match self {
                Self::RotateLeft => {
                    if rotated {
                        8
                    } else {
                        11
                    }
                }
                Self::Rotate => {
                    if rotated {
                        11
                    } else {
                        8
                    }
                }
                Self::FlipX => {
                    if rotated {
                        2
                    } else {
                        1
                    }
                }
                Self::FlipY => {
                    if rotated {
                        1
                    } else {
                        2
                    }
                }
            };
        }
    }
}

impl Stamp {
    fn at(&self, p: IVec2) -> Cell {
        self.cells[((p.y % self.size.y) * self.size.x + p.x % self.size.x) as usize]
    }
    fn transform(&mut self, layer: PhysicsLayer, t: Transform) {
        let w = self.size.x as usize;
        let h = self.size.y as usize;
        let mut out = vec![[0; 6]; self.cells.len()];
        for (i, &cell) in self.cells.iter().enumerate() {
            let (x, y) = (i % w, i / w);
            let dest = match t {
                Transform::Rotate => x * h + h - 1 - y,
                Transform::RotateLeft => (w - 1 - x) * h + y,
                Transform::FlipX => y * w + w - 1 - x,
                Transform::FlipY => (h - 1 - y) * w + x,
            };
            out[dest] = cell;
            t.tile(layer, &mut out[dest]);
        }
        if matches!(t, Transform::Rotate | Transform::RotateLeft) {
            self.size = IVec2::new(self.size.y, self.size.x);
        }
        self.cells = out;
    }
}

impl Editor {
    fn limit(&self) -> IVec2 {
        let m = self.doc.map();
        IVec2::new(m.width as i32 - 1, m.height as i32 - 1)
    }
    fn region(&mut self, d: Drag) -> Result<()> {
        self.commit();
        let (origin, end) = d.bounds();
        let lo = origin.max(IVec2::ZERO);
        let hi = end.min(self.limit());
        if lo.x > hi.x || lo.y > hi.y {
            return Ok(());
        }
        let size = hi - lo + IVec2::ONE;
        let count = size.x as usize * size.y as usize;
        ensure!(
            count
                <= if d.mode == Mode::Copy {
                    16_384
                } else {
                    1_000_000
                },
            "selection too large"
        );
        let mut cells = Vec::new();
        for y in lo.y..=hi.y {
            for x in lo.x..=hi.x {
                let i = self.doc.map().index(x, y).unwrap();
                if d.mode == Mode::Copy {
                    cells.push(self.doc.layer_cell(self.layer, i).unwrap());
                } else {
                    let tile = if d.mode == Mode::Erase {
                        [0; 6]
                    } else if let Some(stamp) = &self.stamp {
                        stamp.at(IVec2::new(x, y) - origin)
                    } else if self.brush[0] == 0 {
                        [0; 6]
                    } else {
                        self.brush
                    };
                    self.write_cell(i, tile)?;
                }
            }
        }
        self.commit();
        self.status.clear();
        if d.mode == Mode::Copy {
            self.stamp = Some(Stamp { size, cells });
        }
        Ok(())
    }
    pub(super) fn region_input(&mut self, k: &Keys, cell: IVec2, inside: bool) -> bool {
        let ctrl = k.down(KeyCode::ControlLeft) || k.down(KeyCode::ControlRight);
        let shift = k.down(KeyCode::ShiftLeft) || k.down(KeyCode::ShiftRight);
        if self.drag.is_none() && !ctrl {
            for (key, t) in [
                (KeyCode::KeyR, Transform::RotateLeft),
                (KeyCode::KeyT, Transform::Rotate),
                (KeyCode::KeyX, Transform::FlipX),
                (KeyCode::KeyN, Transform::FlipX),
                (KeyCode::KeyY, Transform::FlipY),
                (KeyCode::KeyM, Transform::FlipY),
            ] {
                if k.pressed(key) && !k.ctrl_pressed(key) {
                    if let Some(s) = &mut self.stamp {
                        s.transform(self.layer, t);
                    } else {
                        t.tile(self.layer, &mut self.brush);
                    }
                }
            }
        }
        if k.pressed(KeyCode::Escape) {
            return true;
        }
        if inside && self.drag.is_none() {
            let new = if ctrl && k.clicked() {
                Some(Mode::Copy)
            } else if shift && k.clicked() {
                Some(Mode::Fill)
            } else if shift && k.button_pressed(MouseButton::Right) {
                Some(Mode::Erase)
            } else {
                None
            };
            if let Some(mode) = new {
                self.commit();
                self.drag = Some(Drag {
                    mode,
                    start: cell,
                    end: cell,
                });
            }
        }
        if let Some(mut drag) = self.drag {
            if inside {
                drag.end = cell;
            }
            let held = if drag.mode == Mode::Erase {
                k.button_down(MouseButton::Right)
            } else {
                k.left_down()
            };
            if held {
                self.drag = Some(drag);
            } else {
                self.drag = None;
                if let Err(err) = self.region(drag) {
                    self.status = err.to_string();
                }
            }
            return true;
        }
        if inside
            && let Some(s) = &self.stamp
            && (k.clicked() || k.left_down())
        {
            if k.clicked()
                && let Err(err) = self.region(Drag {
                    mode: Mode::Fill,
                    start: cell,
                    end: cell + s.size - IVec2::ONE,
                })
            {
                self.status = err.to_string();
            }
            return true;
        }
        false
    }
    pub(super) fn preview(&self, renderer: &Renderer, cell: IVec2) {
        let v = self.view();
        let step = v.scale * 32.;
        let (lo, hi, mode) = if let Some(d) = self.drag {
            let (lo, hi) = d.bounds();
            (lo, hi, d.mode)
        } else {
            (
                cell,
                cell + self.stamp.as_ref().map_or(IVec2::ONE, |s| s.size) - IVec2::ONE,
                Mode::Fill,
            )
        };
        let a = lo.max(IVec2::ZERO);
        let b = hi.min(self.limit());
        if a.x > b.x || a.y > b.y {
            return;
        }
        let p = v.screen(a.as_vec2() * 32.);
        let size = (b - a + IVec2::ONE).as_vec2() * step;
        let color = match mode {
            Mode::Erase => PINK,
            Mode::Copy => WHITE,
            Mode::Fill => MINT,
        };
        let c = &renderer.canvas;
        c.draw_rectangle(p.x, p.y, size.x, size.y, color.with_alpha(0.23));
        if self.drag.is_some() || self.stamp.is_some() {
            c.draw_rectangle(p.x, p.y, size.x, 1.5, color);
            c.draw_rectangle(p.x, p.y + size.y - 1.5, size.x, 1.5, color);
            c.draw_rectangle(p.x, p.y, 1.5, size.y, color);
            c.draw_rectangle(p.x + size.x - 1.5, p.y, 1.5, size.y, color);
            let dim = b - a + IVec2::ONE;
            text(
                c,
                &format!("{} × {}", dim.x, dim.y),
                p.x,
                p.y - 5.,
                15,
                color,
            );
        }
        if self.drag.is_some() || step < 10. && (b - a + IVec2::ONE).element_product() > 8192 {
            return;
        }
        let (cols, rows) = v.tiles();
        for y in a.y.max(*rows.start())..=b.y.min(*rows.end()) {
            for x in a.x.max(*cols.start())..=b.x.min(*cols.end()) {
                let at = IVec2::new(x, y);
                let brush = self.stamp.as_ref().map_or(self.brush, |s| s.at(at - lo));
                let pos = v.screen(at.as_vec2() * 32. + Vec2::splat(16.));
                renderer.layer_tile(self.layer, brush, pos, step, 0.65, self.style);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeat_reversed_selection_with_partial_edges_and_one_undo() -> Result<()> {
        let mut e = Editor::new(Document::new(32, 16)?, "Brush".into(), None);
        e.select_layer(Switch);
        let a = [22, 7, 0, 9, 0, 0];
        let b = [23, 7, 0, 11, 0, 0];
        e.paint([2, 4], a);
        e.commit();
        e.paint([3, 4], b);
        e.region(Drag {
            mode: Mode::Copy,
            start: IVec2::new(3, 4),
            end: IVec2::new(2, 4),
        })?;
        let original = digest(&e.doc.encode()?);
        e.region(Drag {
            mode: Mode::Fill,
            start: IVec2::new(-1, 5),
            end: IVec2::new(4, 8),
        })?;
        for y in 5..=8 {
            for x in 0..=4 {
                assert_eq!(
                    e.doc.layer_cell(Switch, 32 * y + x),
                    Some(if x % 2 == 0 { b } else { a })
                );
            }
        }
        assert_eq!(e.undo.back().unwrap().1.len(), 20);
        e.history(false);
        assert_eq!(digest(&e.doc.encode()?), original);
        e.history(true);
        e.region(Drag {
            mode: Mode::Erase,
            start: IVec2::new(4, 8),
            end: IVec2::new(0, 5),
        })?;
        assert_eq!(digest(&e.doc.encode()?), original);
        Ok(())
    }
    #[test]
    fn transform_directional_brush_and_speedup_angles() {
        let mut stamp = Stamp {
            size: IVec2::new(2, 1),
            cells: vec![[29, 4, 50, 0, 20, 0], [29, 1, 7, 0, 14, 1]],
        };
        let original = stamp.cells.clone();
        stamp.transform(Speedup, Transform::Rotate);
        assert_eq!(stamp.size, IVec2::new(1, 2));
        assert_eq!(stamp.cells, [[29, 4, 50, 0, 110, 0], [29, 1, 7, 0, 0, 0]]);
        stamp.transform(Speedup, Transform::FlipY);
        assert_eq!(stamp.cells, [[29, 1, 7, 0, 0, 0], [29, 4, 50, 0, 250, 0]]);
        stamp.transform(Speedup, Transform::FlipY);
        for _ in 0..3 {
            stamp.transform(Speedup, Transform::Rotate)
        }
        assert_eq!(stamp.cells, original);
        let mut stop = [60, 19, 0, 8, 0, 0];
        for flags in [8, 3, 11, 0] {
            Transform::Rotate.tile(Switch, &mut stop);
            assert_eq!(stop, [60, 19, flags, 8, 0, 0]);
        }
        Transform::FlipX.tile(Switch, &mut stop);
        assert_eq!(stop, [60, 19, 1, 8, 0, 0]);
        let mut tele = [27, 5, 0, 0, 0, 0];
        Transform::Rotate.tile(Tele, &mut tele);
        assert_eq!(tele, [27, 5, 0, 0, 0, 0]);
    }
}
