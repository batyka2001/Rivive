use super::*;
use crate::demo::{Demo, Recorder};
use std::path::Path;

pub(super) struct Link(pub Option<Transport>);
impl Link {
    pub fn send(&mut self, m: Message, vital: bool) -> Result<()> {
        self.0.as_mut().context("offline demo")?.send(m, vital)
    }
}
pub(super) struct Playback {
    pub demo: Demo,
    origin: Instant,
    pub(super) clock: f64,
    pub(super) ahead: Option<crate::demo::Frame>,
    pub(super) prediction: std::cell::OnceCell<Prediction>,
    at: Instant,
    pub(super) paused: bool,
    speed: f64,
    slice: [Option<i32>; 2],
}
impl Playback {
    fn next_tick(&self) -> Option<i32> {
        self.ahead
            .as_ref()
            .map(|f| f.snapshot.tick)
            .or_else(|| self.demo.next_tick())
    }
}
#[derive(Clone, Copy)]
pub struct PlaybackInfo {
    pub seven: bool,
    pub seconds: f64,
    pub duration: f64,
    pub paused: bool,
    /// The source has gained complete snapshots since it was opened.
    pub live: bool,
    pub near_live: bool,
    pub speed: f64,
}
impl Client {
    pub fn start_recording(&mut self, path: &Path) -> Result<()> {
        self.start_demo_writer(path, self.sixup.is_some())
    }
    /// Compatibility output for consumers that only understand 0.6 objects.
    pub fn start_recording_legacy(&mut self, path: &Path) -> Result<()> {
        self.start_demo_writer(path, false)
    }
    fn start_demo_writer(&mut self, path: &Path, seven: bool) -> Result<()> {
        ensure!(
            self.playback.is_none() && self.state == State::Online,
            "join a game before recording"
        );
        ensure!(self.recorder.is_none(), "already recording");
        self.recorder = Some(self.make_recorder(path, seven)?);
        self.recording_error = None;
        Ok(())
    }
    pub(super) fn make_recorder(&self, path: &Path, seven: bool) -> Result<Recorder> {
        let raw;
        let s = if seven {
            raw = self
                .sixup
                .as_ref()
                .context("not connected by 0.7")?
                .recording_frame(&self.tuning)?;
            &raw
        } else {
            self.snapshot().context("no snapshot")?
        };
        let data = self.raw_map.as_deref().context("map data unavailable")?;
        let mut writer = if seven {
            Recorder::create_as(path, &self.map_name, data, s, false, true)?
        } else {
            Recorder::create(path, &self.map_name, data, s)?
        };
        for msg in self.demo_state(seven) {
            writer.message(&msg.0)?;
        }
        Ok(writer)
    }
    fn demo_state(&self, seven: bool) -> [Message; 2] {
        let mut teams = Message::game(0).bytes(crate::demo::TEAMS.as_bytes());
        for &team in &self.teams {
            teams = teams.int(team);
        }
        [
            if seven {
                self.tuning.demo_message(true)
            } else {
                self.tuning.message()
            },
            teams,
        ]
    }
    pub fn add_marker(&mut self) -> Result<()> {
        self.recorder.as_mut().context("not recording")?.marker()
    }
    pub fn recording(&self) -> bool {
        self.recorder.is_some()
    }
    pub fn stop_recording(&mut self) -> Result<()> {
        self.recorder.take().context("not recording")?.finish()
    }
    pub(super) fn record_result(&mut self, result: Result<()>) {
        if let Err(e) = result {
            self.recorder = None;
            self.recording_error = Some(format!("Demo · {e}"));
            eprintln!("Recording stopped: {e:#}");
        }
    }
    pub fn open_demo(path: &Path, config: Config) -> Result<Self> {
        Self::play_recording(Demo::open(path)?, config)
    }
    /// Interactive playback of a saved demo or an active client/server writer.
    /// Offline exporters and validators deliberately keep a fixed input length.
    pub fn watch_demo(path: &Path, config: Config) -> Result<Self> {
        Self::play_recording(Demo::watch(path)?, config)
    }

    fn play_recording(mut demo: Demo, config: Config) -> Result<Self> {
        if demo.map.is_empty() {
            ensure!(
                !demo.map_name.is_empty()
                    && !demo.map_name.contains(['/', '\\'])
                    && demo.map_name != ".."
                    && demo.map_name != ".",
                "invalid demo map name"
            );
            let local = config.map_files(&demo.map_name, demo.net_version.starts_with("0.7"));
            let cache = config
                .cache
                .as_ref()
                .zip(demo.sha)
                .map(|(dir, sha)| dir.join(format!("{}.map", download::digest_hex(&sha))));
            for file in local.chain(cache) {
                if file
                    .metadata()
                    .is_ok_and(|m| m.is_file() && m.len() <= MAX_FILE as u64)
                    && let Ok(data) = fs::read(file)
                    && crate::demo::verify_map(&data, demo.crc, demo.sha).is_ok()
                {
                    demo.map = data;
                    break;
                }
            }
            ensure!(!demo.map.is_empty(), "demo map not found");
        }
        let mut client = Self::new(SocketAddr::from(([127, 0, 0, 1], 0)), config, false)?;
        client.allow_dummy = false;
        client.map_name = demo.map_name.clone();
        client.map = Some(Arc::new(Map::read(&demo.map)?));
        client.raw_map = Some(std::mem::take(&mut demo.map).into());
        if client.config.visuals {
            client.map_data.clone_from(&client.raw_map);
        }
        let clock = f64::from(demo.first_tick());
        client.playback = Some(Playback {
            demo,
            origin: Instant::now(),
            clock,
            ahead: None,
            prediction: Default::default(),
            at: Instant::now(),
            paused: false,
            speed: 1.,
            slice: [None; 2],
        });
        client.advance_demo(true)?;
        Ok(client)
    }
    pub fn demo_markers(&self) -> impl Iterator<Item = f32> + '_ {
        self.playback.iter().flat_map(|p| {
            p.demo
                .markers
                .iter()
                .copied()
                .filter(move |t| (p.demo.first_tick()..=p.demo.last_tick()).contains(t))
                .map(move |t| {
                    (t - p.demo.first_tick()) as f32
                        / (p.demo.last_tick() - p.demo.first_tick()).max(1) as f32
                })
        })
    }
    /// Effects, chat, votes and notices follow the recording, including when paused.
    pub fn game_now(&self) -> Instant {
        self.playback.as_ref().map_or_else(Instant::now, |p| {
            p.origin + Duration::from_secs_f64((p.clock - f64::from(p.demo.first_tick())) / 50.)
        })
    }
    pub(super) fn event_time(&self) -> Instant {
        if let Some(p) = &self.playback
            && let Some(s) = self.snapshot()
        {
            return p.origin
                + Duration::from_millis(
                    s.tick.saturating_sub(p.demo.first_tick()).max(0) as u64 * 20,
                );
        }
        Instant::now()
    }
    /// Move forward by at most one second, in fractional ticks from the start.
    /// Used for deterministic offline rendering at a rate independent of the game.
    pub fn advance_demo_clock(&mut self, offset: f64) -> Result<()> {
        let p = self.playback.as_mut().context("no demo")?;
        ensure!(offset.is_finite() && offset >= 0., "invalid demo clock");
        let target = (f64::from(p.demo.first_tick()) + offset).min(f64::from(p.demo.last_tick()));
        ensure!(
            target >= p.clock && target - p.clock <= 50.,
            "use seek for a demo clock jump"
        );
        p.paused = true;
        if target == p.clock {
            return Ok(());
        }
        p.clock = target;
        self.advance_demo(false)
    }
    /// Advance exactly one 50 Hz tick, independently of wall time.
    pub fn step_demo(&mut self) -> Result<bool> {
        let p = self.playback.as_mut().context("no demo")?;
        p.paused = true;
        if p.clock >= f64::from(p.demo.last_tick()) {
            return Ok(false);
        }
        p.clock = p.clock.floor() + 1.;
        self.advance_demo(false)?;
        Ok(true)
    }
    pub fn playback(&self) -> Option<PlaybackInfo> {
        let p = self.playback.as_ref()?;
        let start = p.demo.first_tick();
        Some(PlaybackInfo {
            seven: p.demo.net_version.starts_with("0.7"),
            seconds: (p.clock - f64::from(start)) / 50.,
            duration: f64::from(p.demo.last_tick() - start) / 50.,
            speed: p.speed,
            paused: p.paused,
            live: p.demo.live(),
            near_live: p.demo.live() && f64::from(p.demo.last_tick()) - p.clock < 150.,
        })
    }
    pub fn pause_demo(&mut self, paused: bool) -> Result<()> {
        let p = self.playback.as_mut().context("no demo")?;
        p.paused = paused;
        p.at = Instant::now();
        if !paused && !p.demo.following() && p.next_tick().is_none() {
            self.seek_demo(0.)?;
        }
        Ok(())
    }
    pub fn demo_live(&mut self) -> Result<()> {
        let p = self.playback.as_ref().context("no demo")?;
        ensure!(p.demo.live(), "no live recording");
        let last = p.demo.last_tick();
        self.demo_speed(1.)?;
        self.seek_demo_tick(f64::from(last))?;
        self.pause_demo(false)
    }

    pub fn demo_speed(&mut self, speed: f64) -> Result<()> {
        ensure!((0.0..=256.).contains(&speed), "speed must be 0–256");
        let p = self.playback.as_mut().context("no demo")?;
        p.speed = speed;
        p.at = Instant::now();
        Ok(())
    }
    /// Store snapshot ticks so a seek or a speed change never moves a cut.
    pub fn mark_demo_slice(&mut self, end: bool, clear: bool) -> Result<()> {
        let tick = self.snapshot().context("no snapshot")?.tick;
        self.set_demo_slice_tick(end, (!clear).then_some(tick))
    }
    pub fn demo_slice_ticks(&self) -> [Option<i32>; 2] {
        self.playback.as_ref().map_or([None; 2], |p| p.slice)
    }
    pub fn set_demo_slice_tick(&mut self, end: bool, tick: Option<i32>) -> Result<()> {
        let p = self.playback.as_mut().context("no demo")?;
        ensure!(
            tick.is_none_or(|t| (p.demo.first_tick()..=p.demo.last_tick()).contains(&t)),
            "tick outside demo ({}–{})",
            p.demo.first_tick(),
            p.demo.last_tick()
        );
        p.slice[usize::from(end)] = tick;
        if let [Some(a), Some(b)] = p.slice
            && a > b
        {
            p.slice[usize::from(!end)] = None;
        }
        Ok(())
    }
    pub fn demo_slice(&self) -> [Option<f64>; 2] {
        self.playback.as_ref().map_or([None; 2], |p| {
            p.slice
                .map(|t| t.map(|tick| f64::from(tick - p.demo.first_tick()) / 50.))
        })
    }
    pub fn clip_marked_demo(&mut self, path: &Path, chat: bool) -> Result<()> {
        let duration = self.playback().context("no demo")?.duration;
        let [start, end] = self.demo_slice();
        ensure!(
            start.is_some() || end.is_some(),
            "mark a demo interval first"
        );
        self.clip_demo(path, start.unwrap_or(0.), end.unwrap_or(duration), chat)
    }
    pub fn clip_demo(&mut self, path: &Path, start: f64, end: f64, chat: bool) -> Result<()> {
        self.write_clip(path, Some((start, end)), chat, false)
    }
    /// Export a 0.7 recording or a selected time interval as a 0.6 demo.
    pub fn export_demo6(
        &mut self,
        path: &Path,
        range: Option<(f64, f64)>,
        chat: bool,
    ) -> Result<()> {
        self.write_clip(path, range, chat, true)
    }
    fn write_clip(
        &mut self,
        path: &Path,
        range: Option<(f64, f64)>,
        chat: bool,
        legacy: bool,
    ) -> Result<()> {
        let p = self.playback.as_mut().context("no demo")?;
        let map = self.raw_map.as_deref().context("map data unavailable")?;
        let result = p.demo.clip(path, map, range, chat, legacy);
        p.at = Instant::now();
        result
    }
    /// Jump to the nearest marker outside DDNet's ten-tick tolerance.
    pub fn seek_demo_marker(&mut self, forward: bool) -> Result<()> {
        let p = self.playback.as_ref().context("no demo")?;
        let start = p.demo.first_tick();
        let end = p.demo.last_tick();
        let now = p.clock as i32;
        let target = p
            .demo
            .markers
            .iter()
            .copied()
            .filter(|t| (start..=end).contains(t) && (*t > now) == forward && t.abs_diff(now) > 10)
            .min_by_key(|t| t.abs_diff(now))
            .unwrap_or(if forward { end } else { start });
        self.seek_demo_tick(f64::from(target))
    }

    /// Interactive stepping follows recorded snapshots, which can be several
    /// simulation ticks apart. Offline export uses step_demo instead.
    pub fn seek_demo_frame(&mut self, forward: bool) -> Result<()> {
        let now = self.snapshot().context("missing snapshot")?.tick;
        let p = self.playback.as_mut().context("no demo")?;
        p.paused = true;
        let target = p.demo.adjacent_tick(now, forward).unwrap_or(now);
        self.seek_demo_tick(f64::from(target))
    }

    pub fn seek_demo(&mut self, seconds: f64) -> Result<()> {
        ensure!(seconds.is_finite(), "invalid time");
        let start = self.playback.as_ref().context("no demo")?.demo.first_tick();
        self.seek_demo_tick(f64::from(start) + seconds * 50.)
    }

    fn seek_demo_tick(&mut self, tick: f64) -> Result<()> {
        let p = self.playback.as_mut().context("no demo")?;
        let start = p.demo.first_tick();
        // Reserve two seconds for a writer which flushes in bursts, as in
        // CDemoPlayer::SetPos. This limit only applies to explicit seeks.
        let end = if p.demo.live() {
            p.demo.last_tick().saturating_sub(100).max(start)
        } else {
            p.demo.last_tick()
        };
        p.clock = tick.clamp(f64::from(start), f64::from(end));
        p.ahead = None;
        p.prediction.take();
        p.demo.rewind_to_key(p.clock as i32);
        let key = p.next_tick().context("missing keyframe")?;
        let state = p.demo.state_before(key)?;
        p.at = Instant::now();
        self.stats = Default::default();
        self.teams.fill(0);
        self.tuning = Tuning::default();
        for msg in state {
            self.message(true, Reader(&msg))?;
        }
        self.motd.clear();
        self.server_text.clear();
        self.sounds.clear();
        self.clear_effects();
        self.inventory = Default::default();
        self.emoticons.clear();
        self.messages.clear();
        self.alert = None;
        self.broadcast = None;
        self.vote = None;
        self.reset_map_info();
        self.race = Race::default();
        self.advance_demo(true)?;
        self.sounds.clear();
        self.effects.clear();
        self.stop_map_sounds();
        Ok(())
    }
    pub(super) fn advance_demo(&mut self, seek: bool) -> Result<()> {
        self.advance_demo_by(seek, None)
    }

    /// Keep a recorded frame at exactly the selected playback speed even
    /// when reading back the GPU or waiting for the encoder takes longer.
    pub fn advance_video_frame(&mut self, fps: u32) -> Result<()> {
        ensure!((1..=1000).contains(&fps), "invalid video frame rate");
        self.playback
            .as_mut()
            .context("no demo")?
            .demo
            .poll_recording(Instant::now())?;
        self.advance_demo_by(false, Some(50. / f64::from(fps)))
    }
    fn advance_demo_by(&mut self, seek: bool, frame_ticks: Option<f64>) -> Result<()> {
        let p = self.playback.as_mut().context("no demo")?;
        if !seek && !p.paused {
            let delta = frame_ticks.unwrap_or_else(|| p.at.elapsed().as_secs_f64() * 50.);
            let last = f64::from(p.demo.last_tick());
            if p.demo.live() && p.speed > 1. && last - p.clock <= 100. + delta * p.speed {
                p.speed = 1.;
            }
            p.clock = (p.clock + delta * p.speed).min(last);
        }
        let target = p.clock as i32;
        p.at = Instant::now();
        // At high speed or after a stall, do not replay hundreds of old
        // sounds over the next frames while the video clock runs ahead.
        if !seek
            && self
                .snapshot()
                .is_some_and(|s| target.saturating_sub(s.tick) > 100)
        {
            return self.seek_demo_tick(f64::from(target));
        }
        let limit = if seek { 2048 } else { 100 };
        for _ in 0..limit {
            let p = self.playback.as_mut().unwrap();
            if p.next_tick().is_none_or(|t| t > target) {
                break;
            }
            p.prediction.take();
            let frame = match p.ahead.take() {
                Some(frame) => frame,
                None => p.demo.next_frame()?.context("missing demo frame")?,
            };
            self.history.replace(frame.snapshot);
            self.accept_frame();
            for msg in frame.messages {
                // A recording may only deliver game events. Never dispatch
                // system packets such as map downloads or connection setup.
                if msg.first().is_some_and(|tag| tag & 1 == 0) {
                    self.message(true, Reader(&msg))?;
                }
            }
        }
        let p = self.playback.as_mut().unwrap();
        if seek {
            ensure!(
                p.next_tick().is_none_or(|t| t > target),
                "too many frames since last keyframe"
            );
        }
        // Decode one frame ahead for rendering only. Its events and sounds
        // are dispatched exactly once when the playback clock reaches it.
        if p.ahead.is_none() && self.config.visuals {
            p.ahead = p.demo.next_frame()?;
        }
        if p.next_tick().is_none() && !p.demo.following() {
            p.paused = true;
        }
        self.expire_events();
        Ok(())
    }
    // The rolling replay, race and automatic writers always use the
    // connection protocol. Only an explicit record6 uses translated packets.
    pub(super) fn record_wire(&mut self, data: &[u8]) {
        self.replay.message(data);
        let result = self.race_rec.message(data);
        self.race_result(result);
        let result = self.automatic.message(data);
        self.auto_result(result);
        if let Some(rec) = &mut self.recorder
            && rec.seven == self.sixup.is_some()
        {
            let result = rec.message(data);
            self.record_result(result);
        }
    }
    pub(super) fn record_message(&mut self, data: &[u8]) {
        if self.sixup.is_none() {
            self.record_wire(data);
        } else if let Some(rec) = &mut self.recorder
            && !rec.seven
        {
            let result = rec.translated_message(data);
            self.record_result(result);
        }
    }
    pub(super) fn record_snapshot(&mut self) {
        let seven = self.sixup.is_some();
        let replay = self.config.replays && !self.is_dummy;
        let native = if let Some(session) = &self.sixup
            && (replay
                || self.automatic.recording()
                || self.race_recording()
                || self.recorder.as_ref().is_some_and(|rec| rec.seven))
        {
            match session.recording_frame(&self.tuning) {
                Ok(s) => Some(s),
                Err(e) => {
                    // Keep recording from the next valid frame. Never put a
                    // normalized 0.6 snapshot into a native 0.7 stream.
                    self.recording_error = Some(format!("Skipped demo frame: {e}"));
                    return;
                }
            }
        } else {
            None
        };
        let result = self.race_snapshot(native.as_ref());
        self.race_result(result);
        let result = self.auto_snapshot(native.as_ref());
        self.auto_result(result);
        if replay && let Some(s) = native.as_ref().or_else(|| self.history.latest()) {
            self.replay
                .push(s, self.demo_state(seven), self.config.replay_length);
        }
        if let (Some(rec), Some(s)) = (&mut self.recorder, self.history.latest()) {
            let result = rec.snapshot(if rec.seven {
                native.as_ref().expect("native recorder")
            } else {
                s
            });
            self.record_result(result);
        }
    }
}
