//! Incremental TWDEMO indexing. A tick has no length or end tag, so even a
//! complete chunk at EOF may still be followed by a delta or another message.
use super::*;
use std::time::{Duration, Instant};

const POLL: Duration = Duration::from_millis(20);
const QUIET: Duration = Duration::from_secs(2);

pub(super) struct Tail {
    version: u8,
    offset: u64,
    length: u64,
    pending: Option<Tick>,
    polled: Instant,
    changed: Instant,
    live: bool,
}

impl Demo {
    pub(super) fn index_stream(
        &mut self,
        version: u8,
        offset: u64,
        length: u64,
        watch: bool,
    ) -> Result<()> {
        let now = Instant::now();
        let mut scan = Tail {
            version,
            offset,
            length,
            pending: None,
            polled: now,
            changed: now,
            live: false,
        };
        scan.extend(self)?;
        if !watch {
            ensure!(scan.offset == length, "truncated demo chunk");
            scan.finish(self);
        } else if self.ticks.is_empty() && scan.offset == length {
            // A saved single-snapshot demo also has a zero duration header.
            scan.finish(self);
        } else {
            self.tail = Some(scan);
        }
        ensure!(
            self.ticks.first().is_some_and(|t| t.key),
            "no complete demo keyframe"
        );
        Ok(())
    }

    pub(crate) fn live(&self) -> bool {
        self.tail.as_ref().is_some_and(|tail| tail.live)
    }
    pub(crate) fn following(&self) -> bool {
        self.tail.is_some()
    }

    pub(crate) fn poll_recording(&mut self, now: Instant) -> Result<()> {
        let Some(scan) = self.tail.as_ref() else {
            return Ok(());
        };
        if now.saturating_duration_since(scan.polled) < POLL {
            return Ok(());
        }
        let mut scan = self.tail.take().unwrap();
        scan.polled = now;
        let length = self.file.get_ref().metadata()?.len();
        ensure!(length >= scan.length, "recording shortened during playback");
        if length != scan.length {
            let previous = self.ticks.len();
            scan.length = length;
            scan.changed = now;
            scan.extend(self)?;
            scan.live |= self.ticks.len() > previous;
        }
        // DDNet rewrites the duration and marker table on stop, even if
        // the file length did not change. Read through the same open handle.
        self.file.seek(SeekFrom::Start(152))?;
        let stopped = u32::from_be_bytes(read(&mut self.file)?) != 0;
        if stopped || now.saturating_duration_since(scan.changed) >= QUIET {
            self.file.seek(SeekFrom::Start(0))?;
            let meta = DemoMetadata::read(&mut self.file)?;
            ensure!(
                meta.header.version == scan.version
                    && meta.header.crc == self.crc
                    && meta.header.net_version == self.net_version
                    && meta.sha == self.sha,
                "recording changed during playback"
            );
            // The writer may have closed between stat and the header read.
            let final_len = self.file.get_ref().metadata()?.len();
            ensure!(
                final_len >= scan.length,
                "recording shortened during playback"
            );
            if final_len > scan.length {
                scan.length = final_len;
                scan.extend(self)?;
            }
            self.markers = meta.markers;
            if scan.offset == scan.length {
                scan.finish(self);
            } else {
                ensure!(!stopped, "truncated demo chunk");
            }
        } else {
            self.tail = Some(scan);
        }
        Ok(())
    }
}

impl Tail {
    fn finish(&mut self, demo: &mut Demo) {
        if let Some(mut tick) = self.pending.take() {
            tick.end = self.offset;
            demo.ticks.push(tick);
        }
    }

    fn extend(&mut self, demo: &mut Demo) -> Result<()> {
        demo.file.seek(SeekFrom::Start(self.offset))?;
        while self.offset < self.length {
            let pos = self.offset;
            let available = self.length - pos;
            let tag = read::<1>(&mut demo.file)?[0];
            let current = self.pending.as_ref().map_or(-1, |t| t.tick);
            if tag & 128 != 0 {
                let compressed = if self.version >= 5 {
                    tag & 32 != 0
                } else {
                    tag & 63 != 0
                };
                let next = if compressed {
                    let delta = tag & if self.version >= 5 { 31 } else { 63 };
                    ensure!(current >= 0, "demo starts with relative tick");
                    current
                        .checked_add(i32::from(delta))
                        .context("demo tick overflow")?
                } else {
                    if available < 5 {
                        break;
                    }
                    i32::from_be_bytes(read(&mut demo.file)?)
                };
                ensure!(next > current, "invalid demo timeline");
                self.finish(demo);
                ensure!(demo.ticks.len() < MAX_TICKS, "demo tick limit reached");
                self.offset += if compressed { 1 } else { 5 };
                self.pending = Some(Tick {
                    tick: next,
                    start: self.offset,
                    end: self.offset,
                    key: tag & 64 != 0,
                });
                continue;
            }
            let header = match tag & 31 {
                30 => 2,
                31 => 3,
                _ => 1,
            };
            if available < header {
                break;
            }
            let size = chunk_size(&mut demo.file, tag)?;
            if available < header + size as u64 {
                break;
            }
            // Index state only after its entire payload has arrived. Seeking,
            // clipping or decoding may move the reader between two polls.
            if tag >> 5 == 2 && size <= 2048 {
                let msg = clip::read_message(&mut demo.file, size)?;
                if let Some(slot) = clip::state_slot(&msg, demo.seven.is_some()) {
                    let changes = &mut demo.states[slot];
                    if let Some((t, offset)) = changes.last_mut()
                        && *t == current
                    {
                        *offset = pos;
                    } else {
                        ensure!(changes.len() < MAX_TICKS, "too many state changes");
                        changes.push((current, pos));
                    }
                }
            } else {
                demo.file.seek_relative(size as i64)?;
            }
            self.offset += header + size as u64;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::PathBuf};

    const SAMPLE: &str = "tests/fixtures/ddnet7_81a2cb137.demo";
    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            Self(std::env::temp_dir().join(format!("rivive-tail-{}.demo", uuid::Uuid::new_v4())))
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.0);
        }
    }

    fn source() -> Result<Vec<u8>> {
        let mut bytes = fs::read(SAMPLE)?;
        bytes[152..156].fill(0);
        bytes[HEADER..HEADER + TIMELINE].fill(0);
        Ok(bytes)
    }

    fn compare(a: &mut Demo, b: &mut Demo) -> Result<usize> {
        let mut count = 0;
        while let Some(left) = a.next_frame()? {
            let right = b.next_frame()?.context("extra live frame")?;
            assert_eq!(left.snapshot.tick, right.snapshot.tick);
            assert_eq!(left.snapshot.pack_full(), right.snapshot.pack_full());
            assert_eq!(left.messages, right.messages);
            count += 1;
        }
        Ok(count)
    }

    #[test]
    fn byte_at_a_time_matches_all_original_frames_and_events() -> Result<()> {
        let path = Temp::new();
        let mut reference = Demo::open(Path::new(SAMPLE))?;
        let bytes = source()?;
        let split = reference.ticks[3].start as usize;
        let mut writer = File::create_new(&path.0)?;
        writer.write_all(&bytes[..split])?;
        let mut live = Demo::watch(&path.0)?;
        assert_eq!(live.frame_count(), 3);
        let mut n = compare(&mut live, &mut reference)?;
        let mut time = Instant::now();
        for b in &bytes[split..] {
            let before = live.frame_count();
            writer.write_all(&[*b])?;
            time += POLL;
            live.poll_recording(time)?;
            assert!((before..=before + 1).contains(&live.frame_count()));
            n += compare(&mut live, &mut reference)?;
        }
        assert!(live.live());
        assert!(live.markers.is_empty());
        assert_eq!(n, reference.frame_count() - 1);
        // Closing publishes header and marker table but appends no data.
        writer.seek(SeekFrom::Start(0))?;
        writer.write_all(&fs::read(SAMPLE)?[..HEADER + TIMELINE])?;
        live.poll_recording(time + POLL)?;
        n += compare(&mut live, &mut reference)?;
        assert_eq!(n, 168);
        assert_eq!(live.states, reference.states);
        assert_eq!(live.markers, reference.markers);
        assert!(!live.following());
        Ok(())
    }

    #[test]
    fn incomplete_tail_never_reaches_decoder_and_shrink_is_detected() -> Result<()> {
        let path = Temp::new();
        let reference = Demo::open(Path::new(SAMPLE))?;
        let bytes = source()?;
        let split = reference.ticks[8].start as usize;
        for part in [
            &[0x80, 0, 0][..],
            &[0x3e],
            &[0x3f, 0],
            &[0x5e, 120, 1],
            &[0x7f, 20, 0, 2],
        ] {
            let mut f = File::create(&path.0)?;
            f.write_all(&bytes[..split])?;
            f.write_all(part)?;
            assert!(Demo::open(&path.0).is_err());
            let mut live = Demo::watch(&path.0)?;
            assert_eq!(live.frame_count(), 8);
            live.poll_recording(Instant::now() + QUIET)?;
            assert_eq!(live.frame_count(), 8);
            assert!(!live.following());
        }
        fs::write(&path.0, &bytes[..split])?;
        let mut live = Demo::watch(&path.0)?;
        File::create(&path.0)?;
        assert!(live.poll_recording(Instant::now() + POLL).is_err());
        Ok(())
    }

    #[test]
    fn quiet_complete_tail_and_invalid_finalized_tail() -> Result<()> {
        let path = Temp::new();
        let bytes = source()?;
        fs::write(&path.0, &bytes)?;
        let mut live = Demo::watch(&path.0)?;
        assert_eq!(live.frame_count(), 167);
        live.poll_recording(Instant::now() + QUIET)?;
        assert_eq!(live.frame_count(), 168);
        assert!(!live.following());
        let mut writer = File::create(&path.0)?;
        writer.write_all(&bytes)?;
        writer.write_all(&[0x7f, 255])?;
        let mut live = Demo::watch(&path.0)?;
        writer.seek(SeekFrom::Start(152))?;
        writer.write_all(&6_u32.to_be_bytes())?;
        assert!(live.poll_recording(Instant::now() + POLL).is_err());
        Ok(())
    }
}
