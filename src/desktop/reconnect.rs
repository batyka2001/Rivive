use super::*;
use rivive::{Resume, RetryReason};

pub(super) struct Pending {
    pub reason: RetryReason,
    pub at: Instant,
    ticket: Resume,
    password: String,
    dummy: bool,
}
impl App {
    pub(super) fn connection_failed(&mut self, e: anyhow::Error) {
        self.error = format!("{e:#}");
        self.console.error(self.error.clone());
        if self.local.is_some() {
            if let Some(editor) = &mut self.editor {
                editor.status = self.error.clone();
            }
            self.disconnect();
            return;
        }
        let next = e.downcast_ref::<RetryReason>().and_then(|&reason| {
            let delay = match reason {
                RetryReason::Timeout => self.reconnect_timeout,
                RetryReason::Full => self.reconnect_full,
            };
            if delay == 0 {
                return None;
            }
            Some(Pending {
                reason,
                at: Instant::now() + Duration::from_secs(delay),
                ticket: self.client.as_ref()?.resume_ticket()?,
                password: std::mem::take(&mut self.config.password),
                dummy: self.restore_dummy || self.dummy.is_some(),
            })
        });
        self.disconnect();
        self.pending = next;
    }
    pub(super) fn retry_now(&mut self) -> Result<()> {
        let pending = self.pending.take().context("no pending connection")?;
        let mut cfg = self.config.clone();
        cfg.password.clone_from(&pending.password);
        let c = pending.ticket.reconnect(cfg)?;
        self.config.password = pending.password;
        self.client = Some(c);
        self.restore_dummy = pending.dummy;
        self.error.clear();
        self.keys.reset();
        Ok(())
    }
    pub(super) fn retry_dummy(&mut self) {
        if self.restore_dummy
            && self
                .client
                .as_ref()
                .is_some_and(|c| c.state() == State::Online)
        {
            self.restore_dummy = false;
            if self.dummy.is_none()
                && let Err(e) = self.set_dummy_connection(true)
            {
                self.notice = Some((e.to_string(), Instant::now()));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cancellation_and_retries_preserve_only_the_intended_session() -> Result<()> {
        let mut app = App::new(vec2(800., 600.), Config::default(), None, true);
        let socket = std::net::UdpSocket::bind("127.0.0.1:0")?;
        let peer = socket.local_addr()?;
        app.config.password = "temporary".into();
        app.client = Some(Client::connect(peer, app.config.clone())?);
        app.connection_failed(RetryReason::Timeout.into());
        assert!(app.config.password.is_empty());
        assert!(app.pending.is_some());
        app.retry_now()?;
        assert_eq!(app.config.password, "temporary");
        app.connection_failed(RetryReason::Full.into());
        app.disconnect();
        assert!(app.pending.is_none() && app.config.password.is_empty());
        app.client = Some(Client::connect(peer, app.config.clone())?);
        app.reconnect_full = 0;
        app.connection_failed(RetryReason::Full.into());
        assert!(app.pending.is_none());
        app.client = Some(Client::connect(peer, app.config.clone())?);
        app.connection_failed(anyhow::anyhow!("wrong password"));
        assert!(app.pending.is_none());
        Ok(())
    }
}
