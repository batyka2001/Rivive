//! Offline playback uses the same world pass and positional mixer as live play.
use super::*;
mod dialog;
mod recorder;
use anyhow::ensure;
pub(super) use dialog::Dialog;
pub(super) use recorder::Recorder;
use std::{
    fs,
    io::{BufWriter, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

struct Temporary(PathBuf);
impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn ffmpeg() -> Command {
    let mut cmd = Command::new("ffmpeg");
    cmd.args(["-hide_banner", "-loglevel", "error", "-nostdin", "-n"]);
    cmd
}
const PRESETS: [&str; 10] = [
    "ultrafast",
    "superfast",
    "veryfast",
    "faster",
    "fast",
    "medium",
    "slow",
    "slower",
    "veryslow",
    "placebo",
];
pub(super) const NAMES: &[&str] = &["cl_video_recorder_fps", "cl_video_crf", "cl_video_preset"];

#[derive(Debug, Clone, Copy)]
pub(super) struct Settings {
    fps: u32,
    crf: u32,
    preset: u32,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            fps: 50,
            crf: 18,
            preset: 2,
        }
    }
}
impl Settings {
    fn field(&mut self, name: &str) -> Result<(&mut u32, u32, u32)> {
        match name {
            "cl_video_recorder_fps" => Ok((&mut self.fps, 1, 1000)),
            "cl_video_crf" => Ok((&mut self.crf, 0, 51)),
            "cl_video_preset" => Ok((&mut self.preset, 0, 9)),
            _ => anyhow::bail!("unknown video option"),
        }
    }
    pub fn command(&mut self, name: &str, arg: &str) -> Result<String> {
        let (value, min, max) = self.field(name)?;
        if !arg.is_empty() {
            let n = arg.parse::<u32>()?;
            ensure!((min..=max).contains(&n), "{name} {min}..{max}");
            *value = n;
        }
        Ok(format!("{name}  {value}"))
    }
    pub fn load(&mut self, v: &serde_json::Value) {
        for &name in NAMES {
            if let Some(n) = v[name].as_u64() {
                let _ = self.command(name, &n.to_string());
            }
        }
    }
    pub fn save(mut self, v: &mut serde_json::Value) {
        for &name in NAMES {
            v[name] = serde_json::json!(*self.field(name).unwrap().0);
        }
    }
}

#[derive(Default)]
pub struct Options {
    size: Option<(u32, u32)>,
    overrides: Vec<(&'static str, String)>,
    hide_alerts: bool,
    hide_chat: bool,
    hide_hud: bool,
    no_sound: bool,
    live: Option<dialog::Live>,
}
impl Options {
    pub fn specified(&self) -> bool {
        self.size.is_some()
            || !self.overrides.is_empty()
            || self.hide_alerts
            || self.hide_chat
            || self.hide_hud
            || self.no_sound
    }
    pub fn parse(&mut self, flag: &str, args: &mut impl Iterator<Item = String>) -> Result<()> {
        match flag {
            "--video-size" => {
                let size = args.next().context("--video-size WIDTHxHEIGHT")?;
                let (w, h) = size
                    .split_once(['x', 'X'])
                    .context("--video-size WIDTHxHEIGHT")?;
                let (w, h) = (w.parse::<u32>()?, h.parse::<u32>()?);
                ensure!(
                    w >= 320
                        && h >= 180
                        && w <= 8192
                        && h <= 8192
                        && w.is_multiple_of(2)
                        && h.is_multiple_of(2),
                    "video dimensions must be even, 320x180 to 8192x8192"
                );
                self.size = Some((w, h));
            }
            "--no-video-alerts" => self.hide_alerts = true,
            "--no-video-chat" => self.hide_chat = true,
            "--no-video-hud" => self.hide_hud = true,
            "--no-video-sound" => self.no_sound = true,
            _ => {
                let key = match flag {
                    "--video-fps" => NAMES[0],
                    "--video-crf" => NAMES[1],
                    "--video-preset" => NAMES[2],
                    _ => anyhow::bail!("unknown video option {flag}"),
                };
                let value = args
                    .next()
                    .with_context(|| format!("{flag} requires a value"))?;
                ensure!(!value.is_empty(), "empty video option");
                Settings::default().command(key, &value)?;
                self.overrides.push((key, value));
            }
        }
        Ok(())
    }
}

/// Schedule images and stereo PCM independently against the 50 Hz game clock.
/// Count the last tick, then round up to a complete frame. Audio is rounded
/// only once for the entire file, even for rates such as 59 or 144 fps.
#[derive(Debug)]
struct Timeline {
    ticks: u64,
    fps: u64,
    frames: u64,
    stereo_frames: u64,
}
impl Timeline {
    fn new(ticks: u64, fps: u32) -> Self {
        let fps = u64::from(fps);
        let frames = (ticks * fps).div_ceil(50);
        let stereo_frames = (frames * 48000 + fps / 2) / fps;
        Self {
            ticks,
            fps,
            frames,
            stereo_frames,
        }
    }
    fn before_tick(&self, frame: u64, tick: u64) -> bool {
        frame * 50 < tick * self.fps
    }
    fn time(&self, frame: u64) -> f64 {
        (frame * 50) as f64 / self.fps as f64
    }
    fn samples(&self, tick: u64) -> usize {
        self.stereo_frames.saturating_sub(tick * 960).min(960) as usize
    }
}

// Keep incomplete files private. Publish only after the video and optional
// audio streams are finalized and the caller has confirmed completion.
struct Movie {
    encoder: std::process::Child,
    stream: Option<std::process::ChildStdin>,
    sound: Option<BufWriter<fs::File>>,
    temp: Temporary,
    dest: PathBuf,
}
impl Drop for Movie {
    fn drop(&mut self) {
        self.stream.take();
        if self.encoder.try_wait().ok().flatten().is_none() {
            let _ = self.encoder.kill();
            let _ = self.encoder.wait();
        }
    }
}
impl Movie {
    fn new(
        dest: &Path,
        width: u32,
        height: u32,
        settings: Settings,
        with_audio: bool,
    ) -> Result<Self> {
        let Settings { fps, crf, preset } = settings;
        ensure!(!dest.try_exists()?, "output already exists");
        let parent = dest
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."))
            .canonicalize()?;
        let dir = parent.join(format!(".rivive-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&dir)?;
        let temp = Temporary(dir);
        let video = temp.0.join("video.mp4");
        let pcm = temp.0.join("audio.s16le");
        let sound = if with_audio {
            Some(BufWriter::new(fs::File::create_new(&pcm)?))
        } else {
            None
        };
        let mut encoder = ffmpeg()
            .args([
                "-f",
                "rawvideo",
                "-pix_fmt",
                "rgba",
                "-s:v",
                &format!("{width}x{height}"),
                "-framerate",
                &fps.to_string(),
                "-i",
                "pipe:0",
                "-vf",
                "pad=ceil(iw/2)*2:ceil(ih/2)*2",
                "-c:v",
                "libx264",
                "-preset",
                PRESETS[preset as usize],
                "-crf",
                &crf.to_string(),
                "-threads",
                "4",
                "-pix_fmt",
                "yuv420p",
                "-movflags",
                "+faststart",
            ])
            .arg(&video)
            .stdin(Stdio::piped())
            .spawn()
            .context("video export requires FFmpeg with libx264")?;

        let stream = encoder.stdin.take().context("FFmpeg input unavailable")?;
        Ok(Self {
            encoder,
            stream: Some(stream),
            sound,
            temp,
            dest: dest.to_owned(),
        })
    }
    fn finish(mut self, check: impl Fn() -> Result<()>) -> Result<PathBuf> {
        self.stream.take();
        let with_audio = self.sound.is_some();
        if let Some(mut out) = self.sound.take() {
            out.flush()?;
        }
        let status = self.encoder.wait()?;
        ensure!(status.success(), "video encoder failed ({status})");
        check()?;
        let video = self.temp.0.join("video.mp4");
        let done = self.temp.0.join("done.mp4");
        let pcm = self.temp.0.join("audio.s16le");
        let output = if with_audio {
            let status = ffmpeg()
                .arg("-i")
                .arg(&video)
                .args(["-f", "s16le", "-ar", "48000", "-ac", "2", "-i"])
                .arg(pcm)
                .args([
                    "-map",
                    "0:v:0",
                    "-map",
                    "1:a:0",
                    "-c:v",
                    "copy",
                    "-c:a",
                    "aac",
                    "-movflags",
                    "+faststart",
                ])
                .arg(&done)
                .status()?;
            ensure!(status.success(), "audio encoding failed ({status})");
            &done
        } else {
            &video
        };

        check()?;
        fs::hard_link(output, &self.dest).context("could not publish recording")?;
        Ok(self.dest.clone())
    }
}

pub fn render_demo(
    config: Config,
    source: &Path,
    dest: &Path,
    muted: bool,
    options: Options,
) -> Result<()> {
    ensure!(
        dest.extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("mp4")),
        "expected output.mp4"
    );
    ensure!(!dest.try_exists()?, "output already exists");
    let (width, height) = options.size.unwrap_or((1280, 720));
    let size = vec2(width as f32, height as f32);
    let mut app = App::new(size, config, None, muted);
    let progress = if let Some(live) = options.live {
        Some(live.apply(&mut app))
    } else {
        prefs::Preferences::load().apply(&mut app);
        None
    };
    let report = |frames: u64, total: u64| -> Result<()> {
        if let Some(p) = &progress {
            p.update(frames, total)?;
        }
        Ok(())
    };
    report(0, 1)?;
    app.exporting = true;
    for (name, value) in options.overrides {
        app.video.command(name, &value)?;
    }
    if options.hide_alerts {
        app.hud.cl_video_show_important_alerts = 0;
    }
    if options.hide_chat {
        app.hud.cl_video_showchat = 0;
    }
    if options.hide_hud {
        app.hud.cl_video_showhud = 0;
    }
    let with_audio = app.hud.cl_video_sound_enable != 0 && !options.no_sound;
    let fps = app.video.fps;
    app.open_demo(source)?;
    let mut renderer = Renderer::new(Canvas::new(
        vulkan::Gpu::with_adapter(
            None,
            &app.display.gpu_name,
            app.options.gfx_fsaa_samples as u32,
        )?,
        size,
    )?)?;
    renderer.load_custom(&mut app);
    if app.options.cl_overlay_entities == 100 {
        app.entity_background
            .prepare(&renderer.canvas, app.config.maps.as_deref())?;
    }
    let client = app.client.as_mut().context("missing demo")?;
    client.pause_demo(true)?;
    let ticks = (client.playback().unwrap().duration * 50.).round() as u64 + 1;
    let timeline = Timeline::new(ticks, fps);
    let data = client.map_data.take().context("missing demo map")?;
    let mut scene = Scene::load(&renderer.canvas, &data)?;
    scene.configure(&app.options);
    let map_game = if app.options.snd_game != 0 {
        app.levels.game
    } else {
        0
    };
    if with_audio && !app.muted && (app.levels.ambient > 0 || map_game > 0) {
        scene.sounds.prepare(false)
    }
    app.map = Some(scene);
    let capture = vulkan::Capture::new(&renderer.canvas.gpu, width, height)?;
    let mut mixer = audio::OfflineMixer::new(app.levels, app.muted);
    let mut movie = Movie::new(dest, width, height, app.video, with_audio)?;
    let mut frames = 0u64;
    for tick in 0..timeline.stereo_frames.div_ceil(960).max(timeline.ticks) {
        report(frames, timeline.frames)?;
        if tick < timeline.ticks {
            app.client
                .as_mut()
                .unwrap()
                .advance_demo_clock(tick as f64)?;
        }
        if let Some(sound) = &mut movie.sound {
            let center = app.controls.center(app.active_client(), Instant::now());
            let ambient = app.map.as_ref().unwrap().ambient(
                app.active_client(),
                center,
                Instant::now(),
                [app.levels.ambient, map_game],
                true,
            );
            let samples = mixer.tick(
                center,
                app.client
                    .as_mut()
                    .unwrap()
                    .sounds
                    .drain(..)
                    .filter(|s| app.options.sound(s.id)),
                ambient,
            );
            for sample in &samples[..2 * timeline.samples(tick)] {
                sound.write_all(&sample.to_le_bytes())?;
            }
        } else {
            app.client.as_mut().unwrap().sounds.clear();
        }
        while frames < timeline.frames && timeline.before_tick(frames, tick + 1) {
            app.client
                .as_mut()
                .unwrap()
                .advance_demo_clock(timeline.time(frames))?;
            let now = Instant::now();
            let center = app.controls.center(app.active_client(), now);
            renderer.canvas.begin(size);
            renderer.world(&app, center, now);
            let canvas = &mut renderer.canvas;
            capture.render(
                &mut canvas.gpu,
                canvas.frame.get_mut(),
                movie.stream.as_mut().unwrap(),
            )?;
            frames += 1;
            report(frames, timeline.frames)?;
            if frames.is_multiple_of(timeline.fps * 10) {
                eprintln!("Rendered {} seconds", frames / timeline.fps);
            }
        }
    }
    ensure!(frames == timeline.frames, "incomplete video");
    movie.finish(|| report(frames, timeline.frames))?;
    println!(
        "Rendered {frames} frames at {fps} fps ({width}x{height}) to {}",
        dest.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sample_schedule_never_drifts_or_skips_a_game_tick() {
        for ticks in [1, 2, 7, 345, 3001] {
            for fps in [1, 24, 25, 30, 50, 59, 60, 120, 144, 1000] {
                let t = Timeline::new(ticks, fps);
                let mut frame = 0;
                let mut samples = 0;
                for tick in 0..t.stereo_frames.div_ceil(960) {
                    samples += t.samples(tick) as u64;
                    while frame < t.frames && t.before_tick(frame, tick + 1) {
                        assert!(t.time(frame) >= tick as f64);
                        frame += 1;
                    }
                }
                assert_eq!(frame, t.frames);
                assert_eq!(samples, t.stereo_frames);
                assert!((samples as f64 - 48000. * frame as f64 / f64::from(fps)).abs() <= 0.50001);
                assert!(t.time(frame) >= ticks as f64 && t.time(frame - 1) < ticks as f64);
            }
        }
    }
    #[test]
    fn video_options_and_limits() -> Result<()> {
        let mut o = Options::default();
        for (f, v) in [
            ("--video-size", "1279x720"),
            ("--video-size", "32768x2048"),
            ("--video-fps", "0"),
            ("--video-crf", "52"),
            ("--video-preset", "10"),
        ] {
            assert!(o.parse(f, &mut [v.into()].into_iter()).is_err());
        }
        assert!(!o.specified());
        o.parse("--no-video-alerts", &mut std::iter::empty())?;
        assert!(o.specified() && o.hide_alerts && !o.hide_chat && !o.hide_hud);
        o.parse("--video-size", &mut ["1920x1080".into()].into_iter())?;
        assert_eq!(o.size, Some((1920, 1080)));
        let mut s = Settings::default();
        s.command("cl_video_recorder_fps", "144")?;
        let mut v = serde_json::json!({});
        s.save(&mut v);
        let mut restored = Settings::default();
        restored.load(&v);
        assert_eq!(restored.fps, 144);
        Ok(())
    }
}
