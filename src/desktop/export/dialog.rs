use super::*;
use crate::desktop::ui::{INK, MINT, MUTED, button, center, fit, text};
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU32, Ordering::Relaxed},
};
use std::thread::JoinHandle;

const SIZES: [(u32, u32); 5] = [
    (640, 360),
    (960, 540),
    (1280, 720),
    (1920, 1080),
    (3840, 2160),
];
const RATES: [u32; 9] = [24, 25, 30, 50, 60, 90, 120, 144, 240];
#[derive(Default)]
pub(super) struct Progress {
    cancelled: AtomicBool,
    percent: AtomicU32,
}
impl Progress {
    pub(super) fn update(&self, frames: u64, total: u64) -> Result<()> {
        ensure!(!self.cancelled.load(Relaxed), "cancelled");
        self.percent.store((frames * 100 / total) as u32, Relaxed);
        Ok(())
    }
}
pub(super) struct Live {
    progress: Arc<Progress>,
    settings: Settings,
    hud: hud::Settings,
    levels: audio::Levels,
    options: settings::Options,
    background: String,
    gpu_name: String,
    zoom: f32,
    ru: bool,
}
impl Live {
    pub(super) fn apply(self, app: &mut App) -> Arc<Progress> {
        app.video = self.settings;
        app.hud = self.hud;
        app.levels = self.levels;
        app.zoom = self.zoom;
        app.options = self.options;
        let _ = app.entity_background.select(&self.background);
        app.display.gpu_name = self.gpu_name;
        app.ru = self.ru;
        self.progress
    }
}
pub(in crate::desktop) struct Dialog {
    source: PathBuf,
    size: usize,
    options: Settings,
    selected: usize,
    hud: bool,
    chat: bool,
    alerts: bool,
    sound: bool,
    job: Option<JoinHandle<Result<PathBuf>>>,
    progress: Arc<Progress>,
    result: Option<Result<PathBuf>>,
}
impl Drop for Dialog {
    fn drop(&mut self) {
        if let Some(job) = self.job.take() {
            self.progress.cancelled.store(true, Relaxed);
            let _ = job.join();
        }
    }
}
impl Dialog {
    pub fn new(app: &App, source: PathBuf) -> Self {
        Self {
            source,
            size: 2,
            options: app.video,
            selected: 0,
            hud: app.hud.cl_video_showhud != 0,
            chat: app.hud.cl_video_showchat != 0,
            alerts: app.hud.cl_video_show_important_alerts != 0,
            sound: app.hud.cl_video_sound_enable != 0,
            job: None,
            progress: Default::default(),
            result: None,
        }
    }
    fn start(&mut self, app: &App) -> Result<()> {
        let dir = demos::directory()?.with_file_name("videos");
        fs::create_dir_all(&dir)?;
        let time = chrono::DateTime::<chrono::Utc>::from(std::time::SystemTime::now());
        let target = dir.join(format!(
            "rivive_{}.mp4",
            time.format("%Y-%m-%d_%H-%M-%S_%3f")
        ));
        let mut config = app.config.clone();
        config.password.clear();
        let muted = app.muted;
        let mut hud = app.hud.clone();
        hud.cl_video_showhud = self.hud.into();
        hud.cl_video_showchat = self.chat.into();
        hud.cl_video_show_important_alerts = self.alerts.into();
        hud.cl_video_sound_enable = self.sound.into();
        let options = Options {
            size: Some(SIZES[self.size]),
            live: Some(Live {
                progress: self.progress.clone(),
                settings: self.options,
                hud,
                levels: app.levels,
                options: app.options.clone(),
                background: app.entity_background.name.clone(),
                gpu_name: app.display.gpu_name.clone(),
                zoom: app.zoom,
                ru: app.ru,
            }),
            ..Default::default()
        };
        let source = self.source.clone();
        self.job = Some(
            std::thread::Builder::new()
                .name("video export".into())
                .spawn(move || {
                    render_demo(config, &source, &target, muted, options)?;
                    Ok(target)
                })?,
        );
        Ok(())
    }
    fn adjust(&mut self, i: usize, up: bool) {
        let dir = if up { 1 } else { -1 };
        match i {
            0 => self.size = (self.size as isize + dir).rem_euclid(SIZES.len() as isize) as usize,
            1 => {
                self.options.fps = if up {
                    RATES
                        .into_iter()
                        .find(|&v| v > self.options.fps)
                        .unwrap_or(RATES[0])
                } else {
                    RATES
                        .into_iter()
                        .rev()
                        .find(|&v| v < self.options.fps)
                        .unwrap_or(240)
                }
            }
            2 => self.options.crf = self.options.crf.saturating_add_signed(dir as i32).min(51),
            3 => self.hud = !self.hud,
            4 => self.chat = !self.chat,
            5 => self.sound = !self.sound,
            6 => self.alerts = !self.alerts,
            _ => unreachable!(),
        }
    }
    pub fn show(&mut self, c: &Canvas, app: &App, mouse: Vec2) -> bool {
        let k = &app.keys;
        let tr = language(app.ru);
        c.draw_rectangle(146., 50., 732., 620., INK.with_alpha(0.985));
        c.draw_rectangle(146., 50., 732., 4., MINT);
        text(c, tr("Export MP4", "Экспорт MP4"), 178., 105., 31, WHITE);
        let file = self
            .source
            .file_name()
            .unwrap_or_default()
            .to_string_lossy();
        text(c, &fit(c, &file, 650., 18), 178., 142., 18, MUTED);
        if self.job.as_ref().is_some_and(|j| j.is_finished()) {
            self.result = Some(
                self.job
                    .take()
                    .unwrap()
                    .join()
                    .unwrap_or_else(|_| Err(anyhow::anyhow!("video worker stopped"))),
            );
        }
        let cancel = button(
            k,
            c,
            Rect::new(176., 584., 235., 50.),
            if self.job.is_some() {
                tr("Cancel   Esc", "Отменить   Esc")
            } else {
                tr("Back   Esc", "Назад   Esc")
            },
            mouse,
            false,
        ) || k.pressed(KeyCode::Escape);
        if let Some(result) = &self.result {
            let cancelled = self.progress.cancelled.load(Relaxed);
            let (title, path) = match result {
                Ok(p) => (
                    tr("Video saved", "Видео сохранено"),
                    p.display().to_string(),
                ),
                Err(_) if cancelled => (tr("Export cancelled", "Экспорт отменён"), String::new()),
                Err(e) => (tr("Export failed", "Ошибка экспорта"), format!("{e:#}")),
            };
            center(
                c,
                title,
                512.,
                304.,
                26,
                if result.is_ok() { MINT } else { PINK },
            );
            for (i, line) in chat::wrap(&path, 634., |s| c.width(s, 17))
                .into_iter()
                .take(6)
                .enumerate()
            {
                center(c, line, 512., 357. + i as f32 * 24., 17, WHITE);
            }
            return !cancel && !k.enter();
        }
        if self.job.is_some() {
            if cancel {
                self.progress.cancelled.store(true, Relaxed);
            }
            let n = self.progress.percent.load(Relaxed);
            let label = if self.progress.cancelled.load(Relaxed) {
                tr("Cancelling…", "Останавливаем…")
            } else if n == 100 {
                tr("Finalizing…", "Сохранение…")
            } else {
                tr("Rendering", "Отрисовка")
            };
            center(c, &format!("{label}    {n}%"), 512., 300., 26, WHITE);
            c.draw_rectangle(202., 345., 620., 10., WHITE.with_alpha(0.1));
            c.draw_rectangle(202., 345., 6.2 * n as f32, 10., MINT);
            return true;
        }
        if cancel {
            return false;
        }
        let dy =
            isize::from(k.pressed(KeyCode::ArrowDown) || k.pressed(KeyCode::Tab) || k.wheel < 0.)
                - isize::from(k.pressed(KeyCode::ArrowUp) || k.wheel > 0.);
        self.selected = (self.selected as isize + dy).rem_euclid(7) as usize;
        if k.pressed(KeyCode::ArrowLeft)
            || k.pressed(KeyCode::ArrowRight)
            || k.pressed(KeyCode::Space)
        {
            self.adjust(self.selected, !k.pressed(KeyCode::ArrowLeft));
        }
        let (w, h) = SIZES[self.size];
        let yes = |v: bool| {
            if v {
                tr("On", "Вкл")
            } else {
                tr("Off", "Выкл")
            }
        };
        let items = [
            (tr("Resolution", "Разрешение"), format!("{w} × {h}")),
            (
                tr("Frame rate", "Частота кадров"),
                format!("{} fps", self.options.fps),
            ),
            (
                tr("CRF · lower is better", "CRF · ниже — лучше качество"),
                self.options.crf.to_string(),
            ),
            (tr("Show HUD", "Показывать HUD"), yes(self.hud).into()),
            (
                tr("Show chat", "Показывать чат"),
                yes(self.chat && app.hud.cl_showchat != 0).into(),
            ),
            (
                tr("Audio track", "Звуковая дорожка"),
                if self.sound && (app.muted || app.levels.master == 0) {
                    tr("Muted", "Без звука")
                } else {
                    yes(self.sound)
                }
                .into(),
            ),
            (
                tr("Show important alerts", "Показывать предупреждения"),
                yes(self.alerts).into(),
            ),
        ];
        for (i, (label, value)) in items.iter().enumerate() {
            let y = 166. + i as f32 * 50.;
            let r = Rect::new(176., y, 670., 48.);
            c.draw_rectangle(
                r.x,
                r.y,
                r.w,
                r.h,
                if self.selected == i {
                    MINT.with_alpha(0.16)
                } else {
                    WHITE.with_alpha(0.05)
                },
            );
            text(c, label, 192., y + 31., 18, WHITE);
            center(c, value, 702., y + 31., 18, MINT);
            let minus = Rect::new(566., y + 4., 46., 40.);
            let plus = Rect::new(792., y + 4., 46., 40.);
            for (rect, name) in [(minus, "−"), (plus, "+")] {
                if button(k, c, rect, name, mouse, false) {
                    self.selected = i;
                    self.adjust(i, name == "+");
                }
            }
            if k.clicked() && r.contains(mouse) {
                self.selected = i;
            }
        }
        text(
            c,
            tr(
                "↑ ↓  Select     ← →  Change     ·     FFmpeg required",
                "↑ ↓  Выбор     ← →  Изменить     ·     Нужен FFmpeg",
            ),
            178.,
            542.,
            17,
            MUTED,
        );
        if (button(
            k,
            c,
            Rect::new(517., 584., 329., 50.),
            tr("Start export   Enter", "Начать экспорт   Enter"),
            mouse,
            true,
        ) || k.enter())
            && let Err(e) = self.start(app)
        {
            self.result = Some(Err(e));
        }
        true
    }
}
