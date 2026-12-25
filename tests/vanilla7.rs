//! Optional live compatibility check with the upstream Teeworlds 0.7.5 server.
use anyhow::{Context, Result, ensure};
use rivive::snapshot::{CHARACTER, Flag, Phase7};
use rivive::{Client, Config, Input, PlayerVote};
use std::{
    env, fs,
    net::UdpSocket,
    path::PathBuf,
    process::{Child, Command, Stdio},
    thread::sleep,
    time::{Duration, Instant},
};

struct Server(PathBuf, Option<Child>);
impl Drop for Server {
    fn drop(&mut self) {
        if let Some(server) = self.1.as_mut() {
            let _ = server.kill();
            let _ = server.wait();
        }
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn until(
    c: &mut Client,
    mut other: Option<&mut Client>,
    stage: &str,
    ready: impl Fn(&Client) -> bool,
) -> Result<()> {
    let start = Instant::now();
    loop {
        c.update(&Input::default())?;
        if let Some(d) = other.as_deref_mut() {
            d.update_dummy(&Input::default(), c)?;
        }
        if ready(c)
            && other
                .as_ref()
                .is_none_or(|d| d.snapshot().and_then(|s| s.local_id()).is_some())
        {
            return Ok(());
        }
        ensure!(
            start.elapsed() < Duration::from_secs(8),
            "{stage} timed out, {:?}, {:?}, {:?}, chat {:?}",
            c.snapshot().map(|s| (
                s.spectator_view(),
                s.local_id(),
                s.team_sizes(),
                s.match7(),
                s.get(6, 0)
            )),
            c.state(),
            c.server_settings7(),
            c.messages
        );
        sleep(Duration::from_millis(2));
    }
}

fn connect(mode: &str, map: &str) -> Result<(Server, Client, String)> {
    configured(mode, map, "")
}

fn configured(mode: &str, map: &str, settings: &str) -> Result<(Server, Client, String)> {
    let binary = fs::canonicalize(env::var("TEEWORLDS_SERVER")?)?;
    let maps = PathBuf::from(env::var("TEEWORLDS_MAPS")?);
    let addr = UdpSocket::bind("127.0.0.1:0")?.local_addr()?;
    let work = env::temp_dir().join(format!("rivive-vanilla-{}", uuid::Uuid::new_v4()));
    fs::create_dir(&work)?;
    let mut server = Server(work.clone(), None);
    fs::create_dir(work.join("maps"))?;
    let filename = format!("{map}.map");
    let dest = work.join("maps").join(&filename);
    if map == "rivive_ctf" {
        // A straight lane. Both bases and two team spawns fit on one screen.
        let mut lane = rivive::map::Document::new(24, 12)?;
        for i in 0..24 * 12 {
            if lane.cell(i).unwrap()[0] > 2 {
                lane.set(i, [0, 0])?;
            }
        }
        for (x, entity) in [(3, 4), (7, 2), (16, 3), (20, 5)] {
            lane.set(8 * 24 + x, [191 + entity, 0])?;
        }
        fs::write(dest, lane.encode()?)?;
    } else {
        fs::copy(maps.join(&filename), dest)?;
    }
    fs::write(work.join("storage.cfg"), "add_path $CURRENTDIR\n")?;
    let key = uuid::Uuid::new_v4().simple().to_string()[..15].to_owned();
    fs::write(
        work.join("autoexec.cfg"),
        format!(
            "bindaddr 127.0.0.1\nsv_register 0\nsv_port {}\nsv_map {map}\nsv_gametype {mode}\nsv_max_clients 8\nsv_player_slots 6\nsv_spamprotection 0\nsv_rcon_password {key}\nsv_vote_kick 0\nsv_vote_spectate 1\n{settings}\n",
            addr.port()
        ),
    )?;
    server.1 = Some(
        Command::new(binary)
            .current_dir(&work)
            .env("HOME", &work)
            .env("XDG_DATA_HOME", &work)
            .env("XDG_CONFIG_HOME", &work)
            .stdin(Stdio::null())
            .stdout(fs::File::create(work.join("server.log"))?)
            .spawn()?,
    );
    let start = Instant::now();
    while !fs::read_to_string(work.join("server.log"))?.contains("0.7 802f1be60a05665f") {
        ensure!(
            server.1.as_mut().unwrap().try_wait()?.is_none()
                && start.elapsed() < Duration::from_secs(5),
            "server did not start"
        );
        sleep(Duration::from_millis(25));
    }
    let mut c = Client::connect(
        addr,
        Config {
            sixup: true,
            https: false,
            cache: None,
            maps: None,
            name: "Seven".into(),
            ..Default::default()
        },
    )?;
    until(&mut c, None, "entry", |c| c.snapshots >= 8)?;
    assert_eq!(c.map_name, map);
    assert!(c.classic7());
    let (info, _) = rivive::server_info::query7(addr)?;
    let meta = info.seven.context("native server metadata")?;
    assert!(!meta.time_score);
    assert!(meta.skill.is_some());
    assert_eq!(info.map, map);
    assert!(info.roster.iter().any(|p| p.name == "Seven"));
    Ok((server, c, key))
}

#[test]
#[ignore = "requires TEEWORLDS_SERVER, TEEWORLDS_MAPS and loopback UDP"]
fn vanilla_deathmatch_modes() -> Result<()> {
    for mode in ["dm", "tdm", "lms", "lts"] {
        eprintln!("checking {mode}");
        let (_server, mut c, _) = connect(
            mode,
            if matches!(mode, "lms" | "lts") {
                "lms1"
            } else {
                "dm1"
            },
        )?;
        let team_mode = matches!(mode, "tdm" | "lts");
        let s = c.snapshot().unwrap();
        assert_eq!(s.get(6, 0).unwrap()[0] & 1 != 0, team_mode, "{mode}");
        assert!(!s.with_flags());
        let survival = matches!(mode, "lms" | "lts");
        assert_eq!(s.match7().unwrap().survival, survival);
        assert_eq!(
            c.server_info.as_ref().unwrap().game_type.to_lowercase(),
            mode
        );
        let mut d = c.connect_dummy()?;
        until(&mut c, Some(&mut d), mode, |c| {
            c.snapshot().unwrap().team_sizes() == if team_mode { [1, 1] } else { [2, 0] }
        })?;
        if survival {
            until(&mut c, Some(&mut d), "round starts", |c| {
                let s = c.snapshot().unwrap();
                s.match7().unwrap().phase == Phase7::Playing
                    && s.get(CHARACTER, s.local_id().unwrap()).is_some()
            })?;
            let s = c.snapshot().unwrap();
            let m = s.match7().unwrap();
            assert_eq!(m.players, s.team_sizes().map(|n| n as u8));
            assert_eq!(m.alive, m.players);
            assert!(!m.eliminated(s.local_id().unwrap()));
        }
        c.set_spectator(true)?;
        until(&mut c, Some(&mut d), "observer", |c| {
            c.snapshot().unwrap().spectating()
        })?;
        assert!(!c.can_follow_flag());
        assert!(c.follow_flag(Flag::Red).is_err());
        let id = d.snapshot().unwrap().local_id().unwrap();
        if survival {
            until(&mut c, Some(&mut d), "round reset", |c| {
                let s = c.snapshot().unwrap();
                s.match7().unwrap().phase == Phase7::Warmup
            })?;
        }
        c.follow(Some(id))?;
        until(&mut c, Some(&mut d), "player", |c| {
            c.snapshot()
                .unwrap()
                .spectator_view()
                .is_some_and(|(target, _)| target == id)
        })?;
        let spectator = c.snapshot().unwrap().local_id().unwrap();
        let start = Instant::now();
        while !d.snapshot().unwrap().match7().unwrap().watching(spectator) {
            ensure!(
                start.elapsed() < Duration::from_secs(3),
                "{mode} missing WATCHING"
            );
            c.update(&Input::default())?;
            d.update_dummy(&Input::default(), &c)?;
            sleep(Duration::from_millis(2));
        }
        let watched = d.snapshot().unwrap();
        assert_eq!(watched.spectator_count(), Some(1));
        assert_eq!(watched.spectator_count_without(c.snapshot()), Some(0));
        assert_eq!(c.resyncs + d.resyncs, 0);
    }
    Ok(())
}

#[test]
#[ignore = "requires TEEWORLDS_SERVER, TEEWORLDS_MAPS and loopback UDP"]
fn vanilla_ctf_settings_chat_and_teams() -> Result<()> {
    let (server, mut c, key) = connect("ctf", "ctf1")?;
    let work = &server.0;
    assert!(!c.can_follow_flag());
    assert!(c.snapshot().unwrap().with_flags());
    assert!(!c.snapshot().unwrap().time_score());
    let rules = c
        .server_settings7()
        .context("missing vanilla server settings")?;
    assert_eq!(rules.player_slots, 6);
    assert!(!c.player_vote_enabled(PlayerVote::Kick));
    assert!(c.player_vote_enabled(PlayerVote::Spectate));
    let demo = work.join("match.demo");
    c.start_recording(&demo)?;
    let mut d = c.connect_dummy()?;
    until(&mut c, Some(&mut d), "dummy team", |c| {
        c.snapshot().unwrap().team_sizes() == [1, 1]
    })?;
    assert_eq!(d.server_settings7(), Some(rules));
    let id = d
        .snapshot()
        .and_then(|s| s.local_id())
        .context("missing dummy ID")?;
    c.whisper(id, "private pair")?;
    until(&mut c, Some(&mut d), "outgoing whisper", |c| {
        c.messages
            .iter()
            .any(|m| m.channel == 2 && m.contains("private pair"))
    })?;
    let start = Instant::now();
    while !d
        .messages
        .iter()
        .any(|m| m.channel == 3 && m.contains("private pair"))
    {
        ensure!(
            start.elapsed() < Duration::from_secs(3),
            "missing private message"
        );
        c.update(&Input::default())?;
        d.update_dummy(&Input::default(), &c)?;
        sleep(Duration::from_millis(2));
    }
    c.rcon_auth("", &key)?;
    until(&mut c, Some(&mut d), "RCON", |c| c.rcon.authenticated)?;
    until(&mut c, Some(&mut d), "RCON map list", |c| {
        c.rcon.maps.contains("ctf1")
    })?;
    c.rcon_command("lock_teams")?;
    until(&mut c, Some(&mut d), "team lock", |c| {
        c.server_settings7().is_some_and(|s| s.team_lock)
    })?;
    assert!(c.messages.iter().any(|m| m.contains("Teams were locked")));
    c.rcon_command("lock_teams")?;
    until(&mut c, Some(&mut d), "team unlock", |c| {
        c.server_settings7().is_some_and(|s| !s.team_lock)
    })?;
    c.rcon_command("swap_teams")?;
    until(&mut c, Some(&mut d), "swap", |c| {
        c.messages.iter().any(|m| m.contains("Teams were swapped"))
    })?;
    c.rcon_command("shuffle_teams")?;
    until(&mut c, Some(&mut d), "shuffle", |c| {
        c.messages.iter().any(|m| m.contains("Teams were shuffled"))
    })?;
    assert_eq!(c.resyncs + d.resyncs, 0);
    c.set_spectator(true)?;
    until(&mut c, Some(&mut d), "observer", |c| c.can_follow_flag())?;
    let mut positions = Vec::new();
    for flag in [Flag::Red, Flag::Blue] {
        c.follow_flag(flag)?;
        until(&mut c, Some(&mut d), "flag", |c| {
            c.snapshot().unwrap().spectator_flag() == Some(flag)
        })?;
        let s = c.snapshot().unwrap();
        let (target, pos) = s.spectator_view().unwrap();
        assert_eq!(target, -1);
        let (_, v) = s
            .objects(5)
            .find(|(_, v)| v[2] == flag.team() as i32)
            .context("missing flag")?;
        assert_eq!(pos, [v[0], v[1]]);
        positions.push(pos);
    }
    assert_ne!(positions[0], positions[1]);
    c.follow(Some(id))?;
    until(&mut c, Some(&mut d), "player", |c| {
        let s = c.snapshot().unwrap();
        s.spectator_flag().is_none() && s.spectator_view().is_some_and(|v| v.0 == id)
    })?;
    c.follow(None)?;
    until(&mut c, Some(&mut d), "free view", |c| {
        let s = c.snapshot().unwrap();
        s.spectator_flag().is_none() && s.spectator_view().is_some_and(|v| v.0 == -1)
    })?;
    drop(d);
    until(&mut c, None, "dummy left", |c| {
        c.messages.iter().any(|m| m.contains("has left the game"))
    })?;
    let tick = c.snapshots;
    until(&mut c, None, "end frame", |c| c.snapshots >= tick + 4)?;
    c.stop_recording()?;
    assert_eq!(c.resyncs, 0);
    let mut replay = Client::open_demo(&demo, Config::default())?;
    let mut flags = Vec::new();
    while replay.step_demo()? {
        if let Some(flag) = replay.snapshot().unwrap().spectator_flag()
            && flags.last() != Some(&flag)
        {
            flags.push(flag);
        }
    }
    assert_eq!(flags, [Flag::Red, Flag::Blue]);
    let converted = work.join("ctf6.demo");
    replay.export_demo6(&converted, None, false)?;
    let mut legacy = Client::open_demo(&converted, Config::default())?;
    let mut converted_flags = Vec::new();
    while legacy.step_demo()? {
        if let Some(flag) = legacy.snapshot().unwrap().spectator_flag()
            && converted_flags.last() != Some(&flag)
        {
            converted_flags.push(flag);
        }
    }
    assert_eq!(converted_flags, flags);
    assert!(
        !legacy.messages.iter().any(|m| m.contains("private pair")
            || m.contains("joined")
            || m.contains("Teams were"))
    );
    for text in [
        "entered and joined the blue team",
        "left the game",
        "Teams were swapped",
        "Teams were shuffled",
    ] {
        assert_eq!(
            replay.messages.iter().filter(|m| m.contains(text)).count(),
            1,
            "{text}"
        );
    }
    let cut = work.join("no-chat.demo");
    replay.clip_demo(&cut, 0., replay.playback().unwrap().duration, false)?;
    let mut silent = Client::open_demo(&cut, Config::default())?;
    while silent.step_demo()? {}
    for msg in &silent.messages {
        assert!(
            !msg.contains("private pair")
                && !msg.contains("entered and joined")
                && !msg.contains("left the game")
                && !msg.contains("Teams were swapped")
                && !msg.contains("Teams were shuffled")
        );
    }
    assert!(silent.snapshot().unwrap().with_flags());
    Ok(())
}

#[test]
#[ignore = "requires TEEWORLDS_SERVER, TEEWORLDS_MAPS and loopback UDP"]
fn vanilla_flag_capture_in_both_directions() -> Result<()> {
    let (_server, mut c, _) = connect("ctf", "rivive_ctf")?;
    c.set_spectator(true)?;
    until(&mut c, None, "spectator", |c| c.can_follow_flag())?;
    let mut runner = c.connect_dummy()?;
    for (team, flag, direction, color) in [(0, Flag::Blue, 1, "blue"), (1, Flag::Red, -1, "red")] {
        if team == 1 {
            runner.set_team(1)?;
        }
        until(&mut c, Some(&mut runner), "runner spawn", |c| {
            let s = c.snapshot().unwrap();
            s.team_sizes()[team] == 1 && s.objects(CHARACTER).next().is_some()
        })?;
        let id = runner.snapshot().unwrap().local_id().unwrap();
        c.follow_flag(flag)?;
        until(&mut c, Some(&mut runner), "watch base", |c| {
            c.snapshot().unwrap().spectator_flag() == Some(flag)
        })?;
        let base = c.snapshot().unwrap().spectator_view().unwrap().1;
        let mut grabbed = false;
        let mut moved = false;
        let start = Instant::now();
        loop {
            let input = Input {
                direction: if grabbed { -direction } else { direction },
                ..Default::default()
            };
            c.update(&Input::default())?;
            runner.update_dummy(&input, &c)?;
            let s = c.snapshot().unwrap();
            assert_eq!(s.spectator_flag(), Some(flag));
            let (target, pos) = s.spectator_view().unwrap();
            assert_eq!(target, -1);
            let carrier = s.flag_carriers().unwrap()[flag.team()];
            if carrier == id {
                grabbed = true;
                moved |= (pos[0] - base[0]).abs() > 160;
            } else if grabbed
                && pos == base
                && c.messages
                    .iter()
                    .any(|m| m.contains(&format!("The {color} flag was captured")))
            {
                break;
            }
            ensure!(
                start.elapsed() < Duration::from_secs(6),
                "{flag:?}: base {base:?}, pos {pos:?}, runner {:?}, carrier {carrier}, grabbed {grabbed}, {:?}",
                s.get(CHARACTER, id),
                c.messages
            );
            sleep(Duration::from_millis(2));
        }
        assert!(moved);
    }
    assert_eq!(c.resyncs + runner.resyncs, 0);
    Ok(())
}

#[test]
#[ignore = "requires TEEWORLDS_SERVER, TEEWORLDS_MAPS and loopback UDP"]
fn vanilla_ready_countdown_and_balanced_return() -> Result<()> {
    let (server, mut c, _) = configured(
        "tdm",
        "dm1",
        "sv_player_ready_mode 1\nsv_warmup -1\nsv_countdown 2",
    )?;
    let mut d = c.connect_dummy()?;
    until(&mut c, Some(&mut d), "two unready players", |c| {
        let s = c.snapshot().unwrap();
        s.team_sizes() == [1, 1] && s.match7().unwrap().phase == Phase7::Warmup
    })?;
    let local = c.snapshot().unwrap().local_id().unwrap();
    let partner = d.snapshot().unwrap().local_id().unwrap();
    let ready = |c: &Client, id| {
        c.snapshot()
            .unwrap()
            .appearance7(id)
            .is_some_and(|(_, f)| f & 8 != 0)
    };
    let m = c.snapshot().unwrap().match7().unwrap();
    assert_eq!(m.ready, 0);
    assert_eq!(m.players, [1, 1]);
    let legacy = server.0.join("ready6.demo");
    c.start_recording_legacy(&legacy)?;
    c.ready_change()?;
    until(&mut c, Some(&mut d), "first ready", |c| {
        ready(c, local) && !ready(c, partner)
    })?;
    let m = c.snapshot().unwrap().match7().unwrap();
    assert_eq!(m.ready, 1);
    assert!(m.is_ready(local) && !m.is_ready(partner));
    d.ready_change()?;
    until(&mut c, Some(&mut d), "countdown", |c| {
        let m = c.snapshot().unwrap().match7().unwrap();
        m.phase == Phase7::Starting && m.remaining_ticks.is_some()
    })?;
    until(&mut c, Some(&mut d), "match started", |c| {
        c.snapshot().unwrap().match7().unwrap().phase == Phase7::Playing
    })?;
    c.stop_recording()?;
    let mut reader = rivive::demo::Demo::open(&legacy)?;
    assert!(reader.net_version.starts_with("0.6"));
    let mut saw_ready = false;
    let mut countdown = Vec::new();
    let mut started = false;
    while let Some(frame) = reader.next_frame()? {
        let s = frame.snapshot;
        let m = s.match7().context("missing record6 state")?;
        if m.phase == Phase7::Warmup && m.ready == 1 {
            assert!(m.is_ready(local) && !m.is_ready(partner));
            saw_ready = true;
        }
        if m.phase == Phase7::Starting {
            countdown.push(s.tick + m.remaining_ticks.context("countdown missing")?);
        }
        started |= m.phase == Phase7::Playing;
    }
    assert!(saw_ready && countdown.len() > 2 && started);
    assert!(countdown.windows(2).all(|ticks| ticks[0] == ticks[1]));
    d.set_spectator(true)?;
    until(&mut c, Some(&mut d), "blue left", |c| {
        c.snapshot().unwrap().team_sizes() == [1, 0]
    })?;
    let start = Instant::now();
    while !d.snapshot().unwrap().spectating() {
        ensure!(
            start.elapsed() < Duration::from_secs(3),
            "dummy still playing"
        );
        c.update(&Input::default())?;
        d.update_dummy(&Input::default(), &c)?;
        sleep(Duration::from_millis(2));
    }
    assert!(d.classic7());
    assert_eq!(d.snapshot().unwrap().team_sizes(), [1, 0]);
    assert_eq!(c.team_change_wait(), 0);
    assert!((1..=3).contains(&d.team_change_wait()));
    let start = Instant::now();
    while d.team_change_wait() > 0 {
        ensure!(
            start.elapsed() < Duration::from_secs(5),
            "team cooldown did not expire"
        );
        c.update(&Input::default())?;
        d.update_dummy(&Input::default(), &c)?;
        sleep(Duration::from_millis(2));
    }
    d.set_spectator(false)?;
    until(&mut c, Some(&mut d), "joined smaller team", |c| {
        c.snapshot().unwrap().team_sizes() == [1, 1]
    })?;
    assert_eq!(c.resyncs + d.resyncs, 0);
    Ok(())
}

#[test]
#[ignore = "requires TEEWORLDS_SERVER, TEEWORLDS_MAPS and loopback UDP"]
fn vanilla_survival_elimination_and_demo() -> Result<()> {
    let (server, mut c, _) = configured("lms", "lms1", "sv_countdown 1\nsv_warmup 0")?;
    let mut d = c.connect_dummy()?;
    until(&mut c, Some(&mut d), "two survivors", |c| {
        let s = c.snapshot().unwrap();
        let m = s.match7().unwrap();
        m.phase == Phase7::Playing
            && m.alive == [2, 0]
            && s.get(CHARACTER, s.local_id().unwrap()).is_some()
    })?;
    let local = c.snapshot().unwrap().local_id().unwrap();
    let demo = server.0.join("survival.demo");
    c.start_recording(&demo)?;
    let tick = c.snapshots;
    until(&mut c, Some(&mut d), "before elimination", |c| {
        c.snapshots >= tick + 4
    })?;
    c.kill()?;
    let eliminated = |c: &Client| {
        let m = c.snapshot().unwrap().match7().unwrap();
        m.players == [2, 0] && m.alive == [1, 0] && m.eliminated(local)
    };
    until(&mut c, Some(&mut d), "elimination", eliminated)?;
    let tick = c.snapshots;
    until(&mut c, Some(&mut d), "after elimination", |c| {
        c.snapshots >= tick + 4
    })?;
    c.stop_recording()?;
    let mut replay = Client::open_demo(&demo, Config::default())?;
    let converted = server.0.join("lms6.demo");
    replay.export_demo6(&converted, None, true)?;
    for mut replay in [replay, Client::open_demo(&converted, Config::default())?] {
        let mut both_alive = false;
        while replay.step_demo()? {
            if eliminated(&replay) {
                break;
            }
            both_alive |= replay.snapshot().unwrap().match7().unwrap().alive == [2, 0];
        }
        assert!(both_alive && eliminated(&replay));
        replay.seek_demo(0.)?;
        assert_eq!(replay.snapshot().unwrap().match7().unwrap().alive, [2, 0]);
    }
    Ok(())
}
