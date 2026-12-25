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

#[test]
fn export_legacy_preserves_frames_tuning_and_playback_position() -> Result<()> {
    let dir = std::env::temp_dir().join(format!("legacy-{}", uuid::Uuid::new_v4()));
    fs::create_dir(&dir)?;
    let path = dir.join("compat.demo");
    let clean = dir.join("silent.demo");
    let mut c = Client::open_demo(Path::new(SAMPLE), settings())?;
    c.seek_demo(2.5)?;
    let before = c.snapshot().unwrap().tick;
    c.export_demo6(&path, None, true)?;
    let bytes = fs::read(&path)?;
    assert!(c.export_demo6(&path, None, false).is_err());
    assert_eq!(fs::read(&path)?, bytes);
    assert!(c.export_demo6(&clean, Some((4., 1.)), true).is_err());
    assert!(!clean.exists());
    c.export_demo6(&clean, Some((1., 6.5)), false)?;
    assert_eq!(c.snapshot().unwrap().tick, before);
    assert_eq!(c.playback().unwrap().seconds, 2.5);
    c.seek_demo_frame(true)?;
    assert!(c.snapshot().unwrap().tick > before);
    let mut native = Demo::open(Path::new(SAMPLE))?;
    let mut legacy = Demo::open(&path)?;
    assert!(legacy.net_version.starts_with("0.6"));
    assert_eq!(legacy.kind, native.kind);
    assert_eq!(legacy.frame_count(), native.frame_count());
    assert_eq!(legacy.markers, native.markers);
    assert_eq!(legacy.sha, native.sha);
    assert_eq!(legacy.map, fs::read("tests/fixtures/Tutorial.map")?);
    while let Some(frame) = native.next_frame()? {
        let a = frame.snapshot;
        let b = legacy
            .next_frame()?
            .context("missing legacy frame")?
            .snapshot;
        assert_eq!(b.tick, a.tick);
        assert_eq!(b.local_id(), a.local_id());
        assert_eq!(b.match7(), a.match7());
        assert_eq!(b.spectator_view(), a.spectator_view());
        assert_eq!(b.get(6, 0), a.get(6, 0));
        for (id, info) in a.objects(rivive::snapshot::PLAYER_INFO) {
            assert_eq!(b.get(rivive::snapshot::PLAYER_INFO, id), Some(info));
            assert_eq!(b.name(id), a.name(id));
            assert_eq!(b.appearance7(id), a.appearance7(id));
            assert_eq!(
                b.get(rivive::snapshot::CHARACTER, id),
                a.get(rivive::snapshot::CHARACTER, id)
            );
        }
    }
    assert!(legacy.next_frame()?.is_none());
    let mut short = Demo::open(&clean)?;
    assert!(short.first_tick() >= native.first_tick() + 50);
    assert!(short.last_tick() <= native.first_tick() + 325);
    while let Some(frame) = short.next_frame()? {
        assert!(!frame.messages.iter().any(|m| m.first() == Some(&6)));
    }
    for (demo, chat) in [(&path, true), (&clean, false)] {
        let mut replay = Client::open_demo(demo, Config::default())?;
        assert!(!replay.playback().unwrap().seven);
        assert!(
            replay
                .export_demo6(&dir.join("again.demo"), None, true)
                .is_err()
        );
        assert!(!dir.join("again.demo").exists());
        for time in [0., 5., 0.] {
            replay.seek_demo(time)?;
            for (key, value) in [("gravity", 0.73), ("shotgun_strength", 12.5)] {
                assert_eq!(
                    replay.tuning_parameters().find(|p| p.0 == key).unwrap().1,
                    value
                );
            }
        }
        while replay.step_demo()? {}
        assert_eq!(
            replay
                .messages
                .iter()
                .any(|m| m.contains("Native seven chat")),
            chat
        );
    }
    fs::remove_dir_all(dir)?;
    Ok(())
}

#[test]
fn convert_cli_filters_full_chat_and_refuses_overwrites() -> Result<()> {
    use std::process::Command;
    let dir = std::env::temp_dir().join(format!("convert-{}", uuid::Uuid::new_v4()));
    fs::create_dir(&dir)?;
    for chat in [true, false] {
        let path = dir.join(if chat { "all.demo" } else { "clean.demo" });
        let mut command = Command::new(env!("CARGO_BIN_EXE_rivive"));
        command
            .args(["--maps", "tests/fixtures", "--convert-demo6", SAMPLE])
            .arg(&path);
        if !chat {
            command.arg("--no-demo-chat");
        }
        let status = command.output()?;
        assert!(
            status.status.success(),
            "{}",
            String::from_utf8_lossy(&status.stderr)
        );
        let saved = fs::read(&path)?;
        assert!(!command.output()?.status.success());
        assert_eq!(fs::read(&path)?, saved);
        let mut demo = Demo::open(&path)?;
        let mut messages = 0;
        while let Some(frame) = demo.next_frame()? {
            messages += frame
                .messages
                .iter()
                .filter(|m| m.first() == Some(&6))
                .count();
        }
        assert_eq!(messages > 0, chat);
        if let Some(reader) = std::env::var_os("DDNET_DEMO_EXTRACT_CHAT") {
            let result = Command::new(reader)
                .current_dir(&dir)
                .arg(path.file_name().unwrap())
                .output()?;
            assert!(result.status.success());
            let text = String::from_utf8_lossy(&result.stdout);
            assert_eq!(text.contains("NativeSeven: Native seven chat"), chat);
            if !chat {
                assert!(!text.contains("chat:"), "{text}");
            }
        }
    }
    fs::remove_dir_all(dir)?;
    Ok(())
}

#[rustfmt::skip]
const HUFFMAN_FREQ: [u32; 257] = [
    1 << 30, 4545, 2657, 431, 1950, 919, 444, 482, 2244, 617, 838, 542, 715, 1814, 304, 240,
    754, 212, 647, 186, 283, 131, 146, 166, 543, 164, 167, 136, 179, 859, 363, 113, 157, 154,
    204, 108, 137, 180, 202, 176, 872, 404, 168, 134, 151, 111, 113, 109, 120, 126, 129, 100,
    41, 20, 16, 22, 18, 18, 17, 19, 16, 37, 13, 21, 362, 166, 99, 78, 95, 88, 81, 70, 83, 284,
    91, 187, 77, 68, 52, 68, 59, 66, 61, 638, 71, 157, 50, 46, 69, 43, 11, 24, 13, 19, 10, 12,
    12, 20, 14, 9, 20, 20, 10, 10, 15, 15, 12, 12, 7, 19, 15, 14, 13, 18, 35, 19, 17, 14, 8, 5,
    15, 17, 9, 15, 14, 18, 8, 10, 2173, 134, 157, 68, 188, 60, 170, 60, 194, 62, 175, 71, 148,
    67, 167, 78, 211, 67, 156, 69, 1674, 90, 174, 53, 147, 89, 181, 51, 174, 63, 163, 80, 167,
    94, 128, 122, 223, 153, 218, 77, 200, 110, 190, 73, 174, 69, 145, 66, 277, 143, 141, 60,
    136, 53, 180, 57, 142, 57, 158, 61, 166, 112, 152, 92, 26, 22, 21, 28, 20, 26, 30, 21, 32,
    27, 20, 17, 23, 21, 30, 22, 22, 21, 27, 25, 17, 27, 23, 18, 39, 26, 15, 21, 12, 18, 18, 27,
    20, 18, 15, 19, 11, 17, 33, 12, 18, 15, 19, 18, 16, 26, 17, 18, 9, 10, 25, 22, 22, 17, 20,
    16, 6, 16, 15, 20, 14, 18, 24, 335, 1,
];

fn push_int(out: &mut Vec<u8>, v: i32) {
    let mut n = v ^ (v >> 31);
    let mut first = (n & 63) as u8 | if v < 0 { 64 } else { 0 };
    n >>= 6;
    while n != 0 {
        out.push(first | 128);
        first = (n & 127) as u8;
        n >>= 7;
    }
    out.push(first);
}

fn huffman_visit(
    children: &[[usize; 2]],
    codes: &mut [(u32, u32); 257],
    node: usize,
    code: u32,
    depth: u32,
) {
    if node <= 256 {
        codes[node] = (code, depth);
    } else {
        let [a, b] = children[node];
        huffman_visit(children, codes, a, code, depth + 1);
        huffman_visit(children, codes, b, code | (1 << depth), depth + 1);
    }
}

fn huffman_compress(data: &[u8]) -> Vec<u8> {
    let mut nodes: Vec<_> = HUFFMAN_FREQ.into_iter().enumerate().collect();
    let mut children = vec![[0usize; 2]; 257];
    let mut codes = [(0u32, 0u32); 257];
    while nodes.len() > 1 {
        nodes.sort_by_key(|&(_, freq)| std::cmp::Reverse(freq));
        let (a, x) = nodes.pop().unwrap();
        let (b, y) = nodes.pop().unwrap();
        nodes.push((children.len(), x + y));
        children.push([a, b]);
    }
    huffman_visit(&children, &mut codes, nodes[0].0, 0, 0);
    let mut out = Vec::new();
    let (mut bits, mut n) = (0u64, 0u32);
    for sym in data.iter().map(|&x| usize::from(x)).chain([256]) {
        let (code, len) = codes[sym];
        bits |= u64::from(code) << n;
        n += len;
        while n >= 8 {
            out.push(bits as u8);
            bits >>= 8;
            n -= 8;
        }
    }
    if n > 0 {
        out.push(bits as u8);
    }
    out
}

fn demo_chunk(kind: u8, packed: &[u8]) -> Vec<u8> {
    let bytes = huffman_compress(packed);
    let len = u16::try_from(bytes.len()).unwrap();
    let tag = kind << 5;
    let mut out = match len {
        0..=29 => vec![tag | len as u8],
        30..=255 => vec![tag | 30, len as u8],
        _ => vec![tag | 31, len as u8, (len >> 8) as u8],
    };
    out.extend(bytes);
    out
}

fn encode_demo_message(raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    for piece in raw.chunks(4) {
        let mut bytes = [0; 4];
        bytes[..piece.len()].copy_from_slice(piece);
        push_int(&mut out, i32::from_le_bytes(bytes));
    }
    out
}

fn pack_full_snapshot(items: &std::collections::BTreeMap<i32, Vec<i32>>) -> Vec<u8> {
    let mut offsets = Vec::with_capacity(items.len());
    let mut size = 0;
    for data in items.values() {
        offsets.push(size);
        size += 4 * (1 + data.len() as i32);
    }
    let mut out = Vec::new();
    push_int(&mut out, size);
    push_int(&mut out, items.len() as i32);
    for n in offsets {
        push_int(&mut out, n);
    }
    for (&key, values) in items {
        push_int(&mut out, key);
        for &v in values {
            push_int(&mut out, v);
        }
    }
    out
}

fn pack_text(s: &str, count: usize, out: &mut Vec<i32>) {
    let mut bytes = vec![0x80u8; count * 4];
    for (v, &b) in bytes
        .iter_mut()
        .zip(s.as_bytes().iter().take(count * 4 - 1))
    {
        *v = b.wrapping_add(128);
    }
    bytes[count * 4 - 1] = 0;
    out.extend(
        bytes
            .as_chunks::<4>()
            .0
            .iter()
            .copied()
            .map(i32::from_be_bytes),
    );
}

fn write_race7_demo(path: &Path) -> Result<()> {
    use sha2::{Digest, Sha256};
    use std::collections::BTreeMap;

    let map = fs::read("tests/fixtures/Tutorial.map")?;
    let mut header = [0u8; 176];
    header[..7].copy_from_slice(b"TWDEMO\0");
    header[7] = 6;
    let version = b"0.7 802f1be60a05665f";
    header[8..8 + version.len()].copy_from_slice(version);
    let map_name = b"Tutorial";
    header[72..72 + map_name.len()].copy_from_slice(map_name);
    header[136..140].copy_from_slice(&(map.len() as u32).to_be_bytes());
    header[140..144].copy_from_slice(&crc32fast::hash(&map).to_be_bytes());
    header[144..150].copy_from_slice(b"client");
    header[152..156].copy_from_slice(&2u32.to_be_bytes());
    let timestamp = b"2026-01-01_00-00-00";
    header[156..156 + timestamp.len()].copy_from_slice(timestamp);

    let sha_id: [u8; 16] = [
        0x6b, 0xe6, 0xda, 0x4a, 0xce, 0xbd, 0x38, 0x0c, 0x9b, 0x5b, 0x12, 0x89, 0xc8, 0x42, 0xd7,
        0x80,
    ];
    let mut out = Vec::with_capacity(176 + 260 + 48 + map.len() + 512);
    out.extend_from_slice(&header);
    out.extend_from_slice(&[0u8; 260]);
    out.extend_from_slice(&sha_id);
    out.extend_from_slice(&Sha256::digest(&map));
    out.extend_from_slice(&map);

    let mut client_info = Vec::with_capacity(58);
    client_info.extend([1, 0]);
    pack_text("Runner", 4, &mut client_info);
    pack_text("", 3, &mut client_info);
    client_info.push(-1);
    for part in ["standard", "", "", "standard", "standard", "standard"] {
        pack_text(part, 6, &mut client_info);
    }
    client_info.extend([0; 6]);
    client_info.extend([0; 6]);

    let mut items = BTreeMap::new();
    items.insert(6 << 16, vec![50, 0, 0]);
    items.insert(11 << 16, vec![0, -1, 12]);
    items.insert(13 << 16, client_info);
    items.insert(14 << 16, vec![8, 0, 0, 0, 0]);
    items.insert(24 << 16, vec![12345, 3, 3]);
    let snap = demo_chunk(1, &pack_full_snapshot(&items));

    let mut finish = Vec::new();
    for v in [35 * 2, 0, 61059, -30, 1, 1] {
        push_int(&mut finish, v);
    }
    let mut kill = Vec::new();
    for v in [5 * 2, 0, 0, -2, 0] {
        push_int(&mut kill, v);
    }

    for (tick, msg) in [
        (50i32, None),
        (100, Some(finish.as_slice())),
        (150, Some(kill.as_slice())),
    ] {
        out.push(0xc0);
        out.extend_from_slice(&tick.to_be_bytes());
        out.extend_from_slice(&snap);
        if let Some(raw) = msg {
            out.extend(demo_chunk(2, &encode_demo_message(raw)));
        }
    }
    fs::write(path, out)?;
    Ok(())
}

#[test]
fn race7_flags_survive_native_playback_and_legacy_export() -> Result<()> {
    use std::process::Command;

    let dir = std::env::temp_dir().join(format!("race7-{}", uuid::Uuid::new_v4()));
    fs::create_dir(&dir)?;
    let native_path = dir.join("race7.demo");
    let exported = dir.join("race6.demo");
    write_race7_demo(&native_path)?;

    let mut native = Client::open_demo(&native_path, Config::default())?;
    native.export_demo6(&exported, None, true)?;

    for (demo_path, expect_seven) in [(&native_path, true), (&exported, false)] {
        let mut replay = Client::open_demo(demo_path, Config::default())?;
        assert_eq!(replay.playback().unwrap().seven, expect_seven);
        let snap = replay.snapshot().context("missing initial snapshot")?;
        assert_eq!(snap.race_precision(), 3);
        assert_eq!(snap.map_best(), Some(12345));
        assert!(snap.finish_as_chat());
        assert!(snap.hide_kill_messages());

        while replay.step_demo()? {}

        assert!(
            replay
                .messages
                .iter()
                .any(|m| m.contains("Runner") && m.contains("01:01.059")),
            "expected finish in chat, got: {:?}",
            replay.messages
        );
        assert!(
            replay.race.notices.is_empty(),
            "expected no kill or finish notices, got: {:?}",
            replay.race.notices
        );
        assert_eq!(replay.race.personal_best, Some(61059));
        assert_eq!(replay.race.server_best, Some(61059));
        let stats = replay.stats(0).context("missing player stats")?;
        assert_eq!(stats.finishes, 1);
        assert_eq!(stats.best_ms, Some(61059));
        assert_eq!(stats.deaths, 1);
        assert_eq!(stats.suicides, 1);
    }

    if let Some(reader) = std::env::var_os("DDNET_DEMO_EXTRACT_CHAT") {
        let result = Command::new(reader)
            .current_dir(&dir)
            .arg(exported.file_name().unwrap())
            .output()?;
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
    }

    fs::remove_dir_all(dir)?;
    Ok(())
}
