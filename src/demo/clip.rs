use super::*;

pub(super) fn read_message(file: &mut BufReader<File>, size: usize) -> Result<Vec<u8>> {
    let mut raw = vec![0; size];
    file.read_exact(&mut raw)?;
    decode_message(&huffman::decompress_limited(&raw, MAX_CHUNK)?)
}
pub(super) fn state_slot(msg: &[u8], seven: bool) -> Option<usize> {
    match msg.first()? {
        12 => Some(0),           // Sv_TuneParams
        60 if !seven => Some(1), // Sv_TeamsStateLegacy
        0 if msg[1..].starts_with(TEAMS.as_bytes()) => Some(1),
        _ => None,
    }
}

fn chat_only(msg: &[u8], seven: bool) -> bool {
    // In 0.7, demo snapshots already contain the current roster and teams.
    // These messages add chat only. Do not remove sound or broadcast events.
    match msg.first() {
        Some(6) => true,                    // Sv_Chat in both protocols
        Some(8 | 44 | 46) if seven => true, // Sv_Team, De_ClientEnter/Leave
        Some(42) if seven => matches!(msg.get(1), Some(0..=3 | 10)), // Sv_GameMsg
        _ => false,
    }
}

/// Publish a completed file without ever replacing the original or another clip.
pub(crate) fn export(path: &Path, write: impl FnOnce(&Path) -> Result<()>) -> Result<()> {
    let temp = path.with_file_name(format!(".{}.tmp", uuid::Uuid::new_v4()));
    ensure!(!path.try_exists()?, "destination exists");
    let result = write(&temp)
        .and_then(|_| std::fs::hard_link(&temp, path).context("could not publish recording"));
    let _ = std::fs::remove_file(temp);
    result
}

impl Demo {
    pub(crate) fn state_before(&mut self, tick: i32) -> Result<Vec<Vec<u8>>> {
        let mut messages = self.raw_state_before(tick)?;
        if let Some(session) = &mut self.seven {
            for msg in &mut messages {
                if msg.first() == Some(&12) {
                    *msg = session.playback_tune(msg)?;
                }
            }
        }
        Ok(messages)
    }
    fn raw_state_before(&mut self, tick: i32) -> Result<Vec<Vec<u8>>> {
        let mut result = Vec::new();
        for changes in &self.states {
            let count = changes.partition_point(|(t, _)| *t < tick);
            if let Some(&(_, offset)) = changes[..count].last() {
                self.file.seek(SeekFrom::Start(offset))?;
                let tag = read::<1>(&mut self.file)?[0];
                let size = chunk_size(&mut self.file, tag)?;
                let msg = read_message(&mut self.file, size)?;
                ensure!(
                    state_slot(&msg, self.seven.is_some()).is_some(),
                    "invalid state index"
                );
                result.push(msg);
            }
        }
        Ok(result)
    }

    pub(crate) fn clip(
        &mut self,
        path: &Path,
        map: &[u8],
        range: Option<(f64, f64)>,
        chat: bool,
        legacy: bool,
    ) -> Result<()> {
        let seven = self.seven.is_some();
        ensure!(!legacy || seven, "conversion requires a 0.7 demo");
        let first = self.first_tick();
        let duration = f64::from(self.last_tick() - first) / 50.;
        let (start, end) = range.unwrap_or((0., duration));
        ensure!(
            range.is_none() || (start >= 0. && start < end && end <= duration),
            "invalid demo interval"
        );
        let begin = first + (start * 50. - 1e-7).ceil() as i32;
        let stop = first + (end * 50. + 1e-7).floor() as i32;
        let saved = (self.cursor, self.base.take());
        let result = export(path, |temp| {
            self.seek_raw(begin);
            // Never mutate the session driving playback. In particular its
            // roster, damage counters and tuning may be one frame ahead.
            let mut translator = legacy.then(crate::seven::Session::default);
            let mut writer: Option<Recorder> = None;
            let mut local = None;
            while self.next_tick().is_some_and(|t| t <= stop) {
                let mut frame = self.next_raw()?.context("missing demo frame")?;
                if seven && writer.is_none() {
                    local = crate::seven::Session::demo_perspective(&frame.snapshot, local);
                    // The new first frame has no predecessor to inherit from.
                    // Write the resolved perspective only to the clip copy.
                    if frame.snapshot.tick >= begin
                        && let Some(id) = local
                        && let Some([bit @ 0, ..]) = frame
                            .snapshot
                            .items
                            .get_mut(&((13 << 16) | id))
                            .map(Vec::as_mut_slice)
                    {
                        *bit = 1;
                    }
                }
                if frame.snapshot.tick < begin {
                    continue;
                }
                if writer.is_none() {
                    let state = self.raw_state_before(frame.snapshot.tick)?;
                    frame.messages.splice(..0, state);
                }
                frame.messages.retain(|msg| {
                    msg.first().is_some_and(|&tag| tag & 1 == 0) && (chat || !chat_only(msg, seven))
                });
                if let Some(session) = &mut translator {
                    session.play_frame(&mut frame)?;
                }
                if writer.is_none() {
                    let rec = Recorder::create_as(
                        temp,
                        &self.map_name,
                        map,
                        &frame.snapshot,
                        self.kind == "server",
                        seven && !legacy,
                    )?;
                    writer = Some(rec);
                }
                let rec = writer.as_mut().unwrap();
                rec.snapshot(&frame.snapshot)?;
                for msg in frame.messages {
                    if legacy {
                        // Translated game events may generate chat as well as sound.
                        if chat || !chat_only(&msg, false) {
                            rec.translated_message(&msg)?;
                        }
                    } else {
                        rec.message(&msg)?;
                    }
                }
            }
            let mut rec = writer.context("no frames in demo interval")?;
            rec.markers = self
                .markers
                .iter()
                .copied()
                .filter(|t| (rec.first..=rec.base.tick).contains(t))
                .collect();
            rec.finish()
        });
        (self.cursor, self.base) = saved;
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn state_index_and_corrupt_input() -> Result<()> {
        let path = std::env::temp_dir().join(format!("rivive-{}.demo", uuid::Uuid::new_v4()));
        let mut s = Snapshot::default();
        s.tick = 20;
        let mut rec = Recorder::create(&path, "Test", b"data", &s)?;
        rec.message(&Message::game(6).int(60).0)?;
        rec.message(&Message::game(30).int(2).0)?;
        s.tick = 50;
        rec.snapshot(&s)?;
        rec.message(&Message::game(6).int(70).0)?;
        s.tick = 300;
        rec.snapshot(&s)?;
        rec.message(&Message::game(0).bytes(TEAMS.as_bytes()).int(5).0)?;
        rec.finish()?;
        drop(rec);
        let mut demo = Demo::open(&path)?;
        assert!(demo.state_before(20)?.is_empty());
        assert_eq!(demo.state_before(300)?[0][..3], Message::game(6).int(70).0);
        assert_eq!(demo.state_before(300)?[1][..2], Message::game(30).int(2).0);
        assert_eq!(
            demo.state_before(301)?[1][..17],
            Message::game(0).bytes(TEAMS.as_bytes()).0
        );
        assert_eq!(demo.state_before(50)?[0][..2], Message::game(6).int(60).0);
        demo.rewind_to_key(300);
        assert_eq!(demo.next_frame()?.unwrap().snapshot.tick, 300);
        drop(demo);
        let data = fs::read(&path)?;
        for (offset, bytes) in [
            (0, &b"bad"[..]),
            (136, &u32::MAX.to_be_bytes()),
            (HEADER, &65u32.to_be_bytes()),
            (HEADER + TIMELINE + 16, &[0; 32]),
        ] {
            let mut corrupted = data.clone();
            corrupted[offset..offset + bytes.len()].copy_from_slice(bytes);
            fs::write(&path, corrupted)?;
            assert!(Demo::open(&path).is_err());
        }
        fs::write(&path, &data[..data.len() - 1])?;
        assert!(Demo::open(&path).is_err());
        fs::remove_file(path)?;
        Ok(())
    }
}
