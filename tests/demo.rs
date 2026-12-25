#![cfg(target_os = "linux")]
mod support;
use anyhow::{Context, Result, ensure};
use rivive::{Client, Config, Input, State, demo::Demo};
use std::{
    fs,
    process::Command,
    thread::sleep,
    time::{Duration, Instant},
};

#[test]
#[ignore = "requires DDNET_SERVER, Linux FIFO and loopback UDP"]
fn record_both_sides_and_replay() -> Result<()> {
    let (server, addr) = support::start()?;
    let path = server.1.join("client.demo");
    let fifo = server.1.join("test.fifo");
    let config = Config {
        cache: None,
        auto_demo_dir: Some(server.1.join("auto")),
        ..Config::default()
    };
    let mut client = Client::connect(addr, config.clone())?;
    let start = Instant::now();
    while client.state() != State::Online {
        ensure!(start.elapsed() < Duration::from_secs(8), "did not join");
        client.update(&Input::default())?;
        sleep(Duration::from_millis(2));
    }
    fs::write(&fifo, "record server-test\n")?;
    let replay = server.1.join("replay.demo");
    assert!(client.save_replay(&replay, 2).is_err());
    client.set_replay(true, 10);
    client.ghost_record()?;
    client.start_recording(&path)?;
    assert!(client.start_recording(&path).is_err());
    client.add_marker()?;
    assert!(client.add_marker().is_err());
    let start = Instant::now();
    let mut chat = false;
    while start.elapsed() < Duration::from_millis(5700) {
        client.update(&Input {
            direction: 1,
            target: [80, -120],
            jump: start.elapsed().as_millis() % 900 < 200,
            ..Default::default()
        })?;
        if !chat && start.elapsed() > Duration::from_millis(650) {
            client.say("Rivive demo check", false)?;
            chat = true;
        }
        sleep(Duration::from_millis(2));
    }
    let ghost_path = server.1.join("client.gho");
    client.ghost_stop(&ghost_path)?;
    client.unload_ghost();
    client.load_ghost(&ghost_path)?;
    client.play_ghost()?;
    let (ghost, pose) = client.ghost_pose().context("missing initial ghost pose")?;
    assert!(ghost.len() > 100 && ghost.time_ms >= 5_000 && pose.position[0] > 0.);
    assert_eq!(ghost.map, "Tutorial");
    assert_eq!(ghost.skin(), "default");
    assert!(ghost.save(&ghost_path).is_err());
    if let Some(checker) = std::env::var_os("DDNET_GHOST_CHECK") {
        let out = Command::new(checker)
            .current_dir(&server.1)
            .args(["client.gho", "original.gho", "Tutorial"])
            .output()?;
        ensure!(
            out.status.success(),
            "original ghost reader failed {:?} {} {}",
            out.status,
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        let original = server.1.join("original.gho");
        let read = rivive::ghost::Ghost::open(&original)?;
        assert_eq!(ghost.len(), read.len());
        assert_eq!(fs::read(&ghost_path)?, fs::read(&original)?);
        println!(
            "Original GhostLoader/GhostRecorder matched all {} frames byte-for-byte",
            ghost.len()
        );
    }
    let other_path = server.1.join("friend.gho");
    let mut friend = rivive::ghost::Ghost::open(&ghost_path)?;
    friend.owner = "Second".into();
    friend.save(&other_path)?;
    let header = rivive::ghost::GhostHeader::open(&other_path)?;
    assert_eq!(header.owner, "Second");
    assert_eq!(header.map, "Tutorial");
    assert_eq!(header.count, ghost.len());
    assert_eq!(header.sha, Some(client.ghost_map_identity()?.0));
    client.add_ghost(&other_path, friend)?;
    assert!(
        client
            .add_ghost(&other_path, rivive::ghost::Ghost::open(&other_path)?)
            .is_err()
    );
    let tick = f64::from(client.snapshot().unwrap().tick);
    let poses: Vec<_> = client.ghost_poses(tick + 1.5).collect();
    assert_eq!(poses.len(), 2);
    assert_eq!(poses[0].1.position, poses[1].1.position);
    assert_eq!(poses[1].0.owner, "Second");
    assert!(client.remove_ghost(2).is_err());
    assert_eq!(client.active_ghosts().count(), 2);
    client.remove_ghost(0)?;
    assert_eq!(client.ghost_pose().unwrap().0.owner, "Second");
    client.remove_ghost(0)?;
    assert!(client.play_ghost().is_err());
    client.load_ghost(&ghost_path)?;
    let mut bad = fs::read(&ghost_path)?;
    bad[101] ^= 1;
    let wrong = server.1.join("wrong.gho");
    fs::write(&wrong, &bad)?;
    assert!(client.load_ghost(&wrong).is_err());
    assert!(
        client
            .add_ghost(&wrong, rivive::ghost::Ghost::open(&wrong)?)
            .is_err()
    );
    assert_eq!(client.active_ghosts().count(), 1);
    fs::write(&wrong, &bad[..bad.len() - 1])?;
    assert!(rivive::ghost::Ghost::open(&wrong).is_err());
    let job = client.save_replay(&replay, 2)?;
    client.set_replay(false, 10);
    assert!(client.save_replay(&replay, 2).is_err());
    client.stop_recording()?;
    assert!(client.auto_recording());
    client.set_auto_demo(None, 10, false)?;
    assert!(!client.auto_recording());
    let mut automatic = fs::read_dir(server.1.join("auto"))?;
    let auto = automatic.next().context("no auto demo")??.path();
    assert!(automatic.next().is_none());
    let mut auto = Demo::open(&auto)?;
    assert_eq!(auto.last_tick(), client.snapshot().unwrap().tick);
    while auto.next_frame()?.is_some() {}
    println!("Verified automatic recording alongside manual and F12 recordings");
    assert_eq!(job.finish()?, replay);
    let recent = Demo::open(&replay)?;
    assert!((95..=100).contains(&(recent.last_tick() - recent.first_tick())));
    assert_eq!(recent.last_tick(), client.snapshot().unwrap().tick);
    let mut watch = Client::open_demo(&replay, config.clone())?;
    watch.seek_demo(2.)?;
    assert!(
        !watch
            .messages
            .iter()
            .any(|m| m.contains("Rivive demo check"))
    );
    println!("Verified last two seconds of replay, concurrent with recording");
    fs::write(&fifo, "stoprecord\n")?;
    let last = client.snapshot().context("missing live snapshot")?.clone();
    assert!(
        client.start_recording(&path).is_err(),
        "overwrote a recording"
    );
    sleep(Duration::from_millis(300));
    if let Some(extractor) = std::env::var_os("DDNET_DEMO_EXTRACT_CHAT") {
        let out = Command::new(extractor)
            .current_dir(&server.1)
            .arg("client.demo")
            .output()?;
        let stdout = String::from_utf8_lossy(&out.stdout);
        let stderr = String::from_utf8_lossy(&out.stderr);
        ensure!(
            out.status.success() && stdout.contains("Rivive demo check"),
            "DDNet reader failed {stdout} {stderr}"
        );
        println!("Original demo_extract_chat read Rust client chat");
    }
    let mut demo = Demo::open(&path)?;
    assert_eq!(demo.markers, [demo.first_tick()]);
    assert!(demo.last_tick() - demo.first_tick() > 250);
    assert_eq!(demo.last_tick(), last.tick);
    let count = demo.frame_count();
    let mut total = 0;
    while let Some(frame) = demo.next_frame()? {
        total += 1;
        if frame.snapshot.tick == last.tick {
            let id = last.local_id().unwrap();
            assert_eq!(frame.snapshot.get(9, id), last.get(9, id));
        }
    }
    assert_eq!(count, total);
    let mut playback = Client::open_demo(
        &path,
        Config {
            visuals: true,
            ..config.clone()
        },
    )?;
    playback.pause_demo(true)?;
    let initial = playback.snapshot().unwrap().tick;
    let before = playback.messages.len();
    playback.advance_demo_clock(0.5)?;
    assert_eq!(playback.snapshot().unwrap().tick, initial);
    assert_eq!(playback.messages.len(), before);
    assert_eq!(playback.playback().unwrap().seconds, 0.01);
    assert!(playback.advance_demo_clock(0.).is_err());
    assert!(playback.advance_demo_clock(f64::NAN).is_err());
    let mut interpolated = false;
    for _ in 0..250 {
        if !playback.step_demo()? {
            break;
        }
        let Some(id) = playback.snapshot().unwrap().local_id() else {
            continue;
        };
        if let (Some(a), Some(b)) = (
            playback.render_pose(id, Instant::now()),
            playback.character_position(id),
        ) {
            interpolated |= a.position != b.map(|x| x as f32);
        }
    }
    assert!(interpolated);
    assert_eq!(
        playback
            .messages
            .iter()
            .filter(|m| m.contains("Rivive demo check"))
            .count(),
        1
    );
    playback.seek_demo(0.)?;
    playback.pause_demo(true)?;
    let start = playback.game_now();
    sleep(Duration::from_millis(25));
    assert_eq!(playback.game_now(), start);
    assert!(playback.step_demo()?);
    assert_eq!(playback.game_now() - start, Duration::from_millis(20));
    playback.seek_demo(0.)?;
    assert_eq!(playback.game_now(), start);
    playback.seek_demo(2.)?;
    assert!(
        playback
            .messages
            .iter()
            .any(|m| m.contains("Rivive demo check"))
    );
    let clip = server.1.join("clip.demo");
    let silent = server.1.join("nochat.demo");
    let tick = playback.snapshot().unwrap().tick;
    assert!(playback.clip_demo(&clip, 2., 1., true).is_err());
    assert_eq!(playback.demo_slice(), [None; 2]);
    assert!(playback.clip_marked_demo(&clip, true).is_err());
    playback.seek_demo(0.2)?;
    playback.mark_demo_slice(true, false)?;
    playback.seek_demo(2.)?;
    playback.mark_demo_slice(false, false)?;
    assert_eq!(playback.demo_slice()[1], None);
    playback.mark_demo_slice(true, false)?;
    assert!(playback.clip_marked_demo(&clip, true).is_err());
    playback.seek_demo(0.2)?;
    playback.mark_demo_slice(false, false)?;
    let marks = playback.demo_slice();
    assert!(marks[0].unwrap() <= 0.2 && marks[1].unwrap() <= 2.);
    playback.seek_demo(2.)?;
    assert_eq!(playback.demo_slice(), marks);
    let selection = server.1.join("marked.demo");
    playback.clip_marked_demo(&selection, true)?;
    let marked = Demo::open(&selection)?;
    assert_eq!(
        marked.first_tick() - demo.first_tick(),
        (marks[0].unwrap() * 50.).round() as i32
    );
    assert_eq!(marked.last_tick(), tick);
    playback.mark_demo_slice(true, true)?;
    assert_eq!(playback.demo_slice(), [marks[0], None]);
    playback.clip_demo(&clip, 0.2, 2., true)?;
    playback.clip_demo(&silent, 0.2, 2., false)?;
    assert!(playback.clip_demo(&clip, 0.2, 2., false).is_err());
    assert_eq!(playback.snapshot().unwrap().tick, tick);
    assert!(playback.playback().unwrap().paused);
    for (file, with_chat) in [(&clip, true), (&silent, false)] {
        let mut cut = Demo::open(file)?;
        assert!(
            cut.first_tick() >= demo.first_tick() + 10
                && cut.last_tick() <= demo.first_tick() + 100
        );
        assert!(cut.markers.is_empty());
        let first = cut.next_frame()?.unwrap();
        assert!(first.messages.iter().any(|m| m.first() == Some(&12)));
        assert!(first.messages.iter().any(|m| m.first() == Some(&0)));
        let mut c = Client::open_demo(file, config.clone())?;
        c.seek_demo(99.)?;
        assert_eq!(
            c.messages.iter().any(|m| m.contains("Rivive demo check")),
            with_chat
        );
        if let Some(extractor) = std::env::var_os("DDNET_DEMO_EXTRACT_CHAT") {
            let out = Command::new(extractor)
                .current_dir(&server.1)
                .arg(file.file_name().unwrap())
                .output()?;
            assert!(out.status.success());
            assert_eq!(
                String::from_utf8_lossy(&out.stdout).contains("Rivive demo check"),
                with_chat
            );
        }
    }
    println!("Verified clip times, persistent state and optional removal of chat");
    #[cfg(feature = "desktop")]
    if std::env::var("DDNET_VIDEO_CHECK").as_deref() == Ok("1") {
        verify_export(&server.1, &clip)?;
    }
    playback.seek_demo(999.)?;
    assert_eq!(playback.snapshot().unwrap().tick, last.tick);
    playback.pause_demo(false)?;
    assert_eq!(playback.snapshot().unwrap().tick, demo.first_tick());
    assert!(playback.say("no network", false).is_err());
    let server_path = server.1.join("demos/server-test.demo");
    let mut server_demo = Demo::open(&server_path).context("reading DDNet server demo")?;
    assert_eq!(server_demo.map_name, "Tutorial");
    let mut saw_player = false;
    while let Some(frame) = server_demo.next_frame()? {
        saw_player |= frame
            .snapshot
            .objects(10)
            .any(|(id, _)| frame.snapshot.name(id) == "Rust tee");
    }
    ensure!(saw_player, "no players in original demo");
    println!(
        "Read {count} client ticks and {} original server ticks",
        server_demo.frame_count()
    );
    Ok(())
}

/// Exercise the shipped CLI, actual Vulkan readback, PCM alignment and MP4 muxing.
/// Set DDNET_VIDEO_CHECK=1 for machines with Vulkan, ffmpeg and ffprobe.
#[cfg(feature = "desktop")]
fn verify_export(dir: &std::path::Path, source: &std::path::Path) -> Result<()> {
    let demo = Demo::open(source)?;
    let ticks = (demo.last_tick() - demo.first_tick() + 1) as u64;
    for (fps, audio) in [(59_u64, true), (24, false)] {
        let target = dir.join(format!("movie-{fps}.mp4"));
        let mut export = Command::new(env!("CARGO_BIN_EXE_rivive"));
        export
            .current_dir(dir)
            .env("HOME", dir)
            .env("XDG_CONFIG_HOME", dir)
            .env("XDG_DATA_HOME", dir)
            .env_remove("DISPLAY")
            .env_remove("WAYLAND_DISPLAY")
            .arg("--render-demo")
            .arg(source)
            .arg(&target)
            .args([
                "--video-size",
                "640x360",
                "--video-fps",
                &fps.to_string(),
                "--video-preset",
                "0",
            ]);
        if !audio {
            export.args(["--no-video-sound", "--no-video-chat", "--no-video-hud"]);
        }
        ensure!(export.status()?.success(), "video conversion failed");
        let probe = Command::new("ffprobe")
            .args(["-v", "error", "-show_streams", "-of", "json"])
            .arg(&target)
            .output()?;
        ensure!(probe.status.success(), "ffprobe failed");
        let data: serde_json::Value = serde_json::from_slice(&probe.stdout)?;
        let streams = data["streams"].as_array().context("missing streams")?;
        assert_eq!(streams.len(), if audio { 2 } else { 1 });
        let stream = |kind: &str| {
            streams
                .iter()
                .find(|s| s["codec_type"] == kind)
                .context("missing stream")
        };
        let video = stream("video")?;
        assert_eq!(video["codec_name"], "h264");
        assert_eq!(video["width"], 640);
        assert_eq!(video["height"], 360);
        let frames = (ticks * fps).div_ceil(50);
        assert_eq!(video["nb_frames"], frames.to_string());
        let duration = |s: &serde_json::Value| -> Result<f64> {
            Ok(s["duration"]
                .as_str()
                .context("missing duration")?
                .parse()?)
        };
        let expected = frames as f64 / fps as f64;
        assert!((duration(video)? - expected).abs() < 0.00001);
        if audio {
            let sound = stream("audio")?;
            assert_eq!(sound["codec_name"], "aac");
            assert_eq!(sound["channels"], 2);
            assert_eq!(sound["sample_rate"], "48000");
            ensure!(
                (duration(sound)? - expected).abs() < 0.0011,
                "audio timing mismatch"
            );
        }
        let bytes = fs::read(&target)?;
        assert!(!export.output()?.status.success());
        assert_eq!(fs::read(&target)?, bytes);
    }
    Ok(())
}
