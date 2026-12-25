//! Sound panel shared between the main menu and the live game.
use super::{
    ui::{MUTED, center, text},
    *,
};

#[derive(Default)]
pub(super) struct Panel {
    row: usize,
    dragging: bool,
}

struct Layout {
    panel: Rect,
    sliders: [Rect; 5],
    buttons: [Rect; 3],
}
impl Layout {
    fn new(size: Vec2) -> Self {
        let w = (size.x - 20.).clamp(340., 470.);
        let x = (size.x - w) * 0.5;
        let y = (size.y - 426.) * 0.5;
        let bw = (w - 64.) / 3.;
        Self {
            panel: Rect::new(x, y, w, 426.),
            sliders: std::array::from_fn(|i| {
                Rect::new(x + 24., y + 92. + i as f32 * 61., w - 48., 7.)
            }),
            buttons: std::array::from_fn(|i| {
                Rect::new(x + 24. + (bw + 8.) * i as f32, y + 366., bw, 40.)
            }),
        }
    }
    fn hover(&self, mouse: Vec2) -> Option<usize> {
        self.sliders
            .iter()
            .position(|r| Rect::new(r.x - 10., r.y - 34., r.w + 20., 56.).contains(mouse))
    }
}

impl App {
    pub fn toggle_sound_panel(&mut self) {
        self.keys.sound_open = !self.keys.sound_open;
        self.sound_panel = Panel::default();
        self.controls.release();
        self.keys.reset();
    }

    pub fn volume_input(&mut self, audio: Option<&audio::Audio>) {
        if self.keys.console_open {
            return;
        }
        let menu = self.client.is_none();
        let toggle = if menu {
            self.keys.pressed(KeyCode::F9)
        } else {
            self.controls.chat.is_none() && self.keys.hit(Action::SoundPanel)
        };
        if !self.keys.sound_open {
            if toggle {
                self.toggle_sound_panel();
            } else if !menu && self.controls.chat.is_none() {
                let step = i16::from(self.keys.hit(Action::Louder))
                    - i16::from(self.keys.hit(Action::Quieter));
                let mute = self.keys.hit(Action::Mute);
                if mute {
                    self.muted = !self.muted;
                }
                if step != 0 || mute {
                    self.levels.master =
                        (i16::from(self.levels.master) + 5 * step).clamp(0, 100) as u8;
                    let tr = language(self.ru);
                    let label = if self.muted {
                        tr("Muted", "Звук выключен")
                    } else {
                        tr("Volume", "Громкость")
                    };
                    self.notice =
                        Some((format!("{label}   {}%", self.levels.master), Instant::now()));
                }
            }
            return;
        }

        let keys = &self.keys;
        let layout = Layout::new(keys.size);
        let click = |index: usize| keys.clicked() && layout.buttons[index].contains(keys.cursor);
        if keys.pressed(KeyCode::F9) || keys.pressed(KeyCode::Escape) || keys.enter() || click(2) {
            self.toggle_sound_panel();
            return;
        }
        if keys.pressed(KeyCode::KeyM) || click(0) {
            self.muted = !self.muted;
        }
        let panel = &mut self.sound_panel;
        if !keys.focused {
            panel.dragging = false;
        }
        if !panel.dragging {
            if keys.pressed(KeyCode::Tab) || keys.pressed(KeyCode::ArrowDown) {
                panel.row = (panel.row + 1) % 5;
            }
            if keys.pressed(KeyCode::ArrowUp) {
                panel.row = (panel.row + 4) % 5;
            }
            if (keys.clicked() || keys.wheel != 0.)
                && let Some(i) = layout.hover(keys.cursor)
            {
                panel.row = i;
                panel.dragging = keys.clicked();
            }
        }
        let level = match panel.row {
            0 => &mut self.levels.master,
            1 => &mut self.levels.game,
            2 => &mut self.levels.chat,
            3 => &mut self.levels.music,
            _ => &mut self.levels.ambient,
        };
        let old = *level;
        if panel.dragging {
            let r = layout.sliders[panel.row];
            *level = ((keys.cursor.x - r.x) / r.w * 100.).round().clamp(0., 100.) as u8;
            panel.dragging = keys.left_down();
        } else {
            let step = i16::from(keys.pressed(KeyCode::ArrowRight))
                - i16::from(keys.pressed(KeyCode::ArrowLeft));
            let wheel = i16::from(keys.wheel > 0.) - i16::from(keys.wheel < 0.);
            *level = (i16::from(*level) + step + 5 * wheel).clamp(0, 100) as u8;
            if click(1)
                && panel.row < 3
                && !self.muted
                && let Some(audio) = audio
            {
                audio.play(rivive::SoundEvent::global(if panel.row == 2 {
                    33
                } else {
                    10
                }));
            }
        }
        if panel.row == 3 && old != *level && *level > 0 {
            self.options.snd_enable_music = 1;
        }
        self.keys.finish();
    }

    pub fn draw_sound_panel(&self, canvas: &Canvas, available: bool) {
        canvas.screen_layout();
        let tr = language(self.ru);
        let layout = Layout::new(canvas.size);
        let r = layout.panel;
        let mouse = self.keys.cursor;
        canvas.draw_rectangle(0., 0., canvas.size.x, canvas.size.y, BLACK.with_alpha(0.42));
        canvas.rounded(r, 14., BLACK.with_alpha(0.70));
        text(canvas, tr("Sound", "Звук"), r.x + 24., r.y + 40., 26, WHITE);
        let hint = if !available {
            tr("No audio device", "Нет аудиоустройства")
        } else if self.muted {
            tr("Muted", "Звук выключен")
        } else {
            tr("Wheel ±5%    ← → ±1%", "Колесо ±5%    ← → ±1%")
        };
        text(
            canvas,
            hint,
            r.x + r.w - 24. - canvas.width(hint, 15),
            r.y + 38.,
            15,
            MUTED,
        );
        let names = [
            tr("Master volume", "Общая громкость"),
            tr("Game effects", "Звуки игры"),
            tr("Chat", "Уведомления чата"),
            tr("Menu music", "Музыка меню"),
            tr("Map sounds", "Звуки карты"),
        ];
        let levels = [
            self.levels.master,
            self.levels.game,
            self.levels.chat,
            self.levels.music,
            self.levels.ambient,
        ];
        for (i, s) in layout.sliders.iter().enumerate() {
            let active = self.sound_panel.row == i;
            let color = if active {
                WHITE
            } else {
                WHITE.with_alpha(0.70)
            };
            let value = format!("{}%", levels[i]);
            text(
                canvas,
                names[i],
                s.x,
                s.y - 11.,
                17,
                if active { WHITE } else { MUTED },
            );
            text(
                canvas,
                &value,
                s.x + s.w - canvas.width(&value, 17),
                s.y - 11.,
                17,
                color,
            );
            let fill = s.w * f32::from(levels[i]) / 100.;
            canvas.rounded(*s, 3., WHITE.with_alpha(0.18));
            canvas.rounded(Rect::new(s.x, s.y, fill, s.h), 3., color);
            canvas.draw_circle(
                s.x + fill,
                s.y + s.h * 0.5,
                if active || layout.hover(mouse) == Some(i) {
                    9.
                } else {
                    6.
                },
                WHITE,
            );
        }
        let labels = [
            if self.muted {
                tr("Unmute", "Включить")
            } else {
                tr("Mute", "Выключить")
            },
            tr("Test", "Проверить"),
            tr("Done", "Готово"),
        ];
        for (i, b) in layout.buttons.iter().enumerate() {
            let enabled = i != 1 || (available && !self.muted && self.sound_panel.row < 3);
            let hover = b.contains(mouse) && enabled;
            canvas.rounded(
                *b,
                7.,
                WHITE.with_alpha(if hover {
                    0.33
                } else if i == 2 {
                    0.22
                } else {
                    0.10
                }),
            );
            center(
                canvas,
                labels[i],
                b.x + b.w / 2.,
                b.y + 26.,
                16,
                if enabled { WHITE } else { MUTED },
            );
        }
    }
}
