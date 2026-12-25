//! Socket settings are session-local except the three preferred ports.
//! A running transport owns its UDP socket until disconnect.
use super::*;
use anyhow::ensure;
use rivive::UdpBinding;

impl App {
    pub(super) fn sync_map_download(&mut self) {
        let m = &mut self.config.map_download;
        m.connect_ms = self.options.cl_map_download_connect_timeout_ms as u32;
        m.low_speed_limit = self.options.cl_map_download_low_speed_limit as u32;
        m.low_speed_time = self.options.cl_map_download_low_speed_time as u32;
        for c in self
            .client
            .iter_mut()
            .chain(self.dummy.iter_mut().map(|d| &mut d.client))
        {
            c.set_map_download(m);
        }
    }
    pub(super) fn set_connection_value(&mut self, name: &str, value: i32) -> Result<()> {
        self.config.connection.set(name, value)?;
        for client in self
            .client
            .iter_mut()
            .chain(self.dummy.iter_mut().map(|d| &mut d.client))
        {
            client.set_connection_settings(self.config.connection);
        }
        Ok(())
    }
    pub(super) fn socket_setting(&self, name: &str) -> &UdpBinding {
        match name {
            "cl_contact_port" => &self.browser.contact,
            "cl_dummy_port" => &self.dummy_bind,
            _ => &self.config.bind,
        }
    }

    pub(super) fn set_port(&mut self, name: &str, port: u16) -> u16 {
        let slot = match name {
            "cl_contact_port" => &mut self.browser.contact,
            "cl_dummy_port" => &mut self.dummy_bind,
            _ => &mut self.config.bind,
        };
        *slot = slot.with_port(port);
        slot.port()
    }

    fn reset_sockets(&mut self, host: &str) -> Result<()> {
        // Validate before releasing any previously reserved ports.
        let base = UdpBinding::new(host, 0)?;
        base.reserve()?;
        base.release_idle();
        let main = self.client.as_ref().and_then(Client::local_port);
        let dummy = self.dummy.as_ref().and_then(|d| d.client.local_port());
        self.config.bind.release_idle();
        self.dummy_bind.release_idle();
        self.browser.contact.release_idle();
        self.config.bind = base.with_port(self.config.bind.port());
        self.dummy_bind = base.with_port(self.dummy_bind.port());
        self.browser.contact = base.with_port(self.browser.contact.port());
        let tr = language(self.ru);
        for (label, binding, active) in [
            ("main", &self.config.bind, main),
            ("dummy", &self.dummy_bind, dummy),
            ("contact", &self.browser.contact, None),
        ] {
            if let Some(port) = active {
                self.console.print(format!(
                    "{label}  {port}  ·  {}",
                    tr(
                        "active, changes on reconnect",
                        "активен, изменения после переподключения"
                    )
                ));
            } else {
                let local = binding.reserve()?;
                let port = binding.port();
                if port != 0 && port != local.port() {
                    self.console.error(format!(
                        "{label}  {port}  ·  {}",
                        tr(
                            "port unavailable, using automatic port",
                            "порт занят, выбран свободный"
                        )
                    ));
                }
                self.console.print(format!("{label}  {local}"));
            }
        }
        Ok(())
    }

    pub(super) fn network_command(&mut self, name: &str, arg: &str) -> Result<()> {
        let host = self.config.bind.host().to_owned();
        match name {
            "bindaddr" => {
                if !arg.is_empty() {
                    self.reset_sockets(&binds::decode_argument(arg))?;
                }
                self.console
                    .print(format!("bindaddr  {}", self.config.bind.host()));
            }
            "net_reset" => {
                ensure!(arg.is_empty(), "net_reset");
                self.reset_sockets(&host)?;
            }
            _ => {
                if !arg.is_empty() {
                    let port = arg
                        .parse::<u16>()
                        .with_context(|| format!("{name} 0 / 1024–65535"))?;
                    let previous = self.socket_setting(name).port();
                    self.set_port(name, port);
                    if let Err(e) = self.reset_sockets(&host) {
                        self.set_port(name, previous);
                        return Err(e);
                    }
                }
                self.console
                    .print(format!("{name}  {}", self.socket_setting(name).port()));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::UdpSocket;
    fn app() -> App {
        let mut a = App::new(
            vec2(1024., 720.),
            Config {
                cache: None,
                ..Default::default()
            },
            None,
            true,
        );
        a.keys.focused = true;
        a
    }
    #[test]
    fn reset_only_replaces_idle_sockets_and_preserves_preferences() -> Result<()> {
        let mut a = app();
        // Avoid the ephemeral port range used by parallel local-server tests.
        let blocker = (18000..19000)
            .find_map(|port| UdpSocket::bind(("127.0.0.1", port)).ok())
            .context("no free loopback test port")?;
        let requested = blocker.local_addr()?;
        a.command("bindaddr 127.0.0.1")?;
        a.command(&format!("cl_port {}", requested.port()))?;
        let actual = a.config.bind.reserve()?;
        assert_ne!(actual.port(), requested.port());
        assert_eq!(actual.ip(), requested.ip());
        assert!(a.command("bindaddr bad address").is_err());
        assert_eq!(a.config.bind.reserve()?, actual);
        assert!(a.command("cl_port 65536").is_err());
        assert!(a.command("net_reset 1").is_err());
        drop(blocker);
        // A concurrently spawned server can briefly inherit the descriptor
        // between fork and exec. Wait until the OS releases it.
        for _ in 0..50 {
            if UdpSocket::bind(requested).is_ok() {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        a.command("net_reset")?;
        assert_eq!(a.config.bind.reserve()?, requested);
        a.command("cl_contact_port 443")?;
        assert_eq!(a.browser.contact.port(), 0);
        a.command("cl_dummy_port 1010")?;
        assert_eq!(a.dummy_bind.port(), 0);
        let p = prefs::Preferences::panel(&a);
        assert_eq!(p["cl_port"], requested.port());
        assert!(p.get("bindaddr").is_none());
        a.command("reset bindaddr")?;
        assert!(a.config.bind.host().is_empty());
        Ok(())
    }

    fn poll(a: &mut App, step: &str, done: impl Fn(&App) -> bool) -> Result<()> {
        let view = View::new(Vec2::ZERO, 1., a.keys.size);
        let start = Instant::now();
        while !done(a) {
            ensure!(
                start.elapsed() < Duration::from_secs(9),
                "timeout {step}, main {:?}, dummy {:?}",
                a.client
                    .as_ref()
                    .map(|c| (c.state(), c.rcon.authenticated, c.snapshots)),
                a.dummy.as_ref().map(|d| (
                    d.client.state(),
                    d.client.rcon.authenticated,
                    d.client.snapshots
                ))
            );
            a.update_players(view)?;
            std::thread::sleep(Duration::from_millis(2));
        }
        Ok(())
    }

    fn original(seven: bool) -> Result<()> {
        let pw = uuid::Uuid::new_v4().simple().to_string();
        let key = if seven {
            format!("sv_rcon_password {pw}")
        } else {
            format!("auth_add pilot admin {pw}")
        };
        let (_server, addr) = crate::test_server::start_with(&["sv_sixup 1", &key])?;
        let mut a = app();
        let free = (0..4)
            .map(|_| UdpSocket::bind("127.0.0.1:0"))
            .collect::<std::io::Result<Vec<_>>>()?;
        let ports = free
            .iter()
            .map(|s| s.local_addr().unwrap().port())
            .collect::<Vec<_>>();
        drop(free);
        a.command("bindaddr 127.0.0.1")?;
        for (k, p) in ["cl_port", "cl_dummy_port", "cl_contact_port"]
            .into_iter()
            .zip(&ports)
        {
            a.command(&format!("{k} {p}"))?;
        }
        let info = a.browser.contact.query_server(addr, seven)?;
        assert_eq!(info.0.map, "Tutorial");
        assert_eq!(a.browser.contact.reserve()?.port(), ports[2]);
        let scheme = if seven { "tw-0.7+udp://" } else { "" };
        a.command(&format!("connect {scheme}{addr}"))?;
        poll(&mut a, "online", |a| {
            a.active_client().state() == State::Online
        })?;
        a.command("dummy_connect")?;
        poll(&mut a, "dummy", |a| {
            a.dummy
                .as_ref()
                .is_some_and(|d| d.client.state() == State::Online)
        })?;
        a.command("cl_predict_dummy 0")?;
        for client in [a.active_client(), &a.dummy.as_ref().unwrap().client] {
            assert_eq!(client.prediction_options().get("cl_predict_dummy"), Some(0));
            let id = client.snapshot().unwrap().local_id().unwrap();
            let now = Instant::now();
            let before = client.render_pose(id, now).unwrap().position;
            let reference = client.server_position(id, now).unwrap();
            assert!(reference.iter().all(|n| n.is_finite()));
            assert_eq!(client.render_pose(id, now).unwrap().position, before);
        }
        a.command("toggle cl_predict_dummy 0 1")?;
        assert_eq!(
            a.dummy
                .as_ref()
                .unwrap()
                .client
                .prediction_options()
                .get("cl_predict_dummy"),
            Some(1)
        );
        a.command("conn_timeout 25")?;
        a.command("toggle conn_resend_requests_per_second 7 10")?;
        for client in [a.active_client(), &a.dummy.as_ref().unwrap().client] {
            assert_eq!(
                client
                    .connection_settings()
                    .field("conn_timeout")
                    .unwrap()
                    .0,
                25
            );
            assert_eq!(
                client
                    .connection_settings()
                    .field("conn_resend_requests_per_second")
                    .unwrap()
                    .0,
                7
            );
        }
        let n = a.active_client().snapshots;
        let m = a.dummy.as_ref().unwrap().client.snapshots;
        a.command(&format!("cl_port {}", ports[3]))?;
        a.command("net_reset")?;
        assert_eq!(a.active_client().local_port(), Some(ports[0]));
        assert_eq!(
            a.dummy.as_ref().unwrap().client.local_port(),
            Some(ports[1])
        );
        assert_eq!(a.browser.contact.reserve()?.port(), ports[2]);
        assert!(a.command("rcon status").is_err());
        let auth = if seven {
            format!("rcon_auth \"{pw}\"")
        } else {
            format!("rcon_login pilot \"{pw}\"")
        };
        a.command(&auth)?;
        poll(&mut a, "RCON on both connections", |a| {
            a.active_client().rcon.authenticated
                && a.dummy.as_ref().unwrap().client.rcon.authenticated
        })?;
        a.command("cl_dummy 1")?;
        a.command("rcon status")?;
        poll(&mut a, "dummy status", |a| {
            a.active_client()
                .rcon
                .lines
                .iter()
                .any(|s| s.contains("Rust tee"))
        })?;
        a.command("rcon logout")?;
        poll(&mut a, "dummy logout", |a| {
            !a.active_client().rcon.authenticated
        })?;
        assert!(a.command("rcon status").is_err());
        a.command("cl_dummy 0")?;
        assert!(a.active_client().rcon.authenticated);
        a.command("rcon status")?;
        poll(&mut a, "main status", |a| {
            a.active_client()
                .rcon
                .lines
                .iter()
                .any(|s| s.contains("Rust tee"))
        })?;
        assert!(a.active_client().snapshots > n && a.dummy.as_ref().unwrap().client.snapshots > m);
        assert_eq!(a.active_client().resyncs, 0);
        a.command("rcon logout")?;
        poll(&mut a, "main logout", |a| {
            !a.active_client().rcon.authenticated
        })?;
        a.command("reconnect")?;
        poll(&mut a, "rebind", |a| {
            a.active_client().state() == State::Online
        })?;
        assert_eq!(a.active_client().local_port(), Some(ports[3]));
        assert_eq!(a.active_client().connection_settings(), a.config.connection);
        assert!(!a.active_client().rcon.authenticated);
        eprintln!(
            "0.{} main {} dummy {} contact {} reconnected {}",
            if seven { 7 } else { 6 },
            ports[0],
            ports[1],
            ports[2],
            ports[3]
        );
        Ok(())
    }
    #[test]
    #[ignore = "requires DDNET_SERVER"]
    fn ports_and_named_rcon_on_original_server() -> Result<()> {
        original(false)
    }
    #[test]
    #[ignore = "requires DDNET_SERVER"]
    fn ports_and_sixup_rcon_on_original_server() -> Result<()> {
        original(true)
    }
}
