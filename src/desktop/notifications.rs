//! Desktop notifications are consumed even while focused. Switching windows
//! must never expose an earlier whisper or prompt a second time for a vote.
use super::*;

#[derive(Default)]
pub(super) struct Desktop {
    events: Events,
    #[cfg(target_os = "linux")]
    worker: Option<linux::Worker>,
}

impl Desktop {
    pub(super) fn update(&mut self, app: &mut App) -> bool {
        self.events.poll(app, |_title, _message| {
            #[cfg(target_os = "linux")]
            if std::env::var_os("DBUS_SESSION_BUS_ADDRESS").is_some() {
                self.worker
                    .get_or_insert_with(linux::Worker::new)
                    .post(_title, _message);
            }
        })
    }
}

#[derive(Default)]
struct Events {
    seen: Option<Instant>,
    last_chat: Option<Instant>,
}

impl Events {
    fn poll(&mut self, app: &mut App, mut send: impl FnMut(&str, &str)) -> bool {
        let new_alert = app.log_alert();
        let now = Instant::now();
        let since = self.seen.replace(now);
        if app.keys.focused
            || app.options.cl_shownotifications == 0
            || app.exporting
            || app.client.as_ref().is_none_or(|c| c.playback().is_some())
        {
            return false;
        }
        let tr = language(app.ru);
        let mut flash = false;
        if new_alert && let Some(alert) = app.current_alert() {
            let title = if alert.moderator {
                tr("Moderator alert", "Сообщение модератора")
            } else {
                tr("Server alert", "Предупреждение сервера")
            };
            send(title, &alert.message);
            flash = true;
        }
        let connections = || {
            app.client
                .iter()
                .chain(app.dummy.iter().map(|d| &d.client))
                .filter(|c| c.state() == State::Online)
        };
        let fresh = |at: Instant| since.is_none_or(|last| at > last);
        if let Some((_, msg)) = connections()
            .filter(|c| c.rcon.authenticated)
            .filter_map(|c| c.rcon.latest_vote.as_ref())
            .find(|(at, _)| fresh(*at))
        {
            send(tr("Vote", "Голосование"), msg);
            flash = true;
        }
        // One message can arrive on both connections. Keep only the newest
        // accepted highlight and exclude our own two tees and server lines.
        if self
            .last_chat
            .is_none_or(|last| now.saturating_duration_since(last) >= Duration::from_millis(300))
            && let Some(line) = connections()
                .flat_map(|c| c.messages.iter().rev().take_while(|m| fresh(m.received)))
                .filter(|m| m.highlighted && !m.server && m.channel != 2 && m.sender >= 0)
                .filter(|m| {
                    !connections()
                        .any(|c| c.snapshot().and_then(|s| s.local_id()) == Some(m.sender))
                })
                .max_by_key(|m| m.received)
        {
            self.last_chat = Some(now);
            send(
                tr("Chat", "Чат"),
                if app.options.cl_streamer_mode != 0 {
                    tr("New message", "Новое сообщение")
                } else {
                    line
                },
            );
            flash = true;
        }
        flash
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use super::*;
    use dbus::{
        arg::{PropMap, Variant},
        blocking::Connection,
    };
    use std::sync::mpsc::{SyncSender, sync_channel};

    const SERVICE: &str = "org.freedesktop.Notifications";
    const PATH: &str = "/org/freedesktop/Notifications";
    struct Notice {
        title: String,
        body: String,
        posted: Instant,
    }

    // No subprocess, shell or command-line arguments containing chat text.
    // Notifications are optional, bounded and never wait on the render thread.
    pub(super) struct Worker(SyncSender<Notice>);
    impl Worker {
        pub(super) fn new() -> Self {
            let (tx, rx) = sync_channel::<Notice>(4);
            let _ = std::thread::Builder::new()
                .name("desktop-notices".into())
                .spawn(move || {
                    let mut bus = None;
                    for notice in rx {
                        if notice.posted.elapsed() > Duration::from_secs(2) {
                            continue;
                        }
                        if bus.is_none() {
                            bus = Connection::new_session().ok();
                        }
                        if let Some(conn) = &bus
                            && notify(conn, notice).is_err()
                        {
                            bus = None;
                        }
                    }
                });
            Self(tx)
        }
        pub(super) fn post(&self, title: &str, text: &str) {
            let _ = self.0.try_send(Notice {
                title: format!("Rivive · {title}"),
                body: body(text),
                posted: Instant::now(),
            });
        }
    }

    pub(super) fn body(text: &str) -> String {
        let mut out = String::new();
        for ch in text.chars().take(1024) {
            match ch {
                '&' => out.push_str("&amp;"),
                '<' => out.push_str("&lt;"),
                '>' => out.push_str("&gt;"),
                '"' => out.push_str("&quot;"),
                '\'' => out.push_str("&apos;"),
                '\n' => out.push(ch),
                _ if ch.is_control() => out.push(' '),
                _ => out.push(ch),
            }
        }
        out
    }

    fn notify(bus: &Connection, n: Notice) -> Result<(), dbus::Error> {
        let proxy = bus.with_proxy(SERVICE, PATH, Duration::from_millis(750));
        let mut hints = PropMap::new();
        hints.insert("suppress-sound".to_owned(), Variant(Box::new(true)));
        hints.insert("transient".to_owned(), Variant(Box::new(true)));
        let _: (u32,) = proxy.method_call(
            SERVICE,
            "Notify",
            (
                "Rivive",
                0u32,
                "applications-games",
                n.title,
                n.body,
                Vec::<String>::new(),
                hints,
                5000i32,
            ),
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[cfg(target_os = "linux")]
    fn escape_notification_markup_and_cap_unicode() {
        assert_eq!(
            linux::body("<a>\0 & 'x'\nПривет"),
            "&lt;a&gt;  &amp; &apos;x&apos;\nПривет"
        );
        assert_eq!(linux::body(&"🦀".repeat(2048)).chars().count(), 1024);
    }

    #[test]
    fn preferences_and_demo_suppression() -> Result<()> {
        let mut app = App::new(vec2(1280., 800.), Config::default(), None, true);
        assert_eq!(app.options.cl_shownotifications, 1);
        app.command("cl_shownotifications 0")?;
        assert_eq!(prefs::Preferences::panel(&app)["cl_shownotifications"], 0);
        assert!(app.command("cl_shownotifications 2").is_err());
        app.command("cl_shownotifications 1")?;
        app.config.maps = Some("tests/fixtures".into());
        app.open_demo(std::path::Path::new("tests/fixtures/ddnet7_81a2cb137.demo"))?;
        app.keys.focused = false;
        let mut desktop = Desktop::default();
        app.client.as_mut().unwrap().seek_demo(5.)?;
        assert!(!desktop.update(&mut app));
        #[cfg(target_os = "linux")]
        assert!(desktop.worker.is_none());
        Ok(())
    }
    #[test]
    #[ignore = "requires DDNET_SERVER and loopback UDP"]
    fn focused_filtered_and_background_notices_on_original_server() -> Result<()> {
        let (server, addr) = crate::test_server::start_with(&[
            "sv_vote_delay 0",
            "sv_join_vote_delay 0",
            "sv_max_clients_per_ip 4",
        ])?;
        let password = uuid::Uuid::new_v4().simple().to_string();
        std::fs::write(
            server.1.join("test.fifo"),
            format!("sv_rcon_password {password}\n"),
        )?;
        let cfg = |name: &str| Config {
            name: name.into(),
            cache: None,
            ..Config::default()
        };
        let mut a = App::new(vec2(1280., 800.), cfg("Runner"), None, true);
        a.keys.focused = true;
        a.command(&format!("connect {addr}"))?;
        let mut g = Client::connect(addr, cfg("Guest"))?;
        let view = View::new(Vec2::ZERO, 1., a.keys.size);
        let until =
            |a: &mut App, g: &mut Client, done: fn(&Client, &Client) -> bool| -> Result<()> {
                let start = Instant::now();
                while !done(a.active_client(), g) {
                    anyhow::ensure!(
                        start.elapsed() < Duration::from_secs(6),
                        "server events timed out: {:?}",
                        a.active_client().messages
                    );
                    a.update_players(view)?;
                    g.update(&Input::default())?;
                    std::thread::sleep(Duration::from_millis(3));
                }
                Ok(())
            };
        until(&mut a, &mut g, |c, g| {
            c.state() == State::Online
                && g.state() == State::Online
                && c.snapshot()
                    .is_some_and(|s| s.objects(PLAYER_INFO).any(|(id, _)| s.name(id) == "Guest"))
        })?;
        let mut events = Events::default();
        let mut sent = Vec::new();
        let poll = |events: &mut Events, a: &mut App, sent: &mut Vec<String>| {
            events.poll(a, |_, msg| sent.push(msg.to_owned()))
        };
        g.say("Runner: focused", false)?;
        until(&mut a, &mut g, |c, _| {
            c.messages.iter().any(|m| m.contains("focused"))
        })?;
        assert!(!poll(&mut events, &mut a, &mut sent));
        a.keys.focused = false;
        assert!(!poll(&mut events, &mut a, &mut sent));
        g.say("RunnerUp ordinary", false)?;
        until(&mut a, &mut g, |c, _| {
            c.messages.iter().any(|m| m.contains("ordinary"))
        })?;
        assert!(!poll(&mut events, &mut a, &mut sent));
        g.say("Runner: hello", false)?;
        until(&mut a, &mut g, |c, _| {
            c.messages.iter().any(|m| m.contains("Runner: hello"))
        })?;
        assert!(poll(&mut events, &mut a, &mut sent));
        assert_eq!(sent, ["Guest: Runner: hello"]);
        assert!(!poll(&mut events, &mut a, &mut sent));
        g.say("/w Runner private", false)?;
        until(&mut a, &mut g, |c, _| {
            c.messages
                .iter()
                .any(|m| m.channel == 3 && m.contains("private"))
        })?;
        events.last_chat = Some(Instant::now() - Duration::from_millis(301));
        assert!(poll(&mut events, &mut a, &mut sent));
        assert!(sent[1].contains("private"));
        let fifo = server.1.join("test.fifo");
        a.command("cl_shownotifications 0")?;
        std::fs::write(&fifo, "server_alert Disabled\n")?;
        until(&mut a, &mut g, |c, _| c.alert.is_some())?;
        assert!(!poll(&mut events, &mut a, &mut sent));
        a.command("cl_shownotifications 1")?;
        assert!(!poll(&mut events, &mut a, &mut sent));
        std::fs::write(&fifo, "server_alert Check me\n")?;
        until(&mut a, &mut g, |c, _| {
            c.alert.as_ref().is_some_and(|n| n.message == "Check me")
        })?;
        assert!(poll(&mut events, &mut a, &mut sent));
        assert_eq!(sent[2], "Check me");
        a.client.as_mut().unwrap().rcon_auth("", &password)?;
        until(&mut a, &mut g, |c, g| {
            c.rcon.authenticated && !g.vote_options.is_empty()
        })
        .context("wait for RCON and vote options")?;
        assert!(!poll(&mut events, &mut a, &mut sent));
        let option = g
            .vote_options
            .iter()
            .position(|v| v == "Rivive-test")
            .context("missing vote option")?;
        g.call_vote(option, "test")?;
        until(&mut a, &mut g, |c, _| c.rcon.latest_vote.is_some())
            .with_context(|| format!("wait for option vote, guest chat {:?}", g.messages))?;
        assert!(g.rcon.latest_vote.is_none());
        assert!(poll(&mut events, &mut a, &mut sent));
        assert_eq!(sent[3], "Rivive-test (test)");
        assert!(!poll(&mut events, &mut a, &mut sent));
        Ok(())
    }
}
