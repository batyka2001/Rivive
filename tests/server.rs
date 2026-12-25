//! Run with DDNET_SERVER=/path/to/DDNet-Server cargo test --test server -- --ignored --nocapture
use anyhow::{Context, Result, ensure};
use rivive::{
    Client, Config, Input, State,
    snapshot::{CHARACTER, DDNET_CHARACTER, PLAYER_INFO},
};
use std::{
    fs,
    net::UdpSocket,
    thread::sleep,
    time::{Duration, Instant},
};
mod support;
#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn play_on_original_server() -> Result<()> {
    let (server, addr) = join_with_loss(false)?;
    let mut cached = Client::connect(
        addr,
        Config {
            name: "Runner".into(),
            colors: rivive::TeeColors {
                enabled: true,
                body: 0x55ff00,
                feet: 0xaaff00,
            },
            clan: "Rivive".into(),
            country: 276,
            dummy_name: "Observer".into(),
            visuals: true,
            maps: None,
            cache: Some(server.1.join("cache")),
            ..Config::default()
        },
    )?;
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(6) && cached.state() != State::Online {
        cached.update(&Input::default())?;
        ensure!(
            cached.state() != State::Downloading,
            "cache miss on reconnect"
        );
        sleep(Duration::from_millis(2));
    }
    ensure!(
        cached.state() == State::Online && cached.map.is_some(),
        "cached reconnect failed"
    );
    println!("Reconnected with cached map");
    let mut observer = cached.connect_dummy()?;
    ensure!(
        !observer.dummy_allowed(),
        "dummy may not open another connection"
    );
    let start = Instant::now();
    let mut stage = 0;
    let mut camera = Input::default();
    while start.elapsed() < Duration::from_secs(8) && stage < 6 {
        cached.update(&Input::default())?;
        let shown = rivive::ViewInfo {
            size: [1420, 860],
            camera: [1250, 311, 57],
            show_others: 0,
            spectator_count: true,
        };
        cached.update_view(shown)?;
        observer.update_view(rivive::ViewInfo {
            camera: [1000, 0, 0],
            ..shown
        })?;
        observer.update(&camera)?;
        ensure!(
            observer.state() != State::Downloading,
            "dummy downloaded map again"
        );
        let Some(s) = observer.snapshot() else {
            sleep(Duration::from_millis(2));
            continue;
        };
        let player = s
            .objects(PLAYER_INFO)
            .find(|(id, p)| p[2] >= 0 && s.name(*id) == "Runner")
            .map(|(id, _)| id);
        match stage {
            0 if player.is_some()
                && cached.snapshot().is_some_and(|s| {
                    s.local_id()
                        .is_some_and(|id| s.get(CHARACTER, id).is_some())
                }) =>
            {
                let id = s.local_id().context("missing dummy ID")?;
                ensure!(
                    s.name(id) == "Observer" && s.skin(id) == "bluekitty",
                    "wrong dummy profile"
                );
                ensure!(Some(id) != player, "dummy overwrote main player");
                let main = player.unwrap();
                ensure!(
                    s.colors(main) == Some([0x55ff00, 0xaaff00]) && s.colors(id).is_none(),
                    "profile colors did not round-trip"
                );
                ensure!(
                    s.clan(main) == "Rivive" && s.country(main) == Some(276),
                    "missing player info"
                );
                ensure!(
                    std::sync::Arc::ptr_eq(
                        cached.map.as_ref().unwrap(),
                        observer.map.as_ref().unwrap()
                    ),
                    "duplicate map"
                );
                cached.emoticon(2)?;
                stage = 1;
            }
            1 if player.is_some_and(|id| observer.emoticons.get(&id).is_some_and(|e| e.0 == 2)) => {
                observer.set_spectator(true)?;
                stage = 2;
            }
            2 if s.spectating() && player.is_some() => {
                observer.follow(player)?;
                stage = 3;
            }
            3 if s.spectator_view().is_some_and(|(id, _)| Some(id) == player) => {
                ensure!(
                    s.camera_info() == Some([1250, 311, 57]),
                    "camera info mismatch: {:?}",
                    s.camera_info()
                );
                if cached.snapshot().and_then(|v| v.spectator_count()) != Some(1) {
                    sleep(Duration::from_millis(2));
                    continue;
                }
                println!("DDNet forwarded camera and one spectator through snapshots");
                observer.follow(None)?;
                camera.spec_cam = true;
                camera.target = [710, 530];
                stage = 4;
            }
            4 if s.spectator_view() == Some((-1, camera.target)) => {
                observer.set_spectator(false)?;
                camera = Input::default();
                stage = 5;
            }
            5 if !s.spectating()
                && s.local_id()
                    .is_some_and(|id| s.get(CHARACTER, id).is_some()) =>
            {
                stage = 6;
            }
            _ => {}
        }
        sleep(Duration::from_millis(2));
    }
    ensure!(stage == 6, "spectator test stopped at stage {stage}");
    println!("Dummy shared the map, received an emoticon, spectated and resumed play");
    cached.sounds.clear();
    let start = Instant::now();
    let mut predicted = false;
    let mut shot = Input {
        target: [100, 0],
        ..Input::default()
    };
    while start.elapsed() < Duration::from_secs(3) {
        shot.set_fire(start.elapsed().as_millis() % 500 < 100);
        cached.update(&shot)?;
        let now = Instant::now();
        if !predicted && cached.predicted_attack(now).is_some() {
            let initial = cached.prediction_options();
            for name in [
                "cl_predict",
                "cl_antiping",
                "cl_antiping_grenade",
                "cl_antiping_gunfire",
            ] {
                let mut options = initial;
                options.set(name, 0)?;
                cached.set_prediction_options(options);
                assert!(cached.predicted_attack(now).is_none());
                assert!(cached.render_projectiles(now).all(|p| !p.predicted));
            }
            cached.set_prediction_options(initial);
            assert!(cached.predicted_attack(now).is_some());
            predicted = true;
        }

        observer.update(&Input {
            target: [-100, 1],
            jump: start.elapsed().as_millis() % 600 < 100,
            ..Default::default()
        })?;
        if predicted
            && observer.preinputs_received > 0
            && cached
                .sounds
                .iter()
                .any(|e| e.id == 0 && e.position.is_some())
        {
            break;
        }
        sleep(Duration::from_millis(2));
    }
    ensure!(
        cached
            .sounds
            .iter()
            .any(|e| e.id == 0 && e.position.is_some()),
        "server gunshot lost its world position"
    );
    ensure!(predicted, "no local weapon prediction");
    cached.set_predict_weapons(false);
    assert!(cached.predicted_attack(Instant::now()).is_none());
    assert!(
        cached
            .render_projectiles(Instant::now())
            .all(|p| !p.predicted)
    );
    cached.set_predict_weapons(true);
    ensure!(observer.preinputs_received > 0, "missing DDNet PreInput");
    println!(
        "Received positional gunshot and {} valid preinputs from DDNet-Server",
        observer.preinputs_received
    );
    let metrics = cached.network_stats().unwrap();
    assert!(metrics.sent_bytes > metrics.sent_packets && metrics.sent_packets > 2);
    assert!(metrics.received_bytes > metrics.received_packets && metrics.snapshots > 0);
    assert_eq!(metrics.invalid_packets, 0);
    assert_eq!(cached.server_info.as_ref().unwrap().map, "Tutorial");
    assert_eq!(cached.tuning_parameters().count(), 47);
    assert!(cached.tuning_zone().is_some());
    let (info, rtt) = rivive::server_info::query(addr)?;
    assert_eq!(info.clients, 2);
    for name in ["Runner", "Observer"] {
        ensure!(
            info.roster.iter().any(|p| p.name == name),
            "missing {name} in UDP roster"
        );
    }
    println!("Verified UDP player list for both clients, info RTT {rtt:?}");
    cached.update_profile(&Config {
        name: "Runner".into(),
        dummy_name: "Observer".into(),
        skin: "bluekitty".into(),
        ..Config::default()
    })?;
    let changed = Instant::now();
    loop {
        cached.update(&Input::default())?;
        observer.update(&Input::default())?;
        if observer.snapshot().is_some_and(|s| {
            s.objects(PLAYER_INFO).any(|(id, _)| {
                s.name(id) == "Runner"
                    && s.skin(id) == "bluekitty"
                    && s.colors(id).is_none()
                    && s.clan(id).is_empty()
            })
        }) {
            break;
        }
        ensure!(
            changed.elapsed() < Duration::from_secs(8),
            "server did not apply changed profile"
        );
        sleep(Duration::from_millis(2));
    }
    println!("Verified player colors and live profile change from dummy socket");
    ensure!(
        cached.chat.commands.contains_key("team"),
        "missing DDNet /team completion"
    );
    cached.chat.ignore("Observer", true)?;
    observer.say("ignored chat", false)?;
    let start = Instant::now();
    loop {
        cached.update(&Input::default())?;
        observer.update(&Input::default())?;
        if observer.messages.iter().any(|m| m.contains("ignored chat")) {
            break;
        }
        ensure!(
            start.elapsed() < Duration::from_secs(2),
            "missing chat echo"
        );
        sleep(Duration::from_millis(2));
    }
    cached.update(&Input::default())?;
    ensure!(!cached.messages.iter().any(|m| m.contains("ignored chat")));
    cached.chat.ignore("Observer", false)?;
    let mut foes = rivive::Contacts::default();
    foes.add("Observer", "")?;
    cached.set_foes(foes);
    cached.sounds.clear();
    observer.say("/w Runner filtered whisper", false)?;
    let start = Instant::now();
    while !observer
        .messages
        .iter()
        .any(|m| m.contains("filtered whisper"))
        || start.elapsed() < Duration::from_millis(400)
    {
        cached.update(&Input::default())?;
        observer.update(&Input::default())?;
        ensure!(
            start.elapsed() < Duration::from_secs(3),
            "filtered whisper not sent"
        );
        sleep(Duration::from_millis(2));
    }
    assert!(
        !cached
            .messages
            .iter()
            .any(|m| m.contains("filtered whisper"))
    );
    assert!(!cached.sounds.iter().any(|s| s.id == 34));
    cached.set_foes(Default::default());
    cached.sounds.clear();
    observer.say("/w Runner local whisper", false)?;
    let start = Instant::now();
    loop {
        cached.update(&Input::default())?;
        observer.update(&Input::default())?;
        if cached.messages.iter().any(|m| {
            m.channel == 3 && m.highlighted && m.name == "Observer" && m.contains("local whisper")
        }) && observer.messages.iter().any(|m| {
            m.channel == 2 && !m.highlighted && m.name == "Runner" && m.contains("local whisper")
        }) {
            break;
        }
        ensure!(
            start.elapsed() < Duration::from_secs(2),
            "whisper not received. Sender {:?} Receiver {:?}",
            observer.messages,
            cached.messages
        );
        sleep(Duration::from_millis(2));
    }
    ensure!(cached.sounds.iter().any(|s| s.id == 34));
    println!(
        "Verified {} chat commands, ignore, whisper direction and sound",
        cached.chat.commands.len()
    );
    drop(observer);
    let start = Instant::now();
    cached.say("still online", false)?;
    shot.set_fire(false);
    while start.elapsed() < Duration::from_secs(3) {
        cached.update(&shot)?;
        if cached
            .snapshot()
            .is_some_and(|s| s.objects(PLAYER_INFO).count() == 1)
            && cached
                .messages
                .iter()
                .any(|m| m.contains("Runner: still online"))
            && cached
                .sounds
                .iter()
                .any(|e| e.id == 33 && e.position.is_none())
        {
            return Ok(());
        }
        sleep(Duration::from_millis(2));
    }
    anyhow::bail!("main connection did not recover after dummy disconnect")
}

#[test]
#[ignore = "requires original DDNet server with maps7 and loopback UDP"]
fn sixup_packet_loss() -> Result<()> {
    join_with_loss(true)?;
    Ok(())
}

fn join_with_loss(sixup: bool) -> Result<(support::Server, std::net::SocketAddr)> {
    let (server, addr) = if sixup {
        support::start_with(&["sv_sixup 1"])?
    } else {
        support::start()?
    };
    let (info, _) = if sixup {
        rivive::server_info::query7(addr)?
    } else {
        rivive::server_info::query(addr)?
    };
    ensure!(
        info.map == "Tutorial" && info.players == 0,
        "incorrect server info"
    );
    // Route the connection over loopback and discard a map packet in each
    // direction. The real peers must recover through their vital queues.
    let relay = UdpSocket::bind("127.0.0.1:0")?;
    relay.set_nonblocking(true)?;
    let mut peer = None;
    let (mut drop_request, mut drop_response) = (true, true);
    let mut retransmit = false;
    let mut client = Client::connect(
        relay.local_addr()?,
        Config {
            sixup,
            maps: None,
            cache: Some(server.1.join("cache")),
            ..Config::default()
        },
    )?;
    let start = Instant::now();
    let mut previous = client.state();
    let mut downloaded = false;
    let mut origin = None;
    let mut moved = false;
    let mut sent = false;
    let mut ping_reply = None;
    let mut automatic = None;
    let input = Input {
        direction: 1,
        target: [100, -50],
        ..Default::default()
    };
    while start.elapsed() < Duration::from_secs(14) {
        let mut buf = [0; 1400];
        while let Ok((n, source)) = relay.recv_from(&mut buf) {
            let from_server = source == addr;
            let to = if from_server {
                peer.context("no client")?
            } else {
                peer = Some(source);
                addr
            };
            if !from_server && buf[0] & (if sixup { 8 } else { 0x40 }) != 0 {
                retransmit = true;
            }
            if let Some((received, total)) = client.progress()
                && received > total / 8
            {
                if from_server && drop_response && n > 500 {
                    drop_response = false;
                    continue;
                }
                if !from_server && drop_request && received > total / 2 && n >= 3 && buf[2] > 0 {
                    drop_request = false;
                    continue;
                }
            }
            relay.send_to(&buf[..n], to)?;
        }
        client
            .update(&input)
            .with_context(|| format!("state {:?}", client.state()))?;
        if client.state() != previous {
            previous = client.state();
            println!("{previous:?} {:?}", client.map_name);
        }
        downloaded |= client.state() == State::Downloading;
        if let Some(s) = client.snapshot()
            && let Some(id) = s.local_id()
            && let Some(c) = s.get(CHARACTER, id)
        {
            ensure!(
                s.name(id) == "Rust tee",
                "unexpected local player {:?}",
                s.name(id)
            );
            ensure!(
                s.extended(DDNET_CHARACTER).any(|(i, _)| i == id),
                "missing extended character"
            );
            ensure!(client.character_position(id).is_some(), "prediction failed");
            moved |= *origin.get_or_insert(c[1]) != c[1];
            if !sent {
                client.say("hello from Rust", false)?;
                client.ping()?;
                ensure!(client.ping().is_err(), "overlapping legacy pings");
                sent = true;
            }
        }
        if let Some(reply) = client.take_ping_reply() {
            ping_reply = Some(reply?);
            client.take_server_latency();
        } else if let Some((addr, delay)) = client.take_server_latency() {
            assert_eq!(addr, relay.local_addr()?);
            automatic = Some(delay);
        }
        if moved
            && automatic.is_some()
            && ping_reply.is_some()
            && client.snapshots >= 30
            && client
                .messages
                .iter()
                .any(|m| m.contains("hello from Rust"))
        {
            break;
        }
        sleep(Duration::from_millis(2));
    }
    println!(
        "PING_REPLY {:?}, PONGEX {:?}",
        ping_reply.context("no manual reply")?,
        automatic.context("no extended ping")?
    );
    println!(
        "snapshots={} resyncs={} moved={moved} chat={:?}",
        client.snapshots, client.resyncs, client.messages
    );
    ensure!(
        !drop_request && !drop_response && retransmit,
        "loss recovery was not exercised"
    );
    ensure!(
        downloaded && client.map_name == "Tutorial" && client.map.is_some(),
        "map download failed"
    );
    ensure!(
        client.snapshots >= 30 && client.resyncs == 0 && moved,
        "failed to play"
    );
    ensure!(
        client
            .messages
            .iter()
            .any(|m| m.contains("hello from Rust")),
        "missing chat echo"
    );
    ensure!(
        fs::read_dir(server.1.join("cache"))?.count() == 1,
        "missing checked cache"
    );
    ensure!(
        client.motd.contains("Rivive-local"),
        "MOTD missing: {:?}",
        client.motd
    );
    ensure!(
        client.vote_options.iter().any(|v| v == "Rivive-test"),
        "missing test option: {:?}",
        client.vote_options
    );
    let snap = client.snapshot().context("no snapshot")?;
    ensure!(
        snap.game_clock().is_some() && snap.time_score(),
        "no race state"
    );
    ensure!(
        snap.extended(rivive::snapshot::DDNET_PLAYER)
            .next()
            .is_some(),
        "missing extended player"
    );
    drop(client);
    // Forward the close packet as well so the first client actually leaves.
    let mut buffer = [0; 1400];
    while let Ok((n, source)) = relay.recv_from(&mut buffer) {
        if Some(source) == peer {
            relay.send_to(&buffer[..n], addr)?;
        }
    }
    Ok((server, addr))
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires DDNET_SERVER, Linux FIFO and loopback UDP"]
fn local_server_console_session() -> Result<()> {
    check_console(false)
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires original DDNet server, Linux FIFO and loopback UDP"]
fn sixup_console_session() -> Result<()> {
    check_console(true)
}

#[cfg(target_os = "linux")]
fn check_console(sixup: bool) -> Result<()> {
    let (server, addr) = if sixup {
        support::start_with(&["sv_sixup 1"])?
    } else {
        support::start()?
    };
    let password = uuid::Uuid::new_v4().simple().to_string();
    fs::write(
        server.1.join("test.fifo"),
        format!("sv_rcon_password {password}\n"),
    )?;
    let mut c = Client::connect(
        addr,
        Config {
            sixup,
            cache: None,
            ..Config::default()
        },
    )?;
    let until = |c: &mut Client, done: fn(&Client) -> bool| -> Result<()> {
        let start = Instant::now();
        while !done(c) {
            ensure!(
                // DDNet sends at most 16 command descriptors every 128 ticks,
                // then starts the map list after the final command batch.
                start.elapsed() < Duration::from_secs(if sixup { 15 } else { 125 }),
                "timeout, authenticated={}, commands={}, lines={:?}",
                c.rcon.authenticated,
                c.rcon.commands.len(),
                c.rcon.lines
            );
            c.update(&Input::default())?;
            sleep(Duration::from_millis(2));
        }
        Ok(())
    };
    until(&mut c, |c| c.state() == State::Online)?;
    assert!(c.rcon_command("status").is_err());
    c.rcon_auth("", &password)?;
    until(&mut c, |c| {
        c.rcon.authenticated && !c.rcon.commands.is_empty()
    })?;
    c.rcon.lines.clear();
    c.rcon_command("status")?;
    until(&mut c, |c| {
        c.rcon.lines.iter().any(|line| line.contains("Rust tee"))
    })?;
    // CServer::UpdateClientMaplistEntries explicitly skips 0.7.
    if !sixup {
        until(&mut c, |c| {
            c.rcon.maps.contains("Tutorial") && c.rcon.expected_maps.is_none()
        })?;
        println!(
            "RCON command and map groups completed: {} commands, {} maps",
            c.rcon.commands.len(),
            c.rcon.maps.len()
        );
    }
    c.rcon_command("logout")?;
    until(&mut c, |c| !c.rcon.authenticated)?;
    assert!(c.rcon.commands.is_empty() && c.rcon.maps.is_empty());
    assert!(c.rcon_command("status").is_err());
    Ok(())
}

#[test]
#[ignore = "requires DDNET_SERVER, FIFO and loopback UDP"]
fn resume_after_packet_loss() -> Result<()> {
    let (server, addr) = support::start()?;
    fs::write(server.1.join("test.fifo"), "conn_timeout 5\n")?;
    let config = Config {
        cache: None,
        name: "ResumeTest".into(),
        ..Config::default()
    };
    let mut original = Client::connect(addr, config.clone())?;
    let start = Instant::now();
    while original.snapshots < 80 {
        ensure!(
            start.elapsed() < Duration::from_secs(8),
            "did not reach protected state"
        );
        original.update(&Input {
            direction: i32::from(original.snapshots < 15),
            target: [112, -5],
            ..Default::default()
        })?;
        sleep(Duration::from_millis(2));
    }
    let id = original.snapshot().unwrap().local_id().unwrap();
    let pos = original.character_position(id).context("first character")?;
    let ticket = original.resume_ticket().unwrap();
    // Simulate link loss. Keep the old socket open without polling or sending
    // a disconnect packet so the original server enters timeout protection.
    sleep(Duration::from_millis(5800));
    let mut new = ticket.reconnect(config)?;
    let start = Instant::now();
    let mut temporary = None;
    while start.elapsed() < Duration::from_secs(8) {
        new.update(&Input::default())?;
        if let Some(s) = new.snapshot()
            && let Some(local) = s.local_id()
        {
            if local != id {
                temporary = Some(local);
            } else if temporary.is_some()
                && new.snapshots > 51
                && let Some(restored) = new.character_position(id)
            {
                println!(
                    "DDNet restored slot {id} from {temporary:?}, position {pos:?} -> {restored:?}"
                );
                assert!(pos[0].abs_diff(restored[0]) < 4 && pos[1].abs_diff(restored[1]) < 4);
                assert_eq!(s.name(id), "ResumeTest");
                return Ok(());
            }
        }
        sleep(Duration::from_millis(2));
    }
    anyhow::bail!(
        "no slot recovery, first={id}, temporary={temporary:?}, latest={:?}",
        new.snapshot().and_then(|s| s.local_id())
    )
}

#[test]
#[ignore = "requires DDNET_SERVER, FIFO and loopback UDP"]
fn race_on_rust_map_and_automatic_ghost() -> Result<()> {
    let doc = rivive::map::Document::new(36, 16)?;
    let (server, addr) = support::start_map(&[], Some(("RustRace", &doc.encode()?)))?;
    let mut client = Client::connect(
        addr,
        Config {
            race_demo_dir: Some(server.1.join("best")),
            cache: None,
            maps: None,
            ..Config::default()
        },
    )?;
    let start = Instant::now();
    let mut recording = false;

    while start.elapsed() < Duration::from_secs(8) {
        client.update(&Input {
            direction: 1,
            target: [100, 0],
            ..Input::default()
        })?;
        recording |= client.ghost_recording();
        if let Some(ghost) = client.take_finished_ghost() {
            assert_eq!(ghost.map, "RustRace");
            let id = client.snapshot().unwrap().local_id().unwrap();
            let stats = client.stats(id).unwrap();
            assert_eq!(stats.finishes, 1);
            assert_eq!(stats.best_ms, Some(i64::from(ghost.time_ms)));
            assert!(stats.active_ticks > 50);
            let mut export = vec![];
            client.write_stats(&mut export)?;
            let csv = String::from_utf8(export)?;
            assert!(csv.contains("Rust tee"));
            let columns = csv.lines().next().unwrap().split(',').count();
            assert_eq!(columns, 25);
            assert_eq!(csv.lines().nth(1).unwrap().split(',').count(), columns);
            assert!(recording && ghost.time_ms > 1000 && ghost.len() > 25);
            let path = server.1.join("race.gho");
            ghost.save(&path)?;
            client.load_ghost(&path)?;
            println!(
                "Finished RustRace on original DDNet in {} ms, {} ghost frames",
                ghost.time_ms,
                ghost.len()
            );
            assert!(client.race_recording());
            let best_dir = server.1.join("best");
            let (slower, manual) = {
                let raw = fs::read(&path)?;
                let manual = best_dir.join("manual.demo");
                fs::write(&manual, &raw)?;
                let key = client.ghost_key()?;
                let prefix = format!("rivive_RustRace_{}_Rust_tee_", &key[..20]);
                let tmp = best_dir.join(format!("{prefix}10.000.demo"));
                client.start_recording(&tmp)?;
                client.stop_recording()?;
                (tmp, manual)
            };
            let start = Instant::now();
            while client.race_recording() && start.elapsed() < Duration::from_secs(3) {
                client.update(&Input::default())?;
                sleep(Duration::from_millis(2));
            }
            ensure!(
                client.recording_error.is_none(),
                "{:?}",
                client.recording_error
            );
            assert!(!slower.exists());
            assert_eq!(fs::read(manual)?, fs::read(&path)?);
            let files: Vec<_> = fs::read_dir(server.1.join("best"))?
                .filter(|f| f.as_ref().is_ok_and(|f| f.file_name() != "manual.demo"))
                .collect::<std::io::Result<_>>()?;
            assert_eq!(files.len(), 1);
            let best = files[0].path();
            assert!(best.to_string_lossy().ends_with(&format!(
                "_{}.{:03}.demo",
                ghost.time_ms / 1000,
                ghost.time_ms % 1000
            )));
            let mut race = rivive::demo::Demo::open(&best)?;
            assert_eq!(race.map_name, "RustRace");
            assert!(race.last_tick() - race.first_tick() >= ghost.time_ms / 20 + 40);
            while race.next_frame()?.is_some() {}
            let mut replay = Client::open_demo(&best, Config::default())?;
            replay.seek_demo(999.)?;
            assert_eq!(
                replay.race.split.as_ref().and_then(|v| v.time),
                Some(i64::from(ghost.time_ms))
            );
            return Ok(());
        }
        sleep(Duration::from_millis(2));
    }
    for line in fs::read_to_string(server.1.join("server.log"))?
        .lines()
        .filter(|l| {
            l.contains("RustRace")
                || l.contains("datafile")
                || l.contains("failed")
                || l.contains("map/load")
        })
    {
        println!("{line}");
    }
    let pos = client
        .snapshot()
        .and_then(|s| s.local_id())
        .and_then(|id| client.character_position(id));
    anyhow::bail!(
        "no finish, map={} state={:?} pos={pos:?} recorded={recording}, chat={:?}",
        client.map_name,
        client.state(),
        client.messages.iter().map(|m| &**m).collect::<Vec<_>>()
    )
}

#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn vote_for_teammate_on_original_server() -> Result<()> {
    use rivive::PlayerVote;
    for kind in [PlayerVote::Spectate, PlayerVote::Kick] {
        let (server, addr) = support::start_with(&[
            "sv_vote_delay 0",
            "sv_vote_spectate 1",
            "sv_vote_pause 0",
            "sv_vote_kick 1",
            "sv_vote_kick_bantime 0",
        ])?;
        let make = |name: &str| {
            Client::connect(
                addr,
                Config {
                    name: name.into(),
                    cache: None,
                    ..Config::default()
                },
            )
        };
        let mut caller = make("Caller")?;
        let mut teammate = make("Teammate")?;
        let input = Input::default();
        let start = Instant::now();
        let mut submitted = false;
        let mut accepted = false;
        while start.elapsed() < Duration::from_secs(8) {
            caller.update(&input)?;
            if !submitted {
                teammate.update(&input)?;
            }
            if !submitted && let Some((id, name)) = caller.vote_players().pop() {
                assert_eq!(name, "Teammate");
                let me = caller.snapshot().unwrap().local_id().unwrap();
                assert!(
                    caller
                        .call_player_vote(kind, me, "Caller", "invalid self")
                        .is_err()
                );
                assert!(
                    caller
                        .call_player_vote(kind, id, "Replaced", "stale")
                        .is_err()
                );
                assert!(
                    caller
                        .call_player_vote(kind, id, &name, &"ы".repeat(8))
                        .is_err()
                );
                caller.call_player_vote(kind, id, &name, "local vote test")?;
                submitted = true;
            }
            if submitted
                && fs::read_to_string(server.1.join("server.log"))?
                    .lines()
                    .any(|l| {
                        l.contains("local vote test")
                            && l.contains("Caller")
                            && l.contains("Teammate")
                            && l.contains(match kind {
                                PlayerVote::Spectate => "to spectators",
                                PlayerVote::Kick => "kick",
                            })
                    })
            {
                accepted = true;
                break;
            }
            sleep(Duration::from_millis(3));
        }
        ensure!(
            accepted,
            "server did not start {kind:?} vote, submitted={submitted}"
        );
    }
    Ok(())
}

#[test]
#[ignore = "requires original DDNet server"]
fn teleport_on_rust_edited_map() -> Result<()> {
    use rivive::map::{Document, PhysicsLayer::*};
    let mut doc = Document::new(64, 16)?;
    for (x, layer, cell) in [
        (9, Tele, [26, 7, 0, 0, 0, 0]),
        (45, Tele, [27, 7, 0, 0, 0, 0]),
        (51, Speedup, [29, 4, 50, 0, 0, 0]),
        (56, Front, [9, 0, 0, 0, 0, 0]),
        (58, Switch, [22, 1, 0, 3, 0, 0]),
        (59, Tune, [68, 2, 0, 0, 0, 0]),
    ] {
        doc.set_layer_cell(layer, x + 12 * 64, cell)?;
    }
    let (_server, addr) = support::start_map(&[], Some(("RustPortal", &doc.playtest()?)))?;
    let mut client = Client::connect(
        addr,
        Config {
            cache: None,
            maps: None,
            ..Config::default()
        },
    )?;
    let start = Instant::now();
    let mut last = None;
    while start.elapsed() < Duration::from_secs(8) {
        client.update(&Input {
            direction: 1,
            target: [100, 0],
            ..Input::default()
        })?;
        if let Some(s) = client.snapshot()
            && let Some(p) = s.local_id().and_then(|id| s.get(CHARACTER, id))
        {
            if let Some(from) = last
                && from < 11 * 32
                && p[1] >= 45 * 32
            {
                println!(
                    "Original DDNet teleported player from {from} to {} on channel 7",
                    p[1]
                );
                return Ok(());
            }
            last = Some(p[1]);
        }
        sleep(Duration::from_millis(3));
    }
    anyhow::bail!("no teleport, last x={last:?}")
}

/// A changing downlink must not move the local prediction clock in 20 ms steps.
#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn prediction_with_network_jitter() -> Result<()> {
    use std::collections::VecDeque;
    let (_server, server) = support::start()?;
    let relay = UdpSocket::bind("127.0.0.1:0")?;
    relay.set_nonblocking(true)?;
    let mut client = Client::connect(
        relay.local_addr()?,
        Config {
            cache: None,
            visuals: true,
            ..Default::default()
        },
    )?;
    let mut peer = None;
    let mut queues = [VecDeque::new(), VecDeque::new()];
    let mut sequence = [0usize; 2];
    let mut start = None;
    let connect = Instant::now();
    let mut last = None;
    let (mut jumps, mut late, mut sent, mut longest) = (0, 0, 0, Duration::ZERO);
    let mut buf = [0; 2048];
    let mut max_step = 0f32;
    let mut motion = None;
    let mut travelled = 0f32;
    let mut stalls = 0usize;
    loop {
        let now = Instant::now();
        ensure!(
            connect.elapsed() < Duration::from_secs(14),
            "delayed connection timed out"
        );
        while let Ok((n, src)) = relay.recv_from(&mut buf) {
            let i = usize::from(src == server);
            if i == 0 {
                peer = Some(src);
            }
            let ms = if start.is_none() {
                0
            } else if i == 0 {
                [38, 41, 37, 43, 39, 42][sequence[i] % 6]
            } else {
                [42, 68, 31, 45, 57, 38, 33, 81, 39][sequence[i] % 9]
            };
            sequence[i] += 1;
            queues[i].push_back((now + Duration::from_millis(ms), buf[..n].to_vec()));
        }
        if let Some(peer) = peer {
            for (q, dst) in queues.iter_mut().zip([server, peer]) {
                while q.front().is_some_and(|(due, _)| *due <= now) {
                    let (_, bytes) = q.pop_front().unwrap();
                    relay.send_to(&bytes, dst)?;
                }
            }
        }
        if client.snapshots >= 4 {
            start.get_or_insert(now);
        }
        let elapsed = start.map_or(0, |t| now.duration_since(t).as_millis());
        let dir = if elapsed < 1350 {
            0
        } else if (elapsed - 1350) % 900 < 450 {
            1
        } else {
            -1
        };
        client.update(&Input {
            direction: dir,
            target: [100, 0],
            ..Default::default()
        })?;
        if elapsed > 1300
            && let Some(tick) = client.last_input_tick()
        {
            if let Some((prev, at)) = last
                && tick != prev
            {
                let gap = now.duration_since(at);
                longest = longest.max(gap);
                jumps += usize::from(tick != prev + 1);
                late += usize::from(gap > Duration::from_millis(32));
                sent += 1;
            }
            if last.is_none_or(|(t, _)| t != tick) {
                last = Some((tick, now));
            }
            if let Some(id) = client.snapshot().and_then(|s| s.local_id())
                && let Some(pose) = client.render_pose(id, now)
            {
                let x = pose.position[0];
                if let Some((old, at)) = motion {
                    let dt = now.duration_since(at).as_secs_f32();
                    let dx = f32::abs(x - old);
                    travelled += dx;
                    if dt < 0.008 {
                        max_step = max_step.max(dx);
                        stalls += usize::from(dx > dt * 750. + 1.);
                    }
                }
                motion = Some((x, now));
            }
        }
        if elapsed > 4900 {
            break;
        }
        sleep(Duration::from_millis(2));
    }
    println!(
        "Jitter: {sent} sends, {jumps} skipped ticks, {late} long gaps, worst {longest:?}, moved {travelled:.1}, max frame {max_step:.1}, {stalls} large corrections"
    );
    ensure!(
        travelled > 250. && sent >= 160 && jumps <= 1 && late <= 1 && stalls <= 3,
        "prediction jumped or stalled"
    );
    Ok(())
}
