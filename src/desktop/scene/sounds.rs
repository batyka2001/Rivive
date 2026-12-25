//! DDNet sound layers share group transforms and envelopes with the visual scene.
//! Opus decoding never runs inside the audio callback.
use super::*;
use opus_pure::{MAX_PACKET_SAMPLES, OggOpusReader, Trim};
use std::sync::{Arc, OnceLock};
use std::time::Instant;

type Track = Arc<[[i16; 2]]>;
type Bank = Vec<Option<Track>>;
const HZ: usize = 24000;
const MAX_FRAMES: usize = 8 * 1024 * 1024;
const MAX_SOURCES: usize = 512;

fn decode(data: &[u8], left: &mut usize, stopped: impl Fn() -> bool) -> Result<Track> {
    let mut stream = OggOpusReader::new(data)?;
    let channels = usize::from(stream.head().channel_count);
    ensure!((1..=2).contains(&channels), "unsupported channel layout");
    let mut decoder = stream.head().decoder(HZ as i32)?;
    let mut trim = Trim::new(stream.head(), HZ as i32, channels)?;
    let mut block = vec![0i16; MAX_PACKET_SAMPLES * channels];
    let mut frames = Vec::new();
    for packet in stream.packets() {
        let packet = packet?;
        ensure!(
            !stopped() && !packet.data.is_empty(),
            "cancelled or empty packet"
        );
        let n = decoder.decode_s16(&packet.data, MAX_PACKET_SAMPLES, &mut block)?;
        *left = left.checked_sub(n).context("map PCM budget exceeded")?;
        let samples = trim.keep(&packet, &block[..n * channels]);
        frames.extend(
            samples
                .chunks_exact(channels)
                .map(|p| [p[0], p[channels - 1]]),
        );
    }
    ensure!(!frames.is_empty(), "empty map sound");
    Ok(frames.into())
}

#[derive(Default)]
pub(in crate::desktop) struct Soundscape {
    sources: Vec<Source>,
    packets: Vec<Option<Vec<u8>>>,
    bank: Arc<OnceLock<Bank>>,
}
struct Source {
    detail: bool,
    group: usize,
    track: usize,
    words: [i32; 13],
}
impl Soundscape {
    pub(super) fn read(file: &Datafile<'_>, groups: &[Group]) -> Result<Self> {
        let mut scene = Self::default();
        let mut layers = Vec::new();
        let mut tracks = Vec::new();
        for item in file.items() {
            let (kind, raw) = item?;
            match kind {
                5 => layers.push(raw),
                7 if tracks.len() < 64 => tracks.push(raw),
                _ => {}
            }
        }
        if tracks.is_empty() {
            return Ok(scene);
        }
        for (group, g) in groups.iter().enumerate() {
            for raw in &layers[g.layers.clone()] {
                let w: Vec<_> = words(raw).take(7).collect();
                if w.len() != 7
                    || w[1] != 10
                    || !(1..=2).contains(&w[3])
                    || w[6] as usize >= tracks.len()
                    || w[4] <= 0
                {
                    continue;
                }
                let count = w[4] as usize;
                ensure!(
                    count <= MAX_SOURCES - scene.sources.len(),
                    "too many sound sources"
                );
                let Ok(bytes) = file.block(w[5] as usize, count * 52) else {
                    continue;
                };
                for data in bytes.as_chunks::<52>().0 {
                    let mut iter = words(data);
                    let words = std::array::from_fn(|_| iter.next().unwrap());
                    let track = w[6] as usize;
                    scene.sources.push(Source {
                        detail: w[2] & 1 != 0,
                        group,
                        track,
                        words,
                    });
                }
            }
        }
        let mut budget = 8 * 1024 * 1024;
        // A server can address an embedded track without placing a sound
        // source for it. Preserve indices even across missing external files.
        for raw in tracks {
            let w: Vec<_> = words(raw).take(4).collect();
            // Never open paths supplied by a map.
            let data = if w.len() == 4 && w[1] == 0 {
                file.block(w[3] as usize, budget).ok()
            } else {
                None
            };
            budget -= data.as_ref().map_or(0, Vec::len);
            scene.packets.push(data);
        }
        Ok(scene)
    }
    pub(in crate::desktop) fn prepare(&mut self, background: bool) {
        if self.packets.is_empty() {
            return;
        }
        let packets = std::mem::take(&mut self.packets);
        let dest = Arc::downgrade(&self.bank);
        let work = move || {
            let mut left = MAX_FRAMES;
            let mut bank = Vec::new();
            for entry in packets {
                if dest.strong_count() == 0 {
                    return;
                }
                let track = entry.and_then(|data| {
                    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        decode(&data, &mut left, || dest.strong_count() == 0)
                    }));
                    match result {
                        Ok(Ok(track)) => Some(track),
                        _ => {
                            eprintln!("Skipped invalid or oversized map sound");
                            None
                        }
                    }
                });
                bank.push(track);
            }
            if let Some(dest) = dest.upgrade() {
                let _ = dest.set(bank);
            }
        };
        if background {
            let _ = std::thread::Builder::new()
                .name("map-sounds".into())
                .spawn(work);
        } else {
            work()
        }
    }
}
impl Source {
    fn balance(&self, delta: Vec2) -> [f32; 2] {
        let w = &self.words;
        let fall = w[5].clamp(0, 255) as f32 / 255.;
        let fade = |d: f32| {
            if d >= 1. {
                0.
            } else if d <= fall {
                1.
            } else {
                (1. - d) / (1. - fall)
            }
        };
        let (width, gain) = match w[10] {
            1 if w[11] > 0 => {
                let radius = w[11] as f32;
                (radius, fade(delta.length() / radius).powi(2))
            }
            0 if w[11] > 0 && w[12] > 0 => {
                let half = pair(w, 11) / 2048.;
                let d = delta.abs() / half;
                (half.x, fade(d.x) * fade(d.y))
            }
            _ => return [0.; 2],
        };
        let pan = if w[3] != 0 {
            (delta.x / width).clamp(-1., 1.)
        } else {
            0.
        };
        [gain * (1. - pan.max(0.)), gain * (1. + pan.min(0.))]
    }
}
struct Playing {
    id: usize,
    track: Track,
    offset: f64,
    repeat: bool,
    balance: [f32; 2],
}
#[derive(Default)]
pub(in crate::desktop) struct Ambient {
    voices: Vec<Playing>,
    speed: f64,
}
impl Ambient {
    fn trigger(
        &mut self,
        bank: &Bank,
        serial: usize,
        age: f64,
        event: rivive::SoundEvent,
        center: Vec2,
        game_volume: u8,
    ) {
        let Some(Some(track)) = bank.get(event.id as usize) else {
            return;
        };
        let offset = age * HZ as f64;
        if offset >= track.len() as f64 || self.voices.len() >= 24 || game_volume == 0 {
            return;
        }
        let pan = event.position.map_or([1.; 2], |p| {
            crate::desktop::audio::world_balance(Vec2::from_array(p.map(|x| x as f32)), center)
        });
        let balance = pan.map(|v| v * f32::from(game_volume) / 100.);
        if balance == [0.; 2] {
            return;
        }
        self.voices.push(Playing {
            id: MAX_SOURCES.wrapping_add(serial),
            track: track.clone(),
            offset,
            repeat: false,
            balance,
        });
    }
    pub(in crate::desktop) fn sync(&mut self, mut next: Self) {
        // Keep the sample clock between snapshots. A seek or a stall resets it.
        for new in &mut next.voices {
            if let Some(old) = self
                .voices
                .iter()
                .find(|v| v.id == new.id && Arc::ptr_eq(&v.track, &new.track))
                && (new.offset - old.offset).abs() < 0.08 * HZ as f64
            {
                new.offset = old.offset;
            }
        }
        *self = next;
    }
    pub(in crate::desktop) fn frame(&mut self, rate: f32) -> [f32; 2] {
        let mut bus = [0.; 2];
        for v in &mut self.voices {
            if v.offset >= v.track.len() as f64 {
                if !v.repeat {
                    continue;
                }
                v.offset %= v.track.len() as f64;
            }
            let sample = v.track[v.offset as usize];
            for i in 0..2 {
                bus[i] += sample[i] as f32 / 65536. * v.balance[i];
            }
            v.offset += f64::from(rate) * self.speed;
        }
        bus
    }
}
impl Scene {
    pub(in crate::desktop) fn ambient(
        &self,
        c: &rivive::Client,
        center: Vec2,
        now: Instant,
        [level, game_volume]: [u8; 2],
        export: bool,
    ) -> Ambient {
        let mut mix = Ambient::default();
        let Some(bank) = self.sounds.bank.get() else {
            return mix;
        };
        if !export && c.playback().is_some_and(|p| p.paused) {
            return mix;
        }
        mix.speed = if export {
            1.
        } else {
            c.playback().map_or(1., |p| p.speed)
        };
        for (serial, age, event) in c.map_sounds() {
            mix.trigger(bank, serial, age, event, center, game_volume);
        }
        if level == 0 || mix.voices.len() >= 24 {
            return mix;
        }
        let Some(game) = c.snapshot().and_then(|s| s.get(6, 0)) else {
            return mix;
        };
        let tick = c.render_tick(now);
        let time = (tick - f64::from(game[2])) / 50.;
        let ms = (tick * 20.) as i64;
        for (id, s) in self.sounds.sources.iter().enumerate() {
            if s.detail && !self.detail {
                continue;
            }
            let Some(Some(track)) = bank.get(s.track) else {
                continue;
            };
            let w = &s.words;
            let mut offset = (time - f64::from(w[4])) * HZ as f64;
            let repeat = w[2] != 0;
            if offset < 0. || (!repeat && offset >= track.len() as f64) {
                continue;
            }
            offset %= track.len() as f64;
            let group = &self.groups[s.group];
            let pos =
                pair(w, 0) / 1024. + self.env([w[6], w[7]], ms, Vec4::ZERO).truncate().truncate();
            let delta = pos - group.offset - center * group.parallax;
            let vol =
                self.env([w[8], w[9]], ms, Vec4::ONE).x.clamp(0., 1.) * f32::from(level) / 100.;
            let balance = s.balance(delta).map(|x| x * vol);
            if balance == [0.; 2] {
                continue;
            }
            mix.voices.push(Playing {
                id,
                track: track.clone(),
                offset,
                repeat,
                balance,
            });
            if mix.voices.len() == 24 {
                break;
            }
        }
        mix
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_falloff_and_pan() {
        let mut s = Source {
            detail: false,
            group: 0,
            track: 0,
            words: [0; 13],
        };
        s.words[10] = 1;
        s.words[11] = 100;
        s.words[3] = 1;
        assert_eq!(s.balance(vec2(50., 0.)), [0.125, 0.25]);
        assert_eq!(s.balance(vec2(100., 0.)), [0.; 2]);
        s.words[5] = 255;
        assert_eq!(s.balance(vec2(-50., 0.)), [1., 0.5]);
        s.words[5] = 0;
        s.words[10] = 0;
        s.words[11] = 200 * 1024;
        s.words[12] = 100 * 1024;
        s.words[3] = 0;
        assert_eq!(s.balance(vec2(-50., 25.)), [0.25; 2]);
        assert_eq!(s.balance(vec2(0., 50.)), [0.; 2]);
    }
    #[test]
    fn triggered_map_tracks_are_panned_and_do_not_loop() {
        use rivive::SoundEvent;
        let bank = vec![None, Some(Track::from(vec![[16384, 16384], [8192, 8192]]))];
        let mut mix = Ambient {
            speed: 1.,
            ..Default::default()
        };
        let event = SoundEvent::global(1);
        for id in [0, -1, 2, i32::MAX] {
            mix.trigger(&bank, 1, 0., SoundEvent::global(id), Vec2::ZERO, 100);
        }
        mix.trigger(&bank, 1, 0., event, Vec2::ZERO, 0);
        mix.trigger(&bank, 1, 1., event, Vec2::ZERO, 100);
        assert!(mix.voices.is_empty());
        mix.trigger(&bank, 1, 0., event, Vec2::ZERO, 50);
        assert_eq!(mix.frame(1.), [0.125; 2]);
        let mut next = Ambient {
            speed: 1.,
            ..Default::default()
        };
        next.trigger(&bank, 1, 0., event, Vec2::ZERO, 50);
        mix.sync(next);
        assert_eq!(mix.frame(1.), [0.0625; 2]);
        assert_eq!(mix.frame(1.), [0.; 2]);
        let mut world = Ambient {
            speed: 1.,
            ..Default::default()
        };
        let right = SoundEvent {
            id: 1,
            position: Some([750, 0]),
        };
        world.trigger(&bank, 2, 1. / HZ as f64, right, Vec2::ZERO, 100);
        let [l, r] = world.frame(1.);
        assert!(l > 0. && r > l);
        assert_eq!(world.frame(1.), [0.; 2]);
    }
    #[test]
    fn loop_seek_and_stop() {
        let track: Track = vec![[16384, -16384], [8192, -8192]].into();
        let voice = |offset, repeat| Ambient {
            speed: 1.,
            voices: vec![Playing {
                id: 0,
                track: track.clone(),
                offset,
                repeat,
                balance: [1., 0.5],
            }],
        };
        let mut player = voice(1., true);
        assert_eq!(player.frame(1.), [0.125, -0.0625]);
        assert_eq!(player.frame(1.), [0.25, -0.125]);
        player.sync(voice(10000., false));
        assert_eq!(player.frame(1.), [0.; 2]);
        player.sync(voice(1., false));
        assert_eq!(player.frame(1.), [0.125, -0.0625]);
        assert_eq!(player.frame(1.), [0.; 2]);
        player.sync(Ambient::default());
        assert_eq!(player.frame(1.), [0.; 2]);
    }
    #[test]
    fn invalid_opus_is_optional() {
        assert!(decode(b"not an Opus file", &mut 16, || false).is_err());
    }
    #[test]
    #[ignore = "requires original DDNet map"]
    fn original_sunny_side_up() -> Result<()> {
        let bytes = std::fs::read("../ddnet/data/maps/Sunny Side Up.map")?;
        let file = Datafile::parse(&bytes)?;
        let mut groups = Vec::new();
        for entry in file.items() {
            let (kind, raw) = entry?;
            if kind == 4 {
                let w: Vec<_> = words(raw).collect();
                groups.push(Group {
                    offset: pair(&w, 1),
                    parallax: pair(&w, 3) / 100.,
                    clip: None,
                    layers: w[5] as usize..(w[5] + w[6]) as usize,
                });
            }
        }
        let mut sounds = Soundscape::read(&file, &groups)?;
        assert_eq!(sounds.sources.len(), 1);
        let source = &sounds.sources[0];
        let packet = sounds.packets[0].as_deref().unwrap();
        assert!(decode(packet, &mut 10, || false).is_err());
        assert!(decode(packet, &mut MAX_FRAMES.clone(), || true).is_err());
        println!(
            "Sunny track group {:?}, parallax {:?}",
            groups[source.group].offset, groups[source.group].parallax
        );
        sounds.prepare(false);
        let frames = sounds.bank.get().unwrap()[0]
            .as_ref()
            .context("missing decoded track")?;
        println!("Decoded {} stereo frames", frames.len());
        assert_eq!(frames.len(), 2_619_000);
        assert!(frames.iter().any(|f| f[0] != f[1]));
        Ok(())
    }
}
