//! Watch a growing Rivive recording and the C++ server's recording while
//! the same client plays. Never use the user's own demos or server settings.
#![cfg(target_os = "linux")]
#[allow(dead_code)]
mod support;
use anyhow::{Context, Result, ensure};
use rivive::{Client, Config, Input, State, demo::Demo};
use std::{
    fs,
    path::Path,
    thread::sleep,
    time::{Duration, Instant},
};

#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn live_client_and_original_server() -> Result<()> {
    run(false)
}
#[test]
#[ignore = "requires DDNET_SERVER with maps7 and loopback UDP"]
fn live_seven_and_original_server() -> Result<()> {
    run(true)
}

fn watch(path: &Path) -> Result<Client> {
    Client::watch_demo(
        path,
        Config {
            cache: None,
            visuals: true,
            ..Default::default()
        },
    )
}

fn run(seven: bool) -> Result<()> {
    let (server, addr) = support::start_with(&["sv_sixup 1", "sv_map_window 15"])?;
    let fifo = server.1.join("test.fifo");
    let client_path = server.1.join("player.demo");
    let server_path = server.1.join("demos/source.demo");
    let mut c = Client::connect(
        addr,
        Config {
            cache: None,
            sixup: seven,
            ..Default::default()
        },
    )?;
    let join = Instant::now();
    while c.state() != State::Online {
        ensure!(join.elapsed() < Duration::from_secs(10), "join timeout");
        c.update(&Input::default())?;
        sleep(Duration::from_millis(2));
    }
    fs::write(&fifo, "record source\n")?;
    c.start_recording(&client_path)?;
    let start = Instant::now();
    let mut local = None;
    let mut remote = None;
    let mut sent = false;
    let mut marked = false;
    let mut saw_server_live = false;
    let mut previous = 0.;
    let mut seek = false;
    let mut initial = None;
    let mut edge = false;
    while start.elapsed() < Duration::from_secs(7) {
        let elapsed = start.elapsed().as_millis();
        c.update(&Input {
            direction: 1,
            jump: elapsed % 720 < 200,
            target: [220, -100],
            ..Default::default()
        })?;
        if !sent && elapsed > 1100 {
            c.say("live demo check", false)?;
            sent = true;
        }
        if elapsed > 1500 && !marked {
            c.add_marker()?;
            marked = true;
        }
        if local.is_none() && elapsed > 700 {
            let mut player = watch(&client_path)?;
            player.pause_demo(true)?;
            initial = Some(player.snapshot().unwrap().tick);
            local = Some(player);
        }
        if remote.is_none() && elapsed > 750 && server_path.exists() {
            // The original server flushes in blocks, including partial
            // headers, and its initial flush can end inside the map.
            remote = watch(&server_path).ok();
        }
        if let Some(view) = &mut remote {
            view.update(&Input::default())?;
            saw_server_live |= view.playback().unwrap().live;
        }
        if let Some(view) = &mut local {
            view.update(&Input::default())?;
            let info = view.playback().unwrap();
            assert!(info.duration >= previous);
            previous = info.duration;
            if !seek {
                assert_eq!(Some(view.snapshot().unwrap().tick), initial);
                if info.duration > 3.6 {
                    assert!(info.live && !info.near_live && info.paused);
                    view.demo_speed(12.)?;
                    view.demo_live()?;
                    let after = view.playback().unwrap();
                    assert!(after.live && after.near_live && !after.paused);
                    assert!((after.duration - after.seconds - 2.).abs() < 1e-6);
                    assert_eq!(after.speed, 1.);
                    view.demo_speed(64.)?;
                    view.update(&Input::default())?;
                    assert_eq!(view.playback().unwrap().speed, 1.);
                    view.seek_demo(0.)?;
                    view.pause_demo(true)?;
                    view.clip_demo(&server.1.join("cut.demo"), 0., 3., false)?;
                    assert!(Demo::open(&server.1.join("cut.demo"))?.frame_count() > 30);
                    seek = true;
                }
            } else if !edge && info.duration > 4.5 {
                view.demo_live()?;
                edge = true;
            }
        }
        sleep(Duration::from_millis(3));
    }
    let mut local = local.context("missing local viewer")?;
    let mut remote = remote.context("could not open original server recording")?;
    eprintln!(
        "0.{} client {:.2}s, DDNet-Server {:.2}s, active={saw_server_live}",
        if seven { 7 } else { 6 },
        previous,
        remote.playback().unwrap().duration
    );
    assert!(saw_server_live && edge && previous > 6.);
    assert!(local.snapshot().unwrap().tick > initial.unwrap() + 180);
    assert!(local.messages.iter().any(|m| m.contains("live demo check")));
    c.stop_recording()?;
    fs::write(&fifo, "stoprecord\n")?;
    let stop = Instant::now();
    while local.playback().unwrap().live || remote.playback().unwrap().live {
        ensure!(stop.elapsed() < Duration::from_secs(4), "did not finalize");
        c.update(&Input::default())?;
        local.update(&Input::default())?;
        remote.update(&Input::default())?;
        sleep(Duration::from_millis(3));
    }
    assert_eq!(local.demo_markers().count(), 1);
    assert!(local.demo_live().is_err());
    for (v, path) in [(&mut local, &client_path), (&mut remote, &server_path)] {
        let full = Demo::open(path)?;
        v.seek_demo(999.)?;
        assert_eq!(v.snapshot().unwrap().tick, full.last_tick());
        assert!(v.playback().unwrap().paused);
        v.pause_demo(false)?;
        assert_eq!(v.snapshot().unwrap().tick, full.first_tick());
    }
    assert_eq!(c.resyncs, 0);
    Ok(())
}
