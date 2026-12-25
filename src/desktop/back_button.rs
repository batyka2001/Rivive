//! A tap acts as Escape. A drag moves the button without activating
//! controls below it. Track a single pointer until release or cancellation.
use super::*;
use winit::event::{MouseButton, TouchPhase, WindowEvent};

#[derive(Clone, Copy, PartialEq)]
enum Pointer {
    Mouse,
    Finger(u64),
}
struct Drag {
    source: Pointer,
    start: Vec2,
    offset: Vec2,
    moved: bool,
}
#[derive(Default)]
pub(super) struct BackButton {
    drag: Option<Drag>,
}

impl App {
    fn back_rect(&self) -> Option<Rect> {
        if self.options.cl_back_button == 0 || !self.keys.focused || self.exporting {
            return None;
        }
        let captured = self
            .client
            .as_ref()
            .is_some_and(|c| c.state() == State::Online && c.playback().is_none())
            && !self.keys.released
            && !self.keys.overlay_open()
            && self.controls.chat.is_none();
        if captured && self.keys.camera.cl_touch_controls == 0 {
            return None;
        }
        let size = self.keys.size;
        let side = (size.y * 0.1).min(size.x);
        let pos = vec2(
            self.options.cl_back_button_x as f32,
            self.options.cl_back_button_y as f32,
        ) * size
            / 1_000_000.;
        let pos = pos.clamp(Vec2::ZERO, size - Vec2::splat(side));
        Some(Rect::new(pos.x, pos.y, side, side))
    }

    pub(super) fn back_input(&mut self, event: &WindowEvent) -> bool {
        if matches!(
            event,
            WindowEvent::Focused(false) | WindowEvent::Occluded(true)
        ) {
            self.back.drag = None;
            return false;
        }
        let (source, phase, p) = match event {
            WindowEvent::Touch(t) => (
                Pointer::Finger(t.id),
                t.phase,
                vec2(t.location.x as f32, t.location.y as f32),
            ),
            WindowEvent::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } => (
                Pointer::Mouse,
                if state.is_pressed() {
                    TouchPhase::Started
                } else {
                    TouchPhase::Ended
                },
                self.keys.cursor,
            ),
            WindowEvent::CursorMoved { position, .. } if self.back.drag.is_some() => (
                Pointer::Mouse,
                TouchPhase::Moved,
                vec2(position.x as f32, position.y as f32),
            ),
            _ => return false,
        };
        let rect = self.back_rect();
        if phase == TouchPhase::Started && self.back.drag.is_none() {
            let Some(r) = rect.filter(|r| r.contains(p)) else {
                return false;
            };
            if source == Pointer::Mouse
                && self
                    .client
                    .as_ref()
                    .is_some_and(|c| c.state() == State::Online)
                && !self.keys.overlay_open()
                && !self.keys.released
                && self.controls.chat.is_none()
                && self.active_client().playback().is_none()
            {
                return false;
            }
            self.back.drag = Some(Drag {
                source,
                start: p,
                offset: vec2(r.x, r.y) - p,
                moved: false,
            });
            return true;
        }
        let Some(drag) = self.back.drag.as_mut().filter(|d| d.source == source) else {
            return false;
        };
        if source == Pointer::Mouse {
            self.keys.cursor = p;
        }
        if let Some(r) = rect {
            let size = self.keys.size;
            drag.moved |= p.distance(drag.start) > size.y / 120.;
            if drag.moved && phase != TouchPhase::Cancelled {
                let pos = (p + drag.offset).clamp(Vec2::ZERO, size - Vec2::splat(r.w));
                let unit = (pos / size * 1_000_000.).round();
                self.options.cl_back_button_x = unit.x as i32;
                self.options.cl_back_button_y = unit.y as i32;
            } else if phase == TouchPhase::Ended && r.contains(p) {
                self.keys.touch_menu();
            }
        }
        if matches!(phase, TouchPhase::Ended | TouchPhase::Cancelled) {
            self.back.drag = None;
        }
        true
    }
    pub(super) fn draw_back(&self, c: &Canvas) {
        let Some(r) = self.back_rect() else {
            return;
        };
        c.screen_layout();
        let alpha = if self.back.drag.is_some() {
            0.9
        } else if r.contains(self.keys.cursor) {
            0.7
        } else {
            0.5
        };
        c.rounded(r, r.w * 0.2, BLACK.with_alpha(alpha));
        let x = r.x + r.w * 0.32;
        let y = r.y + r.h * 0.5;
        let d = r.w * 0.2;
        for dy in [-d, d] {
            c.draw_line(x, y, x + d, y + dy, r.w * 0.055, WHITE);
        }
        c.draw_line(x, y, x + 2. * d, y, r.w * 0.055, WHITE);
    }
}
