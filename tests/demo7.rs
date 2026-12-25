//! Recorded with DDNet 20.4 (81a2cb137), cl_input_fifo, sv_sixup 1,
//! Tutorial, "tune gravity 0.73", "tune shotgun_strength 12.5".
//! Only the embedded map was removed (map size set to 0); the original
//! recording stream and map SHA-256 are unchanged.
use anyhow::{Context, Result};
use rivive::{Client, Config, demo::Demo};
use std::{
    fs,
    path::{Path, PathBuf},
};

const SAMPLE: &str = "tests/fixtures/ddnet7_81a2cb137.demo";
fn settings() -> Config {
    Config {
        visuals: true,
        maps: Some(PathBuf::from("tests/fixtures")),
        cache: None,
        ..Config::default()
    }
}

#[test]
fn original_07_frames_and_profile() -> Result<()> {
    let mut demo = Demo::open(Path::new(SAMPLE))?;
    assert_eq!(demo.net_version, "0.7 802f1be60a05665f");
    assert!(demo.map.is_empty());
    assert_eq!(demo.markers.len(), 1);
    assert_eq!(demo.frame_count(), 168);
    assert_eq!(demo.last_tick() - demo.first_tick(), 348);
    let mut n = 0;
    let mut saw_dummy = false;
    let mut saw_chat = false;
    let mut spec = false;
    while let Some(frame) = demo.next_frame()? {
        let s = &frame.snapshot;
        let cid = s.local_id().context("local id disappeared")?;
        assert_eq!(cid, if n < 25 { 0 } else { 1 });
        assert_eq!(s.name(0), "NativeSeven");
        assert_eq!(s.clan(0), "Orbit");
        let skin = s.skin7(0).unwrap();
        assert_eq!(skin.parts[0], "standard");
        assert_eq!(skin.colors[0], 1798004);
        saw_dummy |= s.name(1) == "[D] NativeSeven";
        saw_chat |= frame
            .messages
            .iter()
            .any(|m| m.starts_with(&[6, 0, 0]) && m.windows(17).any(|v| v == b"Native seven chat"));
        spec |= s.spectating();
        n += 1;
    }
    assert_eq!(n, 168);
    assert!(
        saw_dummy && saw_chat && spec,
        "dummy={saw_dummy} chat={saw_chat} spec={spec}"
    );
    Ok(())
}

#[test]
fn original_07_seek_clip_and_local_map() -> Result<()> {
    let mut c = Client::open_demo(Path::new(SAMPLE), settings())?;
    let path = std::env::temp_dir().join(format!("clip-{}.demo", uuid::Uuid::new_v4()));
    let check = |c: &Client| {
        for (key, value) in [("gravity", 0.73), ("shotgun_strength", 12.5)] {
            assert_eq!(
                c.tuning_parameters().find(|p| p.0 == key).unwrap().1,
                value,
                "{key}"
            );
        }
    };
    check(&c);
    c.seek_demo(6.9)?;
    check(&c);
    assert!(c.snapshot().unwrap().spectating());
    c.seek_demo(0.)?;
    assert!(!c.snapshot().unwrap().spectating());
    c.clip_demo(&path, 0., 6.9, false)?;
    let mut demo = Demo::open(&path)?;
    assert!(demo.net_version.starts_with("0.7"));
    assert!(!demo.map.is_empty());
    assert_eq!(demo.markers.len(), 1);
    while let Some(f) = demo.next_frame()? {
        assert!(!f.messages.iter().any(|m| m.first() == Some(&6)));
    }
    let mut cut = Client::open_demo(&path, Config::default())?;
    cut.seek_demo(6.8)?;
    check(&cut);
    assert!(cut.snapshot().unwrap().spectating());
    fs::remove_file(path)?;
    c.seek_demo(2.)?;
    assert!(c.messages.iter().any(|m| m.contains("Native seven chat")));
    Ok(())
}

#[test]
fn protocol_specific_sizes_and_map_verification() -> Result<()> {
    let data = fs::read(SAMPLE)?;
    let file = std::env::temp_dir().join(format!("bad-header-{}.demo", uuid::Uuid::new_v4()));
    let mut invalid = data.clone();
    invalid[10] = b'6';
    fs::write(&file, &invalid)?;
    assert!(Demo::open(&file)?.next_frame().is_err());
    invalid[10] = b'8';
    fs::write(&file, &invalid)?;
    assert!(Demo::open(&file).is_err());
    let mut bad_sha = data;
    bad_sha[452] ^= 1;
    fs::write(&file, bad_sha)?;
    assert!(Client::open_demo(&file, settings()).is_err());
    fs::remove_file(file)?;
    Ok(())
}

#[test]
fn navigate_recorded_frames_in_both_directions() -> Result<()> {
    let mut demo = Demo::open(Path::new(SAMPLE))?;
    let mut ticks = Vec::new();
    while let Some(frame) = demo.next_frame()? {
        ticks.push(frame.snapshot.tick);
    }
    let mut c = Client::open_demo(Path::new(SAMPLE), settings())?;
    c.seek_demo_frame(false)?;
    assert_eq!(c.snapshot().unwrap().tick, ticks[0]);
    for (index, &tick) in ticks.iter().enumerate().skip(1) {
        c.seek_demo_frame(true)?;
        let s = c.snapshot().unwrap();
        assert_eq!(s.tick, tick);
        assert_eq!(s.local_id(), Some(if index < 25 { 0 } else { 1 }));
        assert!(c.playback().unwrap().paused);
    }
    c.seek_demo_frame(true)?;
    assert_eq!(c.snapshot().unwrap().tick, demo.last_tick());
    for &tick in ticks.iter().rev().skip(1) {
        c.seek_demo_frame(false)?;
        assert_eq!(c.snapshot().unwrap().tick, tick);
    }
    Ok(())
}

#[test]
fn markers_do_not_get_stuck_within_ten_ticks() -> Result<()> {
    let demo = Demo::open(Path::new(SAMPLE))?;
    let marker = f64::from(demo.markers[0] - demo.first_tick()) / 50.;
    let mut c = Client::open_demo(Path::new(SAMPLE), settings())?;
    let info = |client: &Client| client.playback().unwrap();
    c.seek_demo_marker(true)?;
    assert_eq!(info(&c).seconds, marker);
    c.seek_demo(marker - 0.2)?;
    c.seek_demo_marker(true)?;
    assert_eq!(info(&c).seconds, info(&c).duration);
    assert!(info(&c).paused);
    c.seek_demo_marker(false)?;
    assert_eq!(info(&c).seconds, marker);
    c.seek_demo_marker(false)?;
    assert_eq!(info(&c).seconds, 0.);
    for speed in [0., 0.75, 1.25, 64., 256.] {
        c.demo_speed(speed)?;
        assert_eq!(info(&c).speed, speed);
    }
    for bad in [-1., f64::NAN, f64::INFINITY, 257.] {
        assert!(c.demo_speed(bad).is_err());
    }
    Ok(())
}
