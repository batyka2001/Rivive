#[allow(dead_code)]
mod support;
use anyhow::{Context, Result, ensure};
use rivive::{Client, Config, Input, State};
use std::{
    fs,
    thread::sleep,
    time::{Duration, Instant},
};

#[test]
#[ignore = "requires original DDNet server with maps7"]
fn connect_seven() -> Result<()> {
    let (server, addr) = support::start_with(&["sv_sixup 1", "sv_map_window 15"])?;
    fs::write(
        server.1.join("test.fifo"),
        "tune shotgun_strength 13.5\ntune grenade_fire_delay 423\n",
    )?;
    let config = Config {
        sixup: true,
        skin: "brownbear".into(),
        auto_demo_dir: Some(server.1.join("auto")),
        replays: true,
        visuals: true,
        cache: None,
        maps: None,
        https: false,
        ..Default::default()
    };
    let mut client = Client::connect(addr, config.clone())?;
    let start = Instant::now();
    let mut last = State::Connecting;
    while client.snapshots < 30 {
        let res = client.update(&Input {
            direction: 1,
            ..Default::default()
        });
        if res.is_err() || start.elapsed() > Duration::from_secs(15) {
            let log = fs::read_to_string(server.1.join("server.log"))?;
            eprintln!("{:?}", client.network_stats());
            for line in log.lines().rev().take(12) {
                eprintln!("{line}");
            }
            res?;
            anyhow::bail!("0.7 timeout in {last:?}");
        }
        if last != client.state() {
            last = client.state();
            eprintln!("0.7 {last:?} {:?}", start.elapsed());
        }
        sleep(Duration::from_millis(2));
    }
    let snap = client.snapshot().context("no snapshot")?;
    let cid = snap.local_id().context("missing client ID")?;
    eprintln!(
        "ID={cid} name={} pos={:?}",
        snap.name(cid),
        snap.get(9, cid)
    );
    ensure!(
        client.resyncs == 0 && snap.name(cid) == "Rust tee" && snap.get(9, cid).is_some(),
        "translation"
    );
    assert_eq!(snap.skin(cid), "brownbear");
    assert_eq!(
        snap.skin7(cid),
        Some(&rivive::Skin7::from_legacy("brownbear", Default::default()))
    );
    for (key, expected) in [
        ("laser_damage", 5.),
        ("player_hooking", 1.),
        ("shotgun_strength", 13.5),
        ("grenade_fire_delay", 423.),
    ] {
        let actual = client.tuning_parameters().find(|v| v.0 == key).unwrap().1;
        assert_eq!(actual, expected, "{key}");
    }
    assert!(client.chat.commands.contains_key("help"));
    assert_eq!(
        client
            .server_info
            .as_ref()
            .context("connected server info")?
            .map,
        "Tutorial"
    );
    let (data, ms) = rivive::server_info::query7(addr)?;
    eprintln!("0.7 info {data:?}, {ms:?}");
    assert_eq!(data.map, "Tutorial");
    assert_eq!(data.roster[0].name, "Rust tee");
    let meta = data.seven.context("0.7 metadata")?;
    assert!(meta.time_score);
    assert_eq!(meta.skill, Some(1));
    assert!(client.vote_options.iter().any(|v| v == "Rivive-test"));
    assert_eq!(client.motd, "Rivive-local");
    let path = server.1.join("sixup.demo");
    client.start_recording(&path)?;
    client.add_marker()?;
    client.say("Testing seven", false)?;
    let mut dummy = client.connect_dummy()?;
    let start = Instant::now();
    while dummy.snapshots < 10 {
        ensure!(start.elapsed() < Duration::from_secs(10), "dummy timeout");
        client.update(&Input::default())?;
        dummy.update_dummy(&Input::default(), &client)?;
        sleep(Duration::from_millis(2));
    }
    assert!(
        client
            .messages
            .iter()
            .any(|line| line.contains("Testing seven"))
    );
    let other = dummy
        .snapshot()
        .and_then(|s| s.local_id())
        .context("missing dummy ID")?;
    assert_ne!(cid, other);
    eprintln!("second socket id {other}");
    assert_eq!(dummy.snapshot().unwrap().skin(other), "bluekitty");
    let mut native = rivive::Skin7::preset("fox").unwrap().clone();
    native.parts[2] = "hair".into();
    // This local texture name is absent from the bundled DDNet catalog.
    native.parts[3] = "localhands".into();
    native.colors[1] = 0xc0123456u32 as i32;
    client.update_profile(&Config {
        skin7: Some(native.clone()),
        ..config
    })?;
    while !dummy
        .snapshot()
        .is_some_and(|s| s.skin7(cid) == Some(&native))
        || !client
            .snapshot()
            .is_some_and(|s| s.skin7(cid) == Some(&native))
    {
        ensure!(
            start.elapsed() < Duration::from_secs(10),
            "0.7 custom skin update timed out: {:?}",
            dummy.snapshot().and_then(|s| s.skin7(cid))
        );
        client.update(&Input::default())?;
        dummy.update_dummy(&Input::default(), &client)?;
        sleep(Duration::from_millis(2));
    }
    dummy.emoticon(2)?;
    client.set_spectator(true)?;
    while !client.snapshot().unwrap().spectating() || !client.emoticons.contains_key(&other) {
        ensure!(
            start.elapsed() < Duration::from_secs(13),
            "spectator / emote timeout"
        );
        client.update(&Input::default())?;
        dummy.update_dummy(&Input::default(), &client)?;
        sleep(Duration::from_millis(2));
    }
    assert_eq!(client.emoticons[&other].0, 2);
    client.follow(Some(other))?;
    while client
        .snapshot()
        .and_then(|s| s.spectator_view())
        .map(|view| view.0)
        != Some(other)
    {
        ensure!(
            start.elapsed() < Duration::from_secs(15),
            "could not follow Dummy"
        );
        client.update(&Input::default())?;
        dummy.update_dummy(&Input::default(), &client)?;
        sleep(Duration::from_millis(2));
    }
    let observe = Instant::now();
    while dummy.snapshot().and_then(|s| s.spectator_count()) != Some(1) {
        ensure!(
            observe.elapsed() < Duration::from_secs(3),
            "0.7 spectator count did not reach one"
        );
        client.update(&Input::default())?;
        dummy.update_dummy(&Input::default(), &client)?;
        sleep(Duration::from_millis(2));
    }
    assert_eq!(
        dummy
            .snapshot()
            .unwrap()
            .spectator_count_without(client.snapshot()),
        Some(0)
    );
    client.stop_recording()?;
    let replay = server.1.join("replay.demo");
    client.save_replay(&replay, 5)?.finish()?;
    assert!(client.auto_recording());
    client.set_auto_demo(None, 10, false)?;
    let auto = fs::read_dir(server.1.join("auto"))?
        .next()
        .context("missing automatic recording")??
        .path();
    for source in [&path, &auto, &replay] {
        let mut reader = rivive::demo::Demo::open(source)?;
        assert_eq!(reader.net_version, "0.7 802f1be60a05665f");
        assert!(reader.frame_count() > 2);
        let mut watch = Client::open_demo(source, Config::default())?;
        while watch.step_demo()? {}
        assert_eq!(watch.snapshot().unwrap().skin7(cid), Some(&native));
        assert!(
            watch
                .messages
                .iter()
                .any(|line| line.contains("Testing seven"))
        );
        assert_eq!(
            watch
                .tuning_parameters()
                .find(|p| p.0 == "shotgun_strength")
                .unwrap()
                .1,
            13.5
        );
        assert_eq!(
            watch
                .tuning_parameters()
                .find(|p| p.0 == "grenade_fire_delay")
                .unwrap()
                .1,
            423.
        );
        reader.rewind_to_key(reader.last_tick());
        assert!(reader.next_frame()?.is_some());
    }
    if let Some(folder) = std::env::var_os("RIVIVE_TEST_DEMO_DIR") {
        let output = std::path::PathBuf::from(folder);
        fs::create_dir_all(&output)?;
        for (file, name) in [(&path, "manual"), (&replay, "replay"), (&auto, "auto")] {
            let mut dest = fs::File::create_new(output.join(format!("{name}.demo")))?;
            std::io::copy(&mut fs::File::open(file)?, &mut dest)?;
        }
    }
    let compat = server.1.join("compat.demo");
    client.start_recording_legacy(&compat)?;
    client.say("Testing legacy", false)?;
    let until = Instant::now();
    while until.elapsed() < Duration::from_millis(450) {
        client.update(&Input::default())?;
        dummy.update_dummy(&Input::default(), &client)?;
        sleep(Duration::from_millis(2));
    }
    client.stop_recording()?;
    assert!(
        rivive::demo::Demo::open(&compat)?
            .net_version
            .starts_with("0.6")
    );
    if let Some(reader) = std::env::var_os("DDNET_DEMO_EXTRACT_CHAT") {
        let output = std::process::Command::new(reader)
            .current_dir(&server.1)
            .arg("compat.demo")
            .output()?;
        let stdout = String::from_utf8_lossy(&output.stdout);
        ensure!(
            output.status.success() && stdout.contains("Testing legacy"),
            "DDNet reader failed: {stdout}"
        );
        eprintln!("DDNet demo_extract_chat read the converted 0.7 recording");
    }
    let mut demo = Client::open_demo(&path, Config::default())?;
    while demo.step_demo()? {}
    assert!(demo.snapshot().unwrap().spectating());
    assert_eq!(demo.snapshot().unwrap().skin7(cid), Some(&native));
    assert_eq!(demo.snapshot().unwrap().spectator_view().unwrap().0, other);
    assert_eq!(demo.snapshot().unwrap().name(cid), "Rust tee");
    demo.seek_demo(0.)?;
    assert_eq!(demo.snapshot().unwrap().skin(cid), "brownbear");
    demo.seek_demo(1000.)?;
    assert_eq!(demo.snapshot().unwrap().skin7(cid), Some(&native));
    assert_eq!(dummy.resyncs + client.resyncs, 0);
    Ok(())
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires original DDNet server with maps7 and Linux FIFO"]
fn sixup_rotate_maps_with_dummy() -> Result<()> {
    let (server, addr) = support::start_with(&["sv_sixup 1", "sv_map_window 8"])?;
    let cache = server.1.join("maps-cache");
    let mut main = Client::connect(
        addr,
        Config {
            sixup: true,
            maps: None,
            cache: Some(cache.clone()),
            ..Config::default()
        },
    )?;
    let mut dummy: Option<Client> = None;
    for (index, name) in [
        "Tutorial",
        "Gold Mine",
        "Sunny Side Up",
        "Tsunami",
        "LearnToPlay",
        "Tutorial",
    ]
    .into_iter()
    .enumerate()
    {
        if index != 0 {
            fs::write(
                server.1.join("test.fifo"),
                format!("change_map \"{name}\"\n"),
            )?;
        }
        let start = Instant::now();
        let mut downloaded = false;
        loop {
            ensure!(
                start.elapsed() < Duration::from_secs(18),
                "timeout moving to {name} at {:?} on {}",
                main.state(),
                main.map_name
            );
            main.update(&Input::default())?;
            downloaded |= main.state() == State::Downloading;
            if dummy.is_none() && main.state() == State::Online {
                dummy = Some(main.connect_dummy()?);
            }
            if let Some(other) = &mut dummy {
                other.sync_dummy_map(&main)?;
                other.update_dummy(&Input::default(), &main)?;
                if main.map_name == name
                    && other.map_name == name
                    && main.state() == State::Online
                    && other.state() == State::Online
                    && let Some(a) = main.snapshot().and_then(|s| s.local_id())
                    && let Some(b) = other.snapshot().and_then(|s| s.local_id())
                {
                    assert_ne!(a, b);
                    assert_eq!(main.snapshot().unwrap().name(a), "Rust tee");
                    assert_eq!(main.map_generation(), other.map_generation());
                    assert_eq!(main.resyncs + other.resyncs, 0);
                    assert_eq!(downloaded, index < 5, "{name} cache mismatch");
                    eprintln!("0.7 {name} main={a} dummy={b} UDP download={downloaded}");
                    break;
                }
            }
            sleep(Duration::from_millis(2));
        }
    }
    assert_eq!(fs::read_dir(cache)?.count(), 5);
    Ok(())
}

#[test]
#[ignore = "requires original DDNet server with maps7 and loopback UDP"]
fn sixup_password_and_cached_reconnect() -> Result<()> {
    let secret = uuid::Uuid::new_v4().simple().to_string();
    let (server, addr) = support::start_with(&["sv_sixup 1", &format!("password {secret}")])?;
    let (info, _) = rivive::server_info::query7(addr)?;
    assert!(info.password);
    let cfg = Config {
        sixup: true,
        cache: Some(server.1.join("cache")),
        maps: None,
        https: false,
        ..Config::default()
    };
    let mut missing = Client::connect(addr, cfg.clone())?;
    let start = Instant::now();
    loop {
        if let Err(err) = missing.update(&Input::default()) {
            ensure!(
                err.to_string().to_lowercase().contains("password"),
                "unexpected response: {err}"
            );
            break;
        }
        ensure!(
            start.elapsed() < Duration::from_secs(4),
            "no refusal for missing password"
        );
        sleep(Duration::from_millis(2));
    }
    drop(missing);
    let authorized = Config {
        password: secret,
        ..cfg
    };
    for first in [true, false] {
        let mut c = Client::connect(addr, authorized.clone())?;
        let start = Instant::now();
        let mut downloaded = false;
        while c.snapshots < 5 {
            ensure!(
                start.elapsed() < Duration::from_secs(12),
                "could not reconnect"
            );
            c.update(&Input::default())?;
            downloaded |= c.state() == State::Downloading;
            sleep(Duration::from_millis(2));
        }
        assert_eq!(downloaded, first);
        assert_eq!(c.resyncs, 0);
    }
    Ok(())
}

#[test]
#[ignore = "requires original DDNet server with both protocols and loopback UDP"]
fn mixed_protocol_skins_and_whispers() -> Result<()> {
    let (_server, addr) = support::start_with(&["sv_sixup 1"])?;
    let config = |name: &str, skin: &str, sixup: bool| Config {
        name: name.to_owned(),
        skin: skin.to_owned(),
        sixup,
        cache: None,
        maps: None,
        ..Config::default()
    };
    let mut six = Client::connect(addr, config("Six", "coala", false))?;
    let mut seven = Client::connect(addr, config("Seven", "brownbear", true))?;
    {
        let start = Instant::now();
        while six.snapshots < 9 || seven.snapshots < 9 {
            six.update(&Input::default())?;
            seven.update(&Input::default())?;
            ensure!(
                start.elapsed() < Duration::from_secs(12),
                "mixed protocol timeout"
            );
            sleep(Duration::from_millis(2));
        }
    }
    let a = six
        .snapshot()
        .and_then(|s| s.local_id())
        .context("0.6 ID")?;
    let b = seven
        .snapshot()
        .and_then(|s| s.local_id())
        .context("0.7 ID")?;
    assert_ne!(a, b);
    assert_eq!(six.snapshot().unwrap().skin(b), "brownbear");
    assert_eq!(seven.snapshot().unwrap().skin(a), "coala");
    six.say("/w Seven cross-six", false)?;
    seven.say("/w Six cross-seven", false)?;
    six.update_profile(&config("Six", "twinbop", false))?;
    seven.update_profile(&config("Seven", "limekitty", true))?;
    let start = Instant::now();
    loop {
        six.update(&Input::default())?;
        seven.update(&Input::default())?;
        let heard = |client: &Client, sender: &str, channel: i32, text: &str| {
            client
                .messages
                .iter()
                .any(|line| line.name == sender && line.channel == channel && line.contains(text))
        };
        let new_a = seven.snapshot().unwrap().skin(a);
        let new_b = six.snapshot().unwrap().skin(b);
        if new_a == "twinbop"
            && new_b == "limekitty"
            && heard(&seven, "Six", 3, "cross-six")
            && heard(&seven, "Six", 2, "cross-seven")
            && heard(&six, "Seven", 3, "cross-seven")
            && heard(&six, "Seven", 2, "cross-six")
        {
            break;
        }
        ensure!(
            start.elapsed() < Duration::from_secs(10),
            "mixed exchange timed out: skins {new_a:?} {new_b:?}, messages {:?} {:?}",
            six.messages,
            seven.messages
        );
        sleep(Duration::from_millis(2));
    }
    assert!(six.whisper(b, "unsupported").is_err());
    assert!(seven.whisper(b, "self").is_err());
    assert!(seven.whisper(128, "invalid").is_err());
    assert!(seven.whisper(a, "   ").is_err());
    seven.whisper(a, "native-seven")?;
    let start = Instant::now();
    while !six
        .messages
        .iter()
        .any(|m| m.channel == 3 && m.contains("native-seven"))
        || !seven
            .messages
            .iter()
            .any(|m| m.channel == 2 && m.contains("native-seven"))
    {
        ensure!(
            start.elapsed() < Duration::from_secs(5),
            "0.7 native whisper timeout"
        );
        six.update(&Input::default())?;
        seven.update(&Input::default())?;
        sleep(Duration::from_millis(2));
    }
    assert!(
        !six.messages
            .iter()
            .any(|m| m.channel == 0 && m.contains("native-seven"))
    );
    // The sender in a translated server whisper may be the fake slot 63.
    // Muting the real sender must still work, including after a skin change.
    seven.chat.set_slot_mutes(a, true, false);
    six.say("/w Seven hidden-seven", false)?;
    let first = seven.snapshots;
    let start = Instant::now();
    while !six.messages.iter().any(|m| m.contains("hidden-seven")) || seven.snapshots < first + 10 {
        ensure!(
            start.elapsed() < Duration::from_secs(6),
            "muted message not sent"
        );
        six.update(&Input::default())?;
        seven.update(&Input::default())?;
        sleep(Duration::from_millis(2));
    }
    assert!(!seven.messages.iter().any(|m| m.contains("hidden-seven")));
    assert_eq!(six.resyncs + seven.resyncs, 0);
    Ok(())
}

#[test]
#[cfg(target_os = "linux")]
#[ignore = "requires original DDNet server, maps7, Linux FIFO and loopback UDP"]
fn seven_live_server_settings_and_dummy_votes() -> Result<()> {
    use rivive::PlayerVote::{Kick, Spectate};
    let (server, addr) = support::start_with(&[
        "sv_sixup 1",
        "sv_vote_kick 0",
        "sv_vote_spectate 0",
        "sv_vote_kick_min 3",
        "sv_spectator_slots 2",
        "sv_max_clients 96",
    ])?;
    let mut main = Client::connect(
        addr,
        Config {
            sixup: true,
            https: false,
            cache: None,
            ..Default::default()
        },
    )?;
    let start = Instant::now();
    while main.state() != State::Online {
        ensure!(
            start.elapsed() < Duration::from_secs(12),
            "0.7 connect timed out"
        );
        main.update(&Input::default())?;
        sleep(Duration::from_millis(2));
    }
    let rules = main
        .server_settings7()
        .context("missing initial Sv_ServerSettings")?;
    assert_eq!(rules.kick_min, 3);
    assert!(!rules.team_lock && !rules.team_balance);
    assert!(!main.player_vote_enabled(Kick) && !main.player_vote_enabled(Spectate));
    // The 0.7 browser header is capped at 64. Sv_ServerSettings reports
    // the actual playable slots, including on larger DDNet servers.
    assert_eq!(rules.player_slots, 94);
    let mut dummy = main.connect_dummy()?;
    let wait = |main: &mut Client, dummy: &mut Client, ready: fn(&Client) -> bool| -> Result<()> {
        let start = Instant::now();
        while !ready(main) || !ready(dummy) {
            ensure!(
                start.elapsed() < Duration::from_secs(10),
                "settings sync timed out: {:?} / {:?}",
                main.server_settings7(),
                dummy.server_settings7()
            );
            main.update(&Input::default())?;
            dummy.update_dummy(&Input::default(), main)?;
            sleep(Duration::from_millis(2));
        }
        Ok(())
    };
    wait(&mut main, &mut dummy, |c| {
        c.state() == State::Online && !c.vote_players().is_empty()
    })?;
    assert_eq!(dummy.server_settings7(), Some(rules));
    let (main_id, main_name) = main.vote_players().remove(0);
    let (dummy_id, dummy_name) = dummy.vote_players().remove(0);
    assert!(
        main.call_player_vote(Spectate, main_id, &main_name, "")
            .is_err()
    );
    assert!(
        main.call_player_vote(Kick, main_id, &main_name, "")
            .is_err()
    );
    assert!(
        dummy
            .call_player_vote(Spectate, dummy_id, &dummy_name, "")
            .is_err()
    );
    assert!(
        dummy
            .call_player_vote(Kick, dummy_id, &dummy_name, "")
            .is_err()
    );
    fs::write(
        server.1.join("test.fifo"),
        "sv_vote_kick 1\nsv_vote_spectate 1\n",
    )?;
    wait(&mut main, &mut dummy, |c| {
        c.player_vote_enabled(Kick) && c.player_vote_enabled(Spectate)
    })?;
    assert_eq!(main.kick_minimum_unmet(), Some(3));
    assert_eq!(dummy.kick_minimum_unmet(), Some(3));
    assert!(
        main.call_player_vote(Kick, main_id, &main_name, "")
            .is_err()
    );
    assert!(
        dummy
            .call_player_vote(Kick, dummy_id, &dummy_name, "")
            .is_err()
    );
    fs::write(
        server.1.join("test.fifo"),
        "sv_vote_kick_min 0\nsv_spectator_slots 4\n",
    )?;
    wait(&mut main, &mut dummy, |c| {
        c.server_settings7()
            .is_some_and(|s| s.kick_min == 0 && s.player_slots == 92)
    })?;
    assert_eq!(main.kick_minimum_unmet(), None);
    assert_eq!(dummy.kick_minimum_unmet(), None);
    fs::write(
        server.1.join("test.fifo"),
        "sv_vote_kick 0\nsv_vote_spectate 0\n",
    )?;
    wait(&mut main, &mut dummy, |c| {
        !c.player_vote_enabled(Kick) && !c.player_vote_enabled(Spectate)
    })?;
    assert!(
        main.call_player_vote(Kick, main_id, &main_name, "")
            .is_err()
    );
    assert!(
        main.call_player_vote(Spectate, main_id, &main_name, "")
            .is_err()
    );
    assert!(
        dummy
            .call_player_vote(Kick, dummy_id, &dummy_name, "")
            .is_err()
    );
    assert!(
        dummy
            .call_player_vote(Spectate, dummy_id, &dummy_name, "")
            .is_err()
    );
    Ok(())
}

#[test]
#[ignore = "requires original DDNet server with maps7, FIFO and loopback UDP"]
fn seven_vote_batches_finish_and_reset_on_reload() -> Result<()> {
    let (server, addr) = support::start_with(&["sv_sixup 1", "sv_send_votes_per_tick 1"])?;
    let options = (0..60)
        .map(|i| format!("add_vote Option-{i} \"say {i}\"\n"))
        .collect::<String>();
    fs::write(server.1.join("test.fifo"), options)?;
    // Let DDNet-Server process all 60 FIFO `add_vote` commands before joining.
    sleep(Duration::from_millis(100));
    let mut c = Client::connect(
        addr,
        Config {
            sixup: true,
            cache: None,
            ..Default::default()
        },
    )?;
    for generation in 1..=2 {
        let start = Instant::now();
        let mut started = false;
        loop {
            c.update(&Input::default())?;
            if c.map_generation() == generation {
                started |= c.receiving_vote_options && !c.vote_options.is_empty();
                if c.vote_options.len() == 61 && !c.receiving_vote_options {
                    break;
                }
            }
            ensure!(
                start.elapsed() < Duration::from_secs(10),
                "generation {generation}, count {}, receiving {}",
                c.vote_options.len(),
                c.receiving_vote_options
            );
            sleep(Duration::from_millis(2));
        }
        assert!(started);
        assert!(!c.chat.receiving_commands());
        assert!(c.chat.commands.contains_key("team"));
        assert!(!c.chat.commands.contains_key("oldmap"));
        assert_eq!(
            c.vote_options
                .iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            61
        );
        if generation == 1 {
            c.chat.commands.insert("oldmap".into(), Default::default());
            fs::write(server.1.join("test.fifo"), "reload\n")?;
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires original DDNet server with maps7 and FIFO"]
fn seven_registered_chat_commands() -> Result<()> {
    let (_server, addr) = support::start_with(&[
        "sv_sixup 1",
        "sv_map LearnToPlay",
        "sv_team 1",
        "sv_team_change_delay 0",
    ])?;
    let mut client = Client::connect(
        addr,
        Config {
            sixup: true,
            cache: None,
            ..Default::default()
        },
    )?;
    let start = Instant::now();
    let cid = loop {
        client.update(&Input::default())?;
        if client.chat.commands.contains_key("team")
            && let Some(s) = client.snapshot()
            && let Some(id) = s.local_id()
            && s.get(9, id).is_some()
        {
            break id;
        }
        ensure!(
            start.elapsed() < Duration::from_secs(10),
            "missing player or /team"
        );
        sleep(Duration::from_millis(2));
    };
    for team in [17, 0] {
        client.say(&format!("/team {team}"), false)?;
        let start = Instant::now();
        while client.race_team(cid) != Some(team) {
            client.update(&Input::default())?;
            ensure!(
                start.elapsed() < Duration::from_secs(5),
                "0.7 /team {team} failed: {:?}",
                client.messages
            );
            sleep(Duration::from_millis(2));
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires original DDNet server, maps7, sqlite3 and Linux FIFO"]
fn map_info_from_server_database_with_dummy() -> Result<()> {
    let (server, addr) = support::start_with(&["sv_sixup 1", "sv_sqlite_file info.sqlite"])?;
    let mut main = Client::connect(
        addr,
        Config {
            sixup: true,
            cache: None,
            ..Default::default()
        },
    )?;
    let mut dummy: Option<Client> = None;
    for (generation, mapper) in [(1, ""), (2, "Мастер"), (3, "River")] {
        if generation > 1 {
            let status = std::process::Command::new("sqlite3")
                .current_dir(&server.1)
                .args(["-cmd", ".timeout 3000", "info.sqlite",
                    &format!("INSERT OR REPLACE INTO record_maps(Map, Server, Mapper, Points, Stars) VALUES('Tutorial', 'Novice', '{mapper}', 4, 2)")])
                .status()?;
            ensure!(status.success(), "could not write test map metadata");
            fs::write(server.1.join("test.fifo"), "reload\n")?;
        }
        let start = Instant::now();
        loop {
            main.update(&Input::default())?;
            if dummy.is_none() && main.state() == State::Online {
                dummy = Some(main.connect_dummy()?);
            }
            if let Some(other) = &mut dummy {
                other.sync_dummy_map(&main)?;
                other.update_dummy(&Input::default(), &main)?;
                if main.map_generation() == generation
                    && other.map_generation() == generation
                    && main.state() == State::Online
                    && other.state() == State::Online
                    && !main.map_description.is_empty()
                    && main.map_description == other.map_description
                    && main.map_description.contains(mapper)
                {
                    assert!(main.map_description.contains("Tutorial"));
                    if generation > 1 {
                        assert!(main.map_description.contains("on Novice, ★★✰✰✰, 4 points"));
                    }
                    eprintln!("generation {generation}: {}", main.map_description);
                    break;
                }
            }
            ensure!(
                start.elapsed() < Duration::from_secs(12),
                "generation {generation}, main {:?}, dummy {:?}",
                main.map_description,
                dummy.as_ref().map(|d| &d.map_description)
            );
            sleep(Duration::from_millis(2));
        }
    }
    Ok(())
}
