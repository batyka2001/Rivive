//! Receive text from the currently controlled tee. Ignore the other stream
//! so that swapping characters doesn't replay a server-wide announcement.
use super::*;
use rivive::ServerText;
use winit::{
    event::{TouchPhase, WindowEvent},
    keyboard::PhysicalKey,
};

#[derive(Default)]
pub(super) struct Welcome {
    message: String,
    layout: std::cell::RefCell<(f32, Vec<String>)>,
    until: Option<Instant>,
    finger: Option<u64>,
}

impl Welcome {
    fn active(&self, now: Instant) -> bool {
        self.until.is_some_and(|until| now < until)
    }
    fn show(&mut self, msg: String, seconds: u8, now: Instant) {
        self.until =
            (!msg.is_empty() && seconds > 0).then(|| now + Duration::from_secs(seconds.into()));
        self.message = msg;
        *self.layout.get_mut() = Default::default();
    }
    fn panel(size: Vec2) -> Rect {
        let unit = (size.y / 40.).min(size.x / 22.);
        let w = unit * (694. / 32.);
        Rect::new((size.x - w) * 0.5, size.y / 8., w, unit * 26.)
    }
}

impl App {
    pub(super) fn process_server_text(&mut self) {
        let secondary = self.dummy.as_ref().is_some_and(|d| d.active);
        let now = Instant::now();
        for (client, active) in self
            .client
            .iter_mut()
            .map(|c| (c, !secondary))
            .chain(self.dummy.iter_mut().map(|d| (&mut d.client, secondary)))
        {
            for msg in client.drain_server_text() {
                if !active {
                    continue;
                }
                match msg {
                    ServerText::Welcome(msg) => {
                        if self.hud.cl_print_motd != 0 {
                            for line in msg.lines() {
                                self.console.print(format!("[motd] {line}"));
                            }
                        }
                        self.welcome.show(msg, self.hud.cl_motd_time, now);
                    }
                    ServerText::Broadcast(msg) if self.hud.cl_print_broadcasts != 0 => {
                        for line in msg.lines().filter(|s| !s.is_empty()) {
                            self.console.print(format!("[broadcast] {line}"));
                        }
                    }
                    _ => {}
                }
            }
        }
        if self.current_alert().is_some()
            || self.client.as_ref().is_none_or(|c| {
                c.playback().is_some() || c.state() != State::Online && c.motd.is_empty()
            })
        {
            self.welcome.until = None;
        }
    }
    pub(super) fn show_broadcasts(&self) -> bool {
        self.hud.cl_show_broadcasts != 0
            && !self.controls.input.scoreboard
            && !self.welcome.active(Instant::now())
            && self.current_alert().is_none()
    }
    pub(super) fn welcome_input(&mut self, event: &WindowEvent) -> bool {
        if let WindowEvent::Touch(t) = event
            && self.welcome.finger == Some(t.id)
        {
            if matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled) {
                self.welcome.finger = None;
            }
            return true;
        }
        if matches!(event, WindowEvent::Focused(false)) {
            self.welcome.finger = None;
        }
        if !self.welcome.active(Instant::now())
            || !self.keys.focused
            || self.keys.overlay_open()
            || self.controls.chat.is_some()
            || self.controls.picker.is_some()
            || self.keys.held(Action::Emote)
        {
            return false;
        }
        match event {
            WindowEvent::KeyboardInput {
                event,
                is_synthetic: false,
                ..
            } if event.state.is_pressed()
                && !event.repeat
                && event.physical_key == PhysicalKey::Code(KeyCode::Escape) => {}
            WindowEvent::Touch(t)
                if t.phase == TouchPhase::Started
                    && self.keys.camera.cl_touch_controls != 0
                    && !Welcome::panel(self.keys.size)
                        .contains(vec2(t.location.x as f32, t.location.y as f32)) =>
            {
                self.welcome.finger = Some(t.id);
            }
            _ => return false,
        }
        self.welcome.until = None;
        true
    }
    pub(super) fn draw_welcome(&self, c: &Canvas) {
        if !self.welcome.active(Instant::now()) || self.current_alert().is_some() {
            return;
        }
        let panel = Welcome::panel(c.size);
        let step = panel.h / 26.;
        c.rounded(panel, step, BLACK.with_alpha(0.5));
        let size = step.round().max(1.) as u16;
        let mut y = panel.y + step * 1.8;
        let mut layout = self.welcome.layout.borrow_mut();
        if layout.0 != step {
            layout.0 = step;
            layout.1.clear();
            for line in self.welcome.message.split('\n') {
                if line.is_empty() {
                    layout.1.push(String::new());
                } else {
                    let left = 24 - layout.1.len();
                    layout.1.extend(
                        chat::wrap(line, panel.w - 2. * step, |s| c.width(s, size))
                            .into_iter()
                            .take(left)
                            .map(str::to_owned),
                    );
                }
                if layout.1.len() >= 24 {
                    break;
                }
            }
        }
        for line in &layout.1 {
            c.outlined(line, panel.x + step, y, size, WHITE);
            y += step;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replace_clear_and_expire_welcome() {
        let mut w = Welcome::default();
        let t = Instant::now();
        w.show("Hello".into(), 10, t);
        assert!(w.active(t + Duration::from_secs(9)));
        assert!(!w.active(t + Duration::from_secs(10)));
        w.show("New".into(), 1, t);
        assert_eq!(w.message, "New");
        assert!(!w.active(t + Duration::from_secs(1)));
        w.show("Silent".into(), 0, t);
        assert!(!w.active(t));
        w.show(String::new(), 10, t);
        assert!(!w.active(t));
    }
}
