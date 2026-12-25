//! One overlay for both local connections, independent of the broadcast HUD.
use super::*;
use rivive::ImportantAlert;
use std::cell::Cell;
use winit::{
    event::{TouchPhase, WindowEvent},
    keyboard::PhysicalKey,
};

#[derive(Default)]
pub(super) struct Display {
    last: Option<Instant>,
    hit: Cell<Option<(Instant, Rect)>>,
    finger: Option<u64>,
}

impl App {
    pub(super) fn current_alert(&self) -> Option<&ImportantAlert> {
        self.client
            .iter()
            .chain(self.dummy.iter().map(|d| &d.client))
            .filter(|c| c.state() == State::Online)
            .filter_map(|c| c.alert.as_ref())
            .max_by_key(|a| a.received)
    }

    pub(super) fn log_alert(&mut self) -> bool {
        let Some(a) = self.current_alert() else {
            return false;
        };
        if self.alerts.last == Some(a.received) {
            return false;
        }
        let tag = if a.moderator {
            "moderator_alert"
        } else {
            "server_alert"
        };
        let received = a.received;
        let msg = a.message.clone();
        self.alerts.last = Some(received);
        for line in msg.lines().filter(|l| !l.is_empty()) {
            self.console.print(format!("[{tag}] {line}"));
        }
        self.client.as_ref().is_some_and(|c| c.playback().is_none())
    }

    pub(super) fn alert_input(&mut self, event: &WindowEvent) -> bool {
        if let WindowEvent::Touch(t) = event
            && self.alerts.finger == Some(t.id)
        {
            if matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled) {
                self.alerts.finger = None;
            }
            return true;
        }
        if matches!(event, WindowEvent::Focused(false)) {
            self.alerts.finger = None;
        }
        if !self.keys.focused
            || self.keys.overlay_open()
            || self.controls.chat.is_some()
            || self.controls.picker.is_some()
            || self.keys.held(Action::Emote)
        {
            return false;
        }
        let now = Instant::now();
        let Some(a) = self.current_alert().filter(|a| a.can_dismiss(now)) else {
            return false;
        };
        let received = a.received;
        match event {
            WindowEvent::KeyboardInput {
                event,
                is_synthetic: false,
                ..
            } if event.state.is_pressed()
                && !event.repeat
                && matches!(
                    event.physical_key,
                    PhysicalKey::Code(KeyCode::Escape | KeyCode::Tab)
                ) => {}
            WindowEvent::Touch(t)
                if t.phase == TouchPhase::Started
                    && self.keys.camera.cl_touch_controls != 0
                    && self.alerts.hit.get().is_some_and(|(since, r)| {
                        since == received
                            && r.contains(vec2(t.location.x as f32, t.location.y as f32))
                    }) =>
            {
                self.alerts.finger = Some(t.id);
            }
            _ => return false,
        }
        for c in self
            .client
            .iter_mut()
            .chain(self.dummy.iter_mut().map(|d| &mut d.client))
        {
            if let Some(alert) = &mut c.alert {
                alert.dismiss(now);
            }
        }
        true
    }

    pub(super) fn draw_alert(&self, c: &Canvas) {
        self.alerts.hit.set(None);
        if self.exporting && self.hud.cl_video_show_important_alerts == 0 {
            return;
        }
        let Some(a) = self.current_alert() else {
            return;
        };
        let now = Instant::now();
        let alpha = a.opacity(now);
        if alpha <= 0. {
            return;
        }
        let tr = language(self.ru);
        let title = if a.moderator {
            tr("Moderator alert", "Сообщение модератора")
        } else {
            tr("Server alert", "Предупреждение сервера")
        };
        let scale = (c.size.y / 300.).min(c.size.x / 320.).clamp(0.65, 6.);
        let center = c.size.x * 0.5;
        let outlined = |s: &str, y: f32, size: u16, color: Color| {
            c.outlined(s, center - c.width(s, size) * 0.5, y, size, color);
        };
        let top = c.size.y * (40. / 300.);
        let title_size = (20. * scale).round() as u16;
        let mut size = (16. * scale).round() as u16;
        let width = c.size.x * 0.93;
        let limit = c.size.y * 0.9;
        let mut lines = Vec::new();
        let y = top + 30. * scale;
        loop {
            lines.clear();
            for line in a.message.split('\n') {
                if line.is_empty() {
                    lines.push("");
                } else {
                    lines.extend(chat::wrap(line, width, |s| c.width(s, size)));
                }
            }
            if size <= 12 || y + lines.len() as f32 * size as f32 * 1.2 <= limit {
                break;
            }
            size = (size * 4 / 5).max(12);
        }
        let title = ui::fit(c, title, width, title_size);
        outlined(
            &title,
            top + title_size as f32,
            title_size,
            Color::from_hex(0xff3939).with_alpha(alpha),
        );
        let mut w = c.width(&title, title_size);
        let mut bottom = y;
        for line in lines {
            bottom += size as f32 * 1.2;
            if bottom > limit {
                break;
            }
            w = w.max(c.width(line, size));
            outlined(line, bottom, size, WHITE.with_alpha(alpha));
        }
        let hint_alpha = a.hint_opacity(now);
        if hint_alpha > 0. {
            let touch = self.keys.camera.cl_touch_controls != 0;
            let hint = if touch {
                tr("Tap to dismiss", "Коснитесь, чтобы закрыть")
            } else {
                tr("Press Esc or Tab to dismiss", "Закрыть по Esc или Tab")
            };
            let font = (6. * scale).round().max(11.) as u16;
            outlined(hint, top - 2. * scale, font, WHITE.with_alpha(hint_alpha));
            if touch {
                w = w.max(c.width(hint, font));
                let pad = 10. * scale;
                let y = top - 8. * scale - pad;
                self.alerts.hit.set(Some((
                    a.received,
                    Rect::new(center - w / 2. - pad, y, w + 2. * pad, bottom - y + pad),
                )));
            }
        }
    }
}
