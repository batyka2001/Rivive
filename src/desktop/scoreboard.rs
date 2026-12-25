//! The scoreboard uses its own pointer inside the grabbed window. Clicking
//! never enters the gameplay button queue, including on the dummy socket.
use super::{
    pause::PlayerAction,
    ui::{MINT, MUTED, center, fit, text},
    *,
};
use rivive::snapshot::{CHARACTER, Snapshot, format_race_time as score_time};
use winit::event::MouseButton;

const ROWS: usize = 16;
const OPS: [PlayerAction; 3] = [
    PlayerAction::Friend,
    PlayerAction::MuteChat,
    PlayerAction::MuteEmotes,
];

pub(super) fn automatic(app: &App, c: &Client, s: &Snapshot) -> bool {
    c.playback().is_none()
        && (s.game_over()
            || (app.hud.cl_scoreboard_on_death != 0
                && !s.spectating()
                && s.spectator_view().is_none()
                && s.local_id()
                    .is_some_and(|id| s.get(CHARACTER, id).is_none())
                && !s.get(6, 0).is_some_and(|g| g[1] & 4 != 0)))
}
fn team_name(s: &Snapshot, team: i32, fallback: &str) -> String {
    let mut members = s.objects(PLAYER_INFO).filter(|(_, p)| p[2] == team);
    if let Some((id, _)) = members.next() {
        let clan = s.clan(id);
        if !clan.is_empty()
            && members
                .next()
                .is_some_and(|(other, _)| s.clan(other) == clan)
            && members.all(|(other, _)| s.clan(other) == clan)
        {
            return clan;
        }
    }
    fallback.to_owned()
}
fn rows(s: &Snapshot) -> Vec<(i32, &[i32], Option<i64>)> {
    let timed = s.time_score();
    let mut list: Vec<_> = s
        .objects(PLAYER_INFO)
        .map(|(id, p)| (id, p, s.player_time(id)))
        .collect();
    list.sort_by_key(|&(id, p, time)| {
        (
            p[2] < 0,
            s.match7().is_some_and(|m| m.eliminated(id)),
            if timed {
                time.unwrap_or(i64::MAX)
            } else {
                -i64::from(p[3])
            },
            id,
        )
    });
    list
}
fn row(i: usize) -> Rect {
    Rect::new(115., 144. + i as f32 * 27., 794., 26.)
}
struct Popup {
    id: i32,
    name: String,
    clan: String,
    own: bool,
    rect: Rect,
}
impl Popup {
    fn new(a: &App, s: &Snapshot, id: i32, m: Vec2) -> Self {
        let own = a.owns(id);
        let height = if own { 91. } else { 142. };
        Self {
            id,
            name: s.name(id),
            clan: s.clan(id),
            own,
            rect: Rect::new(m.x.min(742.), m.y.min(712. - height), 274., height),
        }
    }
    fn valid(&self, a: &App, s: &Snapshot) -> bool {
        s.get(PLAYER_INFO, self.id).is_some()
            && self.name == s.name(self.id)
            && self.clan == s.clan(self.id)
            && self.own == a.owns(self.id)
    }
    fn action(&self, i: usize) -> Rect {
        Rect::new(
            self.rect.x + 10. + i as f32 * 86.,
            self.rect.y + 40.,
            81.,
            43.,
        )
    }
    fn follow(&self) -> Rect {
        Rect::new(
            self.rect.x + 10.,
            self.rect.y + self.rect.h - 48.,
            254.,
            38.,
        )
    }
    fn can_follow(&self, s: &Snapshot) -> bool {
        s.get(PLAYER_INFO, self.id).is_some_and(|p| p[2] >= 0)
            && (s.local_id() != Some(self.id) || s.spectator_view().is_none())
    }
}

pub(super) struct Cursor {
    pub active: bool,
    pos: Vec2,
    pub click: Option<MouseButton>,
    pub scroll: isize,
    pub toggle: bool,
    popup: Option<Popup>,
}
impl Default for Cursor {
    fn default() -> Self {
        Self {
            active: false,
            pos: vec2(512., 360.),
            click: None,
            scroll: 0,
            toggle: false,
            popup: None,
        }
    }
}
impl Cursor {
    pub fn close(&mut self) {
        self.active = false;
        self.popup = None;
        self.finish();
    }
    pub fn finish(&mut self) {
        self.click = None;
        self.scroll = 0;
        self.toggle = false;
    }
    pub fn move_by(&mut self, v: Vec2) {
        if v.is_finite() {
            self.pos = (self.pos + v).clamp(Vec2::ZERO, vec2(1023., 719.));
        }
    }
}
impl App {
    fn owns(&self, id: i32) -> bool {
        self.client
            .iter()
            .chain(self.dummy.iter().map(|d| &d.client))
            .any(|c| c.snapshot().and_then(Snapshot::local_id) == Some(id))
    }
    pub(super) fn scoreboard_input(&mut self) {
        if self.keys.board.active && self.keys.take_escape() {
            self.keys.board.close();
            return;
        }
        if !self.keys.focused
            || self.keys.released
            || self.keys.overlay_open()
            || self.controls.chat.is_some()
            || self.controls.picker.is_some()
            || self.keys.held(Action::Statboard)
            || self.client.is_none()
            || self.active_client().playback().is_some()
            || self.active_client().state() != State::Online
            || !(self.keys.held(Action::Scoreboard)
                || self
                    .active_client()
                    .snapshot()
                    .is_some_and(|s| automatic(self, self.active_client(), s)))
        {
            self.keys.board.close();
            return;
        }
        if self.keys.board.toggle || self.keys.hit(Action::ScoreCursor) {
            if self.keys.board.active {
                self.keys.board.close();
                return;
            }
            self.keys.board.active = true;
        }
        if !self.keys.board.active {
            return;
        }
        if self.keys.pointer_fallback() {
            let scale = (self.keys.size / vec2(1024., 720.)).min_element();
            self.keys.board.pos =
                (self.keys.cursor - self.keys.size * 0.5) / scale + vec2(512., 360.);
        }
        if self.keys.board.scroll != 0 {
            self.controls.page = self
                .controls
                .page
                .saturating_add_signed(-self.keys.board.scroll);
        }
        if self.keys.board.scroll != 0
            || self.keys.pressed(KeyCode::PageUp)
            || self.keys.pressed(KeyCode::PageDown)
        {
            self.keys.board.popup = None;
            return;
        }
        let Some(s) = self.active_client().snapshot() else {
            self.keys.board.close();
            return;
        };
        let m = self.keys.board.pos;
        let click = self.keys.board.click;
        if let Some(p) = self.keys.board.popup.as_ref() {
            if !p.valid(self, s) {
                self.keys.board.popup = None;
                return;
            }
            if click.is_none() {
                return;
            }
            if p.rect.contains(m) {
                if click != Some(MouseButton::Left) {
                    return;
                }
                let id = p.id;
                let result = if p.follow().contains(m) && p.can_follow(s) {
                    self.follow_from_board(id)
                } else if !p.own
                    && let Some((_, op)) = OPS
                        .iter()
                        .enumerate()
                        .find(|(i, _)| p.action(*i).contains(m))
                    && self.player_button(id, &p.name, &p.clan, *op).1
                {
                    self.player_action(id, *op)
                } else {
                    return;
                };
                if let Err(e) = result {
                    self.notice = Some((e.to_string(), Instant::now()));
                }
                return;
            }
        }
        if click.is_some() {
            let list = rows(s);
            let page = self.controls.page.min(list.len().saturating_sub(1) / ROWS);
            self.keys.board.popup = list
                .iter()
                .skip(ROWS * page)
                .take(ROWS)
                .enumerate()
                .find(|(i, _)| row(*i).contains(m))
                .map(|(_, entry)| Popup::new(self, s, entry.0, m));
        }
    }
    fn follow_from_board(&mut self, id: i32) -> Result<()> {
        let c = match &mut self.dummy {
            Some(d) if d.active => &mut d.client,
            _ => self.client.as_mut().context("Not connected")?,
        };
        let s = c.snapshot().context("Missing snapshot")?;
        if s.spectating() || s.spectator_view().is_some() {
            let watching = s.spectator_view().is_some_and(|v| v.0 == id);
            let pause = !s.spectating();
            self.controls
                .spectate(c, Action::Spectate, Some(if watching { -1 } else { id }))?;
            if watching && pause {
                c.say("/spec", false)?;
            }
        } else {
            // Send a single chat packet. A player name is never a console command.
            let name = s.name(id);
            if s.local_id() == Some(id) {
                c.say("/spec", false)?;
            } else {
                c.say(&format!("/spec {name}"), false)?;
            }
        }
        Ok(())
    }
}

impl Renderer {
    pub(super) fn scoreboard(&self, a: &App, c: &Client, s: &Snapshot, interactive: bool) {
        let t = &self.canvas;
        t.menu_layout(Vec2::ZERO);
        let tr = language(a.ru);
        let b = &a.keys.board;
        let active = interactive && b.active;
        let m = b.pos;
        let timed = s.time_score();
        let round = s.round_info();
        let teams = !timed && round.is_some_and(|g| g.teams);
        let carriers = s.flag_carriers();
        let followed = a.controls.observed_id(c, s).or(s.local_id());
        let own_clan = s.local_id().map(|id| s.clan(id)).unwrap_or_default();
        let list = rows(s);
        let pages = list.len().div_ceil(ROWS).max(1);
        let page = a.controls.page.min(pages - 1);
        let title = if let Some(info) = &c.server_info {
            format!(
                "{}     ·     {}     ·     {}",
                info.game_type, info.map, info.name
            )
        } else {
            c.map_name.clone()
        };
        t.rounded(Rect::new(104., 58., 816., 40.), 9., BLACK.with_alpha(0.7));
        if teams && let Some(&[red, blue, ..]) = s.get(7, 0) {
            let red_name = team_name(s, 0, tr("Red", "Красные"));
            let blue_name = team_name(s, 1, tr("Blue", "Синие"));
            let [nr, nb] = s.team_sizes();
            let result = if s.game_over() {
                match red.cmp(&blue) {
                    std::cmp::Ordering::Equal => tr("Draw!", "Ничья!").to_owned(),
                    order => {
                        let winner = if order.is_gt() { &red_name } else { &blue_name };
                        if a.ru {
                            format!("Победа — {winner}!")
                        } else {
                            format!("{winner} wins!")
                        }
                    }
                }
            } else {
                title
            };
            center(
                t,
                &fit(t, &format!("{red_name} ({nr})"), 190., 17),
                214.,
                84.,
                17,
                PINK,
            );
            center(t, &red.to_string(), 348., 85., 20, PINK);
            center(t, &fit(t, &result, 236., 17), 512., 84., 17, WHITE);
            center(t, &blue.to_string(), 676., 85., 20, SKYBLUE);
            center(
                t,
                &fit(t, &format!("{blue_name} ({nb})"), 190., 17),
                810.,
                84.,
                17,
                SKYBLUE,
            );
        } else {
            let label = if s.game_over() {
                tr("Game over", "Игра окончена")
            } else {
                &title
            };
            center(t, &fit(t, label, 776., 18), 512., 85., 18, WHITE);
        }
        t.rounded(
            Rect::new(104., 101., 816., 520.),
            12.,
            BLACK.with_alpha(0.67),
        );
        text(
            t,
            &format!("{}  ({})", tr("Players", "Игроки"), list.len()),
            127.,
            130.,
            18,
            WHITE,
        );
        text(t, tr("Clan", "Клан"), 421., 130., 17, WHITE);
        for (x, label) in [
            (640., tr("Team", "Команда")),
            (
                750.,
                if timed {
                    tr("Time", "Время")
                } else {
                    tr("Score", "Счёт")
                },
            ),
            (873., tr("Ping", "Пинг")),
        ] {
            center(t, label, x, 130., 17, WHITE);
        }
        let popup = b.popup.as_ref().filter(|p| active && p.valid(a, s));
        let mut hint = None;
        for (i, (id, p, time)) in list.into_iter().skip(page * ROWS).take(ROWS).enumerate() {
            let rect = row(i);
            let hot = active && rect.contains(m) && !popup.is_some_and(|p| p.rect.contains(m));
            let selected = popup.is_some_and(|p| p.id == id);
            if hot || selected || followed == Some(id) || i % 2 == 0 {
                t.rounded(
                    rect,
                    4.,
                    WHITE.with_alpha(if hot || selected {
                        0.32
                    } else if followed == Some(id) {
                        0.22
                    } else {
                        0.047
                    }),
                );
            }
            let y = rect.y + 19.;
            let name = s.name(id);
            let clan = s.clan(id);
            let friend = a.browser.friends.contains(&name, &clan);
            let game = s.match7();
            let eliminated = game.is_some_and(|m| m.eliminated(id));
            let color = if eliminated {
                MUTED
            } else if friend {
                MINT
            } else if p[2] < 0 {
                MUTED
            } else {
                WHITE
            };
            let pos = vec2(136., y - 6.);
            self.player_tee(
                (s, id, 1.),
                pos,
                0.59,
                if active { (m - pos).to_angle() } else { 0. },
                Default::default(),
                0,
            );
            let mut label = String::new();
            if eliminated {
                label.push_str(tr("[Out] ", "[Выбыл] "));
            } else if p[2] >= 0
                && let Some(m) = game
                && matches!(
                    m.phase,
                    rivive::snapshot::Phase7::Warmup | rivive::snapshot::Phase7::Paused
                )
                && m.remaining_ticks.is_none()
            {
                label.push_str(if m.is_ready(id) {
                    tr("[Ready] ", "[Готов] ")
                } else {
                    tr("[Wait] ", "[Ждёт] ")
                });
            }
            if friend {
                label.push_str("♥ ");
            }
            if a.hud.cl_show_ids != 0 {
                label.push_str(&format!("{id}  "));
            }
            label.push_str(&name);
            let mut start = 159.;
            if let Some(team) = carriers.and_then(|ids| ids.iter().position(|&pid| pid == id)) {
                self.flag_icon(team, vec2(166., y - 6.), 24.);
                start += 19.;
            }
            let flags7 = s.appearance7(id).map_or(0, |(_, flags)| flags);
            let authenticated = flags7 & 1 != 0
                || s.extended_get(rivive::snapshot::DDNET_PLAYER, id)
                    .and_then(|v| v.get(1))
                    .is_some_and(|&rank| (1..=3).contains(&rank));
            let name_color = if authenticated {
                settings::color(a.options.cl_authed_player_color)
            } else {
                color
            };
            let clan_color = if !own_clan.is_empty() && own_clan == clan {
                settings::color(a.options.cl_same_clan_color)
            } else {
                color
            };
            text(
                t,
                &fit(t, &label, 413. - start, 17),
                start,
                y,
                17,
                name_color,
            );
            text(t, &fit(t, &clan, 126., 16), 421., y, 16, clan_color);
            self.flags
                .draw(t, s.country(id).unwrap_or(-1), vec2(576., y - 6.), 45.);
            let team = if p[2] < 0 {
                tr("Spec", "Зрит.").to_string()
            } else if teams {
                if p[2] == 0 {
                    tr("Red", "Красные")
                } else {
                    tr("Blue", "Синие")
                }
                .to_string()
            } else {
                c.race_team(id).unwrap_or_default().to_string()
            };
            let team_color = match (teams, p[2]) {
                (true, 0) => PINK,
                (true, 1) => SKYBLUE,
                _ => color,
            };
            center(t, &fit(t, &team, 74., 16), 640., y, 16, team_color);
            let score = if p[2] < 0 {
                "—".into()
            } else if timed {
                time.map_or_else(|| "—".into(), |v| score_time(v, s.race_precision()))
            } else {
                p[3].to_string()
            };
            center(t, &fit(t, &score, 139., 16), 750., y, 16, color);
            let ping = a.hud.board_ping(p[4]);
            center(t, &p[4].clamp(0, 999).to_string(), 873., y, 16, ping);
            if hot {
                let mut info = format!("ID {id}     ·     {name}     ·     {}", s.skin_label(id));
                for (bit, label) in [
                    (1, tr("Admin", "Админ")),
                    (8, tr("Ready", "Готов")),
                    (16, tr("Dead", "Выбыл")),
                    (32, tr("Watching", "Наблюдает")),
                    (64, tr("Bot", "Бот")),
                ] {
                    if flags7 & bit != 0 {
                        info.push_str("  ·  ");
                        info.push_str(label);
                    }
                }
                hint = Some(info);
            }
        }
        if timed {
            let fmt = |ms: Option<i64>| {
                ms.map_or_else(|| "—".to_string(), |ms| score_time(ms, s.race_precision()))
            };
            let msg = format!(
                "{}  {}        {}  {}",
                tr("Server best", "Рекорд сервера"),
                fmt(s.map_best().or(c.race.server_best)),
                tr("Personal best", "Личный рекорд"),
                fmt(s
                    .local_id()
                    .and_then(|id| s.player_time(id))
                    .or(c.race.personal_best))
            );
            text(t, &fit(t, &msg, 601., 16), 129., 603., 16, WHITE);
        } else if let Some(g) = round {
            let mut goals = Vec::new();
            if g.score_limit > 0 {
                goals.push(format!(
                    "{} {}",
                    tr("Score limit", "Лимит очков"),
                    g.score_limit
                ));
            }
            if g.time_limit > 0 {
                goals.push(format!(
                    "{} {} {}",
                    tr("Time limit", "Лимит времени"),
                    g.time_limit,
                    tr("min", "мин")
                ));
            }
            if g.round > 0 && g.rounds > 0 {
                goals.push(format!("{} {}/{}", tr("Round", "Раунд"), g.round, g.rounds));
            }
            if !goals.is_empty() {
                text(
                    t,
                    &fit(t, &goals.join("     ·     "), 600., 16),
                    129.,
                    603.,
                    16,
                    WHITE,
                );
            }
        }
        if pages > 1 {
            center(
                t,
                &format!("PgUp / PgDn   {} / {pages}", page + 1),
                817.,
                603.,
                14,
                MUTED,
            );
        }
        if interactive && c.playback().is_none() {
            if let Some(p) = popup {
                let r = p.rect;
                t.rounded(r, 10., Color::from_hex(0x121518).with_alpha(0.98));
                text(
                    t,
                    &fit(t, &p.name, 244., 18),
                    r.x + 14.,
                    r.y + 26.,
                    18,
                    WHITE,
                );
                if !p.own {
                    for (i, op) in OPS.into_iter().enumerate() {
                        let (checked, enabled, msg) = a.player_button(p.id, &p.name, &p.clan, op);
                        let rect = p.action(i);
                        let over = rect.contains(m);
                        if over {
                            hint = Some(msg.to_string());
                        }
                        t.rounded(
                            rect,
                            5.,
                            if checked {
                                if i == 0 {
                                    MINT.with_alpha(0.43)
                                } else {
                                    PINK.with_alpha(0.46)
                                }
                            } else {
                                WHITE.with_alpha(if over { 0.29 } else { 0.12 })
                            },
                        );
                        let size = self.gui_icons.size;
                        let col = (i + 2) % 3;
                        t.sprite(
                            &self.gui_icons,
                            Rect::new(col as f32 * size.x / 3., 0., size.x / 3., size.y),
                            vec2(rect.x + 40., rect.y + 21.),
                            vec2(60., 30.),
                            0.,
                            false,
                            WHITE.with_alpha(if enabled { 1. } else { 0.42 }),
                        );
                    }
                }
                let rect = p.follow();
                let watching = s.spectator_view().is_some_and(|v| v.0 == p.id);
                let can = p.can_follow(s);
                let label = if watching {
                    tr("Stop following", "Перестать наблюдать")
                } else {
                    tr("Spectate", "Наблюдать")
                };
                t.rounded(
                    rect,
                    6.,
                    WHITE.with_alpha(if can && rect.contains(m) { 0.32 } else { 0.14 }),
                );
                center(
                    t,
                    label,
                    rect.x + 127.,
                    rect.y + 25.,
                    17,
                    WHITE.with_alpha(if can { 1. } else { 0.42 }),
                );
            }
            let msg = if active {
                hint.unwrap_or_else(|| {
                    tr(
                        "Select a player    ·    Esc hides cursor",
                        "Выберите игрока    ·    Esc скрывает курсор",
                    )
                    .into()
                })
            } else {
                format!(
                    "{}    [{}]",
                    tr("Show cursor", "Показать курсор"),
                    a.key(Action::ScoreCursor)
                )
            };
            let width = (t.width(&msg, 16) + 42.).min(800.);
            t.rounded(
                Rect::new(512. - width / 2., 630., width, 37.),
                9.,
                BLACK.with_alpha(0.69),
            );
            center(t, &fit(t, &msg, width - 22., 16), 512., 654., 16, WHITE);
            if active && !a.keys.pointer_fallback() {
                t.sprite(
                    &self.gui_cursor,
                    Rect::new(0., 0., 64., 64.),
                    m + Vec2::splat(13.),
                    Vec2::splat(28.),
                    0.,
                    false,
                    WHITE,
                );
            }
        }
        t.screen_layout();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn race_precision_from_server() {
        for (precision, value) in ["01:01", "01:01.0", "01:01.05", "01:01.059"]
            .iter()
            .enumerate()
        {
            assert_eq!(score_time(61059, precision), *value);
        }
    }
    #[test]
    #[ignore = "requires original DDNet-Server and loopback UDP"]
    fn scoreboard_actions_on_original_server() -> Result<()> {
        let (_server, addr) = crate::test_server::start_with(&["sv_max_clients_per_ip 4"])?;
        let mut a = App::new(
            vec2(1024., 720.),
            Config {
                cache: None,
                visuals: true,
                name: "Blue".into(),
                ..Config::default()
            },
            None,
            false,
        );
        a.keys.focused = true;
        a.command(&format!("connect {addr}"))?;
        let mut guest = Client::connect(
            addr,
            Config {
                cache: None,
                name: "Ice Runner".into(),
                clan: "Glacier".into(),
                ..Config::default()
            },
        )?;
        let view = View::new(Vec2::ZERO, 1., a.keys.size);
        let mut until =
            |a: &mut App, label: &str, done: &dyn Fn(&Snapshot) -> bool| -> Result<()> {
                let start = Instant::now();
                while !a.active_client().snapshot().is_some_and(done) {
                    anyhow::ensure!(
                        start.elapsed() < Duration::from_secs(8),
                        "timeout waiting for {label}"
                    );
                    guest.update(&Input::default())?;
                    a.scoreboard_input();
                    a.update_players(view)?;
                    a.keys.finish();
                    std::thread::sleep(Duration::from_millis(3));
                }
                Ok(())
            };
        until(&mut a, "both players", &|s| {
            s.objects(PLAYER_INFO).count() == 2 && s.objects(CHARACTER).count() == 2
        })?;
        a.keys.press(KeyCode::Tab, false, None);
        a.keys.press(KeyCode::AltLeft, false, None);
        a.scoreboard_input();
        a.update_players(view)?;
        a.keys.finish();
        a.keys.release_key(KeyCode::AltLeft);
        assert!(a.controls.input.scoreboard && a.keys.board.active);
        let s = a.active_client().snapshot().unwrap();
        let list = rows(s);
        let i = list
            .iter()
            .position(|(id, _, _)| s.name(*id) == "Ice Runner")
            .unwrap();
        let id = list[i].0;
        let click = |a: &mut App, r: Rect, button: MouseButton| {
            a.keys.board.pos = vec2(r.x + 15., r.y + 10.);
            a.keys.board.click = Some(button);
            a.scoreboard_input();
            a.keys.finish();
        };
        click(&mut a, row(i), MouseButton::Right);
        let p = a.keys.board.popup.as_ref().unwrap();
        let buttons = [p.action(0), p.action(1), p.action(2), p.follow()];
        for rect in buttons {
            click(&mut a, rect, MouseButton::Left);
        }
        assert!(a.browser.friends.contains("Ice Runner", "Glacier"));
        assert_eq!(a.active_client().chat.slot_mutes(id), (true, true));
        until(&mut a, "follow named player", &|s| {
            s.spectator_view().is_some_and(|v| v.0 == id)
        })?;
        a.keys.press(KeyCode::Escape, false, None);
        a.scoreboard_input();
        a.pause_input();
        assert!(!a.keys.game_menu && !a.keys.board.active && a.keys.held(Action::Scoreboard));
        a.keys.finish();
        a.keys.release_key(KeyCode::Tab);
        a.update_players(view)?;
        assert!(!a.controls.input.scoreboard);
        Ok(())
    }
}
