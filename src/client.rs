//! 0.6 connection lifecycle, map negotiation and input timing.
mod alert;
pub use alert::ImportantAlert;
mod auto_demo;
mod chat;
pub(crate) use chat::{COMMAND, REMOVE};
mod clock;
mod race_demo;
pub use chat::{Chat, ChatLine};
mod demos;
pub use demos::PlaybackInfo;
mod effects;
mod events;
mod extensions;
pub use effects::Effect;
mod ghosts;
mod interpolation;
pub use interpolation::RenderPose;
mod ping;
mod profile;
mod rcon;
mod replay;
mod resume;
mod saves;
pub use saves::TeamSave;
mod stats;
mod transition;
pub use transition::ServerTransition;
mod view;
mod weapon_feedback;
mod weapon_switch;
use crate::{
    codec::{Message, Reader},
    download::{self, Fetch},
    map::{MAX_FILE, Map},
    physics::{PREINPUT, Pose, PreInputs, Prediction, Tuning},
    snapshot::{History, Snapshot},
    transport::{Event, Transport},
};
use anyhow::{Context, Result, ensure};
pub use events::{Notice, PlayerVote, Race, Split};
pub use profile::TeeColors;
pub use rcon::Rcon;
pub use replay::ReplayJob;
pub use resume::{JoinSettings, Resume, RetryReason};
use sha2::{Digest, Sha256};
pub use stats::PlayerStats;
use std::{
    collections::VecDeque,
    fs,
    net::SocketAddr,
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};
use uuid::{Uuid, uuid};
pub use view::ViewInfo;

const RCON_TYPE: Uuid = uuid!("12810e1f-a1db-3378-b4fb-164ed6505926");
const CAPABILITIES: Uuid = uuid!("f621a5a1-f585-3775-8e73-41beee79f2b2");
const CLIENTVER: Uuid = uuid!("8c001304-8461-3e47-8787-f672b3835bd4");
const MAP_DETAILS: Uuid = uuid!("f9117b3c-8039-3416-9fc0-aef2bcb75c03");
const PING: Uuid = uuid!("bcb43bf5-427c-36d8-b5b8-7975c8c06aa1");
const PONG: Uuid = uuid!("d8295530-14a7-3a0a-b02e-b2cee08d2033");

#[derive(Clone)]
pub struct Config {
    pub bind: crate::UdpBinding,
    pub connection: crate::ConnectionSettings,
    pub sixup: bool,
    pub join: JoinSettings,
    pub name: String,
    pub foes: crate::Contacts,
    pub dummy_name: String,
    pub dummy_clan: Option<String>,
    pub dummy_country: Option<i32>,
    pub dummy_skin: String,
    pub dummy_skin7: Option<crate::Skin7>,
    pub colors: TeeColors,
    pub dummy_colors: TeeColors,
    pub password: String,
    pub maps: Option<PathBuf>,
    pub cache: Option<PathBuf>,
    pub https: bool,
    pub map_download: crate::MapDownloadSettings,
    pub skin: String,
    pub skin7: Option<crate::Skin7>,
    pub clan: String,
    pub country: i32,
    pub visuals: bool,
    pub prediction_options: crate::PredictionOptions,
    pub predict_weapons: bool,
    pub preinput: bool,
    pub ghosts: bool,
    pub ghost_server_control: bool,
    pub ghost_strict_map: bool,
    pub race_demo_dir: Option<PathBuf>,
    pub race_server_control: bool,
    pub demo_name: bool,
    pub auto_demo_dir: Option<PathBuf>,
    pub auto_demo_max: u32,
    pub auto_demo_on_connect: bool,
    pub replays: bool,
    pub replay_length: u32,
}
impl Config {
    fn map_files(&self, name: &str, seven: bool) -> impl Iterator<Item = PathBuf> + use<> {
        let file = format!("{name}.map");
        let local = self.maps.as_ref().map(|dir| dir.join(&file));
        let sibling = self
            .maps
            .as_ref()
            .filter(|dir| seven && dir.ends_with("maps"))
            .map(|dir| dir.with_file_name("maps7").join(&file));
        sibling.into_iter().chain(local)
    }
}
impl Default for Config {
    fn default() -> Self {
        Self {
            bind: Default::default(),
            connection: Default::default(),
            sixup: false,
            join: JoinSettings::default(),
            name: "Rust tee".into(),
            foes: Default::default(),
            dummy_name: String::new(),
            dummy_clan: None,
            dummy_country: None,
            dummy_skin7: None,
            dummy_skin: "bluekitty".into(),
            colors: TeeColors::default(),
            dummy_colors: TeeColors::default(),
            password: String::new(),
            cache: download::cache_dir(),
            https: true,
            map_download: Default::default(),
            skin7: None,
            skin: "default".into(),
            clan: String::new(),
            country: -1,
            visuals: false,
            prediction_options: Default::default(),
            predict_weapons: true,
            preinput: true,
            ghosts: true,
            ghost_server_control: true,
            ghost_strict_map: true,
            race_demo_dir: None,
            race_server_control: true,
            demo_name: true,
            auto_demo_dir: None,
            auto_demo_max: 10,
            auto_demo_on_connect: false,
            replays: false,
            replay_length: 30,
            maps: [
                PathBuf::from("data/maps"),
                PathBuf::from("../ddnet/data/maps"),
                PathBuf::from("ddnet/data/maps"),
            ]
            .into_iter()
            .find(|dir| dir.is_dir())
            .or_else(|| {
                let exe = std::env::current_exe().ok()?;
                let dir = exe.parent()?;
                [dir.join("data/maps"), dir.join("../ddnet/data/maps")]
                    .into_iter()
                    .find(|dir| dir.is_dir())
            }),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Connecting,
    Negotiating,
    Downloading,
    WaitingForMap,
    Ready,
    Entering,
    AwaitingSnapshot,
    Online,
}
#[derive(Default, Clone, Copy)]
pub struct Input {
    pub direction: i32,
    pub target: [i32; 2],
    pub jump: bool,
    pub fire: i32,
    pub hook: bool,
    pub wanted_weapon: i32,
    pub next_weapon: i32,
    pub prev_weapon: i32,
    pub chatting: bool,
    pub scoreboard: bool,
    pub spec_cam: bool,
    pub show_hook: bool,
}
impl Input {
    pub fn set_fire(&mut self, down: bool) {
        if self.fire & 1 != i32::from(down) {
            self.fire = (self.fire + 1) & 63;
        }
    }
    fn pack(&self, ack: i32, tick: i32) -> Message {
        let [x, y] = if self.target == [0, 0] {
            [0, -1]
        } else {
            self.target
        };
        let fields = [
            ack,
            tick,
            40,
            self.direction.clamp(-1, 1),
            x,
            y,
            self.jump.into(),
            self.fire & 63,
            self.hook.into(),
            if self.chatting { 4 } else { 1 }
                | if self.scoreboard { 8 } else { 0 }
                | if self.spec_cam { 32 } else { 0 }
                | if self.show_hook { 16 } else { 0 },
            self.wanted_weapon.clamp(0, 6),
            self.next_weapon & 63,
            self.prev_weapon & 63,
        ];
        fields.into_iter().fold(Message::system(16), Message::int)
    }
}

#[derive(Clone, PartialEq, Debug)]
struct MapId {
    name: String,
    crc: i32,
    size: usize,
}
impl MapId {
    fn parse(name: &str, r: &mut Reader<'_>) -> Result<Self> {
        ensure!(
            !name.is_empty()
                && name.len() <= 128
                && !name.contains(['/', '\\', ':'])
                && !name.chars().any(char::is_control)
                && !matches!(name, "." | ".."),
            "invalid map name"
        );
        let crc = r.int()?;
        let size = r.size(MAX_FILE)?;
        ensure!(size > 0, "empty map");
        Ok(Self {
            name: name.into(),
            crc,
            size,
        })
    }
}
struct Download {
    id: MapId,
    sha: Option<[u8; 32]>,
    next: i32,
    data: Vec<u8>,
}
impl Download {
    fn valid(&self, data: &[u8]) -> bool {
        data.len() == self.id.size
            && crc32fast::hash(data) == self.id.crc as u32
            && self
                .sha
                .is_none_or(|digest| digest == <[u8; 32]>::from(Sha256::digest(data)))
    }
    fn append(&mut self, mut r: Reader<'_>) -> Result<bool> {
        let last = r.size(1)? == 1;
        ensure!(
            r.int()? == self.id.crc && r.int()? == self.next,
            "unexpected map chunk"
        );
        let n = r.size(1023)?;
        ensure!(
            n != 0 && n == r.0.len() && n <= self.id.size - self.data.len(),
            "invalid map chunk length"
        );
        self.data.extend(r.0);
        self.next += 1;
        ensure!(
            last == (self.data.len() == self.id.size),
            "incorrect final map chunk"
        );
        Ok(last)
    }
}

pub struct Vote {
    pub description: String,
    pub reason: String,
    pub yes: usize,
    pub no: usize,
    pub total: usize,
    pub until: Instant,
    pub choice: Option<bool>,
}
impl Vote {
    fn parse(mut r: Reader<'_>, now: Instant) -> Result<Option<Self>> {
        let duration = r.size(i32::MAX as usize)?;
        let description = r.string()?.to_string();
        let reason = r.string()?.to_string();
        Ok((duration != 0).then(|| Self {
            description,
            reason,
            yes: 0,
            no: 0,
            total: 0,
            until: now + Duration::from_secs(duration as u64),
            choice: None,
        }))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundEvent {
    pub id: i32,
    pub position: Option<[i32; 2]>,
}
impl SoundEvent {
    pub fn global(id: i32) -> Self {
        Self { id, position: None }
    }
}

fn dummy_name(name: &str) -> String {
    let suffix = " (2)";
    let end = name.floor_char_boundary(15 - suffix.len());
    format!("{}{suffix}", name[..end].trim_end())
}

/// Text that the desktop can print exactly once, even when two packets
/// of the same type arrive between consecutive rendered frames.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServerText {
    Welcome(String),
    Broadcast(String),
}

pub struct Client {
    server_text: VecDeque<ServerText>,
    team_saves: VecDeque<TeamSave>,
    inventory: weapon_switch::Inventory,
    peer: SocketAddr,
    connection_id: Uuid,
    is_dummy: bool,
    resume: Resume,
    supports_timeout: bool,
    any_player_flag: bool,
    probes: ping::Probes,
    post_frames: u8,
    pending_profile: Option<Instant>,
    profile_unlock: i32,
    allow_dummy: bool,
    map_key: Option<(MapId, Option<[u8; 32]>)>,
    map_generation: u64,
    transition: Option<ServerTransition>,
    reload_pending: bool,
    race_start_tick: Option<i32>,
    net: demos::Link,
    last_view: Option<(ViewInfo, Instant)>,
    pub server_info: Option<crate::server_info::ServerInfo>,
    playback: Option<demos::Playback>,
    automatic: auto_demo::Automatic,
    race_rec: race_demo::RaceRecorder,
    recorder: Option<crate::demo::Recorder>,
    stats: stats::Stats,
    ghost: ghosts::Tracker,
    replay: replay::Replay,
    pub recording_error: Option<String>,
    raw_map: Option<Arc<[u8]>>,
    config: Config,
    state: State,
    details: Option<(MapId, [u8; 32])>,
    download: Option<Download>,
    pub map: Option<Arc<Map>>,
    pub map_data: Option<Arc<[u8]>>,
    fetch: Option<Fetch>,
    pub sounds: VecDeque<SoundEvent>,
    map_sounds: VecDeque<(usize, Instant, SoundEvent)>,
    map_sound_serial: usize,
    pub effects: VecDeque<Effect>,
    visual_state: effects::VisualState,
    weapon_feedback: weapon_feedback::Feedback,
    pub emoticons: std::collections::BTreeMap<i32, (i32, Instant)>,
    pub chat: Chat,
    pub map_name: String,
    sixup: Option<Box<crate::seven::Session>>,
    history: History,
    inputs: VecDeque<(i32, Input)>,
    preinputs: PreInputs,
    pub preinputs_received: u64,
    pub(crate) tuning: Tuning,
    teams: [i32; 128],
    prediction: std::cell::OnceCell<Prediction>,
    corrections: Box<[std::cell::Cell<Option<interpolation::Correction>>]>,
    previous_world: std::cell::OnceCell<Prediction>,
    ack: i32,
    received: Instant,
    entered: Instant,
    predicted_time: clock::PredictionClock,
    sync_weapon_input: bool,
    pub messages: VecDeque<ChatLine>,
    pub vote: Option<Vote>,
    pub vote_options: Vec<String>,
    pub receiving_vote_options: bool,
    pub map_description: String,
    pub motd: String,
    pub rcon: Rcon,
    pub race: Race,
    pub alert: Option<ImportantAlert>,
    pub broadcast: Option<(String, Instant)>,
    pub snapshots: u64,
    pub resyncs: u64,
}
impl Client {
    pub fn connect(peer: SocketAddr, mut config: Config) -> Result<Self> {
        let ip = peer.ip().to_canonical();
        let private = match ip {
            std::net::IpAddr::V4(v) => v.is_private() || v.is_link_local(),
            std::net::IpAddr::V6(v) => v.is_unique_local() || v.is_unicast_link_local(),
        };
        if ip.is_loopback() || private {
            config.https = false;
        }
        Self::new(peer, config, true)
    }
    fn new(peer: SocketAddr, config: Config, online: bool) -> Result<Self> {
        config.validate_profile()?;
        ensure!(
            config.password.len() <= 128 && !config.password.contains('\0'),
            "invalid password"
        );
        Ok(Self {
            sixup: (config.sixup && online).then(Box::default),
            last_view: None,
            server_info: None,
            net: demos::Link(
                online
                    .then(|| {
                        let mut net = Transport::connect(peer, &config.bind, config.sixup)?;
                        net.settings = config.connection;
                        Ok::<_, anyhow::Error>(net)
                    })
                    .transpose()?,
            ),
            playback: None,
            automatic: Default::default(),
            race_rec: Default::default(),
            recorder: None,
            stats: Default::default(),
            ghost: Default::default(),
            replay: Default::default(),
            recording_error: None,
            raw_map: None,
            peer,
            connection_id: Uuid::new_v4(),
            is_dummy: false,
            resume: Resume::new(peer),
            supports_timeout: false,
            any_player_flag: false,
            probes: ping::Probes::default(),
            post_frames: 0,
            pending_profile: None,
            profile_unlock: 0,
            allow_dummy: true,
            map_key: None,
            map_generation: 0,
            transition: None,
            reload_pending: false,
            race_start_tick: None,
            config,
            state: State::Connecting,
            details: None,
            download: None,
            map: None,
            map_data: None,
            fetch: None,
            sounds: VecDeque::new(),
            map_sounds: VecDeque::new(),
            map_sound_serial: 0,
            effects: VecDeque::new(),
            visual_state: Default::default(),
            weapon_feedback: Default::default(),
            team_saves: Default::default(),
            inventory: Default::default(),
            emoticons: Default::default(),
            chat: Chat::default(),
            map_name: String::new(),
            history: History::default(),
            inputs: VecDeque::new(),
            preinputs: Default::default(),
            preinputs_received: 0,
            tuning: Tuning::default(),
            teams: [0; 128],
            prediction: Default::default(),
            corrections: vec![std::cell::Cell::new(None); 128].into_boxed_slice(),
            previous_world: Default::default(),
            ack: -1,
            received: Instant::now(),
            entered: Instant::now(),
            predicted_time: Default::default(),
            sync_weapon_input: false,
            messages: VecDeque::new(),
            vote: None,
            vote_options: vec![],
            receiving_vote_options: false,
            map_description: String::new(),
            motd: String::new(),
            server_text: VecDeque::new(),
            rcon: Rcon::default(),
            race: Race::default(),
            alert: None,
            broadcast: None,
            snapshots: 0,
            resyncs: 0,
        })
    }
    pub fn dummy_allowed(&self) -> bool {
        !self.is_dummy && self.allow_dummy
    }
    /// The second socket uses the same server, credentials and DDNet connection UUID.
    pub fn connect_dummy(&self) -> Result<Self> {
        self.connect_dummy_from(0)
    }
    pub fn local_port(&self) -> Option<u16> {
        self.net.0.as_ref()?.local_port()
    }
    /// Try a preferred UDP source port. A busy port falls back to automatic selection.
    pub fn connect_dummy_from(&self, port: u16) -> Result<Self> {
        self.connect_dummy_bound(self.config.bind.with_port(port))
    }
    pub fn connect_dummy_bound(&self, bind: crate::UdpBinding) -> Result<Self> {
        ensure!(self.dummy_allowed(), "dummy not allowed");
        ensure!(self.state == State::Online, "main player is not online");
        let mut config = self.config.clone();
        config.use_dummy();
        config.bind = bind;
        let mut dummy = Self::new(self.peer, config, true)?;
        for name in self.chat.ignored() {
            dummy.chat.ignore(name, true)?;
        }
        dummy.connection_id = self.connection_id;
        dummy.is_dummy = true;
        dummy.resume.clone_from(&self.resume);
        dummy.map_key.clone_from(&self.map_key);
        dummy.map_generation = self.map_generation;
        dummy.map.clone_from(&self.map);
        dummy.raw_map.clone_from(&self.raw_map);
        Ok(dummy)
    }
    fn push_server_text(&mut self, event: ServerText) {
        if self.server_text.len() >= 64 {
            self.server_text.pop_front();
        }
        self.server_text.push_back(event);
    }
    pub fn drain_server_text(&mut self) -> impl Iterator<Item = ServerText> + '_ {
        self.server_text.drain(..)
    }
    pub fn state(&self) -> State {
        self.state
    }
    pub fn prediction_options(&self) -> crate::PredictionOptions {
        self.config.prediction_options
    }
    pub fn set_prediction_options(&mut self, options: crate::PredictionOptions) {
        self.corrections.fill_with(Default::default);
        let old = self.config.prediction_options;
        if old.players() != options.players()
            || old.dummy() != options.dummy()
            || old.get("cl_predict_freeze") != options.get("cl_predict_freeze")
        {
            self.preinputs.reset_contacts();
        }
        if !options.dummy() {
            self.preinputs.forget_partner();
        }
        self.config.prediction_options = options;
        self.prediction.take();
        self.previous_world.take();
    }
    pub fn set_predict_weapons(&mut self, enabled: bool) {
        self.config.predict_weapons = enabled;
        self.prediction.take();
    }
    pub(crate) fn weapon_tick(&self, now: Instant) -> Option<f64> {
        if self.playback.is_some()
            || !self.config.prediction_options.gunfire()
            || !self.config.predict_weapons
        {
            return None;
        }
        let base = self.snapshot()?.tick;
        let tick = self
            .last_input_tick()?
            .min(base.saturating_add(crate::physics::MAX_PREDICTION_TICKS));
        if tick <= base {
            return None;
        }
        Some(f64::from(tick - 1) + self.input_fraction(now)?)
    }
    /// Local active weapon and owned weapon bits (hammer = bit 0).
    /// The replay is transient and never updates network delta bases.
    pub fn predicted_weapons(&self) -> Option<(i32, u8)> {
        if self.playback.is_some() {
            return None;
        }
        self.prediction()?.local_weapons()
    }
    /// Local freeze start, end and the matching tick in the replay world.
    pub fn predicted_freeze(&self) -> Option<(i32, i32, i32)> {
        self.prediction()?.local_freeze()
    }
    pub fn predicted_attack(&self, now: Instant) -> Option<i32> {
        self.predicted_attack_age(now).map(|t| t as i32)
    }
    pub fn predicted_attack_age(&self, now: Instant) -> Option<f32> {
        let tick = self.weapon_tick(now)?;
        Some((tick - f64::from(self.prediction()?.predicted_attack()?)).max(0.) as f32)
    }
    /// Interpolate between the same two mover ticks used for contact checks.
    pub fn pickup_offset(&self, id: i32, now: Instant) -> [f32; 2] {
        if self.playback.is_some() {
            return [0.; 2];
        }
        self.prediction().map_or([0.; 2], |p| {
            p.entities
                .pickup_offset(id, self.input_fraction(now).unwrap_or(1.) as f32)
        })
    }
    /// Freeze lights use the same pivot and tip as the predicted collision.
    pub fn render_freeze_laser(&self, id: i32, now: Instant) -> Option<[[f32; 2]; 2]> {
        if self.playback.is_some() {
            return None;
        }
        self.prediction()?
            .entities
            .light_segment(id, self.input_fraction(now).unwrap_or(1.) as f32)
    }
    /// Return the interpolated projectile, hiding it on a predicted impact.
    pub fn render_plasma(&self, id: i32, pos: [f32; 2], now: Instant) -> Option<[f32; 2]> {
        let t = self.input_fraction(now).unwrap_or(1.) as f32;
        self.prediction()
            .and_then(|p| p.entities.plasma(id, t))
            .unwrap_or(Some(pos))
    }
    pub fn predicted_beam(&self, now: Instant) -> Option<[[f32; 2]; 2]> {
        self.predicted_laser(now).map(|b| b.segment)
    }
    pub fn beam_replaced(&self, id: i32, now: Instant) -> bool {
        self.weapon_tick(now).is_some() && self.prediction().is_some_and(|p| p.beam_replaced(id))
    }
    pub fn set_preinput(&mut self, enabled: bool) {
        if self.config.preinput != enabled {
            self.config.preinput = enabled;
            self.preinputs = PreInputs::default();
            self.prediction.take();
        }
    }
    fn prediction_margin(&self) -> i32 {
        if self.sync_weapon_input {
            self.config.prediction_options.margin()
        } else {
            10
        }
    }
    pub fn set_connection_settings(&mut self, settings: crate::ConnectionSettings) {
        self.config.connection = settings;
        if let Some(net) = &mut self.net.0 {
            net.settings = settings;
        }
    }
    pub fn connection_settings(&self) -> crate::ConnectionSettings {
        self.config.connection
    }
    /// Like CNetClient::GotProblems, use accepted UDP traffic, including
    /// keepalives. A pause in snapshots alone does not mean a stalled link.
    pub fn connection_problems(&self) -> bool {
        let ticks = 50 + self.prediction_margin() / 20;
        self.state == State::Online
            && self.playback.is_none()
            && self
                .net
                .0
                .as_ref()
                .is_some_and(|net| net.receive_age() > Duration::from_millis(ticks as u64 * 20))
    }
    pub fn network_stats(&self) -> Option<crate::NetworkStats> {
        let mut stats = self.net.0.as_ref()?.stats();
        stats.snapshots = self.snapshots;
        self.predicted_time.record_stats(&mut stats);
        stats.prediction_margin_ms = self.prediction_margin();
        if let Some(frame) = self.snapshot() {
            stats.snapshot_age = self.received.elapsed();
            if let Some(input) = self.last_input_tick() {
                stats.prediction_ms = (i64::from(input) - i64::from(frame.tick)) * 20;
            }
        }
        Some(stats)
    }
    pub fn tuning_parameters(&self) -> impl Iterator<Item = (&'static str, f32, f32)> + '_ {
        self.tuning.parameters()
    }
    pub fn tuning_zone(&self) -> Option<u8> {
        Some(self.prediction()?.live_zone())
    }
    pub(crate) fn input_fraction(&self, now: Instant) -> Option<f64> {
        self.predicted_time.fraction(now)
    }
    pub fn last_input_tick(&self) -> Option<i32> {
        self.inputs.back().map(|(tick, _)| *tick)
    }
    pub fn snapshot(&self) -> Option<&Snapshot> {
        self.history.latest()
    }
    pub fn character_position(&self, id: i32) -> Option<[i32; 2]> {
        self.character_pose(id).map(|p| p.position)
    }
    pub fn race_team(&self, id: i32) -> Option<i32> {
        self.teams.get(id as usize).copied()
    }
    pub(crate) fn prediction(&self) -> Option<&Prediction> {
        let map = self.map.as_ref()?;
        let s = self.snapshot()?;
        Some(self.prediction.get_or_init(|| {
            Prediction::new(
                map,
                &self.tuning,
                s,
                &self.teams,
                &self.inputs,
                &self.preinputs,
                {
                    let mut opts = self.config.prediction_options;
                    opts.weapons = self.config.predict_weapons;
                    opts
                },
            )
        }))
    }
    pub fn switch_active(&self, number: i32) -> bool {
        let Ok(n) = u8::try_from(number) else {
            return true;
        };
        let Some(s) = self.snapshot() else {
            return true;
        };
        let subject = s
            .spectator_view()
            .map(|(id, _)| id)
            .filter(|id| *id >= 0)
            .or_else(|| s.local_id());
        let team = subject
            .and_then(|id| self.race_team(id))
            .unwrap_or_default();
        self.prediction().is_none_or(|p| p.switch_active(team, n))
    }
    /// Available and total jump indicators, capped to ten icons as in CHud.
    pub fn jump_counts(&self, id: i32) -> Option<(u8, u8)> {
        let ext = self
            .snapshot()?
            .extended(crate::snapshot::DDNET_CHARACTER)
            .find(|(cid, _)| *cid == id)?
            .1;
        self.prediction()?
            .jumps(id, self.map.as_ref()?, ext.get(5).is_some_and(|&n| n >= 0))
    }
    /// Position at the latest server tick after dead reckoning, before input replay.
    pub fn snapshot_position(&self, id: i32) -> Option<[i32; 2]> {
        self.prediction()?.authoritative(id).map(|p| p.position)
    }
    pub fn predicted_hook_target(&self, id: i32) -> Option<i32> {
        self.prediction()?.hooked_player(id)
    }
    pub fn character_pose(&self, id: i32) -> Option<Pose> {
        self.prediction()?.pose(id)
    }
    pub fn hook_preview(&self, origin: [i32; 2], target: [i32; 2]) -> Option<([f32; 2], bool)> {
        self.hook_path(origin, target)
            .map(|path| (path.end, path.attached))
    }
    pub fn hook_path(&self, origin: [i32; 2], target: [i32; 2]) -> Option<crate::HookPath> {
        self.hook_path_for(self.snapshot()?.local_id()?, origin, target)
    }
    pub fn hook_path_for(
        &self,
        id: i32,
        origin: [i32; 2],
        target: [i32; 2],
    ) -> Option<crate::HookPath> {
        self.prediction()?
            .preview(self.map.as_ref()?, &self.tuning, id, origin, target)
    }
    pub fn hook_preview_allowed(&self) -> bool {
        self.snapshot().is_some_and(|s| {
            s.extended(crate::snapshot::GAME_INFO_EX).next().map_or(
                self.supports_timeout,
                |(_, v)| match v {
                    [flags, version, ..] if *version >= 2 => flags & (1 << 15) != 0,
                    [flags, ..] => flags & ((1 << 4) | (1 << 5)) != 0,
                    _ => false,
                },
            )
        })
    }
    pub fn projectiles(&self) -> impl Iterator<Item = [f32; 2]> {
        self.projectile_sprites().map(|(_, p)| p)
    }
    pub fn projectile_sprites(&self) -> impl Iterator<Item = (i32, [f32; 2])> {
        let tick = self.snapshot().map_or(0., |s| f64::from(s.tick));
        self.shots(tick, None, false)
            .map(|p| (p.weapon, p.position))
    }
    pub fn set_map_download(&mut self, settings: &crate::MapDownloadSettings) {
        self.config.map_download = settings.clone();
    }
    pub fn map_download_https(&self) -> bool {
        self.fetch.is_some()
    }
    pub fn progress(&self) -> Option<(usize, usize)> {
        self.download.as_ref().map(|d| {
            (
                self.fetch
                    .as_ref()
                    .map_or(d.data.len(), Fetch::received)
                    .min(d.id.size),
                d.id.size,
            )
        })
    }
    pub fn say(&mut self, s: &str, team: bool) -> Result<()> {
        ensure!(
            self.state == State::Online && !s.is_empty() && s.len() <= 255 && !s.contains('\0'),
            "invalid chat message"
        );
        if self.sixup.is_some()
            && !team
            && let Some(line) = s.strip_prefix('/')
        {
            let (name, args) = line.split_once(' ').unwrap_or((line, ""));
            // Only dispatch commands registered by this server. DDNet also
            // supports chat-only aliases and /mc sequences on the legacy path.
            if self.chat.commands.contains_key(name) {
                return self
                    .net
                    .0
                    .as_mut()
                    .context("offline demo")?
                    .command7(name, args);
            }
        }
        self.net
            .send(Message::game(17).int(team.into()).string(s), true)
    }
    /// Send CHAT_WHISPER directly to the target on this connection. Never
    /// fall back to a public chat packet if the recipient is unavailable.
    pub fn whisper(&mut self, target: i32, text: &str) -> Result<()> {
        ensure!(
            self.sixup.is_some() && self.state == State::Online && self.playback.is_none(),
            "whisper requires an online 0.7 connection"
        );
        ensure!(
            !text.trim().is_empty() && text.len() <= 255 && !text.chars().any(char::is_control),
            "invalid whisper"
        );
        let s = self.snapshot().context("missing player list")?;
        ensure!(
            (0..128).contains(&target)
                && s.local_id() != Some(target)
                && s.get(crate::snapshot::PLAYER_INFO, target).is_some()
                && s.get(crate::snapshot::CLIENT_INFO, target).is_some()
                && !s.name(target).trim().is_empty(),
            "invalid whisper target"
        );
        self.net
            .0
            .as_mut()
            .context("offline demo")?
            .whisper7(target, text)
    }
    pub fn vote(&mut self, yes: bool) -> Result<()> {
        if let Some(v) = &mut self.vote
            && v.choice.is_none()
            && v.until > Instant::now()
        {
            self.net
                .send(Message::game(24).int(if yes { 1 } else { -1 }), true)?;
            v.choice = Some(yes);
        }
        Ok(())
    }
    pub fn classic7(&self) -> bool {
        self.sixup.is_some()
            && self.server_info.as_ref().is_some_and(|info| {
                ["dm", "tdm", "ctf", "lms", "lts"]
                    .iter()
                    .any(|mode| info.game_type.eq_ignore_ascii_case(mode))
            })
    }
    pub fn set_spectator(&mut self, enabled: bool) -> Result<()> {
        let join_blue = !enabled
            && self.classic7()
            && self.snapshot().is_some_and(|s| {
                let [red, blue] = s.team_sizes();
                s.round_info().is_some_and(|g| g.teams) && red > blue
            });
        self.set_team(if enabled { -1 } else { i32::from(join_blue) })
    }
    pub fn set_team(&mut self, team: i32) -> Result<()> {
        ensure!((-1..=1).contains(&team), "team -1, 0 or 1");
        self.net.send(Message::game(18).int(team), true)
    }
    pub fn can_follow_flag(&self) -> bool {
        (self.sixup.is_some() || self.playback.is_some())
            && self.snapshot().is_some_and(|s| {
                s.with_flags()
                    && (self.playback.is_some() || s.spectating() || s.spectator_view().is_some())
            })
    }
    pub fn follow_flag(&mut self, flag: crate::snapshot::Flag) -> Result<()> {
        ensure!(
            self.can_follow_flag(),
            "flag view requires a 0.7 CTF spectator"
        );
        self.net
            .0
            .as_mut()
            .context("offline demo")?
            .follow_flag7(flag)
    }
    pub fn follow(&mut self, player: Option<i32>) -> Result<()> {
        ensure!(
            player.is_none_or(|id| (0..128).contains(&id)),
            "invalid player"
        );
        self.net
            .send(Message::game(19).int(player.unwrap_or(-1)), true)
    }
    pub fn emoticon(&mut self, icon: i32) -> Result<()> {
        ensure!((0..16).contains(&icon), "invalid emoticon");
        self.net.send(Message::game(23).int(icon), true)
    }
    pub fn ready_change(&mut self) -> Result<()> {
        ensure!(self.sixup.is_some(), "ready_change requires a 0.7 server");
        self.net.send(Message::game(26), true)
    }
    pub fn kill(&mut self) -> Result<()> {
        self.net.send(Message::game(22), true)
    }
    pub fn update(&mut self, input: &Input) -> Result<()> {
        self.update_input(input, None)
    }
    /// Update the dummy after its primary, sharing only the input timeline.
    /// Acknowledgements, transport and input histories stay independent.
    pub fn update_dummy(&mut self, input: &Input, main: &Client) -> Result<()> {
        ensure!(
            self.is_dummy && !main.is_dummy && self.connection_id == main.connection_id,
            "mismatched dummy connection"
        );
        self.update_input(input, Some(main))
    }
    fn update_input(&mut self, input: &Input, main: Option<&Client>) -> Result<()> {
        if let Some(playback) = &mut self.playback {
            playback.demo.poll_recording(Instant::now())?;
            return self.advance_demo(false);
        }
        for event in self.net.0.as_mut().context("no transport")?.poll()? {
            match event {
                Event::Connected => {
                    self.state = State::Negotiating;
                    let version = Message::system(0)
                        .bytes(CLIENTVER.as_bytes())
                        .bytes(self.connection_id.as_bytes())
                        .int(20040)
                        .string(concat!(
                            "Rivive ",
                            env!("CARGO_PKG_VERSION"),
                            " (DDNet 20.4)"
                        ));
                    self.net.send(version, true)?;
                    self.net.send(
                        Message::system(1)
                            .string("0.6 626fce9a778df4d4")
                            .string(&self.config.password),
                        true,
                    )?;
                }
                Event::ServerInfo(info) => {
                    if info.map == self.map_name {
                        self.server_info = Some(info);
                    }
                }
                Event::Closed(reason) => return Err(RetryReason::closed(&reason)),
                Event::Message { vital, data } => {
                    // Both protocols use the same extended system message header.
                    if vital && self.handle_transition(&data)? {
                        // Remaining events belong to the previous socket.
                        return Ok(());
                    }
                    let messages = if let Some(session) = &mut self.sixup {
                        if data.first() == Some(&9) {
                            if vital && let Ok(info) = crate::seven::info(Reader(&data[1..])) {
                                self.server_info = Some(info);
                            }
                            continue;
                        }
                        let mut demo_event = None;
                        let messages = session.incoming(&data, vital, &mut demo_event)?;
                        if let Some(event) = demo_event {
                            // Native demo snapshots already contain the complete roster.
                            // Keep visible joins/leaves even when a slot is reused.
                            self.record_wire(&event.0);
                        } else if data.first().is_some_and(|tag| tag & 1 == 0)
                            && !(data.first() == Some(&0)
                                && data[1..].starts_with(PREINPUT.as_bytes()))
                        {
                            self.record_wire(&data);
                        }
                        messages
                    } else {
                        [Some(Message(data)), None]
                    };
                    for Message(data) in messages.into_iter().flatten() {
                        self.message(vital, Reader(&data))?;
                        if data.first().is_some_and(|tag| tag & 1 == 0)
                            && !(data.first() == Some(&0)
                                && data[1..].starts_with(PREINPUT.as_bytes()))
                        {
                            self.record_message(&data);
                        }
                    }
                }
            }
        }
        if let Some(result) = self.fetch.as_mut().and_then(Fetch::poll) {
            self.fetch = None;
            if let Ok(bytes) = result
                && self.download.as_ref().is_some_and(|d| d.valid(&bytes))
            {
                let download = self.download.take().unwrap();
                self.finish_map(bytes, download.sha)?;
            } else {
                self.net.send(Message::system(19).int(0), true)?;
            }
        }
        let now = Instant::now();
        self.expire_events();
        if self.state == State::AwaitingSnapshot {
            ensure!(
                self.entered.elapsed() < Duration::from_secs(20),
                "no initial snapshot"
            );
        }
        if self.state == State::Online {
            self.probe_server(now)?;
            self.flush_profile(now)?;
            if self.received.elapsed() >= Duration::from_secs(20) {
                return Err(anyhow::anyhow!("server stopped sending snapshots")
                    .context(RetryReason::Timeout));
            }
            if self.received.elapsed() > Duration::from_secs(1) {
                self.ack = -1;
            }
        }
        if self.state == State::Online {
            let frame = self.snapshot().context("missing frame")?.tick;
            let next = if let Some(primary) =
                main.filter(|p| p.state == State::Online && p.map_generation == self.map_generation)
            {
                self.predicted_time
                    .follow(&primary.predicted_time, now, frame)
            } else {
                self.predicted_time.advance(now, frame)
            };
            if let Some(tick) = next {
                self.prediction.take();
                self.inputs.push_back((tick, *input));
                if self.inputs.len() > 64 {
                    self.inputs.pop_front();
                }
                let mut wire = *input;
                wire.show_hook &= self.any_player_flag;
                self.net.send(wire.pack(self.ack, tick), false)?;
            }
        }
        Ok(())
    }
    fn expire_events(&mut self) {
        let now = self.game_now();
        // Decoded PCM is limited to 8 Mi stereo frames at 24 kHz.
        while self
            .map_sounds
            .front()
            .is_some_and(|(_, start, _)| now.saturating_duration_since(*start).as_secs() >= 350)
        {
            self.map_sounds.pop_front();
        }
        while self
            .effects
            .front()
            .is_some_and(|e| now.saturating_duration_since(e.start).as_millis() >= 1500)
        {
            self.effects.pop_front();
        }
        self.emoticons
            .retain(|_, (_, t)| now.saturating_duration_since(*t).as_secs() < 2);
        if self.vote.as_ref().is_some_and(|v| v.until <= now) {
            self.vote = None;
        }
        if self
            .broadcast
            .as_ref()
            .is_some_and(|(_, until)| *until <= now)
        {
            self.broadcast = None;
        }
    }
    fn cache_path(&self, sha: Option<[u8; 32]>) -> Option<PathBuf> {
        Some(
            self.config
                .cache
                .as_ref()?
                .join(format!("{}.map", download::digest_hex(&sha?))),
        )
    }
    fn finish_map(&mut self, data: Vec<u8>, save: Option<[u8; 32]>) -> Result<()> {
        self.map = Some(Arc::new(
            Map::read(&data).context("could not load game layer")?,
        ));
        if let Some(path) = self.cache_path(save)
            && let Err(err) = download::store(&path, &data)
        {
            eprintln!("Map cache unavailable: {err}");
        }
        self.raw_map = Some(data.into());
        if self.config.visuals {
            self.map_data.clone_from(&self.raw_map);
        }
        self.state = State::Ready;
        self.net.send(Message::system(14), true)
    }
    /// Race timer for the disconnect and quit confirmations. Round age is
    /// unrelated on servers without the RACETIME flag.
    pub fn current_race_seconds(&self) -> u32 {
        if self.playback.is_some() || self.state != State::Online {
            return 0;
        }
        self.race_start_tick
            .zip(self.snapshot())
            .map_or(0, |(start, s)| {
                s.tick.saturating_sub(start).max(0) as u32 / 50
            })
    }
    pub fn map_generation(&self) -> u64 {
        self.map_generation
    }
    pub fn forget_partner_input(&mut self) {
        if self.preinputs.forget_partner() {
            self.prediction.take();
        }
    }
    /// Mirror local inputs before the server can relay them to our other tee.
    pub fn share_partner_input(&mut self, other: &Client) {
        if self.connection_id != other.connection_id
            || self.is_dummy == other.is_dummy
            || self.map_generation != other.map_generation
            || self.state != State::Online
            || other.state != State::Online
            || !self.config.prediction_options.dummy()
        {
            self.forget_partner_input();
            return;
        }
        let valid = self
            .snapshot()
            .zip(other.snapshot())
            .and_then(|(s, other)| {
                let id = other.local_id()?;
                let local = s.local_id()?;
                if local == id
                    || s.extended_get(crate::snapshot::DDNET_PLAYER, id)
                        .and_then(|flags| flags.first())
                        .is_some_and(|flags| flags & 2 != 0)
                {
                    return None;
                }
                s.get(crate::snapshot::CHARACTER, id)?;
                Some((s.tick, id))
            });
        let Some((tick, id)) = valid else {
            self.forget_partner_input();
            return;
        };
        if self.preinputs.share(tick, id, &other.inputs) {
            self.prediction.take();
        }
    }
    /// Both UDP streams can receive MapChange in either order. The dummy
    /// stays connected while the primary verifies the new map.
    pub fn sync_dummy_map(&mut self, primary: &Client) -> Result<()> {
        ensure!(
            self.is_dummy
                && !primary.is_dummy
                && primary.connection_id == self.connection_id
                && primary.peer == self.peer,
            "unrelated client"
        );
        if self.state != State::WaitingForMap {
            return Ok(());
        }
        ensure!(
            self.entered.elapsed() < Duration::from_secs(90),
            "dummy map wait timed out"
        );
        if primary.map_generation != self.map_generation || primary.map.is_none() {
            return Ok(());
        }
        ensure!(
            primary.map_key.is_some() && self.map_key == primary.map_key,
            "dummy map mismatch"
        );
        self.map.clone_from(&primary.map);
        self.raw_map.clone_from(&primary.raw_map);
        self.state = State::Ready;
        self.net.send(Message::system(14), true)
    }
    fn change_map(&mut self, id: MapId) -> Result<()> {
        self.last_view = None;
        self.server_info = None;
        self.map_name = id.name.clone();
        let sha = self
            .details
            .take()
            .filter(|(expected, _)| expected == &id)
            .map(|(_, hash)| hash);
        // A dummy must never load a second world behind the active renderer.
        // Match every piece of map metadata before acknowledging the shared map.
        if self.is_dummy && self.state == State::Negotiating {
            ensure!(
                self.map.is_some() && self.map_key.as_ref() == Some(&(id, sha)),
                "dummy map mismatch"
            );

            self.state = State::Ready;
            return self.net.send(Message::system(14), true);
        }
        let result = self.automatic.finish(self.config.auto_demo_max);
        self.automatic = Default::default();
        self.auto_result(result);
        if std::mem::take(&mut self.reload_pending) {
            self.transition = Some(ServerTransition::MapReload);
        }
        self.map_generation = self.map_generation.wrapping_add(1);
        self.race_start_tick = None;
        self.map_key = Some((id.clone(), sha));
        if self.recording() {
            let result = self.stop_recording();
            self.record_result(result);
        }
        self.map = None;
        self.raw_map = None;
        self.stats = Default::default();
        self.ghost = Default::default();
        self.race_rec = Default::default();
        self.replay = Default::default();
        self.map_data = None;
        self.fetch = None;
        self.sounds.clear();
        self.clear_effects();
        self.weapon_feedback = Default::default();
        self.inventory = Default::default();
        self.emoticons.clear();
        self.chat.clear_slots();
        self.corrections.fill_with(Default::default);
        self.history = History::default();
        self.previous_world.take();
        self.inputs.clear();
        self.preinputs = PreInputs::default();
        self.preinputs_received = 0;
        self.post_frames = 0;
        self.prediction.take();
        self.teams.fill(0);
        self.profile_unlock = 0;
        self.reset_map_info();
        self.race = Race::default();
        self.motd.clear();
        self.server_text.clear();
        self.tuning = Tuning::default();
        self.predicted_time = Default::default();
        self.vote = None;
        self.alert = None;
        self.broadcast = None;
        self.ack = -1;

        self.download = None;
        if self.is_dummy {
            self.state = State::WaitingForMap;
            self.entered = Instant::now();
            return Ok(());
        }
        let download = Download {
            id,
            sha,
            next: 0,
            data: Vec::new(),
        };
        let local = self
            .config
            .map_files(&download.id.name, self.sixup.is_some());
        for path in local.chain(self.cache_path(sha)) {
            if path
                .metadata()
                .is_ok_and(|m| m.is_file() && m.len() == download.id.size as u64)
                && let Ok(data) = fs::read(path)
                && download.valid(&data)
            {
                return self.finish_map(data, None);
            }
        }
        if self.config.https
            && let Some(hash) = sha
        {
            self.fetch = Fetch::start(
                &download.id.name,
                &hash,
                download.id.size,
                &self.config.map_download,
            )
            .ok();
        }
        self.download = Some(download);
        self.state = State::Downloading;
        if self.fetch.is_some() {
            return Ok(());
        }
        self.net.send(Message::system(19).int(0), true)
    }
    // Keep map indices separate from the built-in sound sets. The renderer
    // uses the game clock to find the sample offset, including after a pause.
    fn map_sound(&mut self, event: SoundEvent) {
        if !self.config.visuals || !(0..64).contains(&event.id) {
            return;
        }
        if self.map_sounds.len() >= 24 {
            self.map_sounds.pop_front();
        }
        self.map_sound_serial = self.map_sound_serial.wrapping_add(1);
        self.map_sounds
            .push_back((self.map_sound_serial, self.event_time(), event));
    }
    pub fn map_sounds(&self) -> impl Iterator<Item = (usize, f64, SoundEvent)> + '_ {
        let now = self.game_now();
        self.map_sounds.iter().map(move |&(serial, start, event)| {
            (
                serial,
                now.saturating_duration_since(start).as_secs_f64(),
                event,
            )
        })
    }
    pub fn stop_map_sounds(&mut self) {
        self.map_sounds.clear();
    }
    pub fn set_network_log(&mut self, log: Option<crate::NetworkLog>) {
        if let Some(net) = &mut self.net.0 {
            net.set_network_log(log);
        }
    }
    fn sound(&mut self, event: SoundEvent) {
        if self.config.visuals && self.sounds.len() < 64 {
            self.sounds.push_back(event);
        }
    }
    fn accept_frame(&mut self) {
        self.previous_world.take();
        let previous = self.prediction.take();
        let frame = self.history.latest().unwrap();
        self.ack = frame.tick;
        if self.playback.is_none()
            && !frame.spectating()
            && frame.spectator_view().is_none()
            && let Some(id) = frame.local_id()
            && frame.get(crate::snapshot::CHARACTER, id).is_some()
            && self
                .history
                .previous()
                .is_some_and(|s| s.get(crate::snapshot::CHARACTER, id).is_some())
            && let Some(g) = frame.get(6, 0)
        {
            self.race_start_tick = g[3]
                .checked_neg()
                .filter(|&start| g[1] & 8 != 0 && start >= 0);
        }
        let mut options = self.config.prediction_options;
        if let Some(map) = self.map.as_ref() {
            options.weapons = self.config.predict_weapons;
            self.preinputs.confirm_contacts(
                &self.history,
                map,
                &self.tuning,
                &self.teams,
                &self.inputs,
                options,
            );
            self.preinputs.observe_lights(frame, map);
        }
        self.preinputs.advance(frame, previous.as_ref());
        self.stats.update(frame);
        self.chat.retain_players(frame);
        self.received = Instant::now();
        if self.config.visuals {
            let s = self.snapshot().unwrap();
            let events: Vec<_> = s
                .objects(18)
                .map(|(_, obj)| SoundEvent::global(obj[2]))
                .chain(s.objects(19).map(|(_, obj)| SoundEvent {
                    id: obj[2],
                    position: Some([obj[0], obj[1]]),
                }))
                .take(32)
                .collect();
            let tick = s.tick;
            let map_events: Vec<_> = s
                .extended(crate::snapshot::MAP_SOUND_WORLD)
                .filter_map(|(_, v)| {
                    let &[x, y, id, ..] = v else { return None };
                    Some(SoundEvent {
                        id,
                        position: Some([x, y]),
                    })
                })
                .take(24)
                .collect();
            for event in map_events {
                self.map_sound(event);
            }
            self.snapshot_effects(&events);
            for sound in events {
                if let Some(pos) = sound.position
                    && self.weapon_feedback.confirmed(
                        tick,
                        pos.map(|x| x as f32),
                        Some(sound.id),
                        None,
                    )
                {
                    continue;
                }
                self.sound(sound);
            }
        }
        self.snapshots += 1;
        self.state = State::Online;
    }
    fn message(&mut self, vital: bool, mut r: Reader<'_>) -> Result<()> {
        let header = r.int()?;
        let id = header >> 1;
        if header & 1 == 0 {
            match id {
                0 if r.0.starts_with(events::MAP_SOUND_GLOBAL.as_bytes()) => {
                    self.game_event(id, r)?
                }
                0 if r.0.starts_with(PREINPUT.as_bytes()) => {
                    if self.config.preinput
                        && let Some(s) = self.history.latest()
                        && self
                            .preinputs
                            .receive(Reader(&r.0[16..]), s)
                            .unwrap_or(false)
                    {
                        self.preinputs_received += 1;
                        self.prediction.take();
                    }
                }
                2 => {
                    let text = r.string()?;
                    self.push_server_text(ServerText::Broadcast(text.to_owned()));
                    self.broadcast = (!text.is_empty())
                        .then(|| (text.into(), self.event_time() + Duration::from_secs(10)));
                }
                15 if vital => {
                    let now = self.event_time();
                    self.vote = Vote::parse(r, now)?;
                    if self.rcon.authenticated
                        && self.playback.is_none()
                        && let Some(vote) = &self.vote
                    {
                        let message = if vote.reason.is_empty() {
                            vote.description.clone()
                        } else {
                            format!("{} ({})", vote.description, vote.reason)
                        };
                        self.rcon.latest_vote = Some((now, message));
                    }
                }
                16 if vital => {
                    if let Some(v) = &mut self.vote {
                        v.yes = r.size(128)?;
                        v.no = r.size(128)?;
                        r.size(128)?;
                        v.total = r.size(128)?;
                    }
                }
                9 if vital => self.inventory.pickup(r.int()?),
                10 => {
                    let id = r.int()?;
                    let icon = r.int()?;
                    if (0..128).contains(&id) && (0..16).contains(&icon) {
                        self.emoticons.insert(id, (icon, self.event_time()));
                    }
                }
                5 => self.sound(SoundEvent::global(r.int()?)),
                6 if vital => {
                    self.tuning = Tuning::parse(r)?;
                    self.prediction.take();
                }
                crate::seven::CHECKPOINT
                    if vital
                        && (self.sixup.is_some()
                            || self
                                .playback
                                .as_ref()
                                .is_some_and(|p| p.demo.net_version.starts_with("0.7"))) =>
                {
                    self.race.split = Some(Split {
                        time: None,
                        difference: i64::from(r.int()?),
                        finish: false,
                        received: self.event_time(),
                    });
                }
                0 | 1 | 4 | 11..=14 | 27 | 28 | 30 if vital => self.game_event(id, r)?,
                8 if vital && self.state == State::Entering => {
                    self.state = State::AwaitingSnapshot;
                    self.entered = Instant::now();
                    self.net.send(Message::system(15), true)?;
                }
                3 => self.chat_message(r)?,
                _ => {}
            }
            return Ok(());
        }
        match id {
            0 => match Uuid::from_slice(r.take(16)?)? {
                extensions::WHAT_IS if self.playback.is_none() => {
                    if let Some(reply) = extensions::answer(r.0) {
                        self.net.send(reply, true)?;
                    }
                }
                extensions::CHECKSUM_REQUEST if self.playback.is_none() => {
                    if let Some(reply) = extensions::checksum_reply(r.0) {
                        self.net.send(reply, true)?;
                    }
                }
                RCON_TYPE if vital => {
                    self.rcon.username_required = r.int()? & 1 != 0;
                }
                CAPABILITIES if vital => {
                    let version = r.int()?;
                    let flags = r.int()?;
                    self.probes.extended = version >= 3 && flags & (1 << 3) != 0;
                    self.any_player_flag = version >= 2 && flags & 4 != 0;
                    self.supports_timeout = version >= 1 && flags & 2 != 0;
                    self.sync_weapon_input = version >= 5 && flags & (1 << 5) != 0;
                    self.allow_dummy = version < 4 || flags & (1 << 4) != 0;
                }
                MAP_DETAILS if vital => {
                    let name = r.string()?;
                    let sha = r.take(32)?.try_into()?;
                    self.details = Some((MapId::parse(name, &mut r)?, sha));
                }
                PING => self.net.send(
                    Message::system(0).bytes(PONG.as_bytes()).bytes(r.take(16)?),
                    vital,
                )?,
                PONG if r.0.len() == 16 => self
                    .probes
                    .pong(Uuid::from_slice(r.take(16)?)?, Instant::now()),
                kind if vital && !self.is_dummy => self.rcon.group(kind, r)?,
                _ => {}
            },
            29 | 30 if vital && self.sixup.is_some() && !self.is_dummy => {
                self.rcon.map_entry7(id == 29, r);
            }
            2 if vital => {
                let name = r.string()?;
                let id = MapId::parse(name, &mut r)?;
                if let Some(session) = &mut self.sixup {
                    session.map_change(&mut r)?;
                    if r.0.len() >= 32 {
                        let digest = r.take(32)?.try_into()?;
                        if digest != [0; 32] {
                            self.details = Some((id.clone(), digest));
                        }
                    }
                }
                self.change_map(id)?;
            }
            3 if vital && self.state == State::Downloading && self.fetch.is_none() => {
                let d = self.download.as_mut().context("unrequested download")?;
                let (complete, request) = if let Some(session) = &self.sixup {
                    let len = session.chunk.min(d.id.size - d.data.len());
                    ensure!(len > 0 && r.0.len() == len, "invalid 0.7 map chunk length");
                    d.data.extend_from_slice(r.0);
                    d.next += 1;
                    (d.data.len() == d.id.size, d.next % session.window == 0)
                } else {
                    (d.append(r)?, true)
                };
                if complete {
                    let d = self.download.take().unwrap();
                    ensure!(d.valid(&d.data), "map checksum mismatch");
                    self.finish_map(d.data, d.sha)?;
                } else if request {
                    self.net.send(Message::system(19).int(d.next), true)?;
                }
            }
            4 if vital && self.state == State::Ready => {
                self.state = State::Entering;
                self.net.send(self.config.profile_message(20), true)?;
                self.pending_profile = None;
            }
            5..=7 if matches!(self.state, State::AwaitingSnapshot | State::Online) => {
                let result = if let Some(session) = &mut self.sixup {
                    session.receive(&mut self.history, id, r)
                } else {
                    self.history.receive(id, r)
                };
                match result {
                    Ok(true) => {
                        self.accept_frame();
                        self.record_snapshot();
                        self.ghost_frame();
                        self.post_connect()?;
                    }
                    Ok(false) => {}
                    Err(e) => {
                        self.ack = -1;
                        self.resyncs += 1;
                        if self.resyncs == 1 {
                            eprintln!("Snapshot rejected: {e}");
                        }
                    }
                }
            }
            9 if self.state == State::Online => {
                let tick = r.int()?;
                let remaining = r.int()?;
                let margin = self.prediction_margin();
                self.predicted_time
                    .feedback(Instant::now(), tick, remaining, margin);
            }
            10 | 11 | 25 | 26 if vital => self.rcon.receive(id, r)?,
            22 => self.net.send(Message::system(23), vital)?,
            23 if r.0.is_empty() => self.probes.legacy_reply(Instant::now()),
            _ => {}
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "linux")]
    #[test]
    #[ignore = "requires DDNET_SERVER and loopback sockets"]
    fn stalled_https_mirror_retries_udp_on_original_server() -> Result<()> {
        let (server, addr) = crate::test_server::start()?;
        let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
        listener.set_nonblocking(true)?;
        let cache = server.1.join("mirror-cache");
        let mut config = Config {
            maps: None,
            cache: Some(cache.clone()),
            https: true,
            ..Default::default()
        };
        config
            .map_download
            .set_base(&format!("https://{}", listener.local_addr()?))?;
        config.map_download.connect_ms = 350;
        // Only the test bypasses connect()'s restriction on fetching LAN maps.
        let mut client = Client::new(addr, config, true)?;
        let start = Instant::now();
        let mut stalled = None;
        let mut https = false;
        let mut udp = false;
        while client.snapshots < 3 {
            ensure!(
                start.elapsed() < Duration::from_secs(12),
                "stuck in {:?}",
                client.state()
            );
            client.update(&Input::default())?;
            if stalled.is_none()
                && let Ok((socket, _)) = listener.accept()
            {
                // Leave the TLS handshake unanswered until the client switches transport.
                stalled = Some(socket);
            }
            if client.state() == State::Downloading {
                https |= client.map_download_https();
                udp |= https && !client.map_download_https();
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        ensure!(stalled.is_some() && https && udp, "expected HTTPS then UDP");
        assert_eq!(client.map_name, "Tutorial");
        let cached = std::fs::read_dir(cache)?.collect::<std::io::Result<Vec<_>>>()?;
        assert_eq!(cached.len(), 1);
        assert_eq!(
            std::fs::read(cached[0].path())?,
            client.raw_map.as_deref().unwrap()
        );
        Ok(())
    }

    #[test]
    fn disabling_dummy_prediction_drops_only_shared_input() -> Result<()> {
        let socket = std::net::UdpSocket::bind("127.0.0.1:0")?;
        let mut c = Client::connect(socket.local_addr()?, Config::default())?;
        let mut opts = c.prediction_options();
        let input = Input {
            hook: true,
            direction: 1,
            ..Default::default()
        };
        let shared = VecDeque::from([(100, input), (101, input)]);
        c.inputs.push_back((101, input));
        assert!(c.preinputs.share(100, 7, &shared));
        assert!(c.preinputs.get(101, 7).unwrap().hook);
        assert!(c.preinputs.previous_input(7).is_some());
        opts.set("cl_predict_dummy", 0)?;
        c.set_prediction_options(opts);
        assert!(c.preinputs.get(101, 7).is_none());
        assert!(c.preinputs.previous_input(7).is_none());
        assert!(c.inputs[0].1.hook);
        assert_eq!(c.inputs[0].1.direction, 1);
        opts.set("cl_predict_dummy", 1)?;
        c.set_prediction_options(opts);
        assert!(c.preinputs.get(101, 7).is_none());
        Ok(())
    }

    #[test]
    fn server_text_orders_messages_and_preserves_latest_for_hud() -> Result<()> {
        let socket = std::net::UdpSocket::bind("127.0.0.1:0")?;
        let mut c = Client::connect(socket.local_addr()?, Config::default())?;
        for (id, line) in [(1, "hello\\nмир"), (2, "one"), (2, "two")] {
            c.message(true, Reader(&Message::game(id).string(line).0))?;
        }
        assert_eq!(c.motd, "hello\nмир");
        assert_eq!(c.broadcast.as_ref().unwrap().0, "two");
        assert_eq!(
            c.drain_server_text().collect::<Vec<_>>(),
            [
                ServerText::Welcome("hello\nмир".into()),
                ServerText::Broadcast("one".into()),
                ServerText::Broadcast("two".into())
            ]
        );
        assert!(c.drain_server_text().next().is_none());
        for i in 0..80 {
            c.message(true, Reader(&Message::game(2).string(&i.to_string()).0))?;
        }
        assert_eq!(c.drain_server_text().count(), 64);
        c.message(true, Reader(&Message::game(2).string("").0))?;
        assert!(c.broadcast.is_none());
        Ok(())
    }
    #[test]
    fn dummy_names_fit_protocol() {
        assert_eq!(dummy_name("Player"), "Player (2)");
        assert_eq!(dummy_name("Кирилл"), "Кирил (2)");
        assert_eq!(dummy_name("0123456789👾"), "0123456789 (2)");
        assert_eq!(dummy_name("abcdefghijklmno").len(), 15);
    }
    #[test]
    fn respect_dummy_capabilities_and_map_identity() -> Result<()> {
        let socket = std::net::UdpSocket::bind("127.0.0.1:0")?;
        let mut main = Client::connect(socket.local_addr()?, Config::default())?;
        assert!(main.connect_dummy().is_err());
        main.state = State::Online;
        for (ver, flags, allowed) in [(3, 0, true), (4, 15, false), (5, 16, true)] {
            let msg = Message::system(0)
                .bytes(CAPABILITIES.as_bytes())
                .int(ver)
                .int(flags);
            main.message(true, Reader(&msg.0))?;
            assert_eq!(main.dummy_allowed(), allowed);
            if !allowed {
                assert!(main.connect_dummy().is_err());
            }
        }
        let id = MapId {
            name: "Tutorial".into(),
            crc: 42,
            size: 700,
        };
        main.map = Some(Arc::new(Map::default()));
        main.map_key = Some((id.clone(), Some([42; 32])));
        let mut dummy = main.connect_dummy()?;
        assert_eq!(dummy.connection_id, main.connection_id);
        assert!(dummy.connect_dummy().is_err());
        dummy.state = State::Negotiating;
        dummy.details = Some((id.clone(), [43; 32]));
        assert!(dummy.change_map(id).is_err());
        Ok(())
    }
    #[test]
    fn verify_map_metadata_and_chunks() {
        let bytes = b"test";
        let id = MapId {
            name: "dm1".into(),
            crc: crc32fast::hash(bytes) as i32,
            size: 4,
        };
        let mut d = Download {
            id,
            sha: Some(Sha256::digest(bytes).into()),
            next: 0,
            data: Vec::new(),
        };
        assert!(d.valid(bytes));
        assert!(!d.valid(b"bad!"));
        let part = |index| {
            Message::default()
                .int(index)
                .int(crc32fast::hash(bytes) as i32)
                .int(index)
                .int(2)
                .bytes(if index == 0 { b"te" } else { b"st" })
                .0
        };
        assert!(d.append(Reader(&part(1))).is_err());
        assert!(!d.append(Reader(&part(0))).unwrap());
        assert!(d.append(Reader(&part(1))).unwrap());
        assert!(d.valid(&d.data));
        d.sha = Some([0; 32]);
        assert!(!d.valid(bytes));
        for n in ["../path", "a/b", "a\\b", "", ".."] {
            assert!(MapId::parse(n, &mut Reader(&[0, 1])).is_err());
        }
    }
    #[test]
    fn fire_counter_and_layout() {
        let mut input = Input {
            scoreboard: true,
            ..Default::default()
        };
        input.set_fire(true);
        input.set_fire(true);
        input.set_fire(false);
        let packed = input.pack(-1, 37);
        let mut r = Reader(&packed.0);
        for value in [33, -1, 37, 40, 0, 0, -1, 0, 2, 0, 9, 0, 0, 0] {
            assert_eq!(r.int().unwrap(), value);
        }
        assert!(r.0.is_empty());
    }
    #[test]
    fn vote_timeout_and_clear() {
        let m = Message::default().int(30).string("Restart").string("test");
        let v = Vote::parse(Reader(&m.0), Instant::now()).unwrap().unwrap();
        assert_eq!(v.description, "Restart");
        assert!(v.until > Instant::now());
        assert!(
            Vote::parse(Reader(&[0, 0, 0]), Instant::now())
                .unwrap()
                .is_none()
        );
    }
}
