//! Rebind gameplay controls without typing a console command.
use super::{
    ui::{MUTED, center, fit, text},
    *,
};
use winit::event::MouseButton;

const ITEMS: &[(Action, &str, &str)] = &[
    (Action::Left, "Move left", "Влево"),
    (Action::Right, "Move right", "Вправо"),
    (Action::Jump, "Jump", "Прыжок"),
    (Action::Hook, "Hook", "Крюк"),
    (Action::Fire, "Fire", "Выстрел"),
    (Action::Preview, "Hook collision", "Траектория крюка"),
    (Action::Previous, "Previous weapon", "Предыдущее оружие"),
    (Action::Next, "Next weapon", "Следующее оружие"),
    (Action::Weapon(1), "Hammer", "Молоток"),
    (Action::Weapon(2), "Gun", "Пистолет"),
    (Action::Weapon(3), "Shotgun", "Дробовик"),
    (Action::Weapon(4), "Grenade", "Гранатомёт"),
    (Action::Weapon(5), "Laser", "Лазер"),
    (Action::Kill, "Respawn", "Возродиться"),
    (Action::Ready, "Ready (0.7)", "Готовность (0.7)"),
    (Action::Emote, "Emoticon", "Эмоции"),
    (Action::Chat, "Chat", "Общий чат"),
    (Action::ShowChat, "Show chat", "Показать чат"),
    (Action::TeamChat, "Team chat", "Командный чат"),
    (Action::Scoreboard, "Scoreboard", "Таблица игроков"),
    (Action::ScoreCursor, "Scoreboard cursor", "Курсор таблицы"),
    (Action::Statboard, "Statistics", "Статистика"),
    (Action::Spectate, "Spectate", "Наблюдение"),
    (Action::SpecMenu, "Spectator selector", "Выбор игрока"),
    (Action::SpecNext, "Next player", "Следующий игрок"),
    (Action::SpecPrevious, "Previous player", "Предыдущий игрок"),
    (Action::SpecClosest, "Closest player", "Ближайший игрок"),
    (Action::SpecAuto, "Auto multi-view", "Автовыбор группы"),
    (Action::SpecLock, "Lock camera", "Закрепить камеру"),
    (Action::GhostMenu, "Race ghosts", "Призраки заездов"),
    (Action::Voting, "Voting menu", "Голосования"),
    (Action::Yes, "Vote yes", "Голос за"),
    (Action::No, "Vote no", "Голос против"),
    (Action::Entities, "Game tiles", "Игровые тайлы"),
    (Action::Dummy, "Connect dummy", "Подключить Dummy"),
    (Action::Swap, "Swap players", "Сменить игрока"),
    (Action::Copy, "Copy moves", "Повтор движений"),
    (Action::Hammer, "Dummy hammer", "Молоток Dummy"),
    (
        Action::Teleport,
        "Practice: teleport to cursor",
        "Тренировка · к прицелу",
    ),
    (
        Action::TeleportPartner,
        "Practice: teleport partner",
        "Тренировка · напарник к прицелу",
    ),
    (Action::ZoomIn, "Zoom in", "Приблизить"),
    (Action::ZoomOut, "Zoom out", "Отдалить"),
    (Action::ZoomReset, "Reset zoom", "Сброс масштаба"),
    (Action::Screenshot, "Screenshot", "Снимок экрана"),
    (Action::SaveReplay, "Save replay", "Сохранить повтор"),
    (Action::Mute, "Mute", "Выключить звук"),
    (Action::Louder, "Louder", "Громче"),
    (Action::Quieter, "Quieter", "Тише"),
    (Action::SoundPanel, "Audio settings", "Настройки звука"),
    (
        Action::SensDown,
        "Lower sensitivity",
        "Уменьшить чувствительность",
    ),
    (
        Action::SensUp,
        "Raise sensitivity",
        "Увеличить чувствительность",
    ),
];
const PAGE: usize = 9;
const BAR: Rect = Rect::new(423., 115., 356., 28.);
const CLOSE: Rect = Rect::new(755., 52., 158., 40.);
const RESET: Rect = Rect::new(102., 609., 185., 40.);
const BACK: Rect = Rect::new(645., 609., 70., 40.);
const NEXT: Rect = Rect::new(842., 609., 70., 40.);
const OK: Rect = Rect::new(300., 395., 202., 46.);
const CANCEL: Rect = Rect::new(522., 395., 202., 46.);
fn row(i: usize) -> Rect {
    Rect::new(102., 165. + i as f32 * 47., 810., 42.)
}
#[derive(Default)]
enum Prompt {
    #[default]
    None,
    Key,
    Replace(String, String),
    Clear,
    Defaults,
}
#[derive(Default)]
pub(super) struct Panel {
    row: usize,
    drag: bool,
    prompt: Prompt,
    message: String,
}
impl App {
    pub fn open_controls(&mut self) {
        self.control_panel = Panel::default();
        self.controls.release();
        self.keys.bind_open = true;
        self.keys.reset();
    }
    pub fn controls_input(&mut self) {
        if !self.keys.bind_open {
            if !self.keys.overlay_open()
                && self.controls.chat.is_none()
                && self.keys.ctrl_pressed(KeyCode::F1)
            {
                self.open_controls();
            }
            return;
        }
        let k = &mut self.keys;
        let p = &mut self.control_panel;
        let mouse = (k.cursor - k.size * 0.5) / (k.size / vec2(1024., 720.)).min_element()
            + vec2(512., 360.);
        let clicked = k.clicked();
        let click = |r: Rect| clicked && r.contains(mouse);
        let esc = k.pressed(KeyCode::Escape);
        let action = &ITEMS[p.row].0;
        let tr = language(self.ru);
        if !k.focused {
            p.prompt = Prompt::None;
            p.drag = false;
            k.reset();
            return;
        }
        if !matches!(p.prompt, Prompt::None) {
            let mut done = esc;
            if !done && matches!(p.prompt, Prompt::Key) {
                if let Some((b, mask)) = k.captured {
                    let chosen = binds::Bindings::key_name(b, mask);
                    let old = k.bindings.get(b, mask);
                    match chosen {
                        Err(_) => {
                            p.message = tr("Reserved key", "Зарезервированная клавиша").into()
                        }
                        Ok(_) if old.contains(action) => done = true,
                        Ok(name) if old.is_empty() => {
                            if let Err(e) = k.bindings.bind(&name, &action.command()) {
                                p.message = e.to_string();
                            } else {
                                done = true;
                            }
                        }
                        Ok(name) => {
                            p.message.clear();
                            p.prompt = Prompt::Replace(
                                name,
                                old.iter()
                                    .map(Action::command)
                                    .collect::<Vec<_>>()
                                    .join("; "),
                            );
                        }
                    }
                }
            } else if !done && (k.enter() || click(OK)) {
                match &p.prompt {
                    Prompt::Replace(name, _) => {
                        if let Err(e) = k.bindings.bind(name, &action.command()) {
                            p.message = e.to_string();
                        }
                    }
                    Prompt::Clear => k.bindings.remove_action(action),
                    Prompt::Defaults => k.bindings = binds::Bindings::default(),
                    _ => {}
                }
                done = true;
            } else if click(CANCEL) {
                done = true;
            }
            if done {
                p.prompt = Prompt::None;
                p.message.clear();
                k.reset();
            } else {
                k.finish();
            }
            return;
        }
        if esc || click(CLOSE) || k.ctrl_pressed(KeyCode::F1) {
            k.bind_open = false;
            k.reset();
            return;
        }
        if click(BAR) {
            p.drag = true;
        }
        if p.drag {
            k.sensitivity = (1. + 499. * ((mouse.x - BAR.x) / BAR.w).clamp(0., 1.)).round() / 100.;
            p.drag = k.left_down();
        }
        let change =
            i32::from(k.pressed(KeyCode::ArrowRight)) - i32::from(k.pressed(KeyCode::ArrowLeft));
        if change != 0 {
            k.sensitivity = ((k.sensitivity * 100.).round() + change as f32)
                .clamp(1., input::MOUSE_SENS_MAX as f32)
                / 100.;
        }
        let delta = isize::from(k.pressed(KeyCode::ArrowDown) || k.pressed(KeyCode::Tab))
            - isize::from(k.pressed(KeyCode::ArrowUp));
        let page = isize::from(click(NEXT) || k.pressed(KeyCode::PageDown) || k.wheel < 0.)
            - isize::from(click(BACK) || k.pressed(KeyCode::PageUp) || k.wheel > 0.);
        let last = ITEMS.len() - 1;
        p.row = p.row.saturating_add_signed(delta).min(last);
        if page != 0 {
            p.row = (p.row / PAGE).saturating_add_signed(page).min(last / PAGE) * PAGE;
        }
        let offset = p.row / PAGE * PAGE;
        if click(RESET) {
            p.prompt = Prompt::Defaults;
        } else if k.enter() {
            p.prompt = Prompt::Key;
        } else if k.pressed(KeyCode::Delete) {
            p.prompt = Prompt::Clear;
        } else if (k.clicked() || k.button_pressed(MouseButton::Right))
            && let Some(i) = (0..PAGE.min(ITEMS.len() - offset)).find(|&i| row(i).contains(mouse))
        {
            p.row = offset + i;
            p.prompt = if k.clicked() {
                Prompt::Key
            } else {
                Prompt::Clear
            };
        }
        if matches!(p.prompt, Prompt::None) {
            k.finish();
        } else {
            k.reset();
        }
    }

    pub fn draw_controls(&self, c: &Canvas) {
        c.screen_layout();
        c.clear_background(BLACK.with_alpha(0.40));
        let mouse = c.menu_layout(self.keys.cursor);
        let tr = language(self.ru);
        let p = &self.control_panel;
        let button = |r: Rect, label: &str| {
            c.rounded(
                r,
                5.,
                if r.contains(mouse) {
                    WHITE.with_alpha(0.23)
                } else {
                    WHITE.with_alpha(0.08)
                },
            );
            center(c, label, r.x + r.w * 0.5, r.y + r.h * 0.5 + 6., 17, WHITE);
        };

        c.rounded(Rect::new(79., 34., 866., 644.), 14., BLACK.with_alpha(0.70));
        text(c, tr("Controls", "Управление"), 105., 83., 29, WHITE);
        button(CLOSE, tr("Close   Esc", "Закрыть   Esc"));
        text(
            c,
            tr("Mouse sensitivity", "Чувствительность мыши"),
            105.,
            136.,
            19,
            WHITE,
        );
        let x = ((self.keys.sensitivity - 0.01) / 4.99).clamp(0., 1.) * BAR.w;
        c.draw_rectangle(BAR.x, BAR.y + 10., BAR.w, 8., WHITE.with_alpha(0.15));
        c.draw_rectangle(BAR.x, BAR.y + 10., x, 8., WHITE);
        c.draw_circle(BAR.x + x, BAR.y + 14., 9., WHITE);
        text(
            c,
            &format!("{:.0}%", self.keys.sensitivity * 100.),
            819.,
            136.,
            19,
            WHITE,
        );
        let offset = p.row / PAGE * PAGE;
        for (i, (action, en, ru)) in ITEMS.iter().skip(offset).take(PAGE).enumerate() {
            let r = row(i);
            let active = p.row == offset + i;
            let keys = self
                .keys
                .bindings
                .assigned(action)
                .join("   ·   ")
                .to_ascii_uppercase();
            c.rounded(
                r,
                5.,
                if active {
                    WHITE.with_alpha(0.16)
                } else if r.contains(mouse) {
                    WHITE.with_alpha(0.11)
                } else {
                    WHITE.with_alpha(0.04)
                },
            );
            text(c, tr(en, ru), r.x + 14., r.y + 28., 18, WHITE);
            let value = if keys.is_empty() {
                tr("Unbound", "Не назначено")
            } else {
                &keys
            };
            text(
                c,
                &fit(c, value, 415., 16),
                r.x + 344.,
                r.y + 27.,
                16,
                MUTED,
            );
            center(c, "+", r.x + r.w - 24., r.y + 28., 22, WHITE);
        }
        button(RESET, tr("Reset bindings", "Сброс привязок"));
        button(BACK, "←");
        button(NEXT, "→");
        center(
            c,
            &format!("{}  /  {}", 1 + p.row / PAGE, ITEMS.len().div_ceil(PAGE)),
            779.,
            635.,
            17,
            WHITE,
        );
        center(
            c,
            tr(
                "Enter  Add    ·    Del  Clear",
                "Enter  Добавить    ·    Del  Очистить",
            ),
            466.,
            635.,
            16,
            MUTED,
        );
        if !matches!(p.prompt, Prompt::None) {
            c.draw_rectangle(79., 34., 866., 644., BLACK.with_alpha(0.66));
            c.rounded(
                Rect::new(182., 241., 660., 230.),
                14.,
                BLACK.with_alpha(0.85),
            );
            let (_, en, ru) = ITEMS[p.row];
            let title = match p.prompt {
                Prompt::Key => tr("Press a key or button", "Нажмите клавишу или кнопку мыши"),
                Prompt::Replace(..) => tr("Replace this binding?", "Заменить привязку?"),
                Prompt::Defaults => tr("Restore all default bindings?", "Сбросить все привязки?"),
                _ => tr("Clear keys for this action?", "Очистить клавиши действия?"),
            };
            center(c, title, 512., 293., 24, WHITE);
            let desc = match &p.prompt {
                Prompt::Replace(key, old) => format!(
                    "{}    {}   →   {}",
                    key.to_ascii_uppercase(),
                    old,
                    tr(en, ru)
                ),
                Prompt::Defaults => tr(
                    "Your custom shortcuts will be removed",
                    "Пользовательские привязки будут удалены",
                )
                .into(),
                _ => tr(en, ru).into(),
            };
            center(c, &fit(c, &desc, 610., 19), 512., 348., 19, WHITE);
            if matches!(p.prompt, Prompt::Key) {
                center(
                    c,
                    if p.message.is_empty() {
                        tr("Esc  Cancel", "Esc  Отмена")
                    } else {
                        &p.message
                    },
                    512.,
                    420.,
                    18,
                    MUTED,
                );
            } else {
                button(OK, tr("Confirm   Enter", "Принять   Enter"));
                button(CANCEL, tr("Cancel   Esc", "Отмена   Esc"));
            }
        }
    }
}
