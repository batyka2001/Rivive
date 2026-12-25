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
    use std::{collections::HashMap, net::UdpSocket, sync::Arc};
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

    struct ProxyClient {
        upstream: UdpSocket,
        client_ack: u16,
        server_ack: u16,
        token: Option<[u8; 4]>,
        frozen: bool,
    }

    struct RedirectProxy {
        socket: UdpSocket,
        upstream: std::net::SocketAddr,
        seven: bool,
        clients: HashMap<std::net::SocketAddr, ProxyClient>,
    }

    impl RedirectProxy {
        fn new(upstream: std::net::SocketAddr, seven: bool) -> Result<Self> {
            let socket = UdpSocket::bind("127.0.0.1:0")?;
            socket.set_nonblocking(true)?;
            Ok(Self {
                socket,
                upstream,
                seven,
                clients: HashMap::new(),
            })
        }

        fn addr(&self) -> Result<std::net::SocketAddr> {
            Ok(self.socket.local_addr()?)
        }

        fn pump(&mut self) -> Result<()> {
            let mut buf = [0u8; 2048];
            loop {
                let (n, src) = match self.socket.recv_from(&mut buf) {
                    Ok(pair) => pair,
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                    Err(e) => return Err(e.into()),
                };
                let entry = match self.clients.entry(src) {
                    std::collections::hash_map::Entry::Occupied(e) => e.into_mut(),
                    std::collections::hash_map::Entry::Vacant(e) => {
                        let up = UdpSocket::bind("127.0.0.1:0")?;
                        up.set_nonblocking(true)?;
                        up.connect(self.upstream)?;
                        e.insert(ProxyClient {
                            upstream: up,
                            client_ack: 0,
                            server_ack: 0,
                            token: None,
                            frozen: false,
                        })
                    }
                };
                if !entry.frozen {
                    if n >= 2 {
                        entry.client_ack = u16::from_be_bytes([buf[0] & 3, buf[1]]);
                    }
                    let _ = entry.upstream.send(&buf[..n]);
                }
            }
            for (&client_addr, entry) in &mut self.clients {
                loop {
                    let n = match entry.upstream.recv(&mut buf) {
                        Ok(n) => n,
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                        Err(e) => return Err(e.into()),
                    };
                    if entry.frozen {
                        continue;
                    }
                    if n >= 2 {
                        entry.server_ack = u16::from_be_bytes([buf[0] & 3, buf[1]]);
                    }
                    if self.seven {
                        if n >= 7 {
                            entry.token = Some(buf[3..7].try_into().unwrap());
                        }
                    } else if n >= 12
                        && (buf[0] & 0x10) != 0
                        && buf[3] == 2
                        && &buf[4..8] == b"TKEN"
                    {
                        entry.token = Some(buf[8..12].try_into().unwrap());
                    }
                    let _ = self.socket.send_to(&buf[..n], client_addr);
                }
            }
            Ok(())
        }

        fn send_redirect(&mut self, client_port: u16, target_port: u16) -> Result<()> {
            let (&client_addr, entry) = self
                .clients
                .iter_mut()
                .find(|(addr, _)| addr.port() == client_port)
                .context("proxy client not found")?;
            entry.frozen = true;
            let mut msg = vec![1u8];
            msg.extend(uuid::uuid!("4efe406a-7774-33f1-bfde-1806ff6d1528").as_bytes());
            let mut b = (target_port & 0x3f) as u8;
            let mut rest = target_port >> 6;
            if rest != 0 {
                b |= 0x80;
            }
            msg.push(b);
            while rest != 0 {
                let mut next = (rest & 0x7f) as u8;
                rest >>= 7;
                if rest != 0 {
                    next |= 0x80;
                }
                msg.push(next);
            }
            let seq = (entry.client_ack + 1) & 1023;
            let split = if self.seven { 6 } else { 4 };
            let mask = (1u8 << split) - 1;
            let mut body = vec![
                64 | (msg.len() >> split) as u8,
                (msg.len() as u8 & mask) | (((seq >> 2) as u8) & !mask),
                seq as u8,
            ];
            body.extend(&msg);
            if !self.seven
                && let Some(token) = entry.token
            {
                body.extend(token);
            }
            let mut pkt = vec![(entry.server_ack >> 8) as u8, entry.server_ack as u8, 1u8];
            if self.seven {
                pkt.extend(entry.token.context("missing 0.7 token")?);
            }
            pkt.extend(body);
            self.socket.send_to(&pkt, client_addr)?;
            Ok(())
        }
    }

    fn poll_with_proxy(
        a: &mut App,
        proxy: &mut RedirectProxy,
        step: &str,
        done: impl Fn(&App) -> bool,
    ) -> Result<()> {
        let view = View::new(Vec2::ZERO, 1., a.keys.size);
        let start = Instant::now();
        while !done(a) {
            ensure!(
                start.elapsed() < Duration::from_secs(12),
                "timeout {step}, main {:?}, dummy {:?}",
                a.client.as_ref().map(|c| (c.state(), c.map_name.as_str())),
                a.dummy
                    .as_ref()
                    .map(|d| (d.client.state(), d.active, d.client.map_name.as_str()))
            );
            proxy.pump()?;
            a.update_players(view)?;
            proxy.pump()?;
            std::thread::sleep(Duration::from_millis(2));
        }
        Ok(())
    }

    fn server_redirect_pair(seven: bool, dummy_first: bool, control_dummy: bool) -> Result<()> {
        let (_first, addr_a) = crate::test_server::start_with(&["sv_sixup 1"])?;
        let (_second, addr_b) =
            crate::test_server::start_with(&["sv_sixup 1", "sv_map LearnToPlay"])?;
        let mut proxy = RedirectProxy::new(addr_a, seven)?;
        let mut a = app();
        let free = (0..2)
            .map(|_| UdpSocket::bind("127.0.0.1:0"))
            .collect::<std::io::Result<Vec<_>>>()?;
        let main_port = free[0].local_addr()?.port();
        let dummy_port = free[1].local_addr()?.port();
        drop(free);
        a.command("bindaddr 127.0.0.1")?;
        a.command(&format!("cl_port {main_port}"))?;
        a.command(&format!("cl_dummy_port {dummy_port}"))?;
        let scheme = if seven { "tw-0.7+udp://" } else { "" };
        a.command(&format!("connect {scheme}{}", proxy.addr()?))?;
        poll_with_proxy(&mut a, &mut proxy, "main online on A", |a| {
            a.client
                .as_ref()
                .is_some_and(|c| c.state() == State::Online && c.snapshots >= 3)
        })?;
        a.command("dummy_connect")?;
        poll_with_proxy(&mut a, &mut proxy, "dummy online on A", |a| {
            a.dummy
                .as_ref()
                .is_some_and(|d| d.client.state() == State::Online && d.client.snapshots >= 3)
        })?;
        if control_dummy {
            a.command("cl_dummy 1")?;
            assert!(a.dummy.as_ref().is_some_and(|d| d.active));
        }
        if dummy_first {
            proxy.send_redirect(dummy_port, addr_b.port())?;
            poll_with_proxy(&mut a, &mut proxy, "dummy disconnected on A", |a| {
                a.dummy.is_none()
            })?;
            proxy.send_redirect(main_port, addr_b.port())?;
        } else {
            proxy.send_redirect(main_port, addr_b.port())?;
            proxy.send_redirect(dummy_port, addr_b.port())?;
        }
        poll_with_proxy(&mut a, &mut proxy, "pair online on B", |a| {
            a.client.as_ref().is_some_and(|c| {
                c.state() == State::Online && c.map_name == "LearnToPlay" && c.snapshots >= 2
            }) && a.dummy.as_ref().is_some_and(|d| {
                d.client.state() == State::Online
                    && d.active == control_dummy
                    && d.client.snapshots >= 2
            })
        })?;
        assert_eq!(a.client.as_ref().unwrap().local_port(), Some(main_port));
        assert_eq!(
            a.dummy.as_ref().unwrap().client.local_port(),
            Some(dummy_port)
        );
        assert!(Arc::ptr_eq(
            a.dummy.as_ref().unwrap().client.map.as_ref().unwrap(),
            a.client.as_ref().unwrap().map.as_ref().unwrap()
        ));
        Ok(())
    }

    #[test]
    #[ignore = "requires two local DDNET_SERVER instances"]
    fn server_redirect_transfers_dummy_pair_06() -> Result<()> {
        server_redirect_pair(false, false, false)?;
        server_redirect_pair(false, true, true)?;
        Ok(())
    }

    #[test]
    #[ignore = "requires two local DDNET_SERVER instances with maps7"]
    fn server_redirect_transfers_dummy_pair_07() -> Result<()> {
        server_redirect_pair(true, false, true)?;
        server_redirect_pair(true, true, false)?;
        Ok(())
    }

    #[test]
    #[ignore = "requires two local DDNET_SERVER instances"]
    fn dummy_only_server_redirect_disconnects_without_rejoining() -> Result<()> {
        let (_first, addr_a) = crate::test_server::start_with(&["sv_sixup 1"])?;
        let (_second, addr_b) =
            crate::test_server::start_with(&["sv_sixup 1", "sv_map LearnToPlay"])?;
        let mut proxy = RedirectProxy::new(addr_a, true)?;
        let mut a = app();
        a.command(&format!("connect tw-0.7+udp://{}", proxy.addr()?))?;
        poll_with_proxy(&mut a, &mut proxy, "main online", |a| {
            a.client
                .as_ref()
                .is_some_and(|c| c.state() == State::Online && c.snapshots >= 3)
        })?;
        a.command("dummy_connect")?;
        poll_with_proxy(&mut a, &mut proxy, "dummy online", |a| {
            a.dummy
                .as_ref()
                .is_some_and(|d| d.client.state() == State::Online && d.client.snapshots >= 3)
        })?;
        let dummy_port = a.dummy.as_ref().unwrap().client.local_port().unwrap();
        proxy.send_redirect(dummy_port, addr_b.port())?;
        poll_with_proxy(&mut a, &mut proxy, "dummy dropped", |a| a.dummy.is_none())?;
        let view = View::new(Vec2::ZERO, 1., a.keys.size);
        for _ in 0..20 {
            proxy.pump()?;
            a.update_players(view)?;
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(a.dummy.is_none());
        assert_eq!(a.client.as_ref().unwrap().state(), State::Online);
        assert_eq!(a.client.as_ref().unwrap().map_name, "Tutorial");
        Ok(())
    }
}
