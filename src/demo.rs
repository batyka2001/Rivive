//! Teeworlds 0.6 and 0.7 / DDNet demo container (engine/shared/demo.cpp).
//! Keep the compressed stream on disk and index tick boundaries for seeking.
use crate::{
    codec::{Message, Reader},
    huffman,
    map::MAX_FILE,
    snapshot::Snapshot,
};
use anyhow::{Context, Result, bail, ensure};
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write},
    path::Path,
    time::SystemTime,
};

mod clip;
mod timeline;
pub(crate) use clip::export;
pub(crate) const CHECKPOINT7: uuid::Uuid = uuid::uuid!("524c1c58-6800-405c-a079-843ae72fd3e3");
pub(crate) const TEAMS: uuid::Uuid = uuid::uuid!("a091961a-95e8-3744-bb60-5eac9bd563c6");
const MAGIC: &[u8; 7] = b"TWDEMO\0";
const SHA_ID: [u8; 16] = [
    0x6b, 0xe6, 0xda, 0x4a, 0xce, 0xbd, 0x38, 0x0c, 0x9b, 0x5b, 0x12, 0x89, 0xc8, 0x42, 0xd7, 0x80,
];
const HEADER: usize = 176;
const TIMELINE: usize = 260;
const MAX_CHUNK: usize = 65536;
const MAX_TICKS: usize = 4_000_000;

fn read<const N: usize>(r: &mut impl Read) -> Result<[u8; N]> {
    let mut v = [0; N];
    r.read_exact(&mut v)?;
    Ok(v)
}
fn field(bytes: &[u8]) -> Result<String> {
    let end = bytes
        .iter()
        .position(|&b| b == 0)
        .context("unterminated demo field")?;
    Ok(std::str::from_utf8(&bytes[..end])?.to_owned())
}
fn encode_message(raw: &[u8]) -> Vec<u8> {
    let mut out = Message::default();
    for piece in raw.chunks(4) {
        let mut bytes = [0; 4];
        bytes[..piece.len()].copy_from_slice(piece);
        out = out.int(i32::from_le_bytes(bytes));
    }
    out.0
}
fn decode_message(packed: &[u8]) -> Result<Vec<u8>> {
    let mut r = Reader(packed);
    let mut raw = Vec::new();
    while !r.0.is_empty() {
        ensure!(raw.len() < MAX_CHUNK, "oversized demo message");
        raw.extend_from_slice(&r.int()?.to_le_bytes());
    }
    Ok(raw)
}
fn chunk(kind: u8, packed: &[u8]) -> Result<Vec<u8>> {
    ensure!(packed.len() <= MAX_CHUNK, "oversized demo chunk");
    let bytes = huffman::compress(packed);
    let len = u16::try_from(bytes.len())?;
    let tag = kind << 5;
    let mut chunk = match len {
        0..=29 => vec![tag | len as u8],
        30..=255 => vec![tag | 30, len as u8],
        _ => vec![tag | 31, len as u8, (len >> 8) as u8],
    };
    chunk.extend(bytes);
    Ok(chunk)
}
fn chunk_size(r: &mut impl Read, tag: u8) -> Result<usize> {
    Ok(match tag & 31 {
        30 => usize::from(read::<1>(r)?[0]),
        31 => usize::from(u16::from_le_bytes(read(r)?)),
        n => usize::from(n),
    })
}

pub(crate) fn sizes(seven: bool) -> &'static [usize] {
    if seven {
        &crate::seven::SIZES
    } else {
        &crate::snapshot::SIZES
    }
}
pub(crate) struct Recorder {
    pub(crate) seven: bool,
    startup_frames: u8,
    startup_chat: Vec<u8>,
    out: BufWriter<File>,
    first: i32,
    flushed: i32,
    key: i32,
    base: Snapshot,
    markers: Vec<i32>,
    closed: bool,
}
impl Recorder {
    pub fn create(path: &Path, name: &str, map: &[u8], initial: &Snapshot) -> Result<Self> {
        Self::create_as(path, name, map, initial, false, false)
    }
    pub(crate) fn create_as(
        path: &Path,
        name: &str,
        map: &[u8],
        initial: &Snapshot,
        server: bool,
        seven: bool,
    ) -> Result<Self> {
        ensure!(
            name.len() < 64 && map.len() <= MAX_FILE && !map.is_empty(),
            "invalid demo map"
        );
        let mut header = [0u8; HEADER];
        header[..7].copy_from_slice(MAGIC);
        header[7] = 6;
        let version = if seven {
            b"0.7 802f1be60a05665f"
        } else {
            b"0.6 626fce9a778df4d4"
        };
        header[8..8 + version.len()].copy_from_slice(version);
        header[72..72 + name.len()].copy_from_slice(name.as_bytes());
        header[136..140].copy_from_slice(&(map.len() as u32).to_be_bytes());
        header[140..144].copy_from_slice(&crc32fast::hash(map).to_be_bytes());
        header[144..150].copy_from_slice(if server { b"server" } else { b"client" });
        let utc = chrono::DateTime::<chrono::Utc>::from(SystemTime::now());
        let timestamp = utc.format("%Y-%m-%d_%H-%M-%S").to_string();
        header[156..175].copy_from_slice(timestamp.as_bytes());
        let mut out = BufWriter::new(
            File::create_new(path).with_context(|| format!("creating {}", path.display()))?,
        );
        out.write_all(&header)?;
        out.write_all(&[0; TIMELINE])?;
        out.write_all(&SHA_ID)?;
        out.write_all(&Sha256::digest(map))?;
        out.write_all(map)?;
        let mut recorder = Self {
            seven,
            startup_frames: if seven { 3 } else { 0 },
            startup_chat: Vec::new(),
            out,
            first: initial.tick,
            flushed: initial.tick,
            key: -1,
            base: Snapshot::default(),
            markers: vec![],
            closed: false,
        };
        recorder.snapshot(initial)?;
        Ok(recorder)
    }
    pub fn snapshot(&mut self, s: &Snapshot) -> Result<()> {
        if self.key >= 0 && s.tick <= self.base.tick {
            return Ok(());
        }
        let stored = if self.seven {
            std::borrow::Cow::Borrowed(s)
        } else {
            s.for_legacy_demo()?
        };
        let s = stored.as_ref();
        let delta = if self.key >= 0 && s.tick - self.key <= 250 {
            s.pack_delta(&self.base, sizes(self.seven))
        } else {
            None
        };
        let tick_delta = s.tick.saturating_sub(self.base.tick);
        let (key, bytes) = match delta {
            Some(data) if data.is_empty() => (false, Vec::new()),
            Some(data) if data.len() < MAX_CHUNK => (false, chunk(3, &data)?),
            _ => (true, chunk(1, &s.pack_full())?),
        };
        if key || tick_delta > 31 {
            self.out.write_all(&[if key { 0xc0 } else { 0x80 }])?;
            self.out.write_all(&s.tick.to_be_bytes())?;
        } else {
            self.out.write_all(&[0xa0 | tick_delta as u8])?;
        }
        self.out.write_all(&bytes)?;
        if key {
            self.key = s.tick;
        }
        // Buffered writes otherwise leave a quiet server invisible to viewers
        // for many seconds. A flush publishes bytes without forcing a disk sync.
        if s.tick.saturating_sub(self.flushed) >= 10 {
            self.out.flush()?;
            self.flushed = s.tick;
        }
        self.base = stored.into_owned();
        if self.startup_frames > 0 {
            self.startup_frames -= 1;
            if self.startup_frames == 0 {
                self.flush_chat()?;
            }
        }
        Ok(())
    }
    pub(crate) fn translated_message(&mut self, raw: &[u8]) -> Result<()> {
        self.message(&crate::seven::legacy_demo_message(raw)?)?;
        // A 0.6 client reads the standard centisecond split. Rivive can
        // also recover the signed millisecond value without inventing a time.
        let mut r = Reader(raw);
        if r.int()? == crate::seven::CHECKPOINT << 1 {
            self.message(
                &Message::game(0)
                    .bytes(CHECKPOINT7.as_bytes())
                    .int(r.int()?)
                    .0,
            )?;
        }
        Ok(())
    }
    pub fn message(&mut self, raw: &[u8]) -> Result<()> {
        ensure!(raw.len() <= MAX_CHUNK, "oversized demo message");
        let data = chunk(2, &encode_message(raw))?;
        // DDNet translates De_ClientInfo after creating its display roster.
        // During CDemoPlayer::Play the first two snapshots are still being
        // primed and CChat rejects messages from unnamed players.
        if self.startup_frames != 0 && raw.first() == Some(&6) {
            ensure!(
                self.startup_chat.len() + data.len() <= MAX_CHUNK,
                "too much initial demo chat"
            );
            self.startup_chat.extend_from_slice(&data);
        } else {
            self.out.write_all(&data)?;
        }
        Ok(())
    }
    fn flush_chat(&mut self) -> Result<()> {
        self.out.write_all(&self.startup_chat)?;
        self.startup_chat.clear();
        Ok(())
    }
    pub fn marker(&mut self) -> Result<()> {
        ensure!(self.markers.len() < 64, "demo marker limit reached");
        ensure!(
            self.markers
                .last()
                .is_none_or(|t| self.base.tick - *t >= 50),
            "markers must be one second apart"
        );
        self.markers.push(self.base.tick);
        Ok(())
    }
    pub fn finish(&mut self) -> Result<()> {
        if self.closed {
            return Ok(());
        }
        self.closed = true;
        self.flush_chat()?;
        self.out.seek(SeekFrom::Start(HEADER as u64))?;
        self.out
            .write_all(&(self.markers.len() as u32).to_be_bytes())?;
        for tick in &self.markers {
            self.out.write_all(&tick.to_be_bytes())?;
        }
        // Publish the nonzero duration only after the marker table is visible.
        self.out.seek(SeekFrom::Start(152))?;
        self.out
            .write_all(&((self.base.tick - self.first) / 50).to_be_bytes())?;
        self.out.flush()?;
        Ok(())
    }
}
impl Drop for Recorder {
    fn drop(&mut self) {
        let _ = self.finish();
    }
}

struct Tick {
    tick: i32,
    start: u64,
    end: u64,
    key: bool,
}
pub struct Demo {
    pub net_version: String,
    seven: Option<Box<crate::seven::Session>>,
    file: BufReader<File>,
    ticks: Vec<Tick>,
    tail: Option<timeline::Tail>,
    states: [Vec<(i32, u64)>; 2],
    cursor: usize,
    base: Option<Snapshot>,
    pub map_name: String,
    pub map: Vec<u8>,
    pub kind: String,
    pub timestamp: String,
    pub markers: Vec<i32>,
    pub crc: u32,
    pub sha: Option<[u8; 32]>,
}
pub struct Frame {
    pub snapshot: Snapshot,
    pub messages: Vec<Vec<u8>>,
}
/// Lightweight browser metadata, without decompressing or indexing the recording.
pub struct DemoHeader {
    pub net_version: String,
    pub version: u8,
    pub map_name: String,
    pub kind: String,
    pub timestamp: String,
    pub map_size: usize,
    pub crc: u32,
    pub seconds: u32,
}
impl DemoHeader {
    /// Read the timeline count immediately after this header without loading map or snapshots.
    fn marker_count(&self, file: &mut impl Read) -> Result<u32> {
        if self.version < 4 {
            return Ok(0);
        }
        let count = u32::from_be_bytes(read(file)?);
        ensure!(count <= 64, "invalid marker count");
        Ok(count)
    }
    pub fn read(file: &mut impl Read) -> Result<Self> {
        let header = read::<HEADER>(file)?;
        ensure!(
            &header[..7] == MAGIC && (3..=6).contains(&header[7]),
            "unsupported demo"
        );
        let version = header[7];
        let net_version = field(&header[8..72])?;
        ensure!(
            net_version.starts_with("0.6") || net_version.starts_with("0.7"),
            "unsupported demo network version"
        );
        let map_name = field(&header[72..136])?;
        let kind = field(&header[144..152])?;
        let timestamp = field(&header[156..176])?;
        let map_size = u32::from_be_bytes(header[136..140].try_into()?) as usize;
        let crc = u32::from_be_bytes(header[140..144].try_into()?);
        let seconds = u32::from_be_bytes(header[152..156].try_into()?);
        Ok(Self {
            net_version,
            version,
            map_name,
            kind,
            timestamp,
            map_size,
            crc,
            seconds,
        })
    }
}
/// Header and timeline shared by the demo browser and the full reader.
/// On success the stream points to the start of the embedded map.
pub struct DemoMetadata {
    pub header: DemoHeader,
    pub markers: Vec<i32>,
    pub sha: Option<[u8; 32]>,
}
impl DemoMetadata {
    pub fn read(file: &mut (impl Read + Seek)) -> Result<Self> {
        let header = DemoHeader::read(file)?;
        let version = header.version;
        let count = header.marker_count(file)?;
        let mut markers = vec![];
        if version >= 4 {
            for i in 0..64 {
                let tick = i32::from_be_bytes(read(file)?);
                if i < count {
                    markers.push(tick);
                }
            }
        }
        let sha = if version >= 6 && read::<16>(file)? == SHA_ID {
            Some(read::<32>(file)?)
        } else {
            if version >= 6 {
                file.seek(SeekFrom::Current(-16))?;
            }
            None
        };
        Ok(Self {
            header,
            markers,
            sha,
        })
    }
}
impl Demo {
    pub fn open(path: &Path) -> Result<Self> {
        Self::load(path, false)
    }
    pub(crate) fn watch(path: &Path) -> Result<Self> {
        Self::load(path, true)
    }
    fn load(path: &Path, watch: bool) -> Result<Self> {
        let mut file = BufReader::new(File::open(path)?);
        let length = file.get_ref().metadata()?.len();
        let DemoMetadata {
            header,
            markers,
            sha,
        } = DemoMetadata::read(&mut file)?;
        let seven = header.net_version.starts_with("0.7");
        let watch = watch && header.seconds == 0;
        let DemoHeader {
            version,
            net_version,
            map_name,
            kind,
            timestamp,
            map_size,
            crc,
            ..
        } = header;
        ensure!(
            map_size <= MAX_FILE && file.stream_position()? + map_size as u64 <= length,
            "invalid embedded map size"
        );
        let mut map = vec![0; map_size];
        file.read_exact(&mut map)?;
        if !map.is_empty() {
            verify_map(&map, crc, sha)?;
        }
        let offset = file.stream_position()?;
        let mut demo = Self {
            file,
            ticks: Vec::new(),
            tail: None,
            seven: seven.then(Box::default),
            net_version,
            states: Default::default(),
            cursor: 0,
            base: None,
            map_name,
            map,
            kind,
            timestamp,
            markers,
            crc,
            sha,
        };
        demo.index_stream(version, offset, length, watch)?;
        Ok(demo)
    }
    pub fn first_tick(&self) -> i32 {
        self.ticks[0].tick
    }
    pub fn last_tick(&self) -> i32 {
        self.ticks.last().unwrap().tick
    }
    pub fn frame_count(&self) -> usize {
        self.ticks.len()
    }
    pub fn next_tick(&self) -> Option<i32> {
        self.ticks.get(self.cursor).map(|t| t.tick)
    }
    // The decoder may already have read one frame ahead for interpolation.
    // Look up the displayed snapshot in the timeline instead of using cursor.
    pub(crate) fn adjacent_tick(&self, tick: i32, forward: bool) -> Option<i32> {
        let i = self
            .ticks
            .partition_point(|t| t.tick < tick || (forward && t.tick == tick));
        let index = if forward { i } else { i.checked_sub(1)? };
        self.ticks.get(index).map(|t| t.tick)
    }
    pub fn rewind_to_key(&mut self, target: i32) {
        if let Some(session) = &mut self.seven {
            **session = Default::default();
        }
        self.seek_raw(target);
    }
    fn seek_raw(&mut self, target: i32) {
        let index = self
            .ticks
            .partition_point(|t| t.tick <= target)
            .saturating_sub(1);
        self.cursor = self.ticks[..=index]
            .iter()
            .rposition(|t| t.key)
            .unwrap_or(0);
        self.base = None;
    }
    pub fn next_frame(&mut self) -> Result<Option<Frame>> {
        let Some(mut frame) = self.next_raw()? else {
            return Ok(None);
        };
        if let Some(session) = &mut self.seven {
            session.play_frame(&mut frame)?;
        } else {
            frame.snapshot.restore_demo_match();
        }
        Ok(Some(frame))
    }
    // Keep wire items as the delta base. Translating them before the next
    // delta or a lossless slice would destroy 0.7-only fields.
    fn next_raw(&mut self) -> Result<Option<Frame>> {
        let sizes = sizes(self.seven.is_some());
        let Some(t) = self.ticks.get(self.cursor) else {
            return Ok(None);
        };
        self.file.seek(SeekFrom::Start(t.start))?;
        let mut frame = None;
        let mut messages = vec![];
        let mut budget = 4usize * 1024 * 1024;
        let mut chunks = 0;
        while self.file.stream_position()? < t.end {
            chunks += 1;
            ensure!(chunks <= 2048, "too many chunks in demo tick");
            let tag = read::<1>(&mut self.file)?[0];
            let size = chunk_size(&mut self.file, tag)?;
            ensure!(
                self.file.stream_position()? + size as u64 <= t.end,
                "truncated demo data"
            );
            let mut raw = vec![0; size];
            self.file.read_exact(&mut raw)?;
            let packed = huffman::decompress_limited(&raw, MAX_CHUNK)?;
            budget = budget
                .checked_sub(packed.len())
                .context("demo frame too large")?;
            match tag >> 5 {
                1 => frame = Some(Snapshot::unpack_full(t.tick, &packed, sizes)?),
                2 => messages.push(decode_message(&packed)?),
                3 => {
                    ensure!(!t.key, "delta used as demo keyframe");
                    frame = Some(
                        self.base
                            .as_ref()
                            .context("missing demo delta base")?
                            .delta_sizes(t.tick, &packed, None, sizes)?,
                    )
                }
                _ => bail!("unknown demo chunk"),
            }
        }
        ensure!(!t.key || frame.is_some(), "empty demo keyframe");
        let mut snapshot = frame
            .or_else(|| self.base.clone())
            .context("missing demo snapshot")?;
        snapshot.tick = t.tick;
        self.base = Some(snapshot.clone());
        self.cursor += 1;
        Ok(Some(Frame { snapshot, messages }))
    }
}
pub(crate) fn verify_map(data: &[u8], crc: u32, sha: Option<[u8; 32]>) -> Result<()> {
    ensure!(
        data.len() <= MAX_FILE && crc32fast::hash(data) == crc,
        "demo map CRC mismatch"
    );
    if let Some(hash) = sha {
        ensure!(
            <[u8; 32]>::from(Sha256::digest(data)) == hash,
            "demo map SHA-256 mismatch"
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Client, Config};

    #[test]
    fn clip_start_during_dummy_handoff_keeps_the_previous_local_tee() -> Result<()> {
        let mut source = Demo::open(Path::new("tests/fixtures/ddnet7_81a2cb137.demo"))?;
        let map = std::fs::read("tests/fixtures/Tutorial.map")?;
        let dir = std::env::temp_dir().join(format!("handoff-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&dir)?;
        let path = dir.join("handoff.demo");
        let initial = source.next_raw()?.unwrap().snapshot;
        let mut rec = Recorder::create_as(&path, "Tutorial", &map, &initial, false, true)?;
        let mut handoff = source.next_raw()?.unwrap().snapshot;
        handoff.items.get_mut(&(13 << 16)).unwrap()[0] = 0;
        rec.snapshot(&handoff)?;
        let last = source.next_raw()?.unwrap().snapshot;
        rec.snapshot(&last)?;
        rec.finish()?;
        drop(rec);
        let mut c = Client::open_demo(&path, Config::default())?;
        let start = f64::from(handoff.tick - initial.tick) / 50.;
        let end = f64::from(last.tick - initial.tick) / 50.;
        c.seek_demo(start)?;
        assert_eq!(c.snapshot().unwrap().local_id(), Some(0));
        for legacy in [true, false] {
            let cut = dir.join(format!("clip-{legacy}.demo"));
            if legacy {
                c.export_demo6(&cut, Some((start, end)), true)?;
            } else {
                c.clip_demo(&cut, start, end, true)?;
            }
            let frame = Demo::open(&cut)?.next_frame()?.unwrap();
            assert_eq!(frame.snapshot.tick, handoff.tick);
            assert_eq!(frame.snapshot.local_id(), Some(0));
        }
        std::fs::remove_dir_all(dir)?;
        Ok(())
    }

    #[test]
    fn native_checkpoint_survives_playback_and_seeking() -> Result<()> {
        let mut source = Demo::open(Path::new("tests/fixtures/ddnet7_81a2cb137.demo"))?;
        let map = std::fs::read("tests/fixtures/Tutorial.map")?;
        let path = std::env::temp_dir().join(format!("rivive-{}.demo", uuid::Uuid::new_v4()));
        let initial = source.next_raw()?.unwrap().snapshot;
        let mut rec = Recorder::create_as(&path, "Tutorial", &map, &initial, false, true)?;
        for i in 0..10 {
            rec.snapshot(&source.next_raw()?.unwrap().snapshot)?;
            if i == 3 {
                rec.message(&Message::game(36).int(-747).0)?;
            }
        }
        rec.finish()?;
        drop(rec);
        let client = Client::open_demo(&path, Config::default());
        let _ = std::fs::remove_file(&path);
        let mut c = client?;
        let converted = path.with_extension("legacy.demo");
        c.export_demo6(&converted, None, true)?;
        let legacy = Client::open_demo(&converted, Config::default());
        let _ = std::fs::remove_file(converted);
        for mut c in [c, legacy?] {
            for _ in 0..2 {
                assert!(c.race.split.is_none());
                while c.race.split.is_none() && c.step_demo()? {}
                let split = c.race.split.as_ref().context("missing checkpoint")?;
                assert_eq!(split.time, None);
                assert_eq!(split.difference, -747);
                c.seek_demo(0.)?;
            }
        }
        Ok(())
    }
}
