//! Interactive recording uses one fixed-size video frame per playback step.
//! Window overlays are added after readback and never reach the encoder.
use super::*;
use std::thread::JoinHandle;

#[derive(Default)]
pub(in crate::desktop) struct Recorder {
    session: Option<Session>,
    finishing: Option<JoinHandle<Result<PathBuf>>>,
}

struct Session {
    movie: Movie,
    capture: Option<vulkan::Capture>,
    size: (u32, u32),
    fps: u32,
    count: u64,
    next: Instant,
    due: bool,
    mixer: audio::OfflineMixer,
    samples: Vec<i16>,
}

fn destination(name: &str) -> Result<PathBuf> {
    let stem = name.strip_suffix(".mp4").unwrap_or(name);
    ensure!(
        name.is_empty()
            || (!stem.trim().is_empty()
                && stem.len() <= 128
                && !matches!(stem, "." | "..")
                && !stem.contains(['/', '\\', ':'])
                && !stem.chars().any(char::is_control)),
        "invalid video name"
    );
    let dir = demos::directory()?.with_file_name("videos");
    fs::create_dir_all(&dir)?;
    let stamp = chrono::Utc::now();
    Ok(dir.join(if name.is_empty() {
        format!("video_{}.mp4", stamp.format("%Y-%m-%d_%H-%M-%S_%3f"))
    } else {
        format!("{stem}.mp4")
    }))
}

fn sample_offset(frame: u64, fps: u32) -> u64 {
    (frame * 48000 + u64::from(fps) / 2) / u64::from(fps)
}

impl Recorder {
    pub(in crate::desktop) fn active(&self) -> bool {
        self.session.is_some()
    }
    pub(in crate::desktop) fn has_audio(&self) -> bool {
        self.session
            .as_ref()
            .is_some_and(|s| s.movie.sound.is_some())
    }
    pub(in crate::desktop) fn advance(&mut self, c: &mut Client, pause: bool) -> Result<()> {
        let Some(s) = self.session.as_mut() else {
            return c.update(&Input::default());
        };
        let info = c.playback().context("missing demo")?;
        let now = Instant::now();
        s.due = false;
        if info.paused && (pause || !info.live && info.seconds >= info.duration) {
            s.next = now;
            return c.update(&Input::default());
        }
        if now >= s.next {
            let step = Duration::from_secs_f64(1. / f64::from(s.fps));
            s.next = (s.next + step).max(now);
            s.due = true;
            if s.count > 0 {
                c.advance_video_frame(s.fps)?;
            }
        }
        Ok(())
    }
    pub(in crate::desktop) fn mix(
        &mut self,
        center: Vec2,
        events: impl Iterator<Item = rivive::SoundEvent>,
        ambient: scene::Ambient,
    ) {
        if let Some(s) = self.session.as_mut().filter(|s| s.due) {
            let frames = sample_offset(s.count + 1, s.fps) - sample_offset(s.count, s.fps);
            s.samples.resize(2 * frames as usize, 0);
            s.mixer.render(center, events, ambient, &mut s.samples);
        }
    }
    fn stop(&mut self) -> Result<()> {
        let session = self.session.take().context("no video recording")?;
        ensure!(session.count > 0, "no video frames recorded");
        let movie = session.movie;
        self.finishing = Some(
            std::thread::Builder::new()
                .name("video finalize".into())
                .spawn(move || movie.finish(|| Ok(())))?,
        );
        Ok(())
    }
    fn join(&mut self) -> Result<PathBuf> {
        self.finishing
            .take()
            .context("no video job")?
            .join()
            .map_err(|_| anyhow::anyhow!("video worker failed"))?
    }
}
impl Drop for Recorder {
    fn drop(&mut self) {
        if self.active() {
            let _ = self.stop();
        }
        if self.finishing.is_some()
            && let Err(e) = self.join()
        {
            eprintln!("Video: {e:#}");
        }
    }
}
impl Session {
    fn capture(&mut self, canvas: &mut Canvas) -> Result<()> {
        if !self.due {
            return Ok(());
        }
        self.due = false;
        let (w, h) = self.size;
        ensure!(
            w == canvas.size.x as u32 && h == canvas.size.y as u32,
            "window resized"
        );
        if self.capture.is_none() {
            self.capture = Some(vulkan::Capture::new(&canvas.gpu, w, h)?);
        }
        self.capture.as_ref().unwrap().render(
            &mut canvas.gpu,
            canvas.frame.get_mut(),
            self.movie.stream.as_mut().unwrap(),
        )?;
        if let Some(sound) = self.movie.sound.as_mut() {
            for sample in &self.samples {
                sound.write_all(&sample.to_le_bytes())?;
            }
        }
        self.count += 1;
        Ok(())
    }
}

impl App {
    pub(in crate::desktop) fn video_command(&mut self, cmd: &str, arg: &str) -> Result<String> {
        let tr = language(self.ru);
        ensure!(
            arg.is_empty() || cmd == "start_video",
            "{cmd} takes no arguments"
        );
        match cmd {
            "start_video" => {
                ensure!(
                    self.client.as_ref().and_then(Client::playback).is_some(),
                    "open a demo first"
                );
                ensure!(
                    !self.recorder.active() && self.recorder.finishing.is_none(),
                    "video recorder busy"
                );
                let path = destination(arg)?;
                let size = (self.keys.size.x as u32, self.keys.size.y as u32);
                ensure!(
                    size.0 >= 2 && size.1 >= 2 && size.0 <= 8192 && size.1 <= 8192,
                    "invalid window size"
                );
                let movie = Movie::new(
                    &path,
                    size.0,
                    size.1,
                    self.video,
                    self.hud.cl_video_sound_enable != 0,
                )?;
                self.recorder.session = Some(Session {
                    movie,
                    size,
                    capture: None,
                    fps: self.video.fps,
                    count: 0,
                    next: Instant::now(),
                    due: false,
                    mixer: audio::OfflineMixer::new(self.levels, self.muted),
                    samples: Vec::new(),
                });
                Ok(format!("{}  {}", tr("Recording", "Запись"), path.display()))
            }
            "stop_video" => {
                self.recorder.stop()?;
                Ok(tr("Saving video…", "Сохранение видео…").into())
            }
            _ => Ok(if let Some(s) = &self.recorder.session {
                format!(
                    "{} · {} × {} · {} FPS · {:.2} s",
                    s.movie.dest.display(),
                    s.size.0,
                    s.size.1,
                    s.fps,
                    s.count as f64 / f64::from(s.fps)
                )
            } else if self.recorder.finishing.is_some() {
                tr("Saving video…", "Сохранение видео…").into()
            } else {
                tr("Not recording", "Запись выключена").into()
            }),
        }
    }
    pub(in crate::desktop) fn stop_active_video(&mut self) {
        if self.recorder.active()
            && let Err(e) = self.recorder.stop()
        {
            self.console.error(e.to_string());
        }
    }
    pub(in crate::desktop) fn poll_video(&mut self) {
        if self
            .recorder
            .finishing
            .as_ref()
            .is_some_and(|j| j.is_finished())
        {
            let message = match self.recorder.join() {
                Ok(path) => format!(
                    "{}  {}",
                    language(self.ru)("Video saved", "Видео сохранено"),
                    path.display()
                ),
                Err(e) => format!("Video · {e:#}"),
            };
            self.console.print(&message);
            self.notice = Some((message, Instant::now()));
        }
    }
    pub(in crate::desktop) fn capture_video(&mut self, canvas: &mut Canvas) {
        let Some(session) = self.recorder.session.as_mut() else {
            return;
        };
        if let Err(e) = session.capture(canvas) {
            self.console.error(format!("Video · {e:#}"));
            self.stop_active_video();
            return;
        }
        let paused = self.options.cl_video_pausewithdemo != 0
            && self
                .client
                .as_ref()
                .and_then(Client::playback)
                .is_some_and(|p| p.paused);
        let secs = session.count / u64::from(session.fps);
        let label = format!(
            "{}  {:02}:{:02}",
            if paused { "PAUSE" } else { "REC" },
            secs / 60,
            secs % 60
        );
        canvas.screen_layout();
        let x = (canvas.size.x - canvas.width(&label, 15)) * 0.5;
        canvas.outlined(
            &label,
            x,
            58.,
            15,
            if paused {
                WHITE
            } else {
                Color::from_hex(0xff6565)
            },
        );
    }
}
