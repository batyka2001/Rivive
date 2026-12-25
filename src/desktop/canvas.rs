mod fallback;
pub use super::vulkan::Texture;
use super::vulkan::{Batch, Frame, Gpu, Vertex};
use anyhow::{Error, Result};
use glam::{Vec2, Vec4, vec2};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    time::Instant,
};

#[derive(Clone, Copy)]
pub struct Color(pub [f32; 4]);
impl Color {
    pub const fn from_hex(v: u32) -> Self {
        Self([
            ((v >> 16) & 255) as f32 / 255.,
            ((v >> 8) & 255) as f32 / 255.,
            (v & 255) as f32 / 255.,
            1.,
        ])
    }
    pub fn with_alpha(mut self, a: f32) -> Self {
        self.0[3] = a;
        self
    }
}
pub const WHITE: Color = Color::from_hex(0xffffff);
pub const BLACK: Color = Color::from_hex(0);
pub const BLUE: Color = Color::from_hex(0x0079f1);
pub const SKYBLUE: Color = Color::from_hex(0x66bfff);
pub const PINK: Color = Color::from_hex(0xff6dc2);

#[derive(Clone, Copy)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
    pub fn contains(self, v: Vec2) -> bool {
        (self.x..self.x + self.w).contains(&v.x) && (self.y..self.y + self.h).contains(&v.y)
    }
    fn corners(self) -> [Vec2; 4] {
        let p = vec2(self.x, self.y);
        [
            p,
            p + vec2(self.w, 0.),
            p + vec2(0., self.h),
            p + vec2(self.w, self.h),
        ]
    }
}

// Bake the stroke once into the glyph atlas. A tinted HUD letter still
// takes one textured quad, including its black outline.
fn outlined_glyph(alpha: &[u8], w: usize, h: usize, radius: usize) -> Vec<u8> {
    let stride = w + radius * 2;
    let mut rgba = vec![0; stride * (h + radius * 2) * 4];
    for (i, &a) in alpha.iter().enumerate().filter(|(_, a)| **a != 0) {
        let (x, y) = (i % w, i / w);
        for dy in 0..=2 * radius {
            for dx in 0..=2 * radius {
                if dx.abs_diff(radius).pow(2) + dy.abs_diff(radius).pow(2)
                    <= radius * radius + radius / 2
                {
                    let edge = &mut rgba[((y + dy) * stride + x + dx) * 4 + 3];
                    *edge = (*edge).max(a);
                }
            }
        }
        let offset = ((y + radius) * stride + x + radius) * 4;
        rgba[offset..offset + 3].fill(a);
    }
    rgba
}

struct Atlas {
    texture: Texture,
    generation: u64,
    x: u32,
    y: u32,
    row: u32,
    glyphs: HashMap<(char, u16, bool), (fontdue::Metrics, Rect)>,
    ascii_advances: HashMap<u16, [f32; 95]>,
    advances: HashMap<(char, u16), f32>,
}
impl Atlas {
    const DIM: u32 = 2048;
    fn new(gpu: &Gpu) -> Self {
        Self {
            texture: gpu.texture(Self::DIM, Self::DIM, None, false),
            generation: 0,
            x: 1,
            y: 1,
            row: 0,
            glyphs: HashMap::new(),
            ascii_advances: HashMap::new(),
            advances: HashMap::new(),
        }
    }
    fn ascii_table(&mut self, font: &fontdue::Font, size: u16) -> &[f32; 95] {
        self.ascii_advances.entry(size).or_insert_with(|| {
            std::array::from_fn(|i| fallback::advance(font, (32 + i as u8) as char, size))
        })
    }
    fn advance(&mut self, font: &fontdue::Font, c: char, size: u16) -> f32 {
        if matches!(c, ' '..='~') {
            return self.ascii_table(font, size)[(c as u32 - 32) as usize];
        }
        *self
            .advances
            .entry((c, size))
            .or_insert_with(|| fallback::advance(font, c, size))
    }
    fn glyph(
        &mut self,
        gpu: &Gpu,
        font: &fontdue::Font,
        c: char,
        px: u16,
        outline: bool,
    ) -> (fontdue::Metrics, Rect) {
        let key = (c, px, outline);
        if let Some(&v) = self.glyphs.get(&key) {
            return v;
        }
        let (mut m, alpha) = fallback::rasterize(font, c, px);
        let rgba = if outline && m.width > 0 && m.height > 0 {
            let radius = (px as usize).div_ceil(16).min(5);
            let pixels = outlined_glyph(&alpha, m.width, m.height, radius);
            m.width += radius * 2;
            m.height += radius * 2;
            m.xmin -= radius as i32;
            m.ymin -= radius as i32;
            pixels
        } else {
            alpha.into_iter().flat_map(|a| [255, 255, 255, a]).collect()
        };
        let (w, h) = (m.width as u32, m.height as u32);
        if self.x + w + 1 > Self::DIM {
            self.x = 1;
            self.y += self.row + 2;
            self.row = 0;
        }
        // Old batches keep their bindings until this frame has been submitted.
        if self.y + h + 1 > Self::DIM {
            self.texture = gpu.texture(Self::DIM, Self::DIM, None, false);
            self.generation += 1;
            self.x = 1;
            self.y = 1;
            self.row = 0;
            self.glyphs.clear();
        }
        let rect = Rect::new(self.x as f32, self.y as f32, w as f32, h as f32);
        if w > 0 && h > 0 {
            self.texture.upload(&gpu.queue, self.x, self.y, w, h, &rgba);
            self.x += w + 2;
            self.row = self.row.max(h);
        }
        self.glyphs.insert(key, (m, rect));
        (m, rect)
    }
}

pub struct Canvas {
    pub gpu: Gpu,
    pub size: Vec2,
    pub start: Instant,
    pub fps: u32,
    pub frame: RefCell<Frame>,
    scale: Cell<f32>,
    offset: Cell<Vec2>,
    menu_clip: Cell<Option<[u32; 4]>>,
    pub(super) white: Texture,
    atlas: RefCell<Atlas>,
    font: fontdue::Font,
}
impl Canvas {
    pub fn new(gpu: Gpu, size: Vec2) -> Result<Self> {
        let font = fontdue::Font::from_bytes(
            include_bytes!("../../assets/DejaVuSans.ttf").as_slice(),
            Default::default(),
        )
        .map_err(Error::msg)?;
        Ok(Self {
            white: gpu.texture(1, 1, Some(&[255; 4]), false),
            atlas: RefCell::new(Atlas::new(&gpu)),
            gpu,
            size,
            start: Instant::now(),
            fps: 0,
            frame: RefCell::default(),
            scale: Cell::new(1.),
            offset: Cell::default(),
            menu_clip: Cell::default(),
            font,
        })
    }
    pub fn begin(&mut self, size: Vec2) {
        self.menu_clip.set(None);
        self.size = size.max(Vec2::ONE);
        self.screen_layout();
        let frame = self.frame.get_mut();
        frame.vertices.clear();
        frame.batches.clear();
        frame.tiles.clear();
        self.clear_background(Color::from_hex(0x122644));
    }
    pub fn present(&mut self) -> Result<()> {
        self.gpu.present(self.frame.get_mut(), self.size)
    }
    pub fn hud_scale(&self, percent: i32) -> f32 {
        (percent as f32 * 0.01 * (self.size.y / 800.).max(1.))
            .min(self.size.x / 710.)
            .min(self.size.y / 370.)
    }
    pub fn hud_layout(&self, percent: i32) -> Vec2 {
        let scale = self.hud_scale(percent);
        self.scale.set(scale);
        self.offset.set(Vec2::ZERO);
        self.size / scale
    }
    pub fn screen_layout(&self) {
        self.scale.set(1.);
        self.offset.set(Vec2::ZERO);
    }
    pub fn menu_layout(&self, mouse: Vec2) -> Vec2 {
        let scale = (self.size / vec2(1024., 720.)).min_element();
        let offset = self.size * 0.5 - vec2(512., 360.) * scale;
        self.scale.set(scale);
        self.offset.set(offset);
        (mouse - offset) / scale
    }
    pub fn clear_background(&self, c: Color) {
        self.draw_rectangle(0., 0., self.size.x, self.size.y, c);
    }
    pub fn png(&self, data: &[u8]) -> Result<Texture> {
        let decoded =
            image::load_from_memory_with_format(data, image::ImageFormat::Png)?.into_rgba8();
        Ok(self
            .gpu
            .texture(decoded.width(), decoded.height(), Some(&decoded), false))
    }
    pub fn tile_layer(
        &self,
        binding: &wgpu::BindGroup,
        view: super::scene::View,
        clip: Vec4,
        tint: Color,
        rect: [i32; 4],
    ) -> bool {
        let mut f = self.frame.borrow_mut();
        if f.tiles.len() >= 8192 {
            return false;
        }
        let lo = vec2(clip.x, clip.y).round().clamp(Vec2::ZERO, self.size);
        let hi = vec2(clip.z, clip.w).round().clamp(Vec2::ZERO, self.size);
        let extent = hi - lo;
        if extent.min_element() <= 0. {
            return true;
        }
        let mul = vec2(2., -2.) / self.size;
        let scale = self.scale.get() * mul;
        let offset = (view.half * self.scale.get() + self.offset.get()) * mul + vec2(-1., 1.);
        let i = f.tiles.len() as u32;
        // Above this point use a single layer quad. A fully zoomed out view
        // can cover more cells than fit in a 32-bit draw count.
        let cells = i64::from(rect[2]) * i64::from(rect[3]);
        let overview = cells > 65_536;
        let edge = if overview { 0. } else { view.scale * 32. };
        f.tiles.push(super::vulkan::TileInstance {
            bounds: rect,
            camera: [view.center.x, view.center.y, view.scale, edge],
            ndc: [scale.x, scale.y, offset.x, offset.y],
            color: tint.0,
        });
        f.batches.push(Batch {
            binding: binding.clone(),
            clip: [lo.x as u32, lo.y as u32, extent.x as u32, extent.y as u32],
            indices: 0..if overview { 6 } else { cells as u32 * 6 },
            tile: Some(i),
        });
        true
    }
    pub fn menu_clip(&self, rect: Option<Rect>) {
        self.menu_clip.set(rect.map(|r| {
            let pixel = |x, y| {
                (vec2(x, y) * self.scale.get() + self.offset.get())
                    .round()
                    .clamp(Vec2::ZERO, self.size)
            };
            let lo = pixel(r.x, r.y);
            let hi = pixel(r.x + r.w, r.y + r.h);
            [
                lo.x as u32,
                lo.y as u32,
                (hi.x - lo.x) as u32,
                (hi.y - lo.y) as u32,
            ]
        }));
    }
    pub fn quad(
        &self,
        texture: Option<&Texture>,
        points: [Vec2; 4],
        uv: [Vec2; 4],
        tint: [Color; 4],
        clip: Option<Vec4>,
    ) {
        let size = self.size;
        let clip = if let Some(c) = clip {
            let min = vec2(c.x, c.y).round().clamp(Vec2::ZERO, size);
            let max = vec2(c.z, c.w).round().clamp(Vec2::ZERO, size);
            let d = max - min;
            if d.min_element() <= 0. {
                return;
            }
            [min.x as u32, min.y as u32, d.x as u32, d.y as u32]
        } else {
            self.menu_clip
                .get()
                .unwrap_or([0, 0, size.x as u32, size.y as u32])
        };
        let binding = &texture.unwrap_or(&self.white).binding;
        let mut frame = self.frame.borrow_mut();
        let first = frame.vertices.len() as u32 / 4 * 6;
        if let Some(last) = frame.batches.last_mut()
            && last.tile.is_none()
            && &last.binding == binding
            && last.clip == clip
        {
            last.indices.end += 6;
        } else {
            frame.batches.push(Batch {
                tile: None,
                binding: binding.clone(),
                clip,
                indices: first..first + 6,
            });
        }
        let mul = vec2(2., -2.) / size;
        let offset = self.offset.get() * mul + vec2(-1., 1.);
        let scale = mul * self.scale.get();
        for k in 0..4 {
            frame.vertices.push(Vertex {
                position: (points[k] * scale + offset).to_array(),
                uv: uv[k].to_array(),
                color: tint[k].0,
            });
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn sprite(
        &self,
        sheet: &Texture,
        source: Rect,
        p: Vec2,
        size: Vec2,
        angle: f32,
        flip: bool,
        color: Color,
    ) {
        let mut uv = source.corners().map(|v| v / sheet.size);
        if flip {
            uv.swap(0, 2);
            uv.swap(1, 3);
        }
        let half = size * 0.5;
        let points = if angle == 0. {
            let other = vec2(half.x, -half.y);
            [p - half, p + other, p - other, p + half]
        } else {
            let rot = Vec2::from_angle(angle);
            let d = rot.rotate(half);
            let other = rot.rotate(vec2(half.x, -half.y));
            [p - d, p + other, p - other, p + d]
        };
        self.quad(Some(sheet), points, uv, [color; 4], None);
    }
    fn solid(&self, p: [Vec2; 4], color: Color) {
        self.quad(None, p, [Vec2::ZERO; 4], [color; 4], None);
    }
    pub fn draw_rectangle(&self, x: f32, y: f32, w: f32, h: f32, c: Color) {
        self.solid(Rect::new(x, y, w, h).corners(), c);
    }
    // Non-overlapping strips keep translucent corners the same opacity as the center.
    pub fn rounded(&self, rect: Rect, radius: f32, color: Color) {
        let Rect { x, y, w, h } = rect;
        let r = radius.min(w * 0.5).min(h * 0.5);
        if r <= 0. {
            return;
        }
        self.draw_rectangle(x, y + r, w, h - 2. * r, color);
        let mut a = vec2(r, 0.);
        for (u, v) in [
            (0.690983, 0.048943),
            (0.412215, 0.190983),
            (0.190983, 0.412215),
            (0.048943, 0.690983),
            (0., 1.),
        ] {
            let b = vec2(u, v) * r;
            for (edge, sign) in [(y, 1.), (y + h, -1.)] {
                let left = |p: Vec2| vec2(x + p.x, edge + sign * p.y);
                let right = |p: Vec2| vec2(x + w - p.x, edge + sign * p.y);
                self.solid([left(a), right(a), left(b), right(b)], color);
            }
            a = b;
        }
    }
    pub fn draw_triangle(&self, a: Vec2, b: Vec2, c: Vec2, tint: Color) {
        self.solid([a, b, a, c], tint);
    }
    pub fn draw_line(&self, x: f32, y: f32, u: f32, v: f32, width: f32, c: Color) {
        let a = vec2(x, y);
        let b = vec2(u, v);
        let n = (b - a).normalize_or_zero().perp() * width * 0.5;
        self.solid([a + n, b + n, a - n, b - n], c);
    }
    pub fn draw_circle(&self, x: f32, y: f32, r: f32, c: Color) {
        let p = vec2(x, y);
        let n = (r * 0.65).clamp(16., 96.) as usize;
        let point =
            |i: usize| p + Vec2::from_angle(std::f32::consts::TAU * i as f32 / n as f32) * r;
        for i in 0..n {
            self.draw_triangle(p, point(i), point(i + 1), c);
        }
    }
    pub fn visible_input<'a>(
        &self,
        shown: &'a str,
        cursor: usize,
        size: u16,
        limit: f32,
    ) -> (&'a str, f32) {
        let mut start = 0;
        let before = &shown[..cursor];
        let mut offset = self.width(before, size);
        for (i, c) in before.char_indices() {
            if offset < limit - 20. {
                break;
            }
            start = i + c.len_utf8();
            offset -= self.width(&before[i..start], size);
        }
        let mut end = cursor;
        let mut width = offset;
        for c in shown[cursor..].chars() {
            let next = end + c.len_utf8();
            width += self.width(&shown[end..next], size);
            if width > limit {
                break;
            }
            end = next;
        }
        let line = &shown[start..end];
        (line, offset)
    }
    pub fn width(&self, s: &str, size: u16) -> f32 {
        if s.is_empty() {
            return 0.;
        }
        let mut atlas = self.atlas.borrow_mut();
        if s.is_ascii() {
            let table = atlas.ascii_table(&self.font, size);
            return s
                .bytes()
                .map(|b| {
                    if (32..=126).contains(&b) {
                        table[(b - 32) as usize]
                    } else {
                        fallback::advance(&self.font, b as char, size)
                    }
                })
                .sum();
        }
        s.chars().map(|c| atlas.advance(&self.font, c, size)).sum()
    }
    pub fn fit(&self, s: &str, width: f32, size: u16) -> String {
        let mut atlas = self.atlas.borrow_mut();
        let mut total = 0.;
        let mut end = 0;
        let mut cut = 0;
        let limit = width - 20.;
        for (i, c) in s.char_indices().take(128) {
            total += atlas.advance(&self.font, c, size);
            end = i + c.len_utf8();
            if total <= limit {
                cut = end;
            }
        }
        if total <= width {
            s[..end].to_owned()
        } else {
            let mut out = String::with_capacity(cut + '…'.len_utf8());
            out.push_str(&s[..cut]);
            out.push('…');
            out
        }
    }
    pub fn text(&self, s: &str, x: f32, y: f32, size: u16, c: Color) {
        self.draw_text(s, x, y, size, c, false);
    }
    pub fn outlined(&self, s: &str, x: f32, y: f32, size: u16, c: Color) {
        self.draw_text(s, x, y, size, c, true);
    }
    fn draw_text(&self, s: &str, mut x: f32, y: f32, size: u16, c: Color, outline: bool) {
        if s.is_empty() {
            return;
        }
        let scale = self.scale.get();
        let px = (size as f32 * scale).round().clamp(1., 192.) as u16;
        let clip = self
            .menu_clip
            .get()
            .unwrap_or([0, 0, self.size.x as u32, self.size.y as u32]);
        let mul = vec2(2., -2.) / self.size;
        let offset = self.offset.get() * mul + vec2(-1., 1.);
        let inv_atlas = Vec2::splat(1. / Atlas::DIM as f32);
        let color = c.0;
        let mut atlas = self.atlas.borrow_mut();
        let mut frame = self.frame.borrow_mut();
        let mut batch_gen = None;
        for ch in s.chars() {
            let (m, src) = atlas.glyph(&self.gpu, &self.font, ch, px, outline);
            if m.width != 0 && m.height != 0 {
                if batch_gen != Some(atlas.generation) {
                    let matches = frame.batches.last().is_some_and(|last| {
                        last.tile.is_none()
                            && last.binding == atlas.texture.binding
                            && last.clip == clip
                    });
                    if !matches {
                        let first = frame.vertices.len() as u32 / 4 * 6;
                        frame.batches.push(Batch {
                            tile: None,
                            binding: atlas.texture.binding.clone(),
                            clip,
                            indices: first..first,
                        });
                    }
                    batch_gen = Some(atlas.generation);
                }
                frame.batches.last_mut().unwrap().indices.end += 6;
                let origin =
                    (vec2(x, y) * scale).round() + vec2(m.xmin as f32, -m.ymin as f32 - src.h);
                let x0 = origin.x * mul.x + offset.x;
                let y0 = origin.y * mul.y + offset.y;
                let x1 = (origin.x + src.w) * mul.x + offset.x;
                let y1 = (origin.y + src.h) * mul.y + offset.y;
                let u0 = src.x * inv_atlas.x;
                let v0 = src.y * inv_atlas.y;
                let u1 = (src.x + src.w) * inv_atlas.x;
                let v1 = (src.y + src.h) * inv_atlas.y;
                frame.vertices.extend_from_slice(&[
                    Vertex {
                        position: [x0, y0],
                        uv: [u0, v0],
                        color,
                    },
                    Vertex {
                        position: [x1, y0],
                        uv: [u1, v0],
                        color,
                    },
                    Vertex {
                        position: [x0, y1],
                        uv: [u0, v1],
                        color,
                    },
                    Vertex {
                        position: [x1, y1],
                        uv: [u1, v1],
                        color,
                    },
                ]);
            }
            x += if size == px {
                m.advance_width
            } else {
                atlas.advance(&self.font, ch, size)
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hud_stroke_extends_on_all_sides_without_filling_corners() {
        let rgba = outlined_glyph(&[255], 1, 1, 1);
        assert_eq!(rgba.len(), 36);
        for i in 0..9 {
            let expected = match i {
                4 => [255; 4],
                1 | 3 | 5 | 7 => [0, 0, 0, 255],
                _ => [0; 4],
            };
            assert_eq!(rgba[i * 4..i * 4 + 4], expected);
        }
    }
}
