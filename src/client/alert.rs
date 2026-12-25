//! DDNet extended server and moderator messages. The minimum display time
//! follows the UI clock, even when the demo timeline is paused.
use super::*;

pub(super) const SERVER: Uuid = uuid!("035206dc-9f8b-315c-9abf-5ab9153a857c");
pub(super) const MODERATOR: Uuid = uuid!("d7c55683-7983-32f0-8d9a-877434ea19d5");
const MINIMUM: Duration = Duration::from_secs(5);

#[derive(Debug)]
pub struct ImportantAlert {
    pub moderator: bool,
    pub message: String,
    pub received: Instant,
    dismissed: Option<Instant>,
}
impl ImportantAlert {
    pub(super) fn parse(kind: Uuid, mut r: Reader<'_>) -> Result<Self> {
        let text = r.string()?;
        let message = text[..text.floor_char_boundary(1023)]
            .chars()
            .filter(|&c| c == '\n' || !c.is_control())
            .collect();
        Ok(Self {
            moderator: kind == MODERATOR,
            message,
            received: Instant::now(),
            dismissed: None,
        })
    }
    pub fn opacity(&self, now: Instant) -> f32 {
        self.dismissed.map_or(1., |at| {
            (1. - now.saturating_duration_since(at).as_secs_f32()).max(0.)
        })
    }
    pub fn can_dismiss(&self, now: Instant) -> bool {
        self.dismissed.is_none() && now.saturating_duration_since(self.received) >= MINIMUM
    }
    pub fn hint_opacity(&self, now: Instant) -> f32 {
        (now.saturating_duration_since(self.received)
            .saturating_sub(MINIMUM)
            .as_secs_f32())
        .min(1.)
            * self.opacity(now)
    }
    pub fn dismiss(&mut self, now: Instant) -> bool {
        if !self.can_dismiss(now) {
            return false;
        }
        self.dismissed = Some(now);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vital_only_bounded_utf8_replacement_and_dismissal() -> Result<()> {
        let socket = std::net::UdpSocket::bind("127.0.0.1:0")?;
        let mut c = Client::connect(socket.local_addr()?, Config::default())?;
        let packet = |id: Uuid, s: &str| Message::game(0).bytes(id.as_bytes()).string(s);
        let msg = packet(SERVER, "Line 1\nLine 2");
        c.message(false, Reader(&msg.0))?;
        assert!(c.alert.is_none());
        c.message(true, Reader(&msg.0))?;
        let a = c.alert.as_mut().unwrap();
        let t = a.received;
        assert!(!a.moderator && a.message == "Line 1\nLine 2");
        assert!(!a.dismiss(t + Duration::from_millis(4999)));
        assert_eq!(a.hint_opacity(t + Duration::from_millis(5500)), 0.5);
        assert!(a.dismiss(t + MINIMUM));
        assert!(!a.dismiss(t + MINIMUM));
        assert_eq!(a.opacity(t + Duration::from_millis(5500)), 0.5);
        assert_eq!(a.opacity(t + Duration::from_secs(6)), 0.);
        c.message(true, Reader(&packet(MODERATOR, &"Ж".repeat(600)).0))?;
        let a = c.alert.as_ref().unwrap();
        assert!(a.moderator);
        assert_eq!(a.message.len(), 1022);
        assert_eq!(a.opacity(a.received), 1.);
        Ok(())
    }
}
