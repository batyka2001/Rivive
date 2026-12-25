//! Shared settings for F1, the HUD panel, and the renderer.
use super::{
    ui::{MUTED, center, fit, text},
    *,
};
use anyhow::ensure;
use serde_json::{Value, json};

macro_rules! plate_options {
    ($($name:ident,$initial:literal,$min:literal,$max:literal,$en:literal,$ru:literal;)*) => {
        pub(super) const PLATES: &[&str] = &[$(stringify!($name)),*];
        pub(super) const PLATE_LABELS: &[(&str,&str)] = &[$(($en,$ru)),*];
        #[derive(Debug,PartialEq,Clone)]
        pub(super) struct Plates { $(pub $name: i32,)* }
        impl Default for Plates {
            fn default()->Self { Self { $($name:$initial,)* } }
        }
        impl Plates {
            pub(super) fn field(&mut self, name:&str)->Option<(&mut i32,i32,i32)> {
                match name { $(stringify!($name)=>Some((&mut self.$name,$min,$max)),)* _=>None }
            }
            fn load(&mut self, prefs:&Value) {
                for &name in PLATES {
                    let (field,min,max) = self.field(name).unwrap();
                    if let Some(value) = prefs[name].as_i64().and_then(|v| i32::try_from(v).ok()).filter(|v| (min..=max).contains(v)) {
                        *field=value;
                    }
                }
            }
            fn save(&self,prefs:&mut Value) {
                $(prefs[stringify!($name)] = json!(self.$name);)*
            }
            fn values(&self)->Vec<i32> { vec![$(self.$name),*] }
        }
    }
}
plate_options! {
    cl_nameplates_always,1,0,1,"Always show names","Всегда показывать имена";
    cl_nameplates_teamcolors,1,0,1,"Team colors","Цвета команд";
    cl_nameplates_size,50,-50,100,"Name size","Размер имени";
    cl_nameplates_clan_size,30,-50,100,"Clan size","Размер клана";
    cl_nameplates_ids_seperate_line,0,0,1,"IDs on a separate line","ID отдельной строкой";
    cl_nameplates_ids_size,50,-50,100,"ID size","Размер ID";
    cl_nameplates_offset,30,10,50,"Height above tee","Высота над тишкой";
    cl_nameplates_strong,0,0,2,"Strong / weak hook","Приоритет хука";
    cl_nameplates_strong_size,30,-50,100,"Hook indicator size","Размер значка хука";
    cl_show_direction,1,0,3,"Movement keys","Нажатия клавиш";
    cl_direction_size,30,-50,100,"Arrow size","Размер стрелок";
    cl_video_show_direction,0,0,3,"Movement keys in video","Клавиши на видео";
    cl_show_hook_coll_own,1,0,2,"Own hook line","Своя линия хука";
    cl_show_hook_coll_other,1,0,2,"Other hook lines","Чужие линии хука";
    cl_hook_coll_size,0,0,20,"Own line width","Толщина своей линии";
    cl_hook_coll_size_other,0,0,20,"Other line width","Толщина чужих линий";
    cl_hook_coll_alpha,100,0,100,"Line opacity","Непрозрачность линии";
    cl_video_show_hook_coll_other,0,0,1,"Other hook lines in video","Чужие линии на видео";
}
pub(super) const PACKED_COLORS: &[&str] = &[
    "cl_hook_coll_color_no_coll",
    "cl_hook_coll_color_hookable_coll",
    "cl_hook_coll_color_tee_coll",
    "cl_hook_coll_tip_color",
    "cl_chat_background_color",
];
const DEFAULT_COLORS: [u32; 5] = [65407, 6401973, 2817919, 2150367104, 201326592];
fn color_max(i: usize) -> u32 {
    if i >= 3 { u32::MAX } else { 0xffffff }
}
macro_rules! options {
    ($($name:ident, $initial:literal, $max:literal, $en:literal, $ru:literal;)*) => {
        pub(super) const NAMES: &[&str] = &[$(stringify!($name)),*];
        pub(super) const LABELS: &[(&str,&str)] = &[$(($en,$ru)),*];
        #[derive(Debug,PartialEq,Clone)]
        pub(super) struct Settings {
            pub plates: Plates,
            pub packed_colors:[u32;5],
            $(pub $name: u8,)*
        }
        impl Default for Settings {
            fn default()->Self { Self { packed_colors: DEFAULT_COLORS, plates: Plates::default(), $($name:$initial,)* } }
        }
        impl Settings {
            pub(super) fn field(&mut self, name:&str)->Option<(&mut u8,u8)> {
                match name { $(stringify!($name)=>Some((&mut self.$name,$max)),)* _=>None }
            }
            pub fn load(&mut self, prefs:&Value) {
                self.plates.load(prefs);
                for (i,key) in PACKED_COLORS.iter().enumerate() {
                    if let Some(v)=prefs[*key].as_u64().filter(|v|*v<=u64::from(color_max(i))) {
                        self.packed_colors[i]=v as u32;
                    }
                }
                for &name in NAMES {
                    if let Some(value) = prefs[name].as_u64() {
                        let (field,max)= self.field(name).unwrap();
                        if value <= u64::from(max) { *field=value as u8; }
                    }
                }
            }
            pub fn save(&self,prefs:&mut Value) {
                self.plates.save(prefs);
                for (i,key) in PACKED_COLORS.iter().enumerate(){prefs[*key]=json!(self.packed_colors[i]);}
                $(prefs[stringify!($name)] = json!(self.$name);)*
            }
            fn values(&self)->Vec<i32> { vec![$(i32::from(self.$name)),*] }
        }
    }
}
options! {
    cl_showhud,1,1,"Show HUD","Показывать HUD";
    cl_showhud_healthammo,1,1,"Health, armor and ammo","Здоровье, броня и патроны";
    cl_showhud_timer,1,1,"Game clock","Таймер игры";
    cl_showhud_time_cp_diff,1,1,"Checkpoint difference","Разница на отсечках";
    cl_showhud_dummy_actions,1,1,"Dummy actions","Действия Dummy";
    cl_showhud_spectator,1,1,"Spectator controls","Подсказки наблюдателя";
    cl_showfps,1,1,"FPS counter","Счётчик FPS";
    cl_showpred,0,1,"Prediction time","Время предсказания";
    cl_showhud_player_position,0,1,"Position in tiles","Координаты в тайлах";
    cl_showhud_player_speed,0,1,"Speed in tiles/s","Скорость в тайлах/с";
    cl_showhud_player_angle,0,1,"Aim angle","Угол прицела";
    cl_nameplates,1,1,"Player names","Имена игроков";
    cl_nameplates_own,0,1,"Own name","Своё имя";
    cl_nameplates_clan,0,1,"Clan","Клан";
    cl_nameplates_ids,0,1,"Player IDs","Номера игроков";
    cl_nameplates_friendmark,0,1,"Mark friends","Отметка друзей";
    cl_show_freeze_bars,1,1,"Freeze bars","Шкалы заморозки";
    cl_showkillmessages,1,1,"Kill messages","Сообщения об убийствах";
    cl_show_broadcasts,1,1,"Server broadcasts","Объявления сервера";
    cl_motd_time,10,100,"Welcome message (s)","Приветствие сервера (с)";
    cl_print_motd,1,1,"Log welcome messages","Приветствия в консоли";
    cl_print_broadcasts,1,1,"Log broadcasts","Объявления в консоли";
    cl_unpredicted_shadow,0,3,"Unpredicted tee","Тень без предсказания";
    cl_unpredicted_shadow_alpha,10,100,"Shadow opacity (%)","Непрозрачность тени (%)";
    cl_show_votes_after_voting,1,1,"Votes after choosing","Голоса после выбора";
    cl_chat_old,0,1,"Classic chat","Старый чат";
    cl_chat_teamcolors,1,1,"Team colors in chat","Цвета команд в чате";
    cl_showchat,1,2,"Chat","Чат";
    cl_show_chat_system,1,1,"Server chat","Чат сервера";
    cl_show_chat_team_members_only,0,1,"Team members only","Чат только от команды";
    cl_show_chat_friends,0,1,"Friends only","Чат только от друзей";
    cl_showhud_ddrace,1,1,"DDRace equipment","Снаряжение DDRace";
    cl_showhud_jumps_indicator,1,1,"Available jumps","Оставшиеся прыжки";
    cl_showhud_spectator_count,1,1,"Spectator count","Число наблюдателей";
    cl_showhud_score,1,1,"Match scores","Счёт матча";
    cl_video_showchat,1,1,"Chat in videos","Чат в видео";
    cl_video_sound_enable,1,1,"Audio track in videos","Звуковая дорожка в видео";
    cl_video_show_important_alerts,1,1,"Alerts in videos","Предупреждения в видео";
    cl_video_showhud,1,1,"HUD in video export","HUD при экспорте видео";
    cl_show_ids,0,1,"IDs in chat and scoreboard","ID в чате и таблице";
    cl_scoreboard_on_death,1,1,"Scoreboard on death","Таблица после смерти";
    cl_afk_emote,1,1,"AFK indicator","Значок AFK";
    cl_showemotes,1,1,"Show emoticons","Показывать эмоции";
    cl_show_ninja,1,1,"Show ninja skin","Показывать скин ниндзя";
    cl_freeze_stars,0,1,"Freeze countdown stars","Звёзды таймера заморозки";
    cl_enable_ping_color,1,1,"Scoreboard ping colors","Цвет пинга в таблице";
    ui_colorize_ping,1,1,"Server list ping colors","Цвет пинга в списке серверов";
    cl_freezebars_alpha_inside_freeze,0,100,"Bars inside freeze (%)","Шкалы внутри фриза (%)";
    cl_old_gun_position,0,1,"Classic gun position","Старое положение пистолета";
    cl_showrecord,0,1,"Show race records","Рекорды на экране";
    cl_show_local_time_always,0,1,"Always show local time","Всегда показывать часы";
    cl_freeze_hearts,1,1,"Show freeze pickups as hearts","Сердца вместо снежинок";
    cl_warning_teambalance,1,1,"Team balance warning","Дисбаланс команд";
}
pub(super) fn ping_color(ms: i32) -> Color {
    skin::hsl((300 - ms.clamp(0, 300)) as f32 / 1000., 1., 0.5)
}
impl Settings {
    pub(super) fn chat_background(&self, fade: f32) -> Color {
        let color = self.packed_colors[4];
        settings::color(color as i32).with_alpha((color >> 24) as f32 / 255. * fade)
    }
    pub(super) fn browser_ping(&self, ping: browser::Ping) -> Color {
        use browser::Ping;
        match ping {
            Ping::Unknown | Ping::Pending => MUTED,
            _ if self.ui_colorize_ping == 0 => WHITE,
            Ping::Estimated(n) => ping_color(n.into()),
            Ping::Measured(n) => ping_color(n.min(300) as i32),
            Ping::Timeout => ping_color(300),
        }
    }
    pub(super) fn board_ping(&self, ms: i32) -> Color {
        if self.cl_enable_ping_color != 0 {
            ping_color(ms)
        } else {
            WHITE
        }
    }
    pub(super) fn gun_offset(&self, id: i32) -> Vec2 {
        if id == 1 && self.cl_old_gun_position != 0 {
            vec2(0., -8.)
        } else {
            Vec2::ZERO
        }
    }
    pub(super) fn bar_alpha(&self, ext: &[i32], alpha: f32) -> f32 {
        if self.cl_show_freeze_bars == 0 || ext.get(1).is_none_or(|&end| end <= 0) {
            return 0.;
        }
        if ext[0] & (1 << 21) != 0 {
            alpha * f32::from(self.cl_freezebars_alpha_inside_freeze) / 100.
        } else {
            alpha
        }
    }
    pub(super) fn shadow_alpha(&self, local: bool) -> Option<f32> {
        let mask = if local { 1 } else { 2 };
        (self.cl_unpredicted_shadow & mask != 0 && self.cl_unpredicted_shadow_alpha != 0)
            .then_some(f32::from(self.cl_unpredicted_shadow_alpha) / 100.)
    }
    pub fn command(&mut self, name: &str, arg: &str) -> Result<String> {
        if let Some(i) = PACKED_COLORS.iter().position(|k| *k == name) {
            if !arg.is_empty() {
                let v = if let Some(hex) = arg.strip_prefix("0x") {
                    u32::from_str_radix(hex, 16)?
                } else {
                    arg.parse()?
                };
                ensure!(v <= color_max(i), "color out of range");
                self.packed_colors[i] = v;
            }
            return Ok(format!("{name}  {}", self.packed_colors[i]));
        }
        if let Some((field, min, max)) = self.plates.field(name) {
            if !arg.is_empty() {
                let v = arg
                    .parse()
                    .with_context(|| format!("{name} {min}..{max}"))?;
                ensure!((min..=max).contains(&v), "{name} {min}..{max}");
                *field = v;
            }
            return Ok(format!("{name}  {field}"));
        }
        let (value, max) = self.field(name).context("unknown HUD command")?;
        if !arg.is_empty() {
            let n = arg
                .parse::<u8>()
                .with_context(|| format!("{name} 0..{max}"))?;
            ensure!(n <= max, "{name} 0..{max}");
            *value = n;
        }
        Ok(format!("{name}  {value}"))
    }
}
fn panel(size: Vec2) -> Rect {
    let w = (size.x - 28.).clamp(420., 860.);
    let h = (size.y - 24.).clamp(390., 568.);
    Rect::new((size.x - w) * 0.5, (size.y - h) * 0.5, w, h)
}
fn page_button(p: Rect) -> Rect {
    Rect::new(p.x + p.w * 0.5 - 72., p.y + 11., 144., 32.)
}
fn row(p: Rect, i: usize, n: usize) -> Rect {
    let count = n.div_ceil(2);
    let w = (p.w - 42.) * 0.5;
    let h = (p.h - 112.) / count as f32;
    Rect::new(
        p.x + 16. + (i / count) as f32 * (w + 10.),
        p.y + 55. + (i % count) as f32 * h,
        w,
        h - 2.,
    )
}
impl App {
    pub(super) fn hud_input(&mut self) {
        if !self.keys.hud_open {
            if self.keys.overlay_open()
                || self.controls.chat.is_some()
                || !self.keys.ctrl_pressed(KeyCode::F9)
            {
                return;
            }
            self.keys.hud_open = true;
            self.controls.release();
            self.keys.reset();
            return;
        }
        let k = &self.keys;
        let p = panel(k.size);
        if k.pressed(KeyCode::F3) || k.clicked() && page_button(p).contains(k.cursor) {
            self.plates_page = !self.plates_page;
            self.hud_row = 0;
            self.keys.finish();
            return;
        }
        let n = if self.plates_page {
            PLATES.len()
        } else {
            NAMES.len()
        };
        let hit = (0..n).find(|&i| row(p, i, n).contains(k.cursor));
        if k.pressed(KeyCode::Escape)
            || k.pressed(KeyCode::F9)
            || (k.clicked() && !p.contains(k.cursor))
        {
            self.keys.hud_open = false;
            self.keys.reset();
            return;
        }
        if k.pressed(KeyCode::ArrowDown) || k.pressed(KeyCode::Tab) || k.wheel < 0. {
            self.hud_row = (self.hud_row + 1) % n;
        } else if k.pressed(KeyCode::ArrowUp) || k.wheel > 0. {
            self.hud_row = (self.hud_row + n - 1) % n;
        } else if !self.plates_page
            && (k.pressed(KeyCode::ArrowRight) || k.pressed(KeyCode::ArrowLeft))
        {
            let half = n.div_ceil(2);
            self.hud_row = if self.hud_row < half {
                (self.hud_row + half).min(n - 1)
            } else {
                self.hud_row - half
            };
        }
        if k.clicked()
            && let Some(i) = hit
        {
            self.hud_row = i;
        }
        let change = k.enter() || k.pressed(KeyCode::Space) || (k.clicked() && hit.is_some());
        if self.plates_page
            && (change || k.pressed(KeyCode::ArrowRight) || k.pressed(KeyCode::ArrowLeft))
        {
            let r = row(p, self.hud_row, n);
            let dir =
                if k.pressed(KeyCode::ArrowLeft) || k.clicked() && k.cursor.x < r.x + r.w - 60. {
                    -1
                } else {
                    1
                };
            let (field, min, max) = self.hud.plates.field(PLATES[self.hud_row]).unwrap();
            if max <= 3 {
                *field = (*field + dir).rem_euclid(max + 1);
            } else {
                let step = if max == 20 || k.down(KeyCode::ShiftLeft) || k.down(KeyCode::ShiftRight)
                {
                    1
                } else {
                    5
                };
                *field = (*field + dir * step).clamp(min, max);
            }
        } else if change {
            let (field, max) = self.hud.field(NAMES[self.hud_row]).unwrap();
            *field = (*field + 1) % (max + 1);
        }
        self.keys.finish();
    }
    pub(super) fn draw_hud_panel(&self, c: &Canvas) {
        c.screen_layout();
        let tr = language(self.ru);
        let p = panel(c.size);
        c.draw_rectangle(0., 0., c.size.x, c.size.y, BLACK.with_alpha(0.48));
        c.rounded(p, 14., BLACK.with_alpha(0.73));
        text(
            c,
            if self.plates_page {
                tr("Names & hook", "Подписи и хук")
            } else {
                tr("HUD & chat", "Интерфейс и чат")
            },
            p.x + 21.,
            p.y + 35.,
            24,
            WHITE,
        );
        text(
            c,
            "Ctrl+F9   /   Esc",
            p.x + p.w - 148.,
            p.y + 34.,
            16,
            MUTED,
        );
        let b = page_button(p);
        c.rounded(
            b,
            7.,
            WHITE.with_alpha(if b.contains(self.keys.cursor) {
                0.28
            } else {
                0.14
            }),
        );
        center(
            c,
            if self.plates_page {
                "HUD   F3"
            } else {
                tr("Names / hook  F3", "Имена / хук  F3")
            },
            b.x + b.w / 2.,
            b.y + 22.,
            16,
            WHITE,
        );
        let (names, labels, values) = if self.plates_page {
            (PLATES, PLATE_LABELS, self.hud.plates.values())
        } else {
            (NAMES, LABELS, self.hud.values())
        };
        for (i, v) in values.into_iter().enumerate() {
            let r = row(p, i, names.len());
            let selected = self.hud_row == i;
            let (en, ru) = labels[i];
            let y = r.y + r.h * 0.5 + 5.;
            c.rounded(
                r,
                4.,
                if selected {
                    WHITE.with_alpha(0.19)
                } else if r.contains(self.keys.cursor) {
                    WHITE.with_alpha(0.12)
                } else {
                    WHITE.with_alpha(0.04)
                },
            );
            text(
                c,
                &fit(c, tr(en, ru), r.w - 92., 16),
                r.x + 9.,
                y,
                16,
                WHITE,
            );
            if !self.plates_page
                && !matches!(
                    names[i],
                    "cl_showchat"
                        | "cl_unpredicted_shadow"
                        | "cl_unpredicted_shadow_alpha"
                        | "cl_motd_time"
                        | "cl_freezebars_alpha_inside_freeze"
                )
            {
                let x = r.x + r.w - 42.;
                let mid = r.y + r.h * 0.5;
                let half = (r.h * 0.40).min(10.);
                ui::checkbox(c, vec2(x, mid), half, v != 0);
                continue;
            }
            let numeric;
            let value = match (names[i], v) {
                ("cl_unpredicted_shadow", 1) => tr("Self", "Своя"),
                ("cl_unpredicted_shadow", 2) => tr("Others", "Чужие"),
                ("cl_unpredicted_shadow", 3) => tr("All", "Все"),
                (
                    "cl_unpredicted_shadow_alpha"
                    | "cl_motd_time"
                    | "cl_freezebars_alpha_inside_freeze",
                    _,
                ) => {
                    numeric = v.to_string();
                    &numeric
                }
                ("cl_show_direction" | "cl_video_show_direction", 1) => tr("Others", "Чужие"),
                ("cl_show_direction" | "cl_video_show_direction", 2) => tr("All", "Все"),
                ("cl_show_direction" | "cl_video_show_direction", 3) => tr("Self", "Свои"),
                ("cl_show_hook_coll_own" | "cl_show_hook_coll_other", 1) => tr("Key", "Клав."),
                ("cl_show_hook_coll_own" | "cl_show_hook_coll_other", 2) => tr("Always", "Всегда"),
                ("cl_nameplates_strong", 2) => tr("With ID", "С ID"),
                (name, _)
                    if name.ends_with("_size")
                        || name.ends_with("_offset")
                        || matches!(name, "cl_hook_coll_size_other" | "cl_hook_coll_alpha") =>
                {
                    numeric = v.to_string();
                    &numeric
                }
                (_, v) => match v {
                    0 => tr("Off", "Выкл"),
                    1 => tr("On", "Вкл"),
                    _ => tr("Large", "Полный"),
                },
            };
            if self.plates_page {
                center(c, "‹", r.x + r.w - 84., y, 20, WHITE);
                center(c, "›", r.x + r.w - 9., y, 20, WHITE);
            }
            center(
                c,
                value,
                r.x + r.w - 42.,
                y,
                15,
                if v == 0 { MUTED } else { WHITE },
            );
        }
        text(
            c,
            names[self.hud_row],
            p.x + 21.,
            p.y + p.h - 20.,
            15,
            MUTED,
        );
        text(
            c,
            if self.plates_page {
                tr("← →   Adjust", "← →   Изменить")
            } else {
                tr("Enter  Change", "Enter  Изменить")
            },
            p.x + p.w - 166.,
            p.y + p.h - 20.,
            16,
            WHITE,
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plate_ranges_bindings_and_panel() -> Result<()> {
        let mut a = App::new(vec2(1280., 800.), Config::default(), None, true);
        a.command("cl_nameplates_size -50")?;
        a.command("cl_hook_coll_tip_color 0xfe11aa77")?;
        a.command("cl_hook_coll_color_tee_coll 0xabcdef")?;
        a.command("cl_hook_coll_size 20")?;
        a.command("cl_show_hook_coll_other 2")?;
        assert!(a.command("cl_hook_coll_size 21").is_err());
        assert!(a.command("cl_hook_coll_color_no_coll 0xff111111").is_err());
        assert_eq!(a.hud.packed_colors[3], 0xfe11aa77);
        a.command("cl_nameplates_ids_seperate_line 1")?;
        a.command("cl_show_direction 3")?;
        a.command("cl_video_show_direction 2")?;
        a.command("cl_nameplates_strong 2")?;
        for bad in [
            "cl_nameplates_size -51",
            "cl_nameplates_offset 9",
            "cl_nameplates_strong 3",
            "cl_nameplates_clan_size 101",
            "cl_show_direction 4",
            "toggle cl_nameplates_size -52 70",
            "cl_video_show_direction -1",
        ] {
            assert!(a.command(bad).is_err(), "{bad}");
        }
        let mut v = json!({});
        a.hud.save(&mut v);
        let mut copy = Settings::default();
        copy.load(&v);
        assert_eq!(copy, a.hud);
        assert_eq!(copy.plates.cl_nameplates_size, -50);
        a.command("toggle cl_nameplates_size -50 85")?;
        assert_eq!(a.hud.plates.cl_nameplates_size, 85);
        a.keys.hud_open = true;
        for key in [
            KeyCode::F3,
            KeyCode::ArrowDown,
            KeyCode::ArrowDown,
            KeyCode::ArrowLeft,
        ] {
            a.keys.press(key, false, None);
            a.hud_input();
            a.keys.release_key(key);
        }
        assert!(a.plates_page);
        assert_eq!(a.hud.plates.cl_nameplates_size, 80);
        Ok(())
    }
    #[test]
    fn latency_palette_has_independent_switches() {
        use browser::Ping;
        let mut h = Settings::default();
        assert_eq!(ping_color(-1).0, ping_color(0).0);
        assert_eq!(ping_color(300).0, [1., 0., 0., 1.]);
        assert_eq!(
            h.browser_ping(Ping::Measured(u128::MAX)).0,
            ping_color(300).0
        );
        assert_eq!(h.browser_ping(Ping::Estimated(80)).0, h.board_ping(80).0);
        h.ui_colorize_ping = 0;
        assert_eq!(h.browser_ping(Ping::Measured(117)).0, WHITE.0);
        assert_ne!(h.board_ping(117).0, WHITE.0);
        h.cl_enable_ping_color = 0;
        assert_eq!(h.board_ping(117).0, WHITE.0);
    }
    #[test]
    fn freeze_requires_confirmation_and_respects_team_alpha() {
        let mut h = Settings::default();
        for data in [&[][..], &[0], &[0, 0], &[0, -1], &[1 << 21, 200]] {
            assert_eq!(h.bar_alpha(data, 0.5), 0.);
        }
        assert_eq!(h.bar_alpha(&[0, 200], 0.5), 0.5);
        h.cl_freezebars_alpha_inside_freeze = 40;
        assert_eq!(h.bar_alpha(&[1 << 21, 200], 0.5), 0.2);
        h.cl_show_freeze_bars = 0;
        assert_eq!(h.bar_alpha(&[0, 200], 1.), 0.);
    }
    #[test]
    fn classic_position_moves_only_the_gun() {
        let mut h = Settings::default();
        assert_eq!(h.gun_offset(1), Vec2::ZERO);
        h.cl_old_gun_position = 1;
        for id in 0..6 {
            assert_eq!(
                h.gun_offset(id),
                if id == 1 { vec2(0., -8.) } else { Vec2::ZERO }
            );
        }
    }
    #[test]
    fn server_shadow_modes_and_alpha() {
        let mut opts = Settings::default();
        for (mode, own, others) in [
            (0, false, false),
            (1, true, false),
            (2, false, true),
            (3, true, true),
        ] {
            opts.command("cl_unpredicted_shadow", &mode.to_string())
                .unwrap();
            assert_eq!(opts.shadow_alpha(true), own.then_some(0.1));
            assert_eq!(opts.shadow_alpha(false), others.then_some(0.1));
        }
        opts.command("cl_unpredicted_shadow_alpha", "0").unwrap();
        assert_eq!(opts.shadow_alpha(true), None);
        opts.command("cl_unpredicted_shadow_alpha", "100").unwrap();
        assert_eq!(opts.shadow_alpha(false), Some(1.));
    }

    #[test]
    fn hud_round_trip_and_ranges() {
        let mut h = Settings::default();
        for &name in NAMES {
            let max = h.field(name).unwrap().1;
            assert!(h.command(name, &(max + 1).to_string()).is_err());
            h.command(name, &max.to_string()).unwrap();
            h.command(name, "0").unwrap();
        }
        h.command("cl_showchat", "2").unwrap();
        assert!(h.command("cl_showhud", "2").is_err());
        let mut v = json!({});
        h.save(&mut v);
        let mut r = Settings::default();
        r.load(&v);
        assert_eq!(h, r);
        r.load(&json!({"cl_showchat":-1,"cl_showhud":256,"cl_showhud_timer":true}));
        assert_eq!(h, r);
    }
}
