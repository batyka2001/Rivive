//! Two independent probes on the existing game connection. The console uses
//! the original 0.6 PING. Only PINGEX can identify a particular browser probe.
use super::*;

const TIMEOUT: Duration = Duration::from_secs(5);
const PERIOD: Duration = Duration::from_secs(600);

#[derive(Default)]
pub(super) struct Probes {
    pub(super) extended: bool,
    next: Option<Instant>,
    pending: Option<(Uuid, Instant)>,
    manual: Option<Instant>,
    reply: Option<Option<Duration>>,
    measured: Option<Duration>,
    updated: bool,
}

impl Probes {
    pub(super) fn pong(&mut self, id: Uuid, now: Instant) {
        if let Some((sent, at)) = self.pending
            && id == sent
        {
            self.pending = None;
            let latency = now.saturating_duration_since(at);
            if latency < TIMEOUT {
                self.measured = Some(latency);
                self.updated = true;
            }
        }
    }
    pub(super) fn legacy_reply(&mut self, now: Instant) {
        if let Some(at) = self.manual.take() {
            let latency = now.saturating_duration_since(at);
            let valid = latency < TIMEOUT;
            self.reply = Some(valid.then_some(latency));
            if valid {
                self.measured = Some(latency);
                self.updated = true;
            }
        }
    }
    fn expire(&mut self, now: Instant) {
        if self
            .manual
            .is_some_and(|t| now.duration_since(t) >= TIMEOUT)
        {
            self.manual = None;
            self.reply = Some(None);
        }
        if self
            .pending
            .is_some_and(|(_, t)| now.duration_since(t) >= TIMEOUT)
        {
            self.pending = None;
        }
    }
}
impl Client {
    pub fn ping(&mut self) -> Result<()> {
        ensure!(
            self.state == State::Online && self.net.0.is_some() && !self.is_dummy,
            "no live server"
        );
        ensure!(self.probes.manual.is_none(), "ping in progress");
        self.net.send(Message::system(22), false)?;
        self.probes.manual = Some(Instant::now());
        self.probes.reply = None;
        Ok(())
    }
    /// Pending, successful round trip, or an expired manual request.
    pub fn take_ping_reply(&mut self) -> Option<Result<Duration>> {
        self.probes
            .reply
            .take()
            .map(|delay| delay.context("ping timeout"))
    }
    pub fn take_server_latency(&mut self) -> Option<(SocketAddr, Duration)> {
        if std::mem::take(&mut self.probes.updated) {
            Some((self.peer, self.probes.measured?))
        } else {
            None
        }
    }
    pub fn server_latency(&self) -> Option<Duration> {
        self.probes.measured
    }
    pub(super) fn probe_server(&mut self, now: Instant) -> Result<()> {
        let p = &mut self.probes;
        p.expire(now);
        if !self.is_dummy
            && p.extended
            && now >= *p.next.get_or_insert(now + Duration::from_millis(500))
        {
            let id = Uuid::new_v4();
            self.net.send(
                Message::system(0)
                    .bytes(PING.as_bytes())
                    .bytes(id.as_bytes()),
                false,
            )?;
            p.pending = Some((id, now));
            p.next = Some(now + PERIOD);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_accept_matching_pongs_and_expire_separately() {
        let now = Instant::now();
        let id = Uuid::new_v4();
        let mut p = Probes {
            pending: Some((id, now)),
            manual: Some(now),
            ..Default::default()
        };
        p.pong(Uuid::nil(), now);
        assert!(p.measured.is_none());
        let delta = Duration::from_millis(25);
        p.pong(id, now + delta);
        p.pong(id, now + 2 * delta);
        assert_eq!(p.measured, Some(delta));
        p.expire(now + TIMEOUT);
        p.legacy_reply(now + TIMEOUT);
        assert_eq!(p.reply, Some(None));
        assert_eq!(p.measured, Some(delta));
        p.pending = Some((id, now));
        p.pong(id, now + TIMEOUT);
        assert_eq!(p.measured, Some(delta));
    }
}
