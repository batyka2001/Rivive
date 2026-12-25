//! DDNet TWGHOST v4–6. Item deltas wrap as 32-bit words. Only v4 carries
//! the last item across chunk boundaries (engine/client/ghost.cpp).
use crate::{
    codec::{Message, Reader},
    huffman,
    snapshot::{CLIENT_INFO, Snapshot},
};
use anyhow::{Context, Result, bail, ensure};
use std::{
    fs::File,
    io::{BufWriter, Read, Write},
    path::Path,
};

const MAGIC: &[u8; 8] = b"TWGHOST\0";
const MAX_FILE: u64 = 64 * 1024 * 1024;
pub(crate) const MAX_FRAMES: usize = 2_000_000;
pub(crate) type Frame = [i32; 12];

pub struct GhostHeader {
    pub owner: String,
    pub map: String,
    pub time_ms: i32,
    pub count: usize,
    pub version: u8,
    pub sha: Option<[u8; 32]>,
    pub crc: u32,
}
impl GhostHeader {
    pub fn open(path: &Path) -> Result<Self> {
        let mut file = File::open(path)?;
        let size = file.metadata()?.len();
        ensure!(size <= MAX_FILE, "oversized ghost");
        let mut header = [0; 133];
        file.read_exact(&mut header[..101])?;
        if header[8] == 6 {
            file.read_exact(&mut header[101..])?;
        }
        Self::parse(&mut Reader(&header), size as usize)
    }
    fn parse(file: &mut Reader<'_>, size: usize) -> Result<Self> {
        let h = file.take(101)?;
        let version = h[8];
        ensure!(
            &h[..8] == MAGIC && (4..=6).contains(&version),
            "unsupported ghost"
        );
        let owner = field(&h[9..25])?;
        let map = field(&h[25..89])?;
        let crc = u32::from_be_bytes(h[89..93].try_into()?);
        let count = u32::from_be_bytes(h[93..97].try_into()?) as usize;
        let time_ms = i32::from_be_bytes(h[97..101].try_into()?);
        ensure!(
            time_ms > 0 && (1..=MAX_FRAMES.min(size)).contains(&count),
            "invalid ghost header"
        );
        let sha = if version == 6 {
            Some(file.take(32)?.try_into()?)
        } else {
            None
        };

        Ok(Self {
            owner,
            map,
            time_ms,
            count,
            version,
            sha,
            crc,
        })
    }
}

pub struct Ghost {
    pub owner: String,
    pub map: String,
    pub time_ms: i32,
    pub start: i32,
    pub(crate) sha: Option<[u8; 32]>,
    pub(crate) crc: u32,
    skin: [i32; 9],
    pub(crate) frames: Vec<Frame>,
}

pub struct GhostPose {
    pub position: [f32; 2],
    pub angle: f32,
    pub hook: Option<[f32; 2]>,
    pub weapon: i32,
    pub moving: bool,
    pub attack_age: i32,
}

fn field(bytes: &[u8]) -> Result<String> {
    let end = bytes
        .iter()
        .position(|&b| b == 0)
        .context("unterminated ghost field")?;
    Ok(std::str::from_utf8(&bytes[..end])?.into())
}
fn encode_chunk<const N: usize>(out: &mut impl Write, kind: u8, frames: &[[i32; N]]) -> Result<()> {
    let mut prev = [0i32; N];
    let mut msg = Message::default();
    for frame in frames {
        for (&v, p) in frame.iter().zip(&mut prev) {
            msg = msg.int(v.wrapping_sub(*p));
            *p = v;
        }
    }
    let bytes = huffman::compress(&msg.0);
    ensure!(bytes.len() <= 6400, "ghost chunk too large");
    out.write_all(&[kind, frames.len() as u8])?;
    out.write_all(&(bytes.len() as u16).to_be_bytes())?;
    out.write_all(&bytes)?;
    Ok(())
}
impl Ghost {
    pub(crate) fn begin(
        s: &Snapshot,
        id: i32,
        map: &str,
        sha: [u8; 32],
        start: i32,
    ) -> Result<Self> {
        let ci = s.get(CLIENT_INFO, id).context("no player profile")?;
        Ok(Self {
            owner: s.name(id),
            map: map.into(),
            time_ms: 0,
            start,
            sha: Some(sha),
            crc: 0,
            skin: ci[8..17].try_into()?,
            frames: Vec::new(),
        })
    }
    pub fn len(&self) -> usize {
        self.frames.len()
    }
    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }
    pub fn skin(&self) -> String {
        Snapshot::text(&self.skin[..6])
    }
    pub fn colors(&self) -> Option<[i32; 2]> {
        (self.skin[6] != 0).then_some([self.skin[7], self.skin[8]])
    }
    pub fn pose(&self, elapsed: i32) -> Option<GhostPose> {
        self.pose_at(f64::from(elapsed))
    }
    pub fn pose_at(&self, elapsed: f64) -> Option<GhostPose> {
        let tick = f64::from(self.start) + elapsed;
        if !tick.is_finite() || elapsed < 0. || tick > f64::from(self.frames.last()?[11]) {
            return None;
        }
        let idx = self.frames.partition_point(|f| f64::from(f[11]) < tick);
        let b = self.frames.get(idx)?;
        let a = &self.frames[idx.saturating_sub(1)];
        let f = ((tick - f64::from(a[11])) as f32 / b[11].saturating_sub(a[11]).max(1) as f32)
            .clamp(0., 1.);
        let mix = |i: usize| a[i] as f32 * (1. - f) + b[i] as f32 * f;
        let delta = b[4].wrapping_sub(a[4]) as f32 / 256.;
        Some(GhostPose {
            position: [mix(0), mix(1)],
            angle: a[4] as f32 / 256. + delta.sin().atan2(delta.cos()) * f,
            hook: (b[7] > 0).then(|| {
                if a[7] > 0 {
                    [mix(8), mix(9)]
                } else {
                    [b[8] as f32, b[9] as f32]
                }
            }),
            weapon: b[6],
            moving: b[2].unsigned_abs() > 50,
            attack_age: (tick as i32).saturating_sub(b[10]),
        })
    }
    pub fn save(&self, path: &Path) -> Result<()> {
        ensure!(
            self.owner.len() < 16
                && self.map.len() < 64
                && self.time_ms > 0
                && !self.is_empty()
                && self.len() <= MAX_FRAMES,
            "invalid ghost"
        );
        let mut header = [0u8; 133];
        header[..8].copy_from_slice(MAGIC);
        header[8] = 6;
        header[9..9 + self.owner.len()].copy_from_slice(self.owner.as_bytes());
        header[25..25 + self.map.len()].copy_from_slice(self.map.as_bytes());
        header[93..97].copy_from_slice(&(self.len() as u32).to_be_bytes());
        header[97..101].copy_from_slice(&self.time_ms.to_be_bytes());
        header[101..].copy_from_slice(&self.sha.context("missing map SHA-256")?);
        crate::demo::export(path, |temp| {
            let mut out = BufWriter::new(File::create_new(temp)?);
            out.write_all(&header)?;
            encode_chunk(&mut out, 3, &[[self.start]])?;
            encode_chunk(&mut out, 0, &[self.skin])?;
            for frames in self.frames.chunks(50) {
                encode_chunk(&mut out, 2, frames)?;
            }
            out.flush()?;
            Ok(())
        })
    }
    pub fn open(path: &Path) -> Result<Self> {
        let file = File::open(path)?;
        ensure!(file.metadata()?.len() <= MAX_FILE, "oversized ghost");
        let mut data = Vec::new();
        file.take(MAX_FILE + 1).read_to_end(&mut data)?;
        ensure!(data.len() as u64 <= MAX_FILE, "oversized ghost");
        Self::decode(&data)
    }
    fn decode(data: &[u8]) -> Result<Self> {
        let mut file = Reader(data);
        let GhostHeader {
            owner,
            map,
            time_ms,
            count,
            version,
            sha,
            crc,
        } = GhostHeader::parse(&mut file, data.len())?;
        let mut skin = None;
        let mut start = None;
        let mut frames = Vec::new();
        let mut last_type = None;
        let mut prev = [0i32; 12];
        let mut character_kind = None;
        while !file.0.is_empty() {
            let tag = file.take(4)?;
            let (kind, n, size) = (
                tag[0],
                tag[1],
                u16::from_be_bytes(tag[2..].try_into()?) as usize,
            );
            ensure!(
                (1..=50).contains(&n) && (1..=6400).contains(&size),
                "invalid ghost chunk"
            );
            let packed = huffman::decompress_limited(file.take(size)?, 6400)?;
            let mut r = Reader(&packed);
            let words = match kind {
                0 => 9,
                1 => 11,
                2 => 12,
                3 => 1,
                _ => bail!("unknown ghost item"),
            };
            if version != 4 || last_type != Some(kind) {
                prev.fill(0);
            }
            last_type = Some(kind);
            for _ in 0..n {
                for v in &mut prev[..words] {
                    *v = v.wrapping_add(r.int()?);
                }
                match kind {
                    0 => ensure!(
                        skin.replace(prev[..9].try_into()?).is_none(),
                        "duplicate skin"
                    ),
                    3 => ensure!(start.replace(prev[0]).is_none(), "duplicate start"),
                    _ => {
                        ensure!(
                            *character_kind.get_or_insert(kind) == kind && frames.len() < count,
                            "inconsistent ghost frames"
                        );
                        frames.push(prev);
                    }
                }
            }
            ensure!(r.0.is_empty(), "trailing ghost data");
        }
        ensure!(frames.len() == count, "incomplete ghost");
        if character_kind == Some(1) {
            let mut base = 0;
            for i in 1..count {
                if frames[i][10] != frames[i - 1][10] {
                    base = frames[i][10].saturating_sub(i as i32);
                }
            }
            for (i, f) in frames.iter_mut().enumerate() {
                f[11] = base.saturating_add(i as i32);
            }
        }
        ensure!(
            frames.windows(2).all(|p| p[0][11] <= p[1][11]),
            "invalid ghost timeline"
        );
        let start = start.filter(|&t| t != -1).unwrap_or(frames[0][11]);
        Ok(Self {
            owner,
            map,
            time_ms,
            start,
            sha,
            crc,
            skin: skin.unwrap_or_default(),
            frames,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn legacy_continuation_and_tick_estimation() -> Result<()> {
        let mut raw = vec![0; 101];
        raw[..8].copy_from_slice(MAGIC);
        raw[8] = 4;
        raw[89..93].copy_from_slice(&1234u32.to_be_bytes());
        raw[93..97].copy_from_slice(&2u32.to_be_bytes());
        raw[97..101].copy_from_slice(&100i32.to_be_bytes());
        let a = [10, 20, 30, 0, 0, 1, 1, 0, 0, 0, 5];
        let b = [8, -1, 0, 0, 0, 0, 0, 0, 0, 0, 6];
        encode_chunk(&mut raw, 1, &[a])?;
        encode_chunk(&mut raw, 1, &[b])?;
        let old = Ghost::decode(&raw)?;
        assert_eq!(old.crc, 1234);
        assert_eq!(old.start, 10);
        assert_eq!(old.pose_at(0.5).unwrap().position, [14., 19.5]);
        assert!(old.pose_at(f64::NAN).is_none());
        assert!(old.pose_at(-0.1).is_none());
        assert_eq!(old.pose(1).unwrap().position, [18., 19.]);
        raw[8] = 5;
        let new = Ghost::decode(&raw)?;
        assert_eq!(new.start, 5);
        assert_eq!(new.pose(1).unwrap().position, [8., -1.]);
        assert!(new.pose(2).is_none());
        for len in 0..raw.len() {
            assert!(Ghost::decode(&raw[..len]).is_err());
        }
        Ok(())
    }
}
