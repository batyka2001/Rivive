//! An opt-in rolling replay. Store packed snapshots, never passwords or system packets.
use super::*;
use crate::demo::Recorder;
use std::{path::Path, thread::JoinHandle};

const MAX_BYTES: usize = 64 * 1024 * 1024;
#[derive(Clone)]
struct Buffered {
    tick: i32,
    packed: Vec<u8>,
    messages: Vec<Vec<u8>>,
    size: usize,
}

#[derive(Default)]
pub(super) struct Replay {
    frames: VecDeque<Arc<Buffered>>,
    bytes: usize,
}
impl Replay {
    fn trim(&mut self, length: u32) {
        let Some(last) = self.frames.back() else {
            return;
        };
        let oldest = last.tick.saturating_sub(length.min(600) as i32 * 50);
        while self
            .frames
            .front()
            .is_some_and(|f| f.tick < oldest || self.bytes > MAX_BYTES)
        {
            self.bytes -= self.frames.pop_front().unwrap().size;
        }
    }
    pub fn push(&mut self, s: &Snapshot, state: [Message; 2], length: u32) {
        let packed = s.pack_full();
        let size = packed.capacity() + std::mem::size_of::<Buffered>() + 32;
        self.frames.push_back(Arc::new(Buffered {
            tick: s.tick,
            packed,
            messages: Vec::new(),
            size,
        }));
        self.bytes += size;
        for msg in state {
            self.message(&msg.0);
        }
        self.trim(length);
    }
    pub fn message(&mut self, msg: &[u8]) {
        let Some(last) = self.frames.back_mut() else {
            return;
        };
        let frame = Arc::make_mut(last);
        if frame.messages.len() >= 1024 || frame.size > 2 * 1024 * 1024 {
            return;
        }
        let bytes = msg.len() + 2 * std::mem::size_of::<Vec<u8>>();
        frame.messages.push(msg.to_vec());
        frame.size += bytes;
        self.bytes += bytes;
        if self.bytes > MAX_BYTES {
            self.trim(600);
        }
    }
}

/// Joining on shutdown also lets a pending recording finish when the window closes.
pub struct ReplayJob(Option<JoinHandle<Result<PathBuf>>>);
impl ReplayJob {
    pub fn is_finished(&self) -> bool {
        self.0.as_ref().is_none_or(JoinHandle::is_finished)
    }
    pub fn finish(mut self) -> Result<PathBuf> {
        self.0
            .take()
            .unwrap()
            .join()
            .map_err(|_| anyhow::anyhow!("replay writer stopped"))?
    }
}
impl Drop for ReplayJob {
    fn drop(&mut self) {
        if let Some(job) = self.0.take() {
            let _ = job.join();
        }
    }
}

impl Client {
    pub fn set_replay(&mut self, enabled: bool, length: u32) {
        self.config.replays = enabled;
        self.config.replay_length = length.clamp(10, 600);
        if enabled {
            self.replay.trim(self.config.replay_length);
        } else {
            self.replay = Replay::default();
        }
    }
    pub fn save_replay(&self, path: &Path, seconds: u32) -> Result<ReplayJob> {
        ensure!(
            self.config.replays && self.playback.is_none() && !self.is_dummy,
            "enable cl_replays 1 in game first"
        );
        ensure!(
            (1..=self.config.replay_length.min(600)).contains(&seconds),
            "invalid replay length"
        );
        let buffer = &self.replay.frames;
        let last = buffer.back().context("replay buffer empty")?.tick;
        let begin = last.saturating_sub(seconds as i32 * 50);
        let frames: Vec<_> = buffer.iter().filter(|f| f.tick >= begin).cloned().collect();
        ensure!(frames.len() >= 2, "replay buffer too short");
        let map = self.raw_map.clone().context("no map")?;
        let name = self.map_name.clone();
        let path = path.to_owned();
        let seven = self.sixup.is_some();
        let job = std::thread::Builder::new()
            .name("save-replay".into())
            .spawn(move || {
                crate::demo::export(&path, |temp| {
                    let mut writer: Option<Recorder> = None;
                    for (index, f) in frames.into_iter().enumerate() {
                        let s =
                            Snapshot::unpack_full(f.tick, &f.packed, crate::demo::sizes(seven))?;
                        if let Some(w) = &mut writer {
                            w.snapshot(&s)?;
                        } else {
                            writer =
                                Some(Recorder::create_as(temp, &name, &map, &s, false, seven)?);
                        }
                        // First two messages supply the state at the start of any chosen slice.
                        let skip = if index == 0 { 0 } else { 2 };
                        for msg in &f.messages[skip..] {
                            writer.as_mut().unwrap().message(msg)?;
                        }
                    }
                    writer.context("no replay data")?.finish()
                })?;
                Ok(path)
            })?;
        Ok(ReplayJob(Some(job)))
    }
}
