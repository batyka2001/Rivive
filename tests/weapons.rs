//! Compare predictions made before confirmation with the actual movement in
//! subsequent DDNet snapshots. Run against an unmodified local server only.
use anyhow::{Context, Result, ensure};
use rivive::{Client, Config, Input, map::Document, snapshot::CHARACTER};
use std::{
    collections::{BTreeMap, VecDeque},
    fs,
    net::{SocketAddr, UdpSocket},
    thread::sleep,
    time::{Duration, Instant},
};
pub mod support;

type Queue = VecDeque<(Instant, SocketAddr, Vec<u8>)>;

struct Link {
    relay: UdpSocket,
    peers: BTreeMap<SocketAddr, UdpSocket>,
    server: SocketAddr,
    up: Queue,
    down: Queue,
}
impl Link {
    fn new(server: SocketAddr) -> Result<Self> {
        let relay = UdpSocket::bind("127.0.0.1:0")?;
        relay.set_nonblocking(true)?;
        Ok(Self {
            relay,
            peers: Default::default(),
            server,
            up: VecDeque::new(),
            down: VecDeque::new(),
        })
    }
    fn forward(&mut self, delay: u64) -> Result<()> {
        self.forward_timed(delay, delay)
    }
    fn forward_timed(&mut self, up: u64, down: u64) -> Result<()> {
        let mut buf = [0; 2048];
        let now = Instant::now();
        let send = now + Duration::from_millis(up);
        let receive = now + Duration::from_millis(down);
        while let Ok((len, src)) = self.relay.recv_from(&mut buf) {
            if let std::collections::btree_map::Entry::Vacant(slot) = self.peers.entry(src) {
                let socket = UdpSocket::bind("127.0.0.1:0")?;
                socket.connect(self.server)?;
                socket.set_nonblocking(true)?;
                slot.insert(socket);
            }
            self.up.push_back((send, src, buf[..len].to_vec()));
        }
        for (&peer, socket) in &self.peers {
            while let Ok(len) = socket.recv(&mut buf) {
                self.down.push_back((receive, peer, buf[..len].to_vec()));
            }
        }
        while self.up.front().is_some_and(|(due, ..)| *due <= now) {
            let (_, peer, data) = self.up.pop_front().unwrap();
            self.peers[&peer].send(&data)?;
        }
        while self.down.front().is_some_and(|(due, ..)| *due <= now) {
            let (_, peer, data) = self.down.pop_front().unwrap();
            self.relay.send_to(&data, peer)?;
        }
        Ok(())
    }
}

fn arena(pair_weapon: Option<i32>) -> Result<(support::Server, SocketAddr)> {
    let mut doc = Document::new(32, 16)?;
    let two_tees = pair_weapon.is_some();
    let pickup = match pair_weapon {
        Some(3) => 200,
        Some(5) => 201,
        _ => 199,
    };
    doc.set(12 * 32 + 1, [pickup, 0])?;
    doc.set(12 * 32 + 3, [if two_tees { 192 } else { 200 }, 0])?;
    if two_tees {
        doc.set(12 * 32 + 4, [pickup, 0])?;
    }
    support::start_map(&[], Some(("Weapons", &doc.playtest()?)))
}

fn check_weapon(weapon: i32, target: [i32; 2]) -> Result<()> {
    let (server, addr) = arena(None)?;
    if weapon == 3 && target[0] != 0 {
        fs::write(server.1.join("test.fifo"), "tune grenade_speed 180\n")?;
    }
    let mut relay = Link::new(addr)?;
    let mut c = Client::connect(
        relay.relay.local_addr()?,
        Config {
            cache: None,
            visuals: true,
            ..Config::default()
        },
    )?;
    let began = Instant::now();
    let mut online = None;
    let mut shot = None;
    let mut origin = None;
    let mut predictions = BTreeMap::new();
    let mut prev_snap = 0;
    let mut early = false;
    let mut count = 0;
    let mut error = 0;
    let mut actual_moved = false;
    let mut selected = 0;
    loop {
        let elapsed = online.map_or(0, |t| Instant::now().duration_since(t).as_millis());
        ensure!(
            began.elapsed() < Duration::from_secs(8),
            "timeout selecting weapon {weapon}, got {selected}"
        );
        relay.forward(if online.is_some() { 45 } else { 0 })?;
        let fire = if shot.is_some() {
            2
        } else if elapsed >= 1450 && selected == weapon {
            1
        } else {
            0
        };
        let prev = c.last_input_tick();
        c.update(&Input {
            wanted_weapon: weapon + 1,
            target,
            fire,
            ..Default::default()
        })?;
        sleep(Duration::from_millis(2));
        c.poll_weapon_feedback(Instant::now());
        if c.snapshots < 5 {
            continue;
        }
        online.get_or_insert(Instant::now());
        let Some(s) = c.snapshot() else { continue };
        let Some(id) = s.local_id() else { continue };
        let Some(ch) = s.get(CHARACTER, id) else {
            continue;
        };
        let snap_tick = s.tick;
        let attack_tick = ch[21];
        selected = ch[19];
        let Some(tick) = c.last_input_tick() else {
            continue;
        };
        if fire == 1 && prev != Some(tick) {
            shot = Some(tick);
            origin = c.snapshot_position(id);
            println!(
                "weapon {weapon} input {tick} at {origin:?}, latest snapshot {}",
                snap_tick
            );
        }
        let Some(shot) = shot else { continue };
        let origin = origin.unwrap();
        let pos = c.character_position(id).context("predicted tee missing")?;
        let actual = c.snapshot_position(id).context("snapshot tee missing")?;
        if prev != Some(tick) {
            predictions.insert(tick, pos);
            if actual == origin && pos != origin && !early {
                early = true;
                c.set_predict_weapons(false);
                assert_eq!(c.character_position(id), Some(origin));
                c.set_predict_weapons(true);
                assert_eq!(c.character_position(id), Some(pos));
                let options = c.prediction_options();
                let mut disabled = options;
                disabled.set(
                    if weapon == 3 {
                        "cl_antiping_grenade"
                    } else {
                        "cl_antiping"
                    },
                    0,
                )?;
                c.set_prediction_options(disabled);
                assert_eq!(c.character_position(id), Some(origin));
                c.set_prediction_options(options);
                assert_eq!(c.character_position(id), Some(pos));
                c.poll_weapon_feedback(Instant::now());
            }
        }
        if prev_snap != snap_tick {
            prev_snap = snap_tick;
            if let Some(pred) = predictions.get(&snap_tick) {
                let diff = (pred[0] - actual[0]).abs().max((pred[1] - actual[1]).abs());
                println!(
                    "weapon {weapon}, tick {:+}, attack {:+}, predicted {pred:?}, server {actual:?}, diff {diff}",
                    snap_tick - shot,
                    attack_tick - shot
                );
                actual_moved |= actual != origin;
                count += 1;
                error = error.max(diff);
            }
        }
        if snap_tick >= shot + 18 {
            let sounds = |id| c.sounds.iter().filter(|sound| sound.id == id).count();
            if weapon == 3 {
                ensure!(
                    sounds(2) == 1
                        && sounds(6) == 1
                        && c.effects.iter().filter(|e| e.kind == 14).count() == 1,
                    "grenade sound/particle count {:?}, effects {}",
                    c.sounds,
                    c.effects.len()
                );
            } else {
                ensure!(
                    sounds(1) == 1 && sounds(9) == 1,
                    "shotgun sound count {:?}",
                    c.sounds
                );
            }
            ensure!(
                count >= 7 && early && actual_moved && error <= 2,
                "weapon {weapon} early {early}, moved {actual_moved}, samples {count}, error {error}"
            );
            break;
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn grenade_jump() -> Result<()> {
    check_weapon(3, [0, 100])
}
#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn shotgun_wall_pull() -> Result<()> {
    check_weapon(2, [-100, 0])
}

#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn grenade_in_flight() -> Result<()> {
    check_weapon(3, [-100, 0])
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Partner {
    Dummy,
    Remote,
    Jitter,
}
fn partner_hit(weapon: i32, partner: Partner) -> Result<()> {
    let remote = partner != Partner::Dummy;
    let (server, addr) = arena(Some(weapon))?;
    if weapon == 5 {
        fs::write(server.1.join("test.fifo"), "tune player_collision 0\n")?;
    }
    if remote && weapon == 2 {
        // Leave the tees free to cross so the pull remains visible for
        // multiple snapshots and cannot be mistaken for a player bump.
        fs::write(
            server.1.join("test.fifo"),
            "tune player_collision 0\ntune ground_friction 0.9\n",
        )?;
    }
    let mut relay = Link::new(addr)?;
    let mut main = Client::connect(
        relay.relay.local_addr()?,
        Config {
            cache: None,
            visuals: true,
            ..Config::default()
        },
    )?;
    let start = Instant::now();
    while main.snapshots < 5 {
        ensure!(start.elapsed() < Duration::from_secs(8), "main offline");
        relay.forward(0)?;
        main.update(&Input::default())?;
        sleep(Duration::from_millis(2));
    }
    let mut opts = main.prediction_options();
    opts.set("cl_antiping_players", if weapon == 0 { 2 } else { 3 })?;
    main.set_prediction_options(opts);
    let mut dummy = main.connect_dummy()?;
    let mut rendered = 0;
    let mut last_pose: Option<(Instant, [f32; 2])> = None;
    let mut worst = 0f32;
    let mut frames = 0;
    let mut both = None;
    let mut shot = None;
    let mut direction = 100;
    let mut before = [0, 0];
    let mut early = [false; 2];
    let mut predictions = BTreeMap::new();
    let mut count = 0;
    let mut error = 0;
    let mut last = 0;
    let mut selected = 0;
    loop {
        ensure!(
            start.elapsed() < Duration::from_secs(10),
            "timeout waiting for two players, weapon {selected}"
        );
        let ready =
            both.is_some_and(|t| Instant::now().duration_since(t) > Duration::from_millis(1400));
        if let Some(t) = both
            && partner == Partner::Jitter
        {
            // Ordered UDP in both directions. A slow reply may bunch up with
            // the next one, but must never hold back an outgoing input.
            let ms = Instant::now().duration_since(t).as_millis() as usize;
            relay.forward_timed(
                [38, 41, 37, 43, 39, 42][ms / 20 % 6],
                [42, 68, 31, 45, 57, 38, 33, 81, 39][ms / 40 % 9],
            )?;
        } else {
            relay.forward(if both.is_some() { 45 } else { 0 })?;
        }
        let fire = if shot.is_some() {
            2
        } else if ready && selected == weapon {
            1
        } else {
            0
        };
        let prev = main.last_input_tick();
        main.update(&Input {
            fire,
            wanted_weapon: weapon + 1,
            target: if weapon == 3 {
                [0, 100]
            } else {
                [direction, 0]
            },
            ..Default::default()
        })?;
        dummy.update(&Input {
            target: [100, 0],
            ..Default::default()
        })?;
        dummy.sync_dummy_map(&main)?;
        // Also exercise a remote player with no privileged local input.
        if !remote {
            main.share_partner_input(&dummy);
        }
        dummy.share_partner_input(&main);
        main.poll_weapon_feedback(Instant::now());
        sleep(Duration::from_millis(2));
        if dummy.snapshots < 6 {
            continue;
        }
        let s = main.snapshot().unwrap();
        let Some(local) = s.local_id() else { continue };
        let Some(other) = dummy.snapshot().and_then(|s| s.local_id()) else {
            continue;
        };
        let Some(ch) = s.get(CHARACTER, local) else {
            continue;
        };
        let Some(pos) = main.snapshot_position(other) else {
            continue;
        };
        selected = ch[19];
        both.get_or_insert(Instant::now());
        let tick = main.last_input_tick().unwrap();
        if shot.is_none() {
            direction = (pos[0] - main.snapshot_position(local).unwrap()[0]).signum() * 100;
            if fire == 1 && prev != Some(tick) {
                println!(
                    "weapon {weapon} hit at {tick}: {:?} -> {pos:?}",
                    main.snapshot_position(local)
                );
                shot = Some(tick);
                before = pos;
            }
        }
        let Some(t) = shot else { continue };
        let a = main.character_position(other).unwrap();
        let b = dummy.character_position(other).unwrap();
        let now = Instant::now();
        let pose = main.render_pose(other, now).unwrap().position;
        if let Some((at, previous)) = last_pose {
            let dt = now.duration_since(at).as_secs_f32();
            let step = (pose[0] - previous[0]).hypot(pose[1] - previous[1]);
            if dt < 0.008 {
                frames += 1;
                // The fastest test shot moves 9 units per tick. Allow a
                // faster clock during timing correction and pixel rounding.
                worst = worst.max(step - 650. * dt);
            }
        }
        last_pose = Some((now, pose));
        // Sample the end of interpolation so this checks the actual render
        // branch, not just the physics world that simulates all players.
        if last != s.tick && s.tick >= t && a != pos {
            let at = Instant::now() + Duration::from_millis(120);
            let shown = main.render_pose(other, at).unwrap().position;
            ensure!(
                shown == a.map(|v| v as f32),
                "lost prediction at +{} for weapon {weapon}: shown {shown:?}, predicted {a:?}, snapshot {pos:?}",
                s.tick - t
            );
            rendered += 1;
        }
        if pos == before && a != before {
            early[0] = true;
        }
        if dummy.snapshot_position(other) == Some(before) && b != before {
            early[1] = true;
        }
        if prev != Some(tick) {
            predictions.insert(tick, a);
        }
        if last != s.tick {
            last = s.tick;
            if let Some(pred) = predictions.get(&last) {
                let diff = (pred[0] - pos[0]).abs().max((pred[1] - pos[1]).abs());
                println!(
                    "pair weapon {weapon} +{}: {pred:?}, server {pos:?}, diff {diff}",
                    last - t
                );
                count += 1;
                error = error.max(diff);
            }
        }
        if s.tick >= t + 14 {
            if weapon == 5 {
                let sounds = |id| main.sounds.iter().filter(|sound| sound.id == id).count();
                ensure!(
                    sounds(5) == 1 && sounds(7) == 1,
                    "ninja sounds {:?}",
                    main.sounds
                );
                ensure!(
                    pos[1] < before[1] - 60 && pos[0] == before[0],
                    "expected upward ninja push, got {pos:?}"
                );
            }
            if weapon == 0 {
                let sounds = |id| main.sounds.iter().filter(|sound| sound.id == id).count();
                ensure!(
                    sounds(3) == 1
                        && sounds(4) == 1
                        && main.effects.iter().filter(|e| e.kind == 16).count() == 1,
                    "hammer sound/particle count {:?}, effects {}",
                    main.sounds,
                    main.effects.len()
                );
            }
            println!(
                "render {partner:?} weapon {weapon}: {frames} short frames, excess {worst:.2}, {rendered} predicted snapshots"
            );
            ensure!(
                frames >= 20 && worst <= 2.,
                "position jumped after weapon {weapon} with {partner:?}: excess {worst}"
            );
            ensure!(
                count >= 5
                    && rendered >= if remote { 3 } else { 1 }
                    && early == [true, true]
                    && error <= 2
                    && pos != before,
                "pair weapon {weapon} count {count}, rendered {rendered}, early {early:?}, error {error}, final {pos:?}"
            );
            return Ok(());
        }
    }
}
#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn ninja_partner() -> Result<()> {
    partner_hit(5, Partner::Dummy)
}
#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn dynamic_ninja_remote() -> Result<()> {
    partner_hit(5, Partner::Remote)
}
#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn hammer_partner() -> Result<()> {
    partner_hit(0, Partner::Dummy)
}
#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn shotgun_partner() -> Result<()> {
    partner_hit(2, Partner::Dummy)
}

#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn dynamic_hammer_remote() -> Result<()> {
    partner_hit(0, Partner::Remote)
}

#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn dynamic_shotgun_remote() -> Result<()> {
    partner_hit(2, Partner::Remote)
}

#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn dynamic_grenade_remote() -> Result<()> {
    partner_hit(3, Partner::Remote)
}

#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn dynamic_weapons_with_jitter() -> Result<()> {
    for weapon in [0, 2, 3, 5] {
        partner_hit(weapon, Partner::Jitter)?;
    }
    Ok(())
}

// Walk into range once the network delay has settled. Compare
// positions recorded while the beam or projectile was still in the snapshot.
fn map_force(tile: u8, laser: i32) -> Result<()> {
    use rivive::snapshot::DDNET_LASER;
    let mut doc = Document::new(32, 16)?;
    doc.set(12 * 32 + 26, [tile, 0])?;
    let (_server, addr) = support::start_map(&[], Some(("Forces", &doc.playtest()?)))?;
    let mut relay = Link::new(addr)?;
    let mut c = Client::connect(
        relay.relay.local_addr()?,
        Config {
            cache: None,
            ..Default::default()
        },
    )?;
    let start = Instant::now();
    let mut ready = None;
    let mut move_until = None;
    let mut predictions = BTreeMap::new();
    let mut previous = 0;
    let mut first = None;
    let mut early = false;
    let mut samples = 0;
    let mut worst = 0;
    loop {
        ensure!(
            start.elapsed() < Duration::from_secs(9),
            "timeout for entity {tile}"
        );
        relay.forward(if ready.is_some() { 45 } else { 0 })?;
        let walking = move_until
            .zip(c.last_input_tick())
            .is_some_and(|(end, t)| t < end);
        c.update(&Input {
            direction: i32::from(walking),
            ..Default::default()
        })?;
        sleep(Duration::from_millis(2));
        if c.snapshots < 5 {
            continue;
        }
        if ready.get_or_insert_with(Instant::now).elapsed() > Duration::from_millis(1200)
            && move_until.is_none()
        {
            move_until = c.last_input_tick().map(|t| t + 16);
        }
        let Some(s) = c.snapshot() else { continue };
        let Some(id) = s.local_id() else { continue };
        let Some(tick) = c.last_input_tick() else {
            continue;
        };
        let Some(actual) = c.snapshot_position(id) else {
            continue;
        };
        let beam = s
            .extended(DDNET_LASER)
            .find(|(_, l)| l.get(6) == Some(&laser) && l[5] == id);
        if let Some((_, l)) = beam {
            let pos = c.character_position(id).context("missing prediction")?;
            if first.is_none() {
                println!("tile {tile} snap {} tick {tick} {l:?}", s.tick);
            }
            let at = *first.get_or_insert(s.tick);
            if tick > s.tick {
                predictions.entry(tick).or_insert(pos);
                if !early
                    && (pos[0] - actual[0]).abs() >= 3
                    && s.tick > at + if laser == 4 { 6 } else { 30 }
                {
                    let settings = c.prediction_options();
                    let mut disabled = settings;
                    disabled.set("cl_antiping", 0)?;
                    c.set_prediction_options(disabled);
                    let without = c.character_position(id);
                    c.set_prediction_options(settings);
                    early = without != Some(pos);
                    if early && laser == 6 {
                        assert!(c.predicted_freeze().is_some_and(|(_, until, t)| until > t));
                    }
                    continue;
                }
            }
        }
        let Some(at) = first else { continue };
        if previous == s.tick {
            continue;
        }
        previous = s.tick;
        if let Some(pos) = predictions.get(&s.tick) {
            let diff = (actual[0] - pos[0]).abs().max((actual[1] - pos[1]).abs());
            println!(
                "tile {tile} +{} predicted {pos:?} actual {actual:?} diff {diff}",
                s.tick - at
            );
            samples += 1;
            worst = worst.max(diff);
        }
        if s.tick - at >= if laser == 4 { 23 } else { 49 } {
            ensure!(
                early && samples >= 7 && worst <= 2,
                "tile {tile} early {early}, samples {samples}, error {worst}"
            );
            return Ok(());
        }
    }
}

#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn map_dragger() -> Result<()> {
    map_force(235, 4)
}
#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn map_plasma() -> Result<()> {
    map_force(222, 6)
}

#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn map_heart() -> Result<()> {
    use rivive::snapshot::DDNET_CHARACTER;
    let mut doc = Document::new(32, 16)?;
    doc.set(12 * 32 + 11, [198, 0])?;
    let (_server, addr) = support::start_map(&[], Some(("Heart", &doc.playtest()?)))?;
    let mut relay = Link::new(addr)?;
    let mut c = Client::connect(
        relay.relay.local_addr()?,
        Config {
            cache: None,
            ..Default::default()
        },
    )?;
    let start = Instant::now();
    let mut ready = None;
    let mut early = None;
    while start.elapsed() < Duration::from_secs(8) {
        let walking =
            ready.is_some_and(|t| Instant::now().duration_since(t) > Duration::from_millis(1200));
        relay.forward(if ready.is_some() { 45 } else { 0 })?;
        c.update(&Input {
            direction: i32::from(walking),
            ..Default::default()
        })?;
        sleep(Duration::from_millis(2));
        if c.snapshots < 5 {
            continue;
        }
        ready.get_or_insert_with(Instant::now);
        let Some(s) = c.snapshot() else { continue };
        let Some(id) = s.local_id() else { continue };
        let Some((_, ch)) = s.extended(DDNET_CHARACTER).find(|(cid, _)| *cid == id) else {
            continue;
        };
        if ch[1] > s.tick {
            let at: i32 = early.context("heart not predicted before confirmation")?;
            println!("predicted freeze at {at}, server {}", ch[7]);
            ensure!(at.abs_diff(ch[7]) <= 1, "freeze timing mismatch");
            return Ok(());
        }
        if let Some((at, end, t)) = c.predicted_freeze()
            && end > t
            && early.is_none()
        {
            early = Some(at);
            let settings = c.prediction_options();
            let mut off = settings;
            off.set("cl_predict_freeze", 0)?;
            c.set_prediction_options(off);
            assert!(c.predicted_freeze().is_none());
            c.set_prediction_options(settings);
        }
    }
    anyhow::bail!("no freeze on heart")
}

#[test]
#[ignore = "requires DDNet-Server"]
fn pickup_message_switches_weapon_on_original_server() -> Result<()> {
    let (_server, addr) = arena(None)?;
    let mut c = Client::connect(
        addr,
        Config {
            cache: None,
            ..Config::default()
        },
    )?;
    let mut input = Input {
        target: [100, 0],
        ..Default::default()
    };
    let begin = Instant::now();
    loop {
        ensure!(
            begin.elapsed() < Duration::from_secs(8),
            "No pickup acknowledged, input {}",
            input.wanted_weapon
        );
        c.update(&input)?;
        if let Some(n) = c.automatic_weapon(false, true, true) {
            ensure!((3..=4).contains(&n), "Unexpected pickup {n}");
            input.wanted_weapon = n;
        }
        if input.wanted_weapon != 0
            && let Some(s) = c.snapshot()
            && let Some(ch) = s.local_id().and_then(|id| s.get(CHARACTER, id))
            && ch[19] + 1 == input.wanted_weapon
        {
            ensure!(
                c.automatic_weapon(true, true, true).is_none(),
                "Automatic switch on an unlimited ammo server"
            );
            return Ok(());
        }
        sleep(Duration::from_millis(3));
    }
}

#[test]
#[ignore = "requires DDNet-Server"]
fn predict_inventory_and_wheel_before_confirmation() -> Result<()> {
    use rivive::snapshot::DDNET_CHARACTER;
    let mut doc = Document::new(44, 16)?;
    for (x, tile) in [(9, 199), (16, 200), (26, 226), (34, 197)] {
        doc.set(12 * 44 + x, [tile, 0])?;
    }
    let (_server, addr) = support::start_map(&[], Some(("Pickups", &doc.playtest()?)))?;
    let mut link = Link::new(addr)?;
    let mut c = Client::connect(
        link.relay.local_addr()?,
        Config {
            cache: None,
            visuals: true,
            ..Config::default()
        },
    )?;
    let start = Instant::now();
    let mut ready = None;
    let mut step = 0;
    let mut early = None;
    let states = [(1, 7), (1, 15), (2, 15), (0, 11), (0, 3)];
    let mut sounds = Vec::new();
    while start.elapsed() < Duration::from_secs(8) {
        link.forward(if ready.is_some() { 45 } else { 0 })?;
        let running =
            ready.is_some_and(|t| Instant::now().duration_since(t) > Duration::from_millis(900));
        c.update(&Input {
            direction: i32::from(running),
            next_weapon: if step >= 2 { 2 } else { 0 },
            target: [100, 0],
            ..Default::default()
        })?;
        sleep(Duration::from_millis(2));
        if c.snapshots < 5 {
            continue;
        }
        ready.get_or_insert_with(Instant::now);
        c.poll_weapon_feedback(Instant::now());
        sounds.extend(
            c.sounds
                .drain(..)
                .filter(|s| matches!(s.id, 25..=27))
                .map(|s| s.id),
        );
        let Some(s) = c.snapshot() else { continue };
        let Some(id) = s.local_id() else { continue };
        let Some(ch) = s.get(CHARACTER, id) else {
            continue;
        };
        let Some(ext) = s.extended_get(DDNET_CHARACTER, id) else {
            continue;
        };
        let confirmed = (ch[19], ((ext[0] >> 14) & 63) as u8);
        let predicted = c.predicted_weapons();
        let wanted = states[step];
        if early.is_some() && confirmed != wanted && predicted.is_some() {
            ensure!(
                predicted == Some(wanted),
                "prediction reverted while waiting for {wanted:?}: {predicted:?}, tick {}",
                s.tick
            );
        }
        if confirmed == wanted {
            let at = early.take().with_context(|| {
                format!(
                    "no early prediction for {wanted:?}, x={}, sounds={sounds:?}",
                    c.snapshot_position(id).unwrap()[0]
                )
            })?;
            println!(
                "inventory {wanted:?} predicted while receiving tick {at}, confirmed {} at x={}",
                s.tick,
                c.snapshot_position(id).unwrap()[0]
            );
            ensure!(s.tick > at);
            step += 1;
            if step == states.len() {
                ensure!(
                    sounds == [27, 26, 25, 25],
                    "unexpected pickup sounds {sounds:?}"
                );
                return Ok(());
            }
        } else if predicted == Some(wanted) && early.is_none() {
            early = Some(s.tick);
            c.set_predict_weapons(false);
            assert!(c.predicted_weapons().is_none());
            c.set_predict_weapons(true);
        }
    }
    anyhow::bail!(
        "inventory step {step}, early {early:?}, sounds {sounds:?}, last {:?}",
        c.predicted_weapons()
    )
}

#[test]
#[ignore = "requires DDNet-Server"]
fn ninja_jetpack_predicts_thrust_before_confirmation() -> Result<()> {
    use rivive::snapshot::DDNET_CHARACTER;
    let mut doc = Document::new(44, 16)?;
    doc.set(12 * 44 + 4, [106, 0])?;
    let (_server, addr) = support::start_map(&[], Some(("Jetpack", &doc.playtest()?)))?;
    let mut link = Link::new(addr)?;
    let mut c = Client::connect(
        link.relay.local_addr()?,
        Config {
            cache: None,
            ..Config::default()
        },
    )?;
    let start = Instant::now();
    let mut ready = None;
    let mut firing = false;
    let mut early = false;
    let mut ground = None;
    let mut predictions = BTreeMap::new();
    let mut matched = 0;
    while start.elapsed() < Duration::from_secs(8) {
        link.forward(if ready.is_some() { 45 } else { 0 })?;
        let running =
            ready.is_some_and(|t| Instant::now().duration_since(t) > Duration::from_millis(800));
        c.update(&Input {
            direction: i32::from(running && !firing),
            fire: i32::from(firing),
            target: [0, 100],
            ..Default::default()
        })?;
        sleep(Duration::from_millis(2));
        if c.snapshots < 5 {
            continue;
        }
        if ready.is_none() {
            c.say("/ninjajetpack 1", false)?;
            ready = Some(Instant::now());
        }
        let Some(s) = c.snapshot() else { continue };
        let Some(id) = s.local_id() else { continue };
        let Some(ch) = s.get(CHARACTER, id) else {
            continue;
        };
        let Some(ext) = s.extended_get(DDNET_CHARACTER, id) else {
            continue;
        };
        if ch[19] != 5 || ext[0] & 2 == 0 {
            continue;
        }
        ensure!(ext[0] & (1 << 19) == 0);
        let Some((weapon, _)) = c.predicted_weapons() else {
            continue;
        };
        ensure!(weapon == 1);
        firing = true;
        let actual = c.snapshot_position(id).unwrap()[1];
        let predicted = c.character_position(id).unwrap()[1];
        ground.get_or_insert(actual);
        let tick = c.last_input_tick().unwrap();
        if predicted < actual && Some(actual) == ground && tick > s.tick {
            early = true;
        }
        if let Some(y) = predictions.remove(&s.tick) {
            let error = i32::abs_diff(y, actual);
            println!("jetpack tick {} predicted {y}, actual {actual}", s.tick);
            ensure!(error <= 2, "thrust error {error}");
            matched += 1;
            if matched == 4 {
                ensure!(early, "missed early thrust");
                return Ok(());
            }
        }
        if predicted < actual && predicted > 100 {
            predictions.entry(tick).or_insert(predicted);
        }
    }
    anyhow::bail!("jetpack firing={firing}, early={early}, checked={matched}")
}

#[test]
#[ignore = "requires DDNet-Server"]
fn ninja_dash_crosses_snapshots() -> Result<()> {
    let mut doc = Document::new(32, 16)?;
    doc.set(12 * 32 + 3, [201, 0])?;
    let (_server, addr) = support::start_map(&[], Some(("Dash", &doc.playtest()?)))?;
    let mut link = Link::new(addr)?;
    let mut c = Client::connect(
        link.relay.local_addr()?,
        Config {
            cache: None,
            visuals: true,
            ..Config::default()
        },
    )?;
    let start = Instant::now();
    let mut ready = None;
    let mut launched = None;
    let mut predictions = BTreeMap::new();
    let mut early = false;
    let mut sounds = 0;
    let mut matched = 0;
    while start.elapsed() < Duration::from_secs(8) {
        link.forward(if ready.is_some() { 45 } else { 0 })?;
        let fire =
            ready.is_some_and(|t| Instant::now().duration_since(t) > Duration::from_millis(950));
        let prev = c.last_input_tick();
        c.update(&Input {
            fire: if launched.is_some() {
                2
            } else {
                i32::from(fire)
            },
            target: if launched.is_some() {
                [0, -100]
            } else {
                [100, 0]
            },
            ..Default::default()
        })?;
        sleep(Duration::from_millis(2));
        if c.snapshots < 5 {
            continue;
        }
        c.poll_weapon_feedback(Instant::now());
        sounds += c.sounds.drain(..).filter(|s| s.id == 5).count();
        let Some(s) = c.snapshot() else { continue };
        let Some(id) = s.local_id() else { continue };
        let Some(ch) = s.get(CHARACTER, id) else {
            continue;
        };
        if ch[19] != 5 {
            continue;
        }
        ready.get_or_insert_with(Instant::now);
        let Some(tick) = c.last_input_tick() else {
            continue;
        };
        if fire && prev != Some(tick) {
            launched.get_or_insert(tick);
        }
        let Some(at) = launched else { continue };
        let actual = c.snapshot_position(id).unwrap();
        let predicted = c.character_position(id).unwrap();
        if prev != Some(tick) {
            if (1..=8).contains(&(tick - at)) {
                ensure!(
                    c.ninja_motion(id) == Some([50., 0.]),
                    "trail lost direction at {tick}"
                );
            }
            println!(
                "dash input {at}, predicted {tick} {predicted:?}, server {} {actual:?}, attack {}",
                s.tick, ch[21]
            );
            predictions.insert(tick, predicted);
            early |= predicted[0] > 100 && actual[0] < 100;
        }
        if let Some(pos) = predictions.remove(&s.tick) {
            ensure!(
                pos == actual,
                "dash prediction for {} {pos:?}, got {actual:?}",
                s.tick
            );
            matched += 1;
        }
        if s.tick >= at + 14 {
            ensure!(
                early && matched >= 5 && actual[0] > 500 && sounds == 1,
                "early={early} samples={matched}, position={actual:?} sounds={sounds}"
            );
            return Ok(());
        }
    }
    anyhow::bail!("ninja launch {launched:?}, samples {matched}")
}

#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn held_hammer_fires_once_on_thaw() -> Result<()> {
    thaw_hammer(true)
}
#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn held_hammer_fires_before_refreeze() -> Result<()> {
    thaw_hammer(false)
}

fn thaw_hammer(slide_off: bool) -> Result<()> {
    use rivive::snapshot::DDNET_CHARACTER;
    let mut doc = Document::new(40, 16)?;
    doc.set(12 * 40 + 9, [9, 0])?;
    let (server, addr) =
        support::start_map(&["sv_freeze_delay 1"], Some(("Thaw", &doc.playtest()?)))?;
    if slide_off {
        fs::write(server.1.join("test.fifo"), "tune ground_friction 0.9\n")?;
    }
    let mut link = Link::new(addr)?;
    let mut c = Client::connect(
        link.relay.local_addr()?,
        Config {
            cache: None,
            visuals: true,
            ..Default::default()
        },
    )?;
    let start = Instant::now();
    let mut ready = None;
    let mut end = None;
    let mut early = None;
    let mut sounds = 0;
    while start.elapsed() < Duration::from_secs(8) {
        link.forward(if ready.is_some() { 45 } else { 0 })?;
        let go =
            ready.is_some_and(|at| Instant::now().duration_since(at) > Duration::from_millis(950));
        c.update(&Input {
            wanted_weapon: 1,
            fire: i32::from(end.is_some()),
            direction: i32::from(go && end.is_none()),
            target: [100, 0],
            ..Default::default()
        })?;
        sleep(Duration::from_millis(2));
        if c.snapshots < 5 {
            continue;
        }
        ready.get_or_insert_with(Instant::now);
        c.poll_weapon_feedback(Instant::now());
        sounds += c.sounds.drain(..).filter(|s| s.id == 3).count();
        let Some(s) = c.snapshot() else { continue };
        let Some(id) = s.local_id() else { continue };
        let Some(ch) = s.get(CHARACTER, id) else {
            continue;
        };
        let Some(ext) = s.extended_get(DDNET_CHARACTER, id) else {
            continue;
        };
        if ext[1] > s.tick {
            end.get_or_insert(ext[1]);
        }
        let Some(thaw) = end else { continue };
        if ch[21] == 0 && sounds > 0 && early.is_none() {
            let predicted = c.last_input_tick().unwrap();
            println!(
                "held hammer predicted {predicted}, snapshot {}, freeze end {thaw}",
                s.tick
            );
            ensure!(
                s.tick < thaw - 1 && predicted == thaw - 1,
                "wrong unfreeze timing"
            );
            early = Some(predicted);
        }
        if s.tick >= thaw + 16 {
            ensure!(
                early == Some(ch[21])
                    && sounds == 1
                    && if slide_off {
                        ext[1] == 0
                    } else {
                        ext[1] == thaw + 49
                    },
                "attack {}, thaw {thaw}, early {early:?}, sounds {sounds}, frozen until {}",
                ch[21],
                ext[1]
            );
            return Ok(());
        }
    }
    anyhow::bail!("missing freeze or attack, end {end:?}")
}

#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn pseudofly_pair() -> Result<()> {
    flight(true, false)
}

#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn pseudofly_remote() -> Result<()> {
    flight(false, false)
}

#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn pseudofly_no_weak_hook() -> Result<()> {
    flight(true, true)
}

// Fixed input trace, 18 ticks per swing with two release ticks.
// Both connections see variable latency. Only a local pair shares inputs.
fn flight(paired: bool, no_weak: bool) -> Result<()> {
    let mut doc = Document::new(32, 40)?;
    doc.set(34 * 32 + 2, [192, 0])?;
    let (_server, addr) = support::start_map(
        &[if no_weak {
            "sv_no_weak_hook 1"
        } else {
            "sv_no_weak_hook 0"
        }],
        Some(("Fly", &doc.playtest()?)),
    )?;
    let mut link = Link::new(addr)?;
    let mut lower = Client::connect(
        link.relay.local_addr()?,
        Config {
            cache: None,
            visuals: true,
            ..Default::default()
        },
    )?;
    let start = Instant::now();
    while lower.snapshots < 12 {
        ensure!(
            start.elapsed() < Duration::from_secs(6),
            "first tee offline"
        );
        link.forward(0)?;
        lower.update(&Input {
            wanted_weapon: 1,
            ..Default::default()
        })?;
        sleep(Duration::from_millis(2));
    }
    let mut upper = lower.connect_dummy()?;
    if no_weak {
        // A local partner must stay on the full timeline even when remote
        // players have intentionally reduced prediction.
        let mut options = upper.prediction_options();
        options.set("cl_antiping_percent", 50)?;
        upper.set_prediction_options(options);
    }
    let mut ready = None;
    let mut launch = None;
    let mut last = 0;
    let mut hits = 0;
    let mut cycles = 0;
    let mut off = 0;
    let mut wire = 0.;
    let mut samples = 0;
    let mut attached = 0;
    let mut steps = 0;
    let mut max_frame = 0f32;
    let mut poses = BTreeMap::new();
    let mut max_error = 0;
    let mut first_y = None;
    let mut lift = 0;
    let mut peak = 0f32;
    let mut prev: Option<(Instant, [f32; 2])> = None;
    while start.elapsed() < Duration::from_secs(10) {
        let now = Instant::now();
        let ms = ready.map_or(0, |at| {
            now.saturating_duration_since(at).as_millis() as usize
        });
        if ready.is_some() {
            link.forward_timed(
                [38, 41, 37, 43, 39, 42][ms / 20 % 6],
                [42, 68, 31, 45, 57, 38, 33, 81, 39][ms / 40 % 9],
            )?;
        } else {
            link.forward(0)?;
        }
        let a = lower.last_input_tick().unwrap_or_default();
        let b = upper.last_input_tick().unwrap_or_default();
        if ms > 1300 {
            launch.get_or_insert(a.max(b) + 2);
        }
        let l = launch.map_or(-1, |t| a + 1 - t);
        let u = launch.map_or(-1, |t| b + 1 - t);
        let swing = if l < 0 {
            0
        } else {
            ((l / 18) * 2 + if l % 18 == 0 { 1 } else { 2 }) & 63
        };
        lower.update(&Input {
            wanted_weapon: 1,
            fire: swing,
            target: [0, -100],
            ..Default::default()
        })?;
        let control = Input {
            hook: u >= 0 && u % 18 < 16,
            target: [0, 100],
            ..Default::default()
        };
        if paired {
            upper.update_dummy(&control, &lower)?;
        } else {
            upper.update(&control)?;
        }
        upper.sync_dummy_map(&lower)?;
        if paired {
            upper.share_partner_input(&lower);
            lower.share_partner_input(&upper);
        }
        sleep(Duration::from_millis(2));
        if upper.snapshots < 7 {
            continue;
        }
        let Some(s) = upper.snapshot() else { continue };
        let Some(top) = s.local_id() else { continue };
        let Some(bottom) = lower.snapshot().and_then(|s| s.local_id()) else {
            continue;
        };
        let Some(actual) = upper.snapshot_position(top) else {
            continue;
        };
        let Some(base) = upper.snapshot_position(bottom) else {
            continue;
        };
        ready.get_or_insert(now);
        let Some(t) = launch else { continue };
        let tick = upper.last_input_tick().unwrap();
        let pa = upper.character_position(top).unwrap();
        let pb = upper.character_position(bottom).unwrap();
        poses.entry(tick).or_insert((pa, pb));
        let start_y = *first_y.get_or_insert(actual[1]);
        lift = lift.max(start_y - actual[1]);
        let display = upper.render_pose(top, now).unwrap();
        let partner = upper.render_pose(bottom, now).unwrap();

        if let Some((at, p)) = prev {
            let delta = now.duration_since(at).as_secs_f32();
            if delta < 0.01 {
                steps += 1;
                let movement = (p[1] - display.position[1]).abs();
                max_frame = max_frame.max(movement);
                peak = peak.max(movement - delta * 900.);
            }
        }
        prev = Some((now, display.position));
        if let Some(h) = display.hook
            && upper.predicted_hook_target(top) == Some(bottom)
        {
            attached += 1;
            wire = f32::max(
                wire,
                (h[1] - partner.position[1]).hypot(h[0] - partner.position[0]),
            );
        }
        if tick != lower.last_input_tick().unwrap() {
            off += 1;
        }
        if s.tick != last {
            last = s.tick;
            if s.objects(16).next().is_some() {
                hits += 1;
            }
            if s.get(CHARACTER, top).unwrap()[8] == bottom {
                cycles += 1;
            }
            if let Some((x, y)) = poses.get(&last) {
                let err = (actual[1] - x[1]).abs().max((base[1] - y[1]).abs());
                max_error = max_error.max(err);
                samples += 1;
            }
            if last >= t + 96 {
                println!(
                    "fly paired={paired} no_weak={no_weak}: hits={hits} connected={cycles} lift={lift} drift={off} rope={wire} max_frame={max_frame} excess={peak} raw_error={max_error}"
                );
                ensure!(
                    samples >= 25 && steps >= 100 && cycles >= 12 && attached >= 50 && lift >= 90,
                    "insufficient flight samples or lift"
                );
                ensure!(wire < 0.01, "detached hook tip {wire}");
                ensure!(peak <= 12., "abrupt correction in flight, excess {peak}");
                if paired {
                    ensure!(off == 0, "input timeline split in {off} frames");
                    ensure!(max_error <= 12, "paired flight diverged by {max_error}");
                }
                return Ok(());
            }
        }
    }
    anyhow::bail!("flight timed out")
}

// Each case uses a new server. The relay keeps the portal crossing inside
// the prediction window before the exit arrives in a server snapshot.
#[derive(Clone, Copy, PartialEq)]
enum Target {
    Portal,
    Wall,
    BlueSwitch,
}
fn portal_shot(weapon: i32, target: Target) -> Result<()> {
    let telegun = target != Target::Portal;
    let blue = target == Target::BlueSwitch;
    use rivive::{
        map::PhysicsLayer::*,
        snapshot::{DDNET_LASER, DDNET_PROJECTILE},
    };
    let mut doc = Document::new(48, 16)?;
    let row = 12 * 48;
    if weapon != 1 {
        doc.set(
            row + 3,
            [
                match weapon {
                    2 => 199,
                    3 => 200,
                    _ => 202,
                },
                0,
            ],
        )?;
    }
    if telegun {
        doc.set_layer_cell(
            Front,
            row + 2,
            [
                match weapon {
                    1 => 96,
                    3 => 112,
                    _ => 128,
                },
                0,
                0,
                0,
                0,
                0,
            ],
        )?;
        doc.set(row + 8, [1, 0])?;
        if blue {
            doc.set_layer_cell(Switch, row + 8, [99, 1, 0, 1, 0, 0])?;
        } else {
            doc.set_layer_cell(Front, row + 8, [98, 0, 0, 0, 0, 0])?;
        }
    } else {
        doc.set_layer_cell(Tele, row + 5, [14, 1, 0, 0, 0, 0])?;
        doc.set_layer_cell(
            Tele,
            row + if weapon == 2 { 1 } else { 20 },
            [27, 1, 0, 0, 0, 0],
        )?;
    }
    let (server, addr) = support::start_map(&[], Some(("Portal", &doc.playtest()?)))?;
    if telegun && weapon == 4 {
        fs::write(server.1.join("test.fifo"), "tune laser_bounce_num 0\n")?;
    }
    let mut relay = Link::new(addr)?;
    let mut c = Client::connect(
        relay.relay.local_addr()?,
        Config {
            cache: None,
            visuals: true,
            ..Default::default()
        },
    )?;
    let began = Instant::now();
    let mut online = None;
    let mut shot = None;
    let mut selected = 0;
    let mut predicted = None;
    let mut confirmed = None;
    let mut entrance = false;
    let mut server_exit = false;
    while began.elapsed() < Duration::from_secs(8) {
        let elapsed = online.map_or(0, |t| Instant::now().duration_since(t).as_millis());
        relay.forward(if online.is_some() { 55 } else { 0 })?;
        let fire = if shot.is_some() {
            2
        } else if elapsed > 1250 && selected == weapon {
            1
        } else {
            0
        };
        let old = c.last_input_tick();
        c.update(&Input {
            direction: if blue && fire != 0 { -1 } else { 0 },
            wanted_weapon: weapon + 1,
            target: if telegun && weapon == 3 {
                [100, -8]
            } else {
                [100, 0]
            },
            fire,
            ..Default::default()
        })?;
        sleep(Duration::from_millis(2));
        if c.snapshots < 5 {
            continue;
        }
        online.get_or_insert(Instant::now());
        let Some(s) = c.snapshot() else { continue };
        let Some(id) = s.local_id() else { continue };
        let Some(ch) = s.get(CHARACTER, id) else {
            continue;
        };
        selected = ch[19];
        let Some(tick) = c.last_input_tick() else {
            continue;
        };
        if fire == 1 && old != Some(tick) {
            shot = Some(tick);
        }
        let Some(start) = shot else { continue };
        let now = Instant::now() + Duration::from_millis(60);
        let (early, actual) = if telegun {
            let before = c.character_position(id).filter(|p| p[0] > 150);
            let after = c.snapshot_position(id).filter(|p| p[0] > 150);
            (before.map(|p| p[0]), after.map(|p| p[0]))
        } else if matches!(weapon, 1 | 3) {
            let early = c
                .render_projectiles(now)
                .find(|p| p.weapon == weapon && p.position[0] >= 656.);
            if let Some(p) = &early {
                ensure!(
                    p.trail.iter().flatten().all(|p| p[0] >= 656.),
                    "trail spans portal"
                );
            }
            let actual = s
                .extended(DDNET_PROJECTILE)
                .find(|(_, v)| v[4] == weapon && v[0] == 65600);
            (
                early.map(|p| p.position[0] as i32),
                actual.map(|(_, v)| v[0] / 100),
            )
        } else {
            let x = if weapon == 2 { 48 } else { 656 };
            let beam = c.predicted_beam(now);
            if let Some(frame) = c.predicted_laser(now) {
                ensure!(
                    frame.shotgun == (weapon == 2)
                        && frame.width > 0.
                        && frame.width <= 1.
                        && Some(frame.segment) == beam,
                    "incorrect predicted laser style"
                );
            }
            entrance |= beam.is_some_and(|seg| (159. ..165.).contains(&seg[1][0]));
            let actual = s.extended(DDNET_LASER).find(|(_, v)| v[2] == x);
            server_exit |= actual.is_some();
            if weapon == 2 {
                (
                    c.character_position(id).filter(|p| p[0] < 80).map(|p| p[0]),
                    c.snapshot_position(id).filter(|p| p[0] < 80).map(|p| p[0]),
                )
            } else {
                (
                    beam.filter(|seg| seg[0][0] == 656.)
                        .map(|seg| seg[1][0] as i32),
                    actual.map(|(_, v)| v[0]),
                )
            }
        };
        if confirmed.is_none()
            && actual.is_none()
            && predicted.is_none()
            && let Some(x) = early
        {
            predicted = Some((tick - start, x));
        }
        if confirmed.is_none()
            && let Some(x) = actual
        {
            confirmed = Some((s.tick - start, x));
        }
        if confirmed.is_some() && tick - start > 22 {
            break;
        }
        if tick - start > 60 {
            break;
        }
    }
    println!(
        "weapon={weapon}, telegun={telegun}, predicted={predicted:?}, confirmed={confirmed:?}, entrance={entrance}, exit={server_exit}"
    );
    let (_, p) = predicted.context("no advance prediction")?;
    let (_, a) = confirmed.context("no server confirmation")?;
    if blue {
        ensure!(p < 240 && a < 240, "blue target dropped velocity");
    } else if telegun || weapon == 4 {
        ensure!((p - a).abs() <= 2, "mismatched endpoint");
    }
    if !telegun && matches!(weapon, 2 | 4) {
        ensure!(entrance && server_exit, "missing beam leg");
    }
    Ok(())
}

#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn portal_gun() -> Result<()> {
    portal_shot(1, Target::Portal)
}
#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn portal_grenade() -> Result<()> {
    portal_shot(3, Target::Portal)
}
#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn portal_laser() -> Result<()> {
    portal_shot(4, Target::Portal)
}
#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn portal_shotgun() -> Result<()> {
    portal_shot(2, Target::Portal)
}

#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn telegun_pistol() -> Result<()> {
    portal_shot(1, Target::Wall)
}
#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn telegun_grenade() -> Result<()> {
    portal_shot(3, Target::Wall)
}
#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn telegun_laser() -> Result<()> {
    portal_shot(4, Target::Wall)
}

#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn telegun_blue_switch() -> Result<()> {
    portal_shot(1, Target::BlueSwitch)
}

#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn portal_run_finish() -> Result<()> {
    let data = Document::portal_run()?.playtest()?;
    let (_server, addr) = support::start_map(&[], Some((Document::PORTAL_RUN, &data)))?;
    let mut c = Client::connect(
        addr,
        Config {
            cache: None,
            maps: None,
            ..Config::default()
        },
    )?;
    let start = Instant::now();
    let mut stage = 0;
    let mut fire = 0;
    let mut x = 0;
    while start.elapsed() < Duration::from_secs(8) {
        let old = c.last_input_tick();
        c.update(&Input {
            direction: i32::from(stage == 0 || stage == 3),
            fire,
            target: if stage == 2 { [-100, 0] } else { [100, 0] },
            ..Default::default()
        })?;
        sleep(Duration::from_millis(2));
        if old != c.last_input_tick() && fire & 1 != 0 {
            fire += 1;
        }
        let Some(id) = c.snapshot().and_then(|s| s.local_id()) else {
            continue;
        };
        let Some([pos, _]) = c.snapshot_position(id) else {
            continue;
        };
        x = pos;
        match stage {
            0 if x >= 7 * 32 => {
                stage = 1;
                fire = 1;
            }
            1 if x >= 35 * 32 => {
                stage = 2;
                fire = 3;
            }
            2 if x >= 43 * 32 => stage = 3,
            3 if c.stats(id).is_some_and(|s| s.finishes == 1) => return Ok(()),
            _ => {}
        }
    }
    anyhow::bail!("Portal Run stalled in stage {stage} at x={x}")
}

#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn hazard_light_contact() -> Result<()> {
    let mut doc = Document::new(32, 16)?;
    doc.set(7 * 32 + 12, [206, 0])?;
    doc.set(8 * 32 + 12, [211, 0])?;
    freeze_contact(doc, "Light", 11 * 32)
}
fn freeze_contact(doc: Document, name: &str, min_x: i32) -> Result<()> {
    use rivive::snapshot::DDNET_CHARACTER;
    let (_server, addr) = support::start_map(&[], Some((name, &doc.playtest()?)))?;
    let mut link = Link::new(addr)?;
    let mut c = Client::connect(
        link.relay.local_addr()?,
        Config {
            cache: None,
            ..Default::default()
        },
    )?;
    let start = Instant::now();
    let mut ready = None;
    let mut early = None;
    while start.elapsed() < Duration::from_secs(8) {
        link.forward(if ready.is_some() { 50 } else { 0 })?;
        let walk =
            ready.is_some_and(|t| Instant::now().duration_since(t) > Duration::from_millis(1250));
        c.update(&Input {
            direction: i32::from(walk),
            ..Default::default()
        })?;
        sleep(Duration::from_millis(2));
        if c.snapshots < 5 {
            continue;
        }
        ready.get_or_insert_with(Instant::now);
        let Some(s) = c.snapshot() else { continue };
        let Some(id) = s.local_id() else { continue };
        let Some(ch) = s.extended_get(DDNET_CHARACTER, id) else {
            continue;
        };
        if ch[1] > s.tick {
            ensure!(
                c.snapshot_position(id).is_some_and(|p| p[0] >= min_x),
                "premature freeze on inactive trap"
            );
            let at: i32 = early.context("no freeze before confirmation")?;
            println!("{name} freeze predicted {at}, server {}", ch[7]);
            ensure!(at.abs_diff(ch[7]) <= 1, "freeze tick mismatch");
            return Ok(());
        }
        if let Some((at, end, t)) = c.predicted_freeze()
            && end > t
            && early.is_none()
        {
            early = Some(at);
            let settings = c.prediction_options();
            let mut off = settings;
            off.set("cl_predict_freeze", 0)?;
            c.set_prediction_options(off);
            ensure!(
                c.predicted_freeze().is_none_or(|(_, end, t)| end <= t),
                "freeze prediction was not disabled"
            );
            c.set_prediction_options(settings);
        }
    }
    anyhow::bail!("no {name} contact, predicted {early:?}")
}

fn moving_light(rotor: u8, pulse: u8) -> Result<()> {
    use rivive::snapshot::DDNET_LASER;
    let mut doc = Document::new(36, 20)?;
    doc.set(8 * 36 + 13, [rotor, 0])?;
    doc.set(9 * 36 + 13, [211, 0])?;
    if pulse != 0 {
        doc.set(10 * 36 + 13, [pulse, 0])?;
    }
    let (_server, addr) = support::start_map(&[], Some(("Rotor", &doc.playtest()?)))?;
    let mut link = Link::new(addr)?;
    let mut c = Client::connect(
        link.relay.local_addr()?,
        Config {
            cache: None,
            ..Default::default()
        },
    )?;
    let start = Instant::now();
    let mut predictions = BTreeMap::new();
    let mut comparisons = 0;
    let mut max_error = 0f32;
    let mut tick = -1;
    let mut first = None;
    while start.elapsed() < Duration::from_secs(8) {
        link.forward(if c.snapshots >= 5 { 55 } else { 0 })?;
        c.update(&Input::default())?;
        sleep(Duration::from_millis(2));
        let Some(s) = c.snapshot() else { continue };
        let Some((id, l)) = s.extended(DDNET_LASER).find(|(_, v)| v[6] == 3) else {
            continue;
        };
        let Some(ahead) = c.last_input_tick() else {
            continue;
        };
        if s.tick - *first.get_or_insert(s.tick) < 60 {
            continue;
        }
        if ahead / 7 > s.tick / 7
            && let Some([_, p]) =
                c.render_freeze_laser(id, Instant::now() + Duration::from_millis(50))
        {
            predictions.entry(ahead / 7).or_insert(p);
        }
        if tick == s.tick / 7 {
            continue;
        }
        tick = s.tick / 7;
        if let Some([x, y]) = predictions.get(&tick) {
            comparisons += 1;
            let error = (x - l[2] as f32).hypot(y - l[3] as f32);
            max_error = max_error.max(error);
            if error > 2. {
                println!("step {tick} predicted {x},{y}, got {l:?}");
            }
        }
        if comparisons >= 12 {
            break;
        }
    }
    println!("rotor={rotor} pulse={pulse}, {comparisons} changes ahead, max error {max_error}");
    ensure!(comparisons >= 12 && max_error <= 2., "moving beam mismatch");
    Ok(())
}
#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn hazard_rotating_light() -> Result<()> {
    moving_light(204, 0)
}
#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn hazard_pulsing_light() -> Result<()> {
    moving_light(206, 217)
}
#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn hazard_spinning_pulse() -> Result<()> {
    moving_light(209, 215)
}

#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn hazard_shotgun_contact() -> Result<()> {
    let mut doc = Document::new(32, 16)?;
    doc.set(11 * 32 + 12, [1, 0])?;
    doc.set(12 * 32 + 12, [225, 0])?;
    freeze_contact(doc, "Shotgun", 11 * 32)
}

#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn hazard_ricochet_both_axes() -> Result<()> {
    use rivive::snapshot::DDNET_PROJECTILE;
    let mut doc = Document::new(32, 16)?;
    for (x, y, tile, flags) in [
        (9, 9, 225, 8),
        (6, 9, 1, 0),
        (12, 9, 1, 0),
        (15, 6, 225, 0),
        (15, 3, 1, 0),
        (15, 9, 1, 0),
    ] {
        doc.set(32 * y + x, [tile, flags])?;
    }
    let (_server, addr) = support::start_map(&[], Some(("Ricochet", &doc.playtest()?)))?;
    let mut link = Link::new(addr)?;
    let mut c = Client::connect(
        link.relay.local_addr()?,
        Config {
            cache: None,
            ..Default::default()
        },
    )?;
    let start = Instant::now();
    let mut predictions = BTreeMap::new();
    let mut checked = [0; 2];
    let mut worst = 0f32;
    while start.elapsed() < Duration::from_secs(7) {
        link.forward(if c.snapshots >= 5 { 50 } else { 0 })?;
        c.update(&Input::default())?;
        sleep(Duration::from_millis(2));
        let Some(s) = c.snapshot() else { continue };
        let Some(tick) = c.last_input_tick() else {
            continue;
        };
        if tick - s.tick < 4 {
            continue;
        }
        let now = Instant::now() + Duration::from_millis(60);
        let points: Vec<_> = c
            .render_projectiles(now)
            .filter(|p| p.weapon == 2)
            .map(|p| p.position)
            .collect();
        for (_, raw) in s.extended(DDNET_PROJECTILE).filter(|(_, v)| v[4] == 2) {
            let axis = usize::from(raw[9] & 2 != 0);
            if let Some((base, p)) = predictions.remove(&(s.tick, axis))
                && raw[5] > base
            {
                let sign = (raw[axis + 2] as f32).signum();
                let actual = raw[axis] as f32 / 100. + (s.tick - raw[5]) as f32 * 10. * sign;
                let error: f32 = p - actual;
                worst = worst.max(error.abs());
                checked[axis] += 1;
            }
            if let Some(p) = points
                .iter()
                .find(|p| (p[1 - axis] - raw[1 - axis] as f32 / 100.).abs() < 1.)
            {
                predictions.entry((tick, axis)).or_insert((s.tick, p[axis]));
            }
        }
        if checked.iter().all(|&n| n >= 6) {
            break;
        }
    }
    println!("Server ricochet checks {checked:?}, max error {worst}");
    ensure!(
        checked.iter().all(|&n| n >= 6) && worst < 1.,
        "wrong ricochet"
    );
    Ok(())
}

#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn hazard_frost_sprint_finish() -> Result<()> {
    let name = Document::FROST_SPRINT;
    let bytes = Document::course(name)?.playtest()?;
    let (_server, addr) = support::start_map(&[], Some((name, &bytes)))?;
    let mut c = Client::connect(
        addr,
        Config {
            cache: None,
            maps: None,
            ..Default::default()
        },
    )?;
    let start = Instant::now();
    let mut x = 0;
    let mut seen = [false; 2];
    while start.elapsed() < Duration::from_secs(13) {
        c.update(&Input {
            direction: 1,
            jump: (7 * 32..9 * 32).contains(&x) || (31 * 32..33 * 32).contains(&x),
            ..Default::default()
        })?;
        sleep(Duration::from_millis(2));
        let Some(s) = c.snapshot() else { continue };
        seen[0] |= s
            .extended(rivive::snapshot::DDNET_LASER)
            .any(|(_, v)| v[6] == 3);
        seen[1] |= s
            .extended(rivive::snapshot::DDNET_PROJECTILE)
            .any(|(_, v)| v[4] == 2);
        let Some(id) = s.local_id() else { continue };
        let Some(pos) = c.character_position(id) else {
            continue;
        };
        x = pos[0];
        if c.stats(id).is_some_and(|s| s.finishes == 1) {
            ensure!(seen == [true, true], "missing traps");
            return Ok(());
        }
    }
    anyhow::bail!("Frost Sprint stalled at x={x}")
}

#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn hazard_switched_light() -> Result<()> {
    use rivive::map::PhysicsLayer::Switch;
    let mut doc = Document::new(32, 16)?;
    for (x, y, tile) in [
        (5, 12, 25),
        (9, 7, 206),
        (9, 8, 211),
        (12, 12, 24),
        (17, 7, 206),
        (17, 8, 211),
    ] {
        doc.set_layer_cell(Switch, y * 32 + x, [tile, 1, 0, 0, 0, 0])?;
    }
    freeze_contact(doc, "SwitchLight", 16 * 32)
}

#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn hazard_explosive_push() -> Result<()> {
    let mut doc = Document::new(32, 16)?;
    doc.set(11 * 32 + 15, [1, 0])?;
    doc.set(12 * 32 + 15, [224, 0])?;
    let (_server, addr) = support::start_map(&[], Some(("Blast", &doc.playtest()?)))?;
    let mut link = Link::new(addr)?;
    let mut c = Client::connect(
        link.relay.local_addr()?,
        Config {
            cache: None,
            ..Default::default()
        },
    )?;
    let start = Instant::now();
    let mut ready = None;
    let mut samples = BTreeMap::new();
    let mut n = 0;
    let mut max_error = 0;
    while start.elapsed() < Duration::from_secs(8) {
        link.forward(if ready.is_some() { 50 } else { 0 })?;
        let walk =
            ready.is_some_and(|t| Instant::now().duration_since(t) > Duration::from_millis(1250));
        c.update(&Input {
            direction: i32::from(walk),
            ..Default::default()
        })?;
        sleep(Duration::from_millis(2));
        if c.snapshots < 5 {
            continue;
        }
        ready.get_or_insert_with(Instant::now);
        let Some(s) = c.snapshot() else { continue };
        let Some(id) = s.local_id() else { continue };
        let base = s.tick;
        let Some(tick) = c.last_input_tick() else {
            continue;
        };
        let Some(actual) = c.snapshot_position(id) else {
            continue;
        };
        if let Some(p) = samples.remove(&base) {
            let expected: [i32; 2] = p;
            max_error = max_error.max(
                (expected[0] - actual[0])
                    .abs()
                    .max((expected[1] - actual[1]).abs()),
            );
            n += 1;
            if n >= 8 {
                break;
            }
        }
        if tick <= base || !walk || actual[0] < 320 || samples.contains_key(&tick) {
            continue;
        }
        let Some(p) = c.character_position(id) else {
            continue;
        };
        let settings = c.prediction_options();
        let mut disabled = settings;
        disabled.set("cl_antiping_grenade", 0)?;
        c.set_prediction_options(disabled);
        let without = c.character_position(id);
        c.set_prediction_options(settings);
        if without.is_some_and(|v| (v[0] - p[0]).abs() >= 3) {
            samples.insert(tick, p);
        }
    }
    println!("{n} explosion comparisons, worst position error {max_error}");
    ensure!(n >= 8 && max_error <= 2, "incorrect wall explosion");
    Ok(())
}

#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn effects_delayed_air_jump_and_finish() -> Result<()> {
    use rivive::Effect;
    let bytes = Document::new(24, 16)?.playtest()?;
    let (_server, addr) = support::start_map(&[], Some(("Effects", &bytes)))?;
    let mut relay = Link::new(addr)?;
    let mut c = Client::connect(
        relay.relay.local_addr()?,
        Config {
            cache: None,
            maps: None,
            visuals: true,
            ..Default::default()
        },
    )?;
    let start = Instant::now();
    let mut online = None;
    let mut counts = BTreeMap::new();
    let mut audio = BTreeMap::new();
    let mut last = 0;
    let mut finished = false;
    let mut jumped = false;
    let mut killed = false;
    while start.elapsed() < Duration::from_secs(10) {
        let ms = online.map_or(0, |t: Instant| t.elapsed().as_millis());
        relay.forward(if online.is_some() { 45 } else { 0 })?;
        c.update(&Input {
            jump: (240..340).contains(&ms) || (460..560).contains(&ms),
            direction: if ms >= 1400 { 1 } else { 0 },
            ..Default::default()
        })?;
        c.poll_weapon_feedback(Instant::now());
        sleep(Duration::from_millis(2));
        for event in &c.effects {
            if event.serial > last {
                last = event.serial;
                *counts.entry(event.kind).or_insert(0) += 1;
            }
        }
        for sound in c.sounds.drain(..) {
            *audio.entry(sound.id).or_insert(0) += 1;
        }
        if c.snapshots < 5 {
            continue;
        }
        online.get_or_insert(Instant::now());
        if let Some(s) = c.snapshot()
            && let Some(id) = s.local_id()
        {
            jumped |= s.get(CHARACTER, id).is_some_and(|ch| ch[7] & 2 != 0);
            finished |= c.stats(id).is_some_and(|stats| stats.finishes > 0);
        }
        if finished && !killed && ms > 3500 {
            c.kill()?;
            killed = true;
        }
        if killed && counts.contains_key(&17) && counts.contains_key(&15) && ms > 4200 {
            break;
        }
    }
    eprintln!("effects {counts:?}, sounds {audio:?}");
    ensure!(jumped && finished, "missing server jump or finish");
    ensure!(
        audio.get(&15) == Some(&1),
        "ground jump missing or repeated"
    );
    ensure!(
        counts.get(&Effect::AIR_JUMP) == Some(&1) && audio.get(&14) == Some(&1),
        "air jump missing or repeated"
    );
    ensure!(
        counts.get(&Effect::FINISH) == Some(&1),
        "finish confetti missing"
    );
    ensure!(
        counts.contains_key(&17) && counts.contains_key(&15) && audio.contains_key(&17),
        "missing spawn or death"
    );
    Ok(())
}

#[test]
#[ignore = "requires DDNET_SERVER and loopback UDP"]
fn effects_hook_surfaces_without_weapon_prediction() -> Result<()> {
    let mut doc = Document::new(30, 16)?;
    doc.set(12 * 30, [3, 0])?;
    let (server, addr) = support::start_map(&[], Some(("HookSound", &doc.playtest()?)))?;
    let mut relay = Link::new(addr)?;
    let mut c = Client::connect(
        relay.relay.local_addr()?,
        Config {
            cache: None,
            maps: None,
            visuals: true,
            predict_weapons: false,
            ..Default::default()
        },
    )?;
    let path = server.1.join("hook.demo");
    let mut online = None;
    let start = Instant::now();
    let mut sounds = vec![];
    while start.elapsed() < Duration::from_secs(7) {
        let ms = online.map_or(0, |t: Instant| t.elapsed().as_millis());
        relay.forward(if online.is_some() { 45 } else { 0 })?;
        c.update(&Input {
            hook: (200..420).contains(&ms)
                || (700..960).contains(&ms)
                || (1300..1800).contains(&ms),
            target: if ms < 600 {
                [-500, 0]
            } else if ms < 1200 {
                [0, 500]
            } else {
                [500, 0]
            },
            ..Default::default()
        })?;
        c.poll_weapon_feedback(Instant::now());
        sleep(Duration::from_millis(2));
        sounds.extend(
            c.sounds
                .drain(..)
                .map(|s| s.id)
                .filter(|id| (21..=23).contains(id)),
        );
        if c.snapshots >= 5 && online.is_none() {
            c.start_recording(&path)?;
            online = Some(Instant::now());
        }
        if ms > 2100 {
            break;
        }
    }
    ensure!(
        sounds == [23, 21],
        "nohook, ground, then silent range limit, got {sounds:?}"
    );
    c.stop_recording()?;
    let mut demo = Client::open_demo(
        &path,
        Config {
            visuals: true,
            ..Default::default()
        },
    )?;
    let mut replayed = vec![];
    while demo.step_demo()? {
        replayed.extend(
            demo.sounds
                .drain(..)
                .map(|s| s.id)
                .filter(|id| (21..=23).contains(id)),
        );
    }
    ensure!(replayed == sounds, "recorded hook sounds {replayed:?}");
    Ok(())
}
