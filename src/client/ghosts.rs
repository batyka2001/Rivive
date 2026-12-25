use super::*;
use crate::{
    ghost::{Ghost, GhostPose, MAX_FRAMES},
    physics::Body,
    snapshot::{CHARACTER, DDNET_CHARACTER},
};
use std::path::{Path, PathBuf};

struct Active {
    data: Arc<Ghost>,
    path: Option<PathBuf>,
}
const MAX_ACTIVE: usize = 256;
// The primary slot can be replaced by a new personal best mid-race.
// Budget the additional loaded paths independently of that slot.
const MAX_EXTRA_FRAMES: usize = 4_000_000;

#[derive(Default)]
pub(super) struct Tracker {
    loaded: Option<Active>,
    extra: Vec<Active>,
    best: Option<(String, i32)>,
    current: Option<Ghost>,
    manual: bool,
    completed: Option<(Arc<Ghost>, bool)>,
    playing: Option<i32>,
    start: race_demo::StartLine,
    hash: std::cell::OnceCell<[u8; 32]>,
}
impl Tracker {
    pub fn reset_run(&mut self) {
        self.current = None;
        self.manual = false;
        self.playing = None;
        self.start = Default::default();
    }
    pub fn finish(&mut self, time_ms: i32) {
        if self.manual || time_ms <= 0 {
            return;
        }
        self.playing = None;
        if let Some(mut g) = self.current.take()
            && !g.is_empty()
        {
            g.time_ms = time_ms;
            let best = self
                .best
                .as_ref()
                .is_none_or(|(owner, time)| *owner != g.owner || g.time_ms < *time);
            let g = Arc::new(g);
            if best {
                self.best = Some((g.owner.clone(), g.time_ms));
                self.loaded = Some(Active {
                    data: g.clone(),
                    path: None,
                });
            }
            self.completed = Some((g, best));
        }
    }
}

impl Client {
    pub fn set_ghost_options(&mut self, strict_map: bool, server_control: bool) {
        self.config.ghost_strict_map = strict_map;
        self.config.ghost_server_control = server_control;
    }
    pub fn set_ghosts(&mut self, enabled: bool) {
        self.config.ghosts = enabled;
        if !enabled {
            self.ghost.reset_run();
        }
    }
    pub fn ghost_recording(&self) -> bool {
        self.ghost.current.is_some()
    }
    pub fn ghost_record(&mut self) -> Result<()> {
        ensure!(
            self.playback.is_none() && self.config.ghosts,
            "enable ghosts in game"
        );
        ensure!(!self.ghost.manual, "already recording");
        let s = self.snapshot().context("not online")?;
        let id = s.local_id().context("no player")?;
        ensure!(s.get(CHARACTER, id).is_some(), "no character");
        self.ghost.current = Some(Ghost::begin(
            s,
            id,
            &self.map_name,
            self.ghost_hash()?,
            s.tick,
        )?);
        self.ghost.manual = true;
        self.ghost_frame();
        Ok(())
    }
    pub fn ghost_stop(&mut self, path: &Path) -> Result<()> {
        ensure!(self.ghost.manual, "no manual ghost recording");
        let g = self.ghost.current.as_mut().context("recording stopped")?;
        let end = g.frames.last().context("no ghost frames")?[11];
        g.time_ms = end.saturating_sub(g.start).saturating_mul(20);
        ensure!(g.time_ms > 0, "recording too short");
        g.save(path)?;
        self.ghost.loaded = self.ghost.current.take().map(|g| Active {
            data: Arc::new(g),
            path: Some(path.to_owned()),
        });
        self.ghost.manual = false;
        self.ghost.playing = None;
        Ok(())
    }
    fn ghost_hash(&self) -> Result<[u8; 32]> {
        let map = self.raw_map.as_deref().context("no map")?;
        Ok(*self.ghost.hash.get_or_init(|| Sha256::digest(map).into()))
    }
    pub fn ghost_key(&self) -> Result<String> {
        let mut hash = Sha256::new();
        hash.update(self.ghost_hash()?);
        hash.update(self.config.name.as_bytes());
        Ok(download::digest_hex(&hash.finalize().into()))
    }
    pub fn ghost_map_identity(&self) -> Result<([u8; 32], u32)> {
        Ok((
            self.ghost_hash()?,
            crc32fast::hash(self.raw_map.as_deref().context("missing map")?),
        ))
    }
    fn check_ghost(&self, g: &Ghost, strict: bool) -> Result<()> {
        ensure!(g.map == self.map_name, "ghost belongs to a different map");
        if !strict {
            return Ok(());
        }
        let matches = if let Some(sha) = g.sha {
            sha == self.ghost_hash()?
        } else {
            crc32fast::hash(self.raw_map.as_deref().context("no map")?) == g.crc
        };
        ensure!(matches, "ghost map version mismatch");
        Ok(())
    }
    pub fn load_ghost(&mut self, path: &Path) -> Result<()> {
        let g = Ghost::open(path)?;
        self.check_ghost(&g, self.config.ghost_strict_map)?;
        self.unload_ghost();
        self.ghost.loaded = Some(Active {
            data: Arc::new(g),
            path: Some(path.to_owned()),
        });
        Ok(())
    }
    pub fn load_best_ghost(&mut self, path: &Path) -> Result<()> {
        let g = Ghost::open(path)?;
        self.check_ghost(&g, true)?;
        ensure!(g.owner == self.config.name, "wrong ghost owner");
        self.ghost.best = Some((g.owner.clone(), g.time_ms));
        self.ghost.loaded = Some(Active {
            data: Arc::new(g),
            path: Some(path.to_owned()),
        });
        Ok(())
    }
    pub fn saved_best_ghost(&mut self, g: &Ghost, path: &Path) {
        if let Some(active) = &mut self.ghost.loaded
            && std::ptr::eq(g, active.data.as_ref())
        {
            active.path = Some(path.to_owned());
        }
    }
    pub fn add_ghost(&mut self, path: &Path, g: Ghost) -> Result<()> {
        self.check_ghost(&g, self.config.ghost_strict_map)?;
        ensure!(
            !self.active_ghosts().any(|(p, _)| p == Some(path)),
            "ghost already loaded"
        );
        let frames: usize = self.ghost.extra.iter().map(|a| a.data.len()).sum();
        ensure!(
            self.ghost.extra.len() < MAX_ACTIVE - 1 && frames + g.len() <= MAX_EXTRA_FRAMES,
            "active ghost limit reached"
        );
        self.ghost.extra.push(Active {
            data: Arc::new(g),
            path: Some(path.to_owned()),
        });
        Ok(())
    }
    pub fn active_ghosts(&self) -> impl Iterator<Item = (Option<&Path>, &Ghost)> {
        self.ghost
            .loaded
            .iter()
            .chain(&self.ghost.extra)
            .map(|a| (a.path.as_deref(), a.data.as_ref()))
    }
    pub fn remove_ghost(&mut self, index: usize) -> Result<()> {
        let primary = usize::from(self.ghost.loaded.is_some());
        if index < primary {
            self.ghost.loaded = None;
        } else {
            ensure!(index - primary < self.ghost.extra.len(), "no such ghost");
            self.ghost.extra.remove(index - primary);
        }
        if self.active_ghosts().next().is_none() {
            self.ghost.playing = None;
        }
        Ok(())
    }
    pub fn unload_ghost(&mut self) {
        self.ghost.loaded = None;
        self.ghost.extra.clear();
        self.ghost.playing = None;
    }
    pub fn play_ghost(&mut self) -> Result<()> {
        ensure!(
            self.config.ghosts && self.active_ghosts().next().is_some(),
            "no active ghost"
        );
        self.ghost.playing = Some(self.snapshot().context("not online")?.tick);
        Ok(())
    }
    pub fn take_finished_ghost(&mut self) -> Option<Arc<Ghost>> {
        self.take_finished_run(true)
    }
    /// Non-record runs can be archived without replacing the active best ghost.
    pub fn take_finished_run(&mut self, only_best: bool) -> Option<Arc<Ghost>> {
        self.ghost
            .completed
            .take()
            .and_then(|(g, best)| (!only_best || best).then_some(g))
    }
    pub fn ghost_pose(&self) -> Option<(&Ghost, GhostPose)> {
        self.ghost_poses(f64::from(self.snapshot()?.tick)).next()
    }
    pub fn ghost_poses(&self, tick: f64) -> impl Iterator<Item = (&Ghost, GhostPose)> {
        let elapsed = self.ghost.playing.map(|start| tick - f64::from(start));
        self.active_ghosts()
            .filter_map(move |(_, g)| Some((g, g.pose_at(elapsed?)?)))
    }
    pub(super) fn ghost_frame(&mut self) {
        if !self.config.ghosts || self.playback.is_some() || self.is_dummy {
            return;
        }
        let Some(s) = self.history.latest() else {
            return;
        };
        let Some((id, c)) = s
            .local_id()
            .and_then(|id| s.get(CHARACTER, id).map(|c| (id, c)))
        else {
            self.ghost.reset_run();
            return;
        };
        let Some(map) = self.map.as_deref() else {
            return;
        };
        let mut body = Body::read(c);
        body.reckon(s.tick, c[0], map, &self.tuning);
        let pose = body.pose();
        let [x, y] = pose.position;
        if !self.ghost.manual {
            let server = s
                .get(6, 0)
                .filter(|g| self.config.ghost_server_control && g[1] & 8 != 0)
                .and_then(|g| g[3].checked_neg());
            let start = self.ghost.start.detect(map, [x, y], s.tick, server);
            if let Some(start) = start
                && let Ok(sha) = self.ghost_hash()
            {
                self.ghost.current = Ghost::begin(s, id, &self.map_name, sha, start).ok();
                self.ghost.playing = Some(start);
            }
        }
        let Some(g) = self.ghost.current.as_mut() else {
            return;
        };
        if g.len() >= MAX_FRAMES {
            self.ghost.reset_run();
            self.recording_error = Some("Ghost frame limit reached".into());
            return;
        }
        let [hx, hy] = pose
            .hook
            .map(|v| v.map(|a| a.round() as i32))
            .unwrap_or([c[11], c[12]]);
        let frozen = s
            .extended(DDNET_CHARACTER)
            .any(|(i, f)| i == id && f.get(1).is_some_and(|&end| end != 0));
        g.frames.push([
            x,
            y,
            c[3],
            0,
            c[5],
            c[6],
            if frozen { 5 } else { c[19] },
            c[9],
            hx,
            hy,
            c[21],
            s.tick,
        ]);
    }
}

#[test]
fn slower_run_does_not_replace_active_record() -> Result<()> {
    let socket = std::net::UdpSocket::bind("127.0.0.1:0")?;
    let mut c = Client::connect(socket.local_addr()?, Config::default())?;
    let delta = Message::default()
        .int(0)
        .int(1)
        .int(0)
        .int(crate::snapshot::CLIENT_INFO)
        .int(0)
        .bytes(&[0; 17]);
    let snapshot = Snapshot::default().delta(50, &delta.0, None)?;
    for (time, only_best, saved) in [(1000, true, true), (1500, true, false), (1300, false, true)] {
        let mut g = Ghost::begin(&snapshot, 0, "Map", [0; 32], 50)?;
        g.frames.push([0; 12]);
        c.ghost.current = Some(g);
        c.ghost.finish(time);
        assert_eq!(c.take_finished_run(only_best).is_some(), saved);
        assert_eq!(c.active_ghosts().next().unwrap().1.time_ms, 1000);
    }
    Ok(())
}
