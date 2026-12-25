//! Window sizes are physical pixels. Borderless fullscreen uses the selected
//! display's desktop mode, so changing a window preset never changes its Hz.
use super::*;
use winit::{
    dpi::PhysicalSize,
    monitor::{MonitorHandle, VideoModeHandle},
    window::{Fullscreen, Window},
};

#[derive(Default)]
pub(in crate::desktop) struct Display {
    monitors: Vec<MonitorHandle>,
    sizes: Vec<(u32, u32)>,
    pending: usize,
    pub(in crate::desktop) preferred: Option<(u32, u32)>,
    applied: Option<[i32; 7]>,
    modes: Vec<[u32; 3]>,
    desktop: Option<(MonitorHandle, PhysicalSize<u32>, u32)>,
    pending_mode: usize,
    last_fullscreen: i32,
    pub(in crate::desktop) wayland: bool,
    pub(in crate::desktop) gpu_name: String,
    pub(in crate::desktop) active_gpu: String,
    pub(in crate::desktop) adapters: Vec<String>,
    warning: String,
    resize: bool,
    scanned: Option<Instant>,
}

fn presets(max: (u32, u32), extra: impl Iterator<Item = (u32, u32)>) -> Vec<(u32, u32)> {
    let mut list = vec![
        (640, 480),
        (800, 600),
        (960, 540),
        (1024, 720),
        (1024, 768),
        (1152, 720),
        (1280, 720),
        (1280, 800),
        (1280, 960),
        (1366, 768),
        (1440, 900),
        (1600, 900),
        (1680, 1050),
        (1920, 1080),
        (1920, 1200),
        (2560, 1440),
        (3440, 1440),
        (3840, 2160),
    ];
    list.extend(extra);
    list.push(max);
    list.retain(|&(w, h)| (480..=max.0).contains(&w) && (320..=max.1).contains(&h));
    list.sort_unstable();
    list.dedup();
    list
}

fn mode_key(mode: &VideoModeHandle) -> [u32; 3] {
    let size = mode.size();
    [
        size.width,
        size.height,
        (mode.refresh_rate_millihertz() + 500) / 1000,
    ]
}
fn mode_text([w, h, hz]: [u32; 3]) -> String {
    format!("{w} × {h}  ·  {hz} Hz")
}
impl Display {
    pub(in crate::desktop) fn mode_list(&self) -> impl Iterator<Item = String> + '_ {
        self.modes.iter().copied().map(mode_text)
    }
}
impl App {
    pub(in crate::desktop) fn toggle_fullscreen(&mut self) {
        self.options.gfx_fullscreen = if self.options.gfx_fullscreen == 0 {
            self.display.last_fullscreen.max(1)
        } else {
            0
        };
    }
    pub(in crate::desktop) fn sync_display(&mut self, win: &Window, now: Instant) {
        let d = &mut self.display;
        let o = &self.options;
        let tr = language(self.ru);
        let mode = o.gfx_fullscreen;
        if mode > 0 {
            d.last_fullscreen = mode;
        }
        if d.last_fullscreen == 0 {
            d.last_fullscreen = 2;
        }
        let state = [
            mode,
            o.gfx_borderless,
            o.gfx_screen,
            o.gfx_screen_width,
            o.gfx_screen_height,
            o.gfx_screen_refresh_rate,
            o.gfx_display_all_video_modes,
        ];
        let changed = d.applied != Some(state);
        if changed
            || ((self.start_settings || self.keys.game_menu)
                && o.ui_settings_page == 6
                && d.scanned
                    .is_none_or(|t| now.duration_since(t) > Duration::from_secs(2)))
        {
            d.scanned = Some(now);
            let monitors: Vec<_> = win.available_monitors().take(16).collect();
            let monitor = monitors
                .get(o.gfx_screen as usize)
                .cloned()
                .or_else(|| win.current_monitor());
            let previous = d.applied;
            let mut exclusive = None;
            if let Some(mon) = &monitor {
                // In exclusive mode the monitor reports the game's resolution.
                // Keep the desktop bounds so the normal list can still take
                // the user back to their original resolution and refresh rate.
                if previous.is_none_or(|p| p[0] != 1)
                    || d.desktop.as_ref().is_none_or(|(m, _, _)| m != mon)
                {
                    let hz = (mon.refresh_rate_millihertz().unwrap_or(60000) + 500) / 1000;
                    d.desktop = Some((mon.clone(), mon.size(), hz));
                }
                let (_, size, desktop_hz) = d.desktop.as_ref().unwrap();
                let mut modes: Vec<_> = mon
                    .video_modes()
                    .filter(|v| {
                        let [w, h, hz] = mode_key(v);
                        w >= 480 && h >= 320 && hz > 0
                    })
                    .collect();
                modes.sort_by_key(|m| (mode_key(m), std::cmp::Reverse(m.bit_depth())));
                modes.dedup_by_key(|m| mode_key(m));
                let requested = [
                    if o.gfx_screen_width == 0 {
                        size.width
                    } else {
                        o.gfx_screen_width as u32
                    },
                    if o.gfx_screen_height == 0 {
                        size.height
                    } else {
                        o.gfx_screen_height as u32
                    },
                    if o.gfx_screen_refresh_rate == 0 {
                        *desktop_hz
                    } else {
                        o.gfx_screen_refresh_rate as u32
                    },
                ];
                exclusive = modes
                    .iter()
                    .filter(|m| mode_key(m)[..2] == requested[..2])
                    .min_by_key(|m| mode_key(m)[2].abs_diff(requested[2]))
                    .cloned();
                let mut choices: Vec<_> = modes.iter().map(mode_key).collect();
                if o.gfx_display_all_video_modes == 0 {
                    choices.retain(|&[w, h, _]| {
                        w <= size.width && h <= size.height || [w, h] == requested[..2]
                    });
                }
                if choices != d.modes || changed {
                    d.pending_mode = exclusive
                        .as_ref()
                        .and_then(|mode| choices.iter().position(|&x| x == mode_key(mode)))
                        .unwrap_or_default();
                    d.modes = choices;
                }
                let list = presets(
                    (size.width, size.height),
                    modes.iter().map(|m| (m.size().width, m.size().height)),
                );
                if list != d.sizes || previous.is_none() {
                    let chosen = d
                        .preferred
                        .unwrap_or((self.keys.size.x as u32, self.keys.size.y as u32));
                    d.pending = list
                        .iter()
                        .position(|&s| s == chosen)
                        .unwrap_or_else(|| list.len().saturating_sub(1));
                    d.sizes = list;
                }
                if previous.is_none() && d.preferred.is_some_and(|x| d.sizes.contains(&x)) {
                    d.resize = true;
                }
            } else {
                d.desktop = None;
                d.modes.clear();
                d.sizes.clear();
            }
            if previous.is_none_or(|p| p[..3] != state[..3] || mode == 1 && p[3..6] != state[3..6])
                || monitors != d.monitors
            {
                d.warning.clear();
                if previous.is_some_and(|p| p[0] == 3) {
                    win.set_maximized(false);
                }
                match mode {
                    1 if !d.wayland && exclusive.is_some() => {
                        let chosen = exclusive.unwrap();
                        if o.gfx_screen_refresh_rate != 0
                            && mode_key(&chosen)[2] != o.gfx_screen_refresh_rate as u32
                        {
                            d.warning = format!(
                                "{}  {}",
                                tr("Closest mode", "Ближайший режим"),
                                mode_text(mode_key(&chosen))
                            );
                        }
                        win.set_fullscreen(Some(Fullscreen::Exclusive(chosen)));
                    }
                    1 | 2 => {
                        if mode == 1 {
                            d.warning = tr(
                                "Exclusive unavailable. Using desktop mode",
                                "Эксклюзивный режим недоступен. Используется режим рабочего стола",
                            )
                            .into();
                        }
                        win.set_fullscreen(Some(Fullscreen::Borderless(monitor.clone())));
                    }
                    _ => {
                        if previous.is_some_and(|p| matches!(p[0], 1 | 2)) {
                            win.set_fullscreen(None);
                        }
                        win.set_decorations(mode == 0 && o.gfx_borderless == 0);
                        if mode == 3 {
                            if !d.wayland
                                && let Some(mon) = &monitor
                            {
                                win.set_outer_position(mon.position());
                            }
                            win.set_maximized(true);
                        } else if previous.is_some_and(|p| p[0] != 0) {
                            d.resize = true;
                        }
                    }
                }
                if !d.warning.is_empty() {
                    self.console.print(&d.warning);
                }
            }
            d.monitors = monitors;
            d.applied = Some(state);
        }
        if mode == 0 && d.resize {
            d.resize = false;
            if let Some((w, h)) = d.preferred {
                let _ = win.request_inner_size(PhysicalSize::new(w, h));
            }
        }
    }

    pub(super) fn display_rows(&mut self, c: &Canvas, m: Vec2) {
        let tr = language(self.ru);
        let d = &mut self.display;
        let screen = self.options.gfx_screen as usize;
        let name = d
            .monitors
            .get(screen)
            .map(|mon| {
                let hz = mon
                    .refresh_rate_millihertz()
                    .map_or_else(String::new, |v| format!(" · {:.1} Hz", v as f32 / 1000.));
                format!("{} · {}{}", screen + 1, mon.name().unwrap_or_default(), hz)
            })
            .unwrap_or_else(|| tr("Current display", "Текущий экран").into());
        let k = &self.keys;
        text(c, tr("Display", "Монитор"), 68., 482., 17, WHITE);
        if button(
            k,
            c,
            Rect::new(286., 457., 490., 36.),
            &fit(c, &name, 460., 17),
            m,
            false,
        ) && !d.monitors.is_empty()
        {
            self.options.gfx_screen = ((screen + 1) % d.monitors.len()) as i32;
        }
        let mode = self.options.gfx_fullscreen;
        let exclusive = mode == 1;
        if !d.warning.is_empty() {
            text(c, &fit(c, &d.warning, 705., 15), 68., 597., 15, PINK);
        }
        if (exclusive && !d.wayland && !d.modes.is_empty()) || (mode == 0 && !d.sizes.is_empty()) {
            let (index, len) = if exclusive {
                (&mut d.pending_mode, d.modes.len())
            } else {
                (&mut d.pending, d.sizes.len())
            };
            text(
                c,
                if exclusive {
                    tr("Video mode", "Видеорежим")
                } else {
                    tr("Window size", "Размер окна")
                },
                68.,
                523.,
                17,
                WHITE,
            );
            if button(k, c, Rect::new(267., 498., 40., 35.), "‹", m, false) {
                *index = (*index + len - 1) % len;
            }
            if button(k, c, Rect::new(563., 498., 40., 35.), "›", m, false) {
                *index = (*index + 1) % len;
            }
            let label = if exclusive {
                mode_text(d.modes[*index])
            } else {
                let (w, h) = d.sizes[*index];
                format!("{w} × {h}")
            };
            center(c, &label, 434., 522., 17, MINT);
            if button(
                k,
                c,
                Rect::new(611., 498., 165., 35.),
                tr("Apply", "Применить"),
                m,
                false,
            ) {
                if exclusive {
                    let [w, h, hz] = d.modes[*index];
                    self.options.gfx_screen_width = w as i32;
                    self.options.gfx_screen_height = h as i32;
                    self.options.gfx_screen_refresh_rate = hz as i32;
                } else {
                    d.preferred = Some(d.sizes[*index]);
                    d.resize = true;
                }
            }
        }
        text(
            c,
            tr("GPU after restart", "GPU после перезапуска"),
            68.,
            562.,
            16,
            WHITE,
        );
        let label = if d.gpu_name == "auto" {
            format!("Auto · {}", d.active_gpu)
        } else {
            d.gpu_name.clone()
        };
        if button(
            k,
            c,
            Rect::new(294., 538., 482., 35.),
            &fit(c, &label, 450., 17),
            m,
            false,
        ) && !d.adapters.is_empty()
        {
            let pos = d
                .adapters
                .iter()
                .position(|n| n == &d.gpu_name)
                .unwrap_or_default();
            d.gpu_name
                .clone_from(&d.adapters[(pos + 1) % d.adapters.len()]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_window_sizes() {
        let sizes = presets(
            (1360, 768),
            [(1280, 800), (640, 480), (320, 240), (1272, 720)].into_iter(),
        );
        assert!(sizes.contains(&(1272, 720)));
        assert_eq!(sizes.last(), Some(&(1360, 768)));
        assert!(sizes.windows(2).all(|p| p[0] < p[1]));
        assert!(
            sizes
                .iter()
                .all(|&(w, h)| w >= 480 && (320..=768).contains(&h))
        );
    }
}
