//! Live in-game menu. Keep the network and game clock running while open.
use super::{
    ui::{button, center, fit, text},
    *,
};

#[derive(Default)]
pub(super) struct Panel {
    tab: Tab,
    page: usize,
    pub(super) child: bool,
    message: String,
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Tab {
    #[default]
    Game,
    Players,
    Prediction,
    Camera,
    Video,
}
#[derive(Clone, Copy)]
enum MenuAction {
    Settings,
    Resume,
    Disconnect,
    Spectate,
    ChangeTeam,
    Join(i32),
    ShowPlayers,
    Ready,
    Pause,
    Dummy,
    Record,
    Controls,
    Sound,
    Hud,
    Vote,
    Server,
    Follow(i32),
    Player(i32, PlayerAction),
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum PlayerAction {
    MuteChat,
    MuteEmotes,
    Friend,
}

#[derive(Debug, PartialEq, Eq)]
struct TeamButtonBlocks {
    join: Option<String>,
    switch: Option<String>,
}

fn team_button_blocks(
    settings: Option<rivive::ServerSettings7>,
    active_players: Option<usize>,
    wait: u32,
    observer: bool,
    ru: bool,
) -> TeamButtonBlocks {
    let tr = language(ru);
    let countdown =
        (wait > 0).then(|| format!("{} {wait} {}", tr("Wait", "Ждать"), tr("s", "с")));
    let locked = settings.is_some_and(|rules| rules.team_lock);
    let join = settings
        .filter(|_| observer)
        .and_then(|rules| {
            if rules.team_lock {
                Some(tr("Locked", "Закрыто").to_owned())
            } else if active_players.is_some_and(|n| n >= rules.player_slots) {
                Some(tr("Full", "Мест нет").to_owned())
            } else {
                None
            }
        })
        .or_else(|| countdown.clone());
    let switch = if locked {
        Some(tr("Locked", "Закрыто").to_owned())
    } else {
        countdown
    };
    TeamButtonBlocks { join, switch }
}

fn client_team_button_blocks(client: &Client, observer: bool, ru: bool) -> TeamButtonBlocks {
    team_button_blocks(
        client.server_settings7(),
        client.snapshot().map(|s| s.team_sizes().iter().sum()),
        client.team_change_wait(),
        observer,
        ru,
    )
}
struct Row {
    key: &'static str,
    label: &'static str,
    value: i32,
    min: i32,
    max: i32,
    step: i32,
}
impl Row {
    fn new(
        key: &'static str,
        label: &'static str,
        value: i32,
        min: i32,
        max: i32,
        step: i32,
    ) -> Self {
        Self {
            key,
            label,
            value,
            min,
            max,
            step,
        }
    }
    fn switch(key: &'static str, label: &'static str, value: bool) -> Self {
        Self::new(key, label, i32::from(value), 0, 1, 1)
    }
    fn display(&self, ru: bool) -> String {
        let tr = language(ru);
        match (self.key, self.value) {
            ("cl_antiping_players", n) => [
                tr("Off", "Выкл"),
                tr("Always", "Всегда"),
                tr("Contact", "Контакт"),
                tr("+ Frozen", "+ Заморозка"),
            ][n as usize]
                .into(),
            ("gfx_refresh_rate", 0) => tr("Unlimited", "Без лимита").into(),
            ("cl_hud_scale" | "inp_mousesens" | "cl_antiping_percent", n) => format!("{n}%"),
            ("cl_smooth_zoom_time" | "cl_antiping_limit" | "cl_prediction_margin", n) => {
                format!("{n} {}", tr("ms", "мс"))
            }
            (_, n) if self.max == 1 => if n != 0 {
                tr("On", "Вкл")
            } else {
                tr("Off", "Выкл")
            }
            .into(),
            (_, n) => n.to_string(),
        }
    }
    fn next(&self, sign: i32, fine: bool) -> i32 {
        if self.max == 1 {
            return 1 - self.value;
        }
        if self.key == "gfx_refresh_rate" && !fine {
            let rates = [
                0, 60, 90, 120, 144, 165, 180, 240, 300, 360, 480, 500, 1000, 2000, 4000, 10000,
            ];
            return if sign > 0 {
                *rates.iter().find(|&&n| n > self.value).unwrap_or(&0)
            } else {
                *rates
                    .iter()
                    .rev()
                    .find(|&&n| n < self.value)
                    .unwrap_or(&10000)
            };
        }
        (self.value + sign * if fine { 1 } else { self.step }).clamp(self.min, self.max)
    }
}
impl App {
    pub(super) fn pause_input(&mut self) {
        if self.client.is_none() {
            self.keys.game_menu = false;
            self.pause.child = false;
            return;
        }
        if self.keys.game_menu
            && (self.start_settings || self.flag_picker.is_some() || self.skin_picker.is_some())
        {
            return;
        }
        if self.pause.child && !self.keys.overlay_open() {
            self.pause.child = false;
            self.keys.game_menu = true;
            self.keys.reset();
            return;
        }
        if !self.keys.pressed(KeyCode::Escape)
            || self.controls.chat.is_some()
            || self.controls.picker.is_some()
            || self.active_client().playback().is_some()
            || self.active_client().state() != State::Online
        {
            return;
        }
        if self.controls.icons && !self.keys.overlay_open() {
            self.keys.cancel_emote();
            self.controls.icons = false;
            return;
        }
        if self.keys.game_menu || !self.keys.overlay_open() {
            self.keys.game_menu = !self.keys.game_menu;
            self.pause.tab = Tab::Game;
            self.pause.page = 0;
            self.pause.message.clear();
            self.controls.release();
            self.keys.reset();
            self.keys.released = false;
        }
    }
    fn pause_rows(&self) -> Vec<Row> {
        let tr = language(self.ru);
        let prediction = self.config.prediction_options;
        let option = |key| prediction.get(key).unwrap();
        let k = &self.keys.camera;
        match self.pause.tab {
            Tab::Prediction => vec![
                Row::switch(
                    "cl_predict",
                    tr("Local movement prediction", "Предсказание движения"),
                    option("cl_predict") != 0,
                ),
                Row::switch(
                    "cl_antiping",
                    tr("AntiPing", "Антипинг"),
                    option("cl_antiping") != 0,
                ),
                Row::new(
                    "cl_antiping_players",
                    tr("Other players", "Другие игроки"),
                    option("cl_antiping_players"),
                    0,
                    3,
                    1,
                ),
                Row::switch(
                    "cl_antiping_preinput",
                    tr("Early player inputs", "Ранний ввод игроков"),
                    self.config.preinput,
                ),
                Row::switch(
                    "cl_antiping_weapons",
                    tr("Weapon prediction", "Предсказание оружия"),
                    self.config.predict_weapons,
                ),
                Row::switch(
                    "cl_antiping_grenade",
                    tr("Projectiles", "Снаряды"),
                    option("cl_antiping_grenade") != 0,
                ),
                Row::switch(
                    "cl_antiping_gunfire",
                    tr("Local firing effects", "Эффекты выстрела"),
                    option("cl_antiping_gunfire") != 0,
                ),
                Row::new(
                    "cl_antiping_percent",
                    tr("Prediction amount", "Доля предсказания"),
                    option("cl_antiping_percent"),
                    0,
                    100,
                    5,
                ),
                Row::new(
                    "cl_antiping_limit",
                    tr("Extra delay (overrides %)", "Задержка вместо процентов"),
                    option("cl_antiping_limit"),
                    0,
                    500,
                    10,
                ),
                Row::switch(
                    "cl_antiping_smooth",
                    tr("Smooth player corrections", "Сглаживание игроков"),
                    option("cl_antiping_smooth") != 0,
                ),
                Row::new(
                    "cl_prediction_margin",
                    tr("Prediction margin", "Запас времени ввода"),
                    option("cl_prediction_margin"),
                    1,
                    300,
                    5,
                ),
            ],
            Tab::Camera => vec![
                Row::new(
                    "zoom",
                    tr("Zoom level · lower is farther", "Масштаб · меньше — дальше"),
                    camera::level(self.zoom).round() as i32,
                    -4,
                    24,
                    1,
                ),
                Row::new(
                    "cl_default_zoom",
                    tr("Default zoom", "Базовый масштаб"),
                    k.cl_default_zoom,
                    0,
                    20,
                    1,
                ),
                Row::new(
                    "cl_smooth_zoom_time",
                    tr("Zoom transition", "Плавность масштаба"),
                    k.cl_smooth_zoom_time,
                    0,
                    5000,
                    50,
                ),
                Row::switch(
                    "cl_dyncam",
                    tr("Dynamic camera", "Динамическая камера"),
                    k.cl_dyncam != 0,
                ),
                Row::switch(
                    "cl_spec_auto_sync",
                    tr("Use followed player's camera", "Камера наблюдаемого игрока"),
                    k.cl_spec_auto_sync != 0,
                ),
                Row::switch(
                    "cl_spec_cursor",
                    tr(
                        "Show followed player's cursor",
                        "Прицел наблюдаемого игрока",
                    ),
                    k.cl_spec_cursor != 0,
                ),
                Row::switch(
                    "cl_spectator_mouseclicks",
                    tr("Switch target with mouse", "Смена цели мышью"),
                    k.cl_spectator_mouseclicks != 0,
                ),
                Row::new(
                    "inp_mousesens",
                    tr("Mouse sensitivity", "Чувствительность мыши"),
                    (self.keys.sensitivity * 100.).round() as i32,
                    1,
                    input::MOUSE_SENS_MAX,
                    1,
                ),
            ],
            _ => vec![
                Row::new(
                    "gfx_refresh_rate",
                    tr("Frame limit", "Ограничение FPS"),
                    k.gfx_refresh_rate,
                    0,
                    10000,
                    1,
                ),
                Row::switch(
                    "gfx_vsync",
                    tr("Vertical sync", "Вертикальная синхронизация"),
                    k.gfx_vsync != 0,
                ),
                Row::new(
                    "cl_hud_scale",
                    tr("HUD scale", "Размер HUD"),
                    k.cl_hud_scale,
                    75,
                    200,
                    5,
                ),
                Row::switch(
                    "cl_showhud_ddrace",
                    tr("DDRace indicators", "Иконки DDRace"),
                    self.hud.cl_showhud_ddrace != 0,
                ),
                Row::switch(
                    "cl_showhud_jumps_indicator",
                    tr("Jumps", "Прыжки"),
                    self.hud.cl_showhud_jumps_indicator != 0,
                ),
                Row::switch(
                    "cl_showhud_player_position",
                    tr("Tile coordinates", "Координаты в тайлах"),
                    self.hud.cl_showhud_player_position != 0,
                ),
                Row::switch(
                    "cl_showhud_player_speed",
                    tr("Speed in tiles/s", "Скорость в тайлах/с"),
                    self.hud.cl_showhud_player_speed != 0,
                ),
                Row::switch(
                    "cl_showhud_player_angle",
                    tr("Aim angle", "Угол прицела"),
                    self.hud.cl_showhud_player_angle != 0,
                ),
                Row::switch(
                    "cl_showhud_dummy_actions",
                    tr("Dummy actions", "Действия Dummy"),
                    self.hud.cl_showhud_dummy_actions != 0,
                ),
                Row::switch(
                    "cl_showfps",
                    tr("FPS counter", "Счётчик FPS"),
                    self.hud.cl_showfps != 0,
                ),
                Row::switch(
                    "cl_showpred",
                    tr("Prediction time", "Время предсказания"),
                    self.hud.cl_showpred != 0,
                ),
            ],
        }
    }
    fn leave_menu(&mut self) {
        self.keys.game_menu = false;
        self.keys.reset();
        self.controls.release();
    }
    pub(super) fn player_button(
        &self,
        id: i32,
        name: &str,
        clan: &str,
        op: PlayerAction,
    ) -> (bool, bool, &'static str) {
        use PlayerAction::*;
        let tr = language(self.ru);
        let client = self.active_client();
        let friend = self.browser.friends.contains(name, clan);
        let (muted, hidden) = client.chat.slot_mutes(id);
        let filtered = self.hud.cl_show_chat_friends != 0 && !friend;
        let foe = self.config.foes.player(name, clan);
        let ignored = client.chat.ignored().any(|other| other == name);
        let disabled = match op {
            MuteChat if foe => Some(tr("Blocked in foes", "Игрок в списке блокировки")),
            MuteChat | MuteEmotes if filtered => {
                Some(tr("Friends-only filter", "Включён фильтр «Только друзья»"))
            }
            Friend if friend && !self.browser.friends.player(name, clan) => {
                Some(tr("Friend by clan", "В друзьях весь клан"))
            }
            _ => None,
        };
        let checked = disabled.is_some()
            || match op {
                MuteChat => muted || ignored,
                MuteEmotes => hidden,
                Friend => friend,
            };

        let msg = disabled.unwrap_or_else(|| match (op, checked) {
            (MuteChat, false) => tr("Mute chat", "Скрыть сообщения"),
            (MuteChat, true) => tr("Unmute chat", "Показывать сообщения"),
            (MuteEmotes, false) => tr("Mute emoticons", "Скрыть эмоции"),
            (MuteEmotes, true) => tr("Unmute emoticons", "Показывать эмоции"),
            (Friend, false) => tr("Add friend", "Добавить в друзья"),
            (Friend, true) => tr("Remove friend", "Удалить из друзей"),
        });
        (checked, disabled.is_none(), msg)
    }
    pub(super) fn player_action(&mut self, id: i32, action: PlayerAction) -> Result<()> {
        let c = self.active_client();
        let s = c.snapshot().context("missing snapshot")?;
        anyhow::ensure!(
            s.local_id() != Some(id) && s.get(PLAYER_INFO, id).is_some(),
            "Player has left"
        );
        let (name, clan) = (s.name(id), s.clan(id));
        if action == PlayerAction::Friend {
            let contacts = &mut self.browser.friends;
            if !contacts.remove(&name, &clan) {
                contacts.add(&name, &clan)?;
            }
            self.browser.search();
            return Ok(());
        }
        let (mut chat, mut icons) = c.chat.slot_mutes(id);
        let unignore = action == PlayerAction::MuteChat && c.chat.ignored().any(|n| n == name);
        if action == PlayerAction::MuteChat {
            chat = !chat && !unignore;
        } else {
            icons = !icons;
        }
        for client in self
            .client
            .iter_mut()
            .chain(self.dummy.iter_mut().map(|d| &mut d.client))
        {
            if unignore {
                client.chat.ignore(&name, false)?;
            }
            if let Some(s) = client.snapshot()
                && s.name(id) == name
                && s.clan(id) == clan
            {
                client.chat.set_slot_mutes(id, chat, icons);
            }
        }
        Ok(())
    }
    fn pause_action(&mut self, action: MenuAction, observer: bool, watching: bool) -> Result<()> {
        use MenuAction::*;
        match action {
            Disconnect => {
                if self.ask_to_leave(confirmation::Request::Disconnect) {
                    return Ok(());
                }
                self.leave_menu();
                self.disconnect();
            }
            ShowPlayers => {
                self.pause.tab = Tab::Players;
                self.pause.page = 0;
            }
            Settings => self.open_settings(),
            Resume => self.leave_menu(),
            Player(id, op) => self.player_action(id, op)?,
            Spectate | ChangeTeam | Join(_) | Ready | Pause | Follow(_) => {
                match action {
                    Follow(id) => self.command(&format!("spectate {id}"))?,
                    ChangeTeam => self.command(if observer { "team 0" } else { "team -1" })?,
                    Join(team) => self.command(&format!("team {team}"))?,
                    Ready => self.command("ready_change")?,
                    Spectate => self.command("say /spec")?,
                    _ => self.command(if watching { "spec_lock" } else { "say /pause" })?,
                }
                self.leave_menu();
            }
            Dummy => {
                if self.dummy.is_some() && self.ask_to_leave(confirmation::Request::Dummy) {
                    return Ok(());
                }
                self.set_dummy_connection(self.dummy.is_none())?;
                self.leave_menu();
            }
            Record => {
                let recording = self.client.as_ref().is_some_and(|c| c.recording());
                self.command(if recording { "stoprecord" } else { "record" })?;
            }
            Controls | Sound | Hud | Vote | Server => {
                self.leave_menu();
                self.pause.child = true;
                match action {
                    Controls => self.open_controls(),
                    Sound => self.toggle_sound_panel(),
                    Hud => self.keys.hud_open = true,
                    _ => self.open_vote_panel(matches!(action, Server)),
                }
            }
        }
        Ok(())
    }

    fn game_page(
        &mut self,
        renderer: &Renderer,
        m: Vec2,
        observer: bool,
        watching: bool,
    ) -> Option<MenuAction> {
        use MenuAction::*;
        let tr = language(self.ru);
        let c = &renderer.canvas;
        let mut action = None;
        let mut item = |r, label, cmd| {
            if button(&self.keys, c, r, label, m, false) {
                action = Some(cmd);
            }
        };
        c.rounded(Rect::new(23., 71., 978., 60.), 12., BLACK.with_alpha(0.52));
        let team = if observer {
            tr("Join game", "Войти в игру")
        } else {
            tr("Spectators", "В зрители")
        };
        let spec = if watching {
            tr("Return", "Вернуться")
        } else {
            tr("Spectate", "Наблюдать")
        };
        let lock = if !watching {
            tr("Pause", "Пауза")
        } else if self.controls.spec_lock {
            tr("Unlock view", "Отпустить")
        } else {
            tr("Lock view", "Закрепить")
        };
        let record = if self.client.as_ref().is_some_and(|c| c.recording()) {
            tr("Stop record", "Стоп запись")
        } else {
            tr("Record demo", "Запись демо")
        };
        let dummy = if self.dummy.is_some() {
            tr("Disconnect Dummy", "Отключить Dummy")
        } else {
            tr("Connect Dummy", "Подключить Dummy")
        };
        let client = self.active_client();
        let blocks = client_team_button_blocks(client, observer, self.ru);
        let join_block = blocks.join.as_deref();
        let classic = client.classic7();
        let snap = client.snapshot();
        let teams = classic && snap.and_then(|s| s.round_info()).is_some_and(|r| r.teams);
        let disabled = |r: Rect, label| {
            c.rounded(r, 7., WHITE.with_alpha(0.035));
            center(c, label, r.x + r.w * 0.5, r.y + 26., 17, ui::MUTED);
        };
        let first = Rect::new(33., 81., 140., 40.);
        let second = Rect::new(179., 81., 140., 40.);
        let last = Rect::new(325., 81., 125., 40.);
        if observer && teams && join_block.is_none() {
            item(Rect::new(33., 81., 99., 40.), tr("Red", "Красные"), Join(0));
            item(Rect::new(138., 81., 90., 40.), tr("Blue", "Синие"), Join(1));
            item(
                Rect::new(234., 81., 95., 40.),
                tr("Free view", "Свободно"),
                Follow(-1),
            );
            item(Rect::new(335., 81., 115., 40.), lock, Pause);
        } else {
            if let Some(reason) = join_block {
                disabled(first, reason);
            } else {
                item(first, team, ChangeTeam);
            }
            if observer {
                item(second, tr("Free view", "Своб. камера"), Follow(-1));
            } else if classic {
                let ready = snap.is_some_and(|s| {
                    s.local_id()
                        .and_then(|id| s.appearance7(id))
                        .is_some_and(|(_, flags)| flags & 8 != 0)
                });
                item(
                    second,
                    if ready {
                        tr("Unready", "Не готов")
                    } else {
                        tr("Ready", "Готов")
                    },
                    Ready,
                );
            } else {
                item(second, spec, Spectate);
            }
            if teams && !observer && !watching {
                let red = snap.is_some_and(|s| {
                    s.local_id()
                        .and_then(|id| s.get(PLAYER_INFO, id))
                        .is_some_and(|p| p[2] == 0)
                });
                if let Some(reason) = blocks.switch.as_deref() {
                    disabled(last, reason);
                } else if red {
                    item(last, tr("Join blue", "В синие"), Join(1));
                } else {
                    item(last, tr("Join red", "В красные"), Join(0));
                }
            } else if classic && !watching {
                item(last, tr("Players", "Игроки"), ShowPlayers);
            } else {
                item(last, lock, Pause);
            }
        }
        item(Rect::new(456., 81., 142., 40.), record, Record);
        item(Rect::new(604., 81., 203., 40.), dummy, Dummy);
        item(
            Rect::new(813., 81., 178., 40.),
            tr("Disconnect", "Отключиться"),
            Disconnect,
        );

        c.rounded(
            Rect::new(23., 536., 565., 160.),
            13.,
            BLACK.with_alpha(0.59),
        );
        let editing_dummy = self.dummy.as_ref().is_some_and(|d| d.active);
        if renderer
            .flags
            .button(c, self, editing_dummy, Rect::new(268., 626., 58., 40.), m)
        {
            self.selected = false;
            self.flag_picker = Some(country::Picker::new(self, &renderer.flags, editing_dummy));
        }
        let client = self.active_client();
        let info = client.server_info.as_ref();
        let name = info.map_or(self.address.as_str(), |v| v.name.as_str());
        c.outlined(&fit(c, name, 520., 21), 43., 571., 21, WHITE);
        let mut map = client.map_name.clone();
        if let Some(info) = info {
            map.push_str(&format!("     {}", info.game_type));
        }
        if let Some(s) = client.snapshot() {
            let count = s.objects(PLAYER_INFO).count();
            map.push_str(&format!("     {}  {count}", tr("Players", "Игроков")));
            if let Some(id) = s.local_id() {
                let p = vec2(67., 646.);
                renderer.player_tee(
                    (s, id, 1.),
                    p,
                    1.22,
                    (m - p).to_angle(),
                    Default::default(),
                    0,
                );
                c.outlined(&fit(c, &s.name(id), 150., 19), 109., 644., 19, WHITE);
                let ping = s.get(PLAYER_INFO, id).map_or(0, |p| p[4]);
                text(
                    c,
                    &format!("{ping} ms     {} FPS", c.fps),
                    109.,
                    669.,
                    15,
                    WHITE.with_alpha(0.84),
                );
            }
        }
        text(c, &fit(c, &map, 520., 17), 43., 600., 17, WHITE);
        item(
            Rect::new(335., 627., 233., 43.),
            tr("Server message", "Сообщение сервера"),
            Server,
        );
        c.rounded(
            Rect::new(599., 536., 402., 160.),
            13.,
            BLACK.with_alpha(0.59),
        );
        c.outlined(tr("Settings", "Настройки"), 619., 571., 21, WHITE);
        for (i, (label, cmd)) in [
            (tr("Controls", "Управление"), Controls),
            (tr("Sound", "Звук"), Sound),
            (tr("HUD and chat", "Интерфейс и чат"), Hud),
            (tr("All settings", "Все настройки"), Settings),
        ]
        .into_iter()
        .enumerate()
        {
            item(
                Rect::new(
                    612. + (i % 2) as f32 * 191.,
                    585. + (i / 2) as f32 * 50.,
                    185.,
                    43.,
                ),
                label,
                cmd,
            );
        }
        action
    }

    fn players_page(&mut self, renderer: &Renderer, m: Vec2, watching: bool) -> Option<MenuAction> {
        let c = &renderer.canvas;
        let tr = language(self.ru);
        let client = self.active_client();
        let snap = client.snapshot()?;
        let mut players: Vec<_> = snap.objects(PLAYER_INFO).collect();
        players.sort_by_key(|(id, p)| (p[2] < 0, client.race_team(*id), *id));
        let pages = players.len().div_ceil(10).max(1);
        let mut page = self.pause.page.min(pages - 1);
        use PlayerAction::*;
        let ops = [MuteChat, MuteEmotes, Friend];
        let op_x = |i: usize| 806. + i as f32 * 68.;
        let mut hint = if watching {
            tr(
                "Click a player to follow",
                "Нажмите на игрока, чтобы следить за ним",
            )
        } else {
            tr(
                "Switch to spectator mode to follow a player",
                "Для выбора игрока перейдите в зрители",
            )
        }
        .to_owned();
        c.rounded(Rect::new(32., 81., 960., 598.), 15., BLACK.with_alpha(0.65));
        for (title, x) in [
            ("ID", 60.),
            (tr("Player", "Игрок"), 136.),
            (tr("Clan", "Клан"), 355.),
            (tr("Team", "Команда"), 515.),
            (tr("Ping", "Пинг"), 616.),
        ] {
            text(c, title, x, 120., 17, WHITE);
        }
        let icon = renderer.gui_icons.size;
        for (i, label) in [
            tr("Mute chat", "Скрыть сообщения"),
            tr("Mute emoticons", "Скрыть эмоции"),
            tr("Friend", "Друг"),
        ]
        .iter()
        .enumerate()
        {
            let x = op_x(i);
            c.sprite(
                &renderer.gui_icons,
                Rect::new(i as f32 * icon.x / 3., 0., icon.x / 3., icon.y),
                vec2(x, 108.),
                vec2(56., 28.),
                0.,
                false,
                WHITE,
            );
            if Rect::new(x - 30., 89., 60., 42.).contains(m) {
                hint = label.to_string();
            }
        }
        let mut action = None;
        for (i, (id, p)) in players.into_iter().skip(page * 10).take(10).enumerate() {
            let r = Rect::new(45., 135. + i as f32 * 45., 934., 42.);
            let own = snap.local_id() == Some(id);
            let name = snap.name(id);
            let clan = snap.clan(id);
            let skin = snap.skin_label(id);
            let friend = self.browser.friends.contains(&name, &clan);
            let hot = watching && !own && p[2] >= 0 && r.contains(m) && m.x < 770.;
            if hot && self.keys.clicked() {
                action = Some(MenuAction::Follow(id));
            }
            c.rounded(
                r,
                6.,
                WHITE.with_alpha(if hot {
                    0.29
                } else if own {
                    0.18
                } else {
                    0.055
                }),
            );
            let y = r.y + 27.;
            center(c, &id.to_string(), 68., y, 16, WHITE);
            let pt = vec2(106., y - 6.);
            renderer.player_tee(
                (snap, id, 1.),
                pt,
                0.82,
                (m - pt).to_angle(),
                Default::default(),
                0,
            );
            if (m - pt).length() < 20. {
                hint = format!("{}    {skin}", tr("Skin", "Скин"));
            }
            text(
                c,
                &fit(c, &name, 212., 17),
                136.,
                y,
                17,
                if friend { ui::MINT } else { WHITE },
            );
            text(c, &fit(c, &clan, 148., 16), 355., y, 16, WHITE);
            let team = if p[2] < 0 {
                tr("Spec", "Зритель").into()
            } else {
                client.race_team(id).unwrap_or_default().to_string()
            };
            center(c, &team, 553., y, 16, WHITE);
            center(c, &p[4].to_string(), 639., y, 16, WHITE);
            renderer
                .flags
                .draw(c, snap.country(id).unwrap_or(-1), vec2(722., y - 6.), 54.);
            if own {
                continue;
            }
            for (j, op) in ops.iter().copied().enumerate() {
                let x = op_x(j);
                let hit = Rect::new(x - 28., r.y, 56., r.h);
                let (checked, enabled, msg) = self.player_button(id, &name, &clan, op);
                if hit.contains(m) {
                    hint = format!("{msg}    ·    {name}");
                    if enabled {
                        c.rounded(hit, 6., WHITE.with_alpha(0.2));
                        if self.keys.clicked() {
                            action = Some(MenuAction::Player(id, op));
                        }
                    }
                }
                ui::checkbox(c, vec2(x, y - 6.), 12., checked);
                if !enabled {
                    c.rounded(
                        Rect::new(x - 13., y - 19., 26., 26.),
                        4.,
                        BLACK.with_alpha(0.56),
                    );
                }
            }
        }
        text(c, &fit(c, &hint, 615., 17), 66., 637., 17, WHITE);
        if pages > 1 {
            if button(
                &self.keys,
                c,
                Rect::new(712., 607., 46., 42.),
                "‹",
                m,
                false,
            ) || self.keys.wheel > 0.
                || self.keys.pressed(KeyCode::PageUp)
            {
                page = page.saturating_sub(1);
            }
            if button(
                &self.keys,
                c,
                Rect::new(865., 607., 46., 42.),
                "›",
                m,
                false,
            ) || self.keys.wheel < 0.
                || self.keys.pressed(KeyCode::PageDown)
            {
                page = (page + 1).min(pages - 1);
            }
            center(c, &format!("{} / {pages}", page + 1), 812., 634., 17, WHITE);
        }
        self.pause.page = page;
        action
    }
    fn settings_page(&mut self, c: &Canvas, m: Vec2) {
        let tr = language(self.ru);
        c.rounded(
            Rect::new(115., 81., 794., 575.),
            14.,
            BLACK.with_alpha(0.65),
        );
        let mut hint = tr(
            "Mouse wheel to adjust    ·    Hold Ctrl for fine steps",
            "Колесо меняет значение    ·    Ctrl для точной настройки",
        );
        if self.pause.tab == Tab::Prediction
            && self.config.prediction_options.get("cl_predict") == Some(0)
        {
            hint = tr(
                "Enable movement prediction to use AntiPing.",
                "Для антипинга включите предсказание движения.",
            );
        }
        let mut setting = None;
        for (i, r) in self.pause_rows().into_iter().enumerate() {
            let y = 99. + i as f32 * 46.;
            let rect = Rect::new(132., y, 760., 42.);
            let hot = rect.contains(m);
            if hot {
                hint = r.key;
            }
            c.rounded(rect, 6., WHITE.with_alpha(if hot { 0.17 } else { 0.055 }));
            text(c, r.label, 150., y + 28., 18, WHITE);
            let mut delta = 0;
            if r.max == 1 {
                ui::checkbox(c, vec2(857., y + 21.), 14., r.value != 0);
                if hot && self.keys.clicked() {
                    delta = 1;
                }
            } else {
                if button(
                    &self.keys,
                    c,
                    Rect::new(640., y + 3., 39., 36.),
                    "−",
                    m,
                    false,
                ) {
                    delta = -1;
                }
                if button(
                    &self.keys,
                    c,
                    Rect::new(837., y + 3., 39., 36.),
                    "+",
                    m,
                    false,
                ) {
                    delta = 1;
                }
                center(c, &r.display(self.ru), 758., y + 27., 17, WHITE);
            }
            if hot && self.keys.wheel != 0. {
                delta = self.keys.wheel.signum() as i32;
            }
            if delta != 0 {
                let fine =
                    self.keys.down(KeyCode::ControlLeft) || self.keys.down(KeyCode::ControlRight);
                setting = Some(format!("{} {}", r.key, r.next(delta, fine)));
            }
        }
        if let Some(cmd) = setting {
            self.pause.message = self
                .command(&cmd)
                .err()
                .map(|e| e.to_string())
                .unwrap_or_default();
        }
        text(c, hint, 149., 633., 16, WHITE.with_alpha(0.82));
    }
    pub(super) fn draw_pause(&mut self, renderer: &Renderer) {
        let c = &renderer.canvas;
        let tr = language(self.ru);
        c.screen_layout();
        c.clear_background(BLACK.with_alpha(if self.pause.tab == Tab::Game {
            0.23
        } else {
            0.42
        }));
        let m = c.menu_layout(self.keys.cursor);
        if let Some(mut picker) = self.flag_picker.take() {
            if picker.show(self, renderer, m) {
                self.flag_picker = Some(picker);
            } else {
                self.keys.reset();
                self.selected = false;
            }
            c.screen_layout();
            return;
        }
        if let Some(mut picker) = self.skin_picker.take() {
            if picker.show(renderer, self, m) {
                self.skin_picker = Some(picker);
            } else {
                self.keys.reset();
                self.selected = false;
            }
            c.screen_layout();
            return;
        }
        if self.start_settings {
            self.settings_menu(renderer, m);
            c.screen_layout();
            return;
        }
        let snap = self.active_client().snapshot();
        let observer = snap.is_some_and(|s| s.spectating());
        let watching = observer || snap.is_some_and(|s| s.spectator_view().is_some());
        let mut action = None;
        for (x, w, label, tab) in [
            (23., 101., tr("Game", "Игра"), Some(Tab::Game)),
            (129., 120., tr("Players", "Игроки"), Some(Tab::Players)),
            (254., 161., tr("Call vote", "Голосование"), None),
            (
                448.,
                136.,
                tr("AntiPing", "Антипинг"),
                Some(Tab::Prediction),
            ),
            (589., 119., tr("Camera", "Камера"), Some(Tab::Camera)),
            (
                713.,
                156.,
                tr("Video & HUD", "Видео и HUD"),
                Some(Tab::Video),
            ),
        ] {
            let r = Rect::new(x, 19., w, 44.);
            let active = tab == Some(self.pause.tab);
            if button(&self.keys, c, r, label, m, active) {
                if let Some(tab) = tab {
                    self.pause.tab = tab;
                    self.pause.message.clear();
                } else {
                    action = Some(MenuAction::Vote);
                }
            }
        }
        if button(
            &self.keys,
            c,
            Rect::new(891., 19., 110., 44.),
            tr("Close", "Закрыть"),
            m,
            false,
        ) || self.keys.enter()
        {
            action = Some(MenuAction::Resume);
        }
        let page_action = match self.pause.tab {
            Tab::Game => self.game_page(renderer, m, observer, watching),
            Tab::Players => self.players_page(renderer, m, watching),
            _ => {
                self.settings_page(c, m);
                None
            }
        };
        if !self.pause.message.is_empty() {
            let msg = fit(c, &self.pause.message, 895., 17);
            c.outlined(
                &msg,
                (1024. - c.width(&msg, 17)) * 0.5,
                715.,
                17,
                Color::from_hex(0xff9a86),
            );
        }
        if self.keys.ctrl_pressed(KeyCode::KeyD) {
            action = Some(MenuAction::Disconnect);
        }
        if let Some(cmd) = action.or(page_action) {
            self.pause.message = self
                .pause_action(cmd, observer, watching)
                .err()
                .map(|e| e.to_string())
                .unwrap_or_default();
        }
        c.screen_layout();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires DDNET_SERVER and loopback UDP"]
    fn roster_filters_follow_both_connections_on_original_server() -> Result<()> {
        use PlayerAction::*;
        let (_server, addr) = crate::test_server::start_with(&["sv_max_clients_per_ip 4"])?;
        let config = Config {
            visuals: true,
            cache: None,
            name: "Runner".into(),
            ..Config::default()
        };
        let mut a = App::new(vec2(1280., 800.), config, None, true);
        a.keys.focused = true;
        a.command(&format!("connect {addr}"))?;
        let mut guest = Client::connect(
            addr,
            Config {
                cache: None,
                name: "Guest".into(),
                clan: "Test".into(),
                country: 643,
                ..Config::default()
            },
        )?;
        let view = View::new(Vec2::ZERO, 1., a.keys.size);
        let until = |a: &mut App,
                     other: &mut Client,
                     label: &str,
                     done: &dyn Fn(&App, &Client) -> bool|
         -> Result<()> {
            let start = Instant::now();
            while !done(a, other) {
                anyhow::ensure!(
                    start.elapsed() < Duration::from_secs(8),
                    "timeout waiting for {label}"
                );
                other.update(&Input::default())?;
                a.update_players(view)?;
                std::thread::sleep(Duration::from_millis(3));
            }
            Ok(())
        };
        until(&mut a, &mut guest, "other player", &|a, g| {
            g.state() == State::Online
                && a.active_client().state() == State::Online
                && a.active_client()
                    .snapshot()
                    .is_some_and(|s| s.objects(PLAYER_INFO).any(|(id, _)| s.name(id) == "Guest"))
        })?;
        let id = guest.snapshot().unwrap().local_id().unwrap();
        assert_eq!(a.active_client().snapshot().unwrap().country(id), Some(643));
        let (info, _) = rivive::server_info::query(addr)?;
        assert!(
            info.roster
                .iter()
                .any(|p| p.name == "Guest" && p.country == 643)
        );
        a.player_action(id, MuteChat)?;
        a.player_action(id, MuteEmotes)?;
        a.command("dummy_connect")?;
        until(&mut a, &mut guest, "dummy", &|a, _| {
            a.dummy
                .as_ref()
                .is_some_and(|d| d.client.state() == State::Online)
        })?;
        a.command("cl_dummy 1")?;
        assert_eq!(a.active_client().chat.slot_mutes(id), (true, true));
        a.dummy.as_mut().unwrap().client.sounds.clear();
        guest.say("muted test", false)?;
        guest.emoticon(3)?;
        until(&mut a, &mut guest, "emote and chat echo", &|a, g| {
            g.messages.iter().any(|line| line.contains("muted test"))
                && a.active_client().emoticons.contains_key(&id)
        })?;
        let active = a.active_client();
        assert!(!active.chat.show_emoticon(active.snapshot().unwrap(), id));
        assert!(!active.sounds.iter().any(|e| matches!(e.id, 33 | 34)));
        assert!(!active.messages.iter().any(|m| m.contains("muted test")));
        a.player_action(id, MuteEmotes)?;
        assert_eq!(
            a.client.as_ref().unwrap().chat.slot_mutes(id),
            (true, false)
        );
        a.player_action(id, MuteChat)?;
        a.command("cl_show_chat_friends 1")?;
        guest.say("stranger test", false)?;
        until(&mut a, &mut guest, "filtered echo", &|_, g| {
            g.messages.iter().any(|line| line.contains("stranger test"))
        })?;
        a.player_action(id, Friend)?;
        assert!(a.browser.friends.contains("Guest", "Test"));
        guest.say("friend test", false)?;
        until(
            &mut a,
            &mut guest,
            "friend echo on both sockets",
            &|a, _| {
                [a.client.as_ref().unwrap(), a.active_client()]
                    .iter()
                    .all(|c| c.messages.iter().any(|line| line.contains("friend test")))
            },
        )?;
        let active = a.active_client();
        assert!(active.chat.show_emoticon(active.snapshot().unwrap(), id));
        assert!(active.sounds.iter().any(|e| e.id == 33));
        for c in [a.client.as_ref().unwrap(), active] {
            assert!(!c.messages.iter().any(|line| line.contains("stranger test")));
        }
        a.player_action(id, Friend)?;
        assert!(!a.browser.friends.contains("Guest", "Test"));
        a.disconnect();
        Ok(())
    }
    #[test]
    fn video_menu_applies_hud_switches_and_scale_through_console() -> Result<()> {
        let mut a = App::new(vec2(800., 600.), Config::default(), None, true);
        a.pause.tab = Tab::Video;
        let rows = a.pause_rows();
        assert!(rows.len() <= 11);
        for key in [
            "cl_showhud_player_speed",
            "cl_showhud_player_angle",
            "cl_showhud_dummy_actions",
        ] {
            let item = rows.iter().find(|r| r.key == key).unwrap();
            a.command(&format!("{key} {}", item.next(1, false)))?;
            assert_eq!(
                a.pause_rows().iter().find(|r| r.key == key).unwrap().value,
                1 - item.value
            );
        }
        let scale = rows.iter().find(|r| r.key == "cl_hud_scale").unwrap();
        assert_eq!(scale.next(1, false), scale.value + 5);
        assert_eq!(scale.next(-1, true), scale.value - 1);
        Ok(())
    }

    #[test]
    fn pause_team_button_blocks_cover_lock_slots_and_cooldown() -> Result<()> {
        let rules = |team_lock, player_slots| {
            Some(rivive::ServerSettings7 {
                kick_vote: true,
                kick_min: 0,
                spec_vote: true,
                team_lock,
                team_balance: false,
                player_slots,
            })
        };
        assert_eq!(
            team_button_blocks(None, Some(2), 0, true, false),
            TeamButtonBlocks {
                join: None,
                switch: None,
            }
        );
        assert_eq!(
            team_button_blocks(None, Some(2), 4, false, false),
            TeamButtonBlocks {
                join: Some("Wait 4 s".into()),
                switch: Some("Wait 4 s".into()),
            }
        );
        assert_eq!(
            team_button_blocks(rules(true, 2), Some(2), 3, true, false),
            TeamButtonBlocks {
                join: Some("Locked".into()),
                switch: Some("Locked".into()),
            }
        );
        assert_eq!(
            team_button_blocks(rules(true, 2), Some(2), 3, false, false),
            TeamButtonBlocks {
                join: Some("Wait 3 s".into()),
                switch: Some("Locked".into()),
            }
        );
        assert_eq!(
            team_button_blocks(rules(false, 4), Some(4), 2, true, false),
            TeamButtonBlocks {
                join: Some("Full".into()),
                switch: Some("Wait 2 s".into()),
            }
        );
        assert_eq!(
            team_button_blocks(rules(false, 4), Some(4), 2, false, false),
            TeamButtonBlocks {
                join: Some("Wait 2 s".into()),
                switch: Some("Wait 2 s".into()),
            }
        );
        assert_eq!(
            team_button_blocks(rules(false, 4), Some(3), 0, true, false),
            TeamButtonBlocks {
                join: None,
                switch: None,
            }
        );
        assert_eq!(
            team_button_blocks(rules(false, 4), Some(4), 2, true, true),
            TeamButtonBlocks {
                join: Some("Мест нет".into()),
                switch: Some("Ждать 2 с".into()),
            }
        );

        let server = std::net::UdpSocket::bind("127.0.0.1:0")?;
        server.set_read_timeout(Some(Duration::from_secs(1)))?;
        let mut client = Client::connect(
            server.local_addr()?,
            Config {
                sixup: true,
                cache: None,
                ..Default::default()
            },
        )?;
        let mut buf = [0u8; 1400];
        let (n, peer) = server.recv_from(&mut buf)?;
        assert!(n >= 12);
        let local: [u8; 4] = buf[8..12].try_into()?;
        let mut pkt = vec![0x04, 0, 0];
        pkt.extend_from_slice(&local);
        pkt.push(5);
        pkt.extend_from_slice(&[1, 2, 3, 4]);
        server.send_to(&pkt, peer)?;
        client.update(&Input::default())?;
        let _ = server.recv_from(&mut buf)?;
        let mut accept = vec![0x04, 0, 0];
        accept.extend_from_slice(&local);
        accept.push(2);
        server.send_to(&accept, peer)?;
        client.update(&Input::default())?;

        let send_settings = |seq: u8, team_lock: u8| -> Result<()> {
            let mut msg = vec![0, 0, 1];
            msg.extend_from_slice(&local);
            msg.extend_from_slice(&[64, 7, seq, 34, 1, 0, 1, team_lock, 0, 16]);
            server.send_to(&msg, peer)?;
            Ok(())
        };
        send_settings(1, 1)?;
        client.update(&Input::default())?;

        let mut a = App::new(vec2(800., 600.), Config::default(), None, true);
        a.client = Some(client);
        assert_eq!(
            client_team_button_blocks(a.active_client(), true, false),
            TeamButtonBlocks {
                join: Some("Locked".into()),
                switch: Some("Locked".into()),
            }
        );
        assert_eq!(
            client_team_button_blocks(a.active_client(), false, false),
            TeamButtonBlocks {
                join: None,
                switch: Some("Locked".into()),
            }
        );
        send_settings(2, 0)?;
        a.client.as_mut().unwrap().update(&Input::default())?;
        assert_eq!(
            client_team_button_blocks(a.active_client(), true, false),
            TeamButtonBlocks {
                join: None,
                switch: None,
            }
        );
        Ok(())
    }

    #[test]
    #[ignore = "requires DDNET_SERVER and loopback UDP"]
    fn escape_returns_to_live_game_after_child_panels() -> Result<()> {
        let (_server, addr) = crate::test_server::start()?;
        let mut a = App::new(
            vec2(1280., 800.),
            Config {
                cache: None,
                ..Config::default()
            },
            None,
            true,
        );
        a.keys.focused = true;
        a.command(&format!("connect {addr}"))?;
        let start = Instant::now();
        while a.active_client().state() != State::Online {
            anyhow::ensure!(
                start.elapsed() < Duration::from_secs(8),
                "did not reach game"
            );
            a.update_players(View::new(Vec2::ZERO, 1., a.keys.size))?;
            std::thread::sleep(Duration::from_millis(5));
        }
        a.keys.press(KeyCode::Escape, false, None);
        a.pause_input();
        assert!(a.keys.game_menu);
        for action in [
            MenuAction::Controls,
            MenuAction::Hud,
            MenuAction::Sound,
            MenuAction::Vote,
            MenuAction::Server,
        ] {
            a.pause_action(action, false, false)?;
            assert!(!a.keys.game_menu && a.keys.overlay_open());
            a.keys.press(KeyCode::Escape, false, None);
            match action {
                MenuAction::Controls => a.controls_input(),
                MenuAction::Hud => a.hud_input(),
                MenuAction::Sound => a.volume_input(None),
                _ => {
                    assert!(a.keys.vote_open);
                    a.keys.vote_open = false;
                    a.keys.reset();
                }
            }
            a.pause_input();
            assert!(a.keys.game_menu && !a.pause.child);
        }
        a.keys.press(KeyCode::Escape, false, None);
        a.pause_input();
        assert!(!a.keys.overlay_open());
        assert_eq!(a.active_client().state(), State::Online);
        a.disconnect();
        Ok(())
    }
}
