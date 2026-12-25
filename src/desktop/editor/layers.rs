use super::*;
use PhysicsLayer::*;
type Label = (u8, &'static str, &'static str);
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Palette {
    Tiles,
    Traps,
    Items,
    Devices,
}
const ITEMS: &[Label] = &[
    (192, "Spawn", "Спавн"),
    (193, "Red spawn", "Спавн кр."),
    (194, "Blue spawn", "Спавн син."),
    (195, "Red flag", "Красн. флаг"),
    (196, "Blue flag", "Синий флаг"),
    (197, "Shield", "Щит"),
    (198, "Freeze", "Снежинка"),
    (199, "Shotgun", "Дробовик"),
    (200, "Grenade", "Граната"),
    (201, "Ninja", "Ниндзя"),
    (202, "Laser", "Лазер"),
    (226, "− Shotgun", "− Дробовик"),
    (227, "− Grenade", "− Граната"),
    (228, "− Ninja", "− Ниндзя"),
    (229, "− Laser", "− Лазер"),
    (0, "Erase", "Ластик"),
];
const DEVICES: &[Label] = &[
    (220, "Explosive", "Взрыв"),
    (221, "Freeze", "Заморозка"),
    (222, "Both", "Оба эфф."),
    (223, "Unfreeze", "Разморозка"),
    (233, "Pull 1", "Тяга 1"),
    (234, "Pull 2", "Тяга 2"),
    (235, "Pull 3", "Тяга 3"),
    (236, "Wall pull 1", "Сквозь 1"),
    (237, "Wall pull 2", "Сквозь 2"),
    (238, "Wall pull 3", "Сквозь 3"),
    (240, "Door", "Дверь"),
    (210, "3 tiles", "3 тайла"),
    (211, "6 tiles", "6 тайлов"),
    (212, "9 tiles", "9 тайлов"),
    (0, "Erase", "Ластик"),
];
impl Palette {
    pub(super) fn for_id(id: u8) -> Self {
        match id {
            192..=202 | 226..=229 => Self::Items,
            203..=218 | 224 | 225 => Self::Traps,
            220..=223 | 233..=238 | 240 => Self::Devices,
            _ => Self::Tiles,
        }
    }
}
const TRAPS: &[Label] = &[
    (206, "Static laser", "Стат. лазер"),
    (205, "CCW slow", "Против ч. 1"),
    (204, "CCW normal", "Против ч. 2"),
    (203, "CCW fast", "Против ч. 3"),
    (207, "CW slow", "По час. 1"),
    (208, "CW normal", "По час. 2"),
    (209, "CW fast", "По час. 3"),
    (210, "3 tiles", "3 тайла"),
    (211, "6 tiles", "6 тайлов"),
    (212, "9 tiles", "9 тайлов"),
    (213, "Retract 1", "Втянуть 1"),
    (214, "Retract 2", "Втянуть 2"),
    (215, "Retract 3", "Втянуть 3"),
    (216, "Extend 1", "Выдвинуть 1"),
    (217, "Extend 2", "Выдвинуть 2"),
    (218, "Extend 3", "Выдвинуть 3"),
    (225, "Freeze shot", "Заморозка"),
    (224, "Explosive", "Взрывной"),
    (0, "Erase", "Ластик"),
];
pub(super) fn brush_height(layer: PhysicsLayer) -> f32 {
    match layer {
        Front => 25.5,
        Game => 37.,
        Switch => 39.,
        _ => 43.,
    }
}

pub(super) fn brushes(layer: PhysicsLayer) -> &'static [Label] {
    match layer {
        Game => BRUSHES,
        Tele => &[
            (26, "In", "Вход"),
            (27, "Out", "Выход"),
            (10, "Evil in", "Сброс скор."),
            (14, "Weapon", "Оружие"),
            (15, "Hook", "Крюк"),
            (29, "Checkpoint", "Отсечка"),
            (30, "Check out", "Выход отс."),
            (31, "Check in", "Вход отс."),
            (63, "Evil check", "Сброс отс."),
            (0, "Erase", "Ластик"),
        ],
        Front => &[
            (2, "Death", "Смерть"),
            (9, "Freeze", "Заморозка"),
            (11, "Unfreeze", "Разморозка"),
            (12, "Deep", "Глубокая"),
            (13, "Undeep", "Снять глуб."),
            (33, "Start", "Старт"),
            (34, "Finish", "Финиш"),
            (16, "Wall jump", "Прыжок"),
            (32, "Refill", "Пополнение"),
            (60, "Stop", "Стоп"),
            (96, "Tele gun +", "Теле-пист. +"),
            (97, "Tele gun −", "Теле-пист. −"),
            (112, "Tele nade +", "Теле-гран. +"),
            (113, "Tele nade −", "Теле-гран. −"),
            (128, "Tele laser +", "Теле-лазер +"),
            (129, "Tele laser −", "Теле-лазер −"),
            (98, "Tele target", "Цель ТП"),
            (99, "Blue target", "Синяя цель"),
            (0, "Erase", "Ластик"),
        ],
        Speedup => &[
            (29, "Speedup", "Ускоритель"),
            (28, "Legacy", "Старый"),
            (0, "Erase", "Ластик"),
        ],
        Switch => &[
            (24, "Open", "Открыть"),
            (25, "Close", "Закрыть"),
            (22, "Timed open", "Откр. таймер"),
            (23, "Timed close", "Закр. таймер"),
            (98, "Tele target", "Цель ТП"),
            (99, "Blue target", "Синяя цель"),
            (9, "Freeze", "Заморозка"),
            (12, "Deep", "Глубокая"),
            (13, "Undeep", "Снять глуб."),
            (0, "Erase", "Ластик"),
        ],
        Tune => &[(68, "Zone", "Зона"), (0, "Erase", "Ластик")],
    }
}
pub(super) fn title(layer: PhysicsLayer, ru: bool) -> &'static str {
    let tr = language(ru);
    match layer {
        Game => tr("1  Game", "1  Игровой"),
        Tele => tr("2  Tele", "2  Телепорт"),
        Speedup => tr("3  Speedup", "3  Ускорение"),
        Front => tr("4  Front", "4  Передний"),
        Switch => tr("5  Switch", "5  Триггеры"),
        Tune => tr("6  Tune", "6  Настройки"),
    }
}
fn weapon_name(delay: u8, ru: bool) -> &'static str {
    let tr = language(ru);
    match delay {
        1 => tr("Gun", "Пистолет"),
        2 => tr("Grenade", "Граната"),
        3 => tr("Laser", "Лазер"),
        _ => tr("All weapons", "Всё оружие"),
    }
}
impl Editor {
    pub(super) fn palette(&self) -> (&'static [Label], f32) {
        match self.page {
            Palette::Tiles => (brushes(self.layer), brush_height(self.layer)),
            Palette::Traps => (TRAPS, 23.),
            Palette::Items if self.layer == Switch => (&ITEMS[5..], 36.),
            Palette::Items => (ITEMS, 30.),
            Palette::Devices => (DEVICES, 29.),
        }
    }
    pub(super) fn toggle_traps(&mut self) {
        self.toggle_page(Palette::Traps);
    }
    pub(super) fn toggle_page(&mut self, page: Palette) {
        self.set_page(if page == self.page {
            Palette::Tiles
        } else {
            page
        });
    }
    pub(super) fn set_page(&mut self, page: Palette) {
        if !matches!(self.layer, Game | Switch) || page == self.page {
            return;
        }
        self.commit();
        self.stamp = None;
        self.drag = None;
        let slot = usize::from(self.layer == Switch);
        self.pages[slot][self.page as usize] = self.brush;
        self.page = page;
        self.brush = self.pages[slot][page as usize];
    }
    pub(super) fn select_layer(&mut self, layer: PhysicsLayer) {
        self.commit();
        self.drag = None;
        self.stamp = None;
        self.set_page(Palette::Tiles);
        self.palettes[self.layer as usize] = self.brush;
        if self.layer != layer {
            self.overview.clear();
        }
        self.layer = layer;
        self.brush = self.palettes[layer as usize];
        self.status.clear();
    }
    pub(super) fn layer_input(&mut self, k: &Keys, mouse: Vec2) {
        let hit = |i| k.clicked() && page_rect(i).contains(mouse);
        if k.pressed(KeyCode::KeyH) || hit(0) {
            self.toggle_traps();
        } else if k.pressed(KeyCode::KeyJ) || hit(1) {
            self.toggle_page(Palette::Items);
        } else if k.pressed(KeyCode::KeyK) || hit(2) {
            self.toggle_page(Palette::Devices);
        }
        let shift = k.down(KeyCode::ShiftLeft) || k.down(KeyCode::ShiftRight);
        if k.pressed(KeyCode::Tab) || (k.clicked() && Rect::new(8., 69., 158., 37.).contains(mouse))
        {
            let pos = (self.layer as usize + if shift { 5 } else { 1 }) % 6;
            self.select_layer(PhysicsLayer::ALL[pos]);
        }
        for (key, layer) in [
            KeyCode::Digit1,
            KeyCode::Digit2,
            KeyCode::Digit3,
            KeyCode::Digit4,
            KeyCode::Digit5,
            KeyCode::Digit6,
        ]
        .into_iter()
        .zip(PhysicsLayer::ALL)
        {
            if k.pressed(key) {
                self.select_layer(layer);
            }
        }
    }
    pub(super) fn parameters(
        &mut self,
        c: &Canvas,
        k: &Keys,
        mouse: Vec2,
        ru: bool,
        enabled: bool,
    ) {
        let tr = language(ru);
        let (labels, h) = self.palette();
        let mut y = 114. + labels.len() as f32 * h;
        let mut field = |label: &str, v: i32, min: i32, max: i32, step: i32| -> i32 {
            let r = Rect::new(9., y, LEFT - 18., 38.);
            let left = Rect::new(r.x, y, 32., 35.);
            let right = Rect::new(LEFT - 41., y, 32., 35.);
            let inc = i32::from(button(k, c, right, "+", mouse, false))
                - i32::from(button(k, c, left, "−", mouse, false));
            center(c, label, LEFT * 0.5, y + 12., 13, MUTED);
            center(c, &v.to_string(), LEFT * 0.5, y + 31., 16, MINT);
            y += 46.;
            if !enabled || !r.contains(mouse) {
                return v;
            }
            let delta = inc
                + if k.wheel > 0. {
                    1
                } else if k.wheel < 0. {
                    -1
                } else {
                    0
                };
            let factor = if k.down(KeyCode::ShiftLeft) || k.down(KeyCode::ShiftRight) {
                10
            } else {
                1
            };
            if delta == 0 {
                v
            } else {
                (v + delta * step * factor - min).rem_euclid(max - min + 1) + min
            }
        };
        let b = &mut self.brush;
        match self.layer {
            Tele | Tune | Switch => {
                b[1] = field(
                    tr("Number", "Номер"),
                    b[1] as i32,
                    if self.layer == Switch { 0 } else { 1 },
                    255,
                    1,
                ) as u8;
                if self.layer == Switch && self.page == Palette::Tiles {
                    b[3] = if matches!(b[0], 98 | 99) {
                        field(weapon_name(b[3], ru), b[3] as i32, 0, 3, 1)
                    } else {
                        field(tr("Delay", "Время"), b[3] as i32, 0, 255, 1)
                    } as u8;
                }
            }
            Speedup => {
                b[1] = field(tr("Force", "Сила"), b[1] as i32, 1, 255, 1) as u8;
                b[2] = field(tr("Max", "Предел"), b[2] as i32, 0, 255, 1) as u8;
                let angle = i16::from_le_bytes([b[4], b[5]]);
                let v = field(
                    tr("Angle °", "Угол °"),
                    angle as i32,
                    0,
                    359,
                    if k.down(KeyCode::ControlLeft) || k.down(KeyCode::ControlRight) {
                        1
                    } else {
                        15
                    },
                );
                b[4..].copy_from_slice(&(v as i16).to_le_bytes());
            }
            Front => {
                let flags = [0, 8, 3, 11];
                let current = flags.iter().position(|v| *v == b[1] & 11).unwrap_or(0) as i32;
                let next = field(tr("Rotation", "Поворот"), current, 0, 3, 1);
                if next != current {
                    b[1] = (b[1] & !11) | flags[next as usize];
                }
            }
            Game => {}
        }
    }
}
pub(super) fn page_rect(index: usize) -> Rect {
    Rect::new(9. + index as f32 * 53., 599., 50., 36.)
}
#[derive(Clone, Copy)]
pub(super) struct Style {
    pub labels: bool,
    pub label_size: f32,
    pub items: bool,
}
impl Renderer {
    fn item_icon(&self, id: u8, flags: u8, p: Vec2, size: f32, alpha: f32) -> bool {
        use draw::{game_rect, weapon};
        let src = match id {
            195 | 196 => game_rect(if id == 195 { 16 } else { 12 }, 8, 4, 8),
            197 => game_rect(12, 2, 2, 2),
            198 => game_rect(6, 2, 2, 2),
            199 => weapon(2),
            200 => weapon(3),
            201 => weapon(5),
            202 => weapon(4),
            226 => game_rect(15, 2, 2, 2),
            227 => game_rect(17, 2, 2, 2),
            228 => game_rect(10, 10, 2, 2),
            229 => game_rect(19, 2, 2, 2),
            _ => return false,
        };
        let dims = vec2(src.w, src.h) * (size / src.w.max(src.h));
        let sign = |mask| if flags & mask == 0 { 1. } else { -1. };
        self.canvas.sprite(
            &self.game,
            src,
            p,
            dims * vec2(sign(1), sign(2)),
            if flags & 8 != 0 {
                std::f32::consts::FRAC_PI_2
            } else {
                0.
            },
            false,
            WHITE.with_alpha(alpha),
        );
        true
    }
    pub(super) fn layer_tile(
        &self,
        layer: PhysicsLayer,
        b: Cell,
        p: Vec2,
        size: f32,
        alpha: f32,
        style: Style,
    ) {
        if b[0] == 0 {
            return;
        }
        let c = &self.canvas;
        let tint = match layer {
            Tele if matches!(b[0], 27 | 30) => MINT,
            Tele => PINK,
            Switch if b[0] == 99 => Color::from_hex(0x66baff),
            Switch if matches!(b[0], 22 | 24 | 98) => MINT,
            Switch if matches!(b[0], 23 | 25) => PINK,
            Switch => Color::from_hex(0xffc073),
            Tune => Color::from_hex(0x87aaff),
            _ => WHITE,
        }
        .with_alpha(alpha);
        match layer {
            Switch if b[0] >= 192 => {
                if !style.items || !self.item_icon(b[0], b[2], p, size, alpha) {
                    self.editor_tile(b[0], b[2], p, size, alpha);
                }
                if style.labels && size >= style.label_size && b[1] > 0 {
                    center(
                        c,
                        &b[1].to_string(),
                        p.x,
                        p.y + size * 0.4,
                        12,
                        WHITE.with_alpha(alpha),
                    );
                }
            }
            Game | Front => {
                if !style.items || !self.item_icon(b[0], b[1], p, size, alpha) {
                    self.editor_tile(b[0], b[1], p, size, alpha);
                }
            }
            Speedup => {
                let angle = (i16::from_le_bytes([b[4], b[5]]) as f32).to_radians();
                let d = Vec2::from_angle(angle) * size * 0.38;
                c.draw_circle(p.x, p.y, size * 0.47, INK.with_alpha(alpha));
                c.draw_triangle(
                    p + d,
                    p - d + d.perp() * 0.55,
                    p - d - d.perp() * 0.55,
                    MINT.with_alpha(alpha),
                );
            }
            _ => {
                c.draw_circle(p.x, p.y, size * 0.47, tint);
                c.draw_circle(p.x, p.y, size * 0.39, INK.with_alpha(alpha));
                // Keep the channel number legible even when zoomed out.
                if (b[0] == 22 || b[0] == 23) && layer == Switch
                    || layer == Tele && matches!(b[0], 29..=31 | 63)
                {
                    c.draw_circle(p.x, p.y - size * 0.42, size * 0.1, WHITE.with_alpha(alpha));
                }
                if style.labels && size >= style.label_size {
                    let number = if layer == Switch && matches!(b[0], 98 | 99) {
                        b[3]
                    } else {
                        b[1]
                    };
                    let font =
                        (size * if number < 100 { 0.42 } else { 0.32 }).clamp(7., 28.) as u16;
                    center(
                        c,
                        &number.to_string(),
                        p.x,
                        p.y + font as f32 * 0.34,
                        font,
                        tint,
                    );
                }
            }
        }
    }
}

impl Editor {
    pub(super) fn describe(&self, cell: Cell, ru: bool) -> String {
        let tr = language(ru);
        let id = cell[0];
        let name = brushes(self.layer)
            .iter()
            .chain(TRAPS)
            .chain(ITEMS)
            .chain(DEVICES)
            .find(|t| t.0 == id)
            .map_or(tr("Tile", "Тайл"), |t| tr(t.1, t.2));
        let base = format!("{name} [{id}]");
        match self.layer {
            Tele | Tune => format!("{base}   № {}", cell[1]),
            Switch if id >= 192 => format!("{base}   № {}", cell[1]),
            Switch if matches!(id, 98 | 99) => format!("{base}   {}", weapon_name(cell[3], ru)),
            Switch => format!(
                "{base}   № {}   {} {}",
                cell[1],
                tr("Delay", "Время"),
                cell[3]
            ),
            Speedup => format!(
                "{base}   {} {}   {} {}   {}°",
                tr("Force", "Сила"),
                cell[1],
                tr("Max", "Предел"),
                cell[2],
                i16::from_le_bytes([cell[4], cell[5]])
            ),
            _ => base,
        }
    }
}
