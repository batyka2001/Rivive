use super::{
    ui::{MINT, MUTED, button, center, fit, text},
    *,
};
use rivive::PlayerVote;

#[derive(Default)]
pub(super) struct Panel {
    filter: String,
    reason: String,
    reason_focus: bool,
    select: bool,
    offset: usize,
    row: usize,
    motd: bool,
    mode: Option<PlayerVote>,
    pending: Option<Proposal>,
    error: String,
    generation: u64,
    dummy: bool,
}

#[derive(Clone, PartialEq, Eq)]
enum Proposal {
    Option(String),
    Player(PlayerVote, i32, String),
}
impl Proposal {
    fn resolve(&self, c: &Client) -> Option<Choice> {
        match self {
            Self::Option(name) => c
                .vote_options
                .iter()
                .position(|v| v == name)
                .map(Choice::Call),
            Self::Player(kind, id, name) => c
                .vote_players()
                .into_iter()
                .find(|(i, n)| i == id && n == name)
                .map(|(i, n)| Choice::Player(*kind, i, n)),
        }
    }
    fn label(&self, ru: bool) -> String {
        let tr = language(ru);
        match self {
            Self::Option(name) => name.clone(),
            Self::Player(kind, id, name) => {
                let action = match kind {
                    PlayerVote::Spectate => tr("Move to spectators", "В зрители"),
                    PlayerVote::Kick => tr("Kick", "Исключить"),
                };
                format!("{action}   ·   {id}   {name}")
            }
        }
    }
}

enum Choice {
    Player(PlayerVote, i32, String),
    Close,
    Vote(bool),
    Call(usize),
}

fn vote_restriction(
    kick_enabled: bool,
    spec_enabled: bool,
    kick_min_unmet: Option<usize>,
    mode: Option<PlayerVote>,
    ru: bool,
) -> Option<String> {
    let tr = language(ru);
    let kind = mode?;
    let enabled = match kind {
        PlayerVote::Kick => kick_enabled,
        PlayerVote::Spectate => spec_enabled,
    };
    if !enabled {
        Some(
            tr(
                "Vote disabled by the server",
                "Сервер отключил это голосование",
            )
            .to_owned(),
        )
    } else if kind == PlayerVote::Kick
        && let Some(min) = kick_min_unmet
    {
        Some(format!(
            "{} {min}",
            tr("Minimum number of players", "Минимум игроков")
        ))
    } else {
        None
    }
}

fn mode_restriction(client: &Client, mode: Option<PlayerVote>, ru: bool) -> Option<String> {
    vote_restriction(
        client.player_vote_enabled(PlayerVote::Kick),
        client.player_vote_enabled(PlayerVote::Spectate),
        client.kick_minimum_unmet(),
        mode,
        ru,
    )
}
impl App {
    pub fn voting_input(&mut self) {
        if !self.keys.vote_open
            && !self.keys.overlay_open()
            && self.controls.chat.is_none()
            && self.keys.hit(Action::Voting)
            && self.client.is_some()
            && self.active_client().playback().is_none()
            && self.active_client().state() == State::Online
        {
            self.open_vote_panel(false);
        }
    }
    pub(super) fn open_vote_panel(&mut self, motd: bool) {
        self.keys.vote_open = true;
        self.voting = Panel {
            motd,
            generation: self.active_client().map_generation(),
            dummy: self.dummy.as_ref().is_some_and(|d| d.active),
            ..Default::default()
        };
        self.controls.release();
        self.keys.reset();
    }
    pub fn voting_menu(&mut self, c: &Canvas) {
        let dummy = self.dummy.as_ref().is_some_and(|d| d.active);
        let mut panel = std::mem::take(&mut self.voting);
        let choice = if self.client.is_none()
            || self.active_client().state() != State::Online
            || self.active_client().map_generation() != panel.generation
            || dummy != panel.dummy
        {
            Some(Choice::Close)
        } else {
            panel.show(c, self.active_client(), &self.keys, self.ru)
        };
        if let Some(choice) = choice {
            let result = if let Some(client) = match &mut self.dummy {
                Some(d) if d.active => Some(&mut d.client),
                _ => self.client.as_mut(),
            } {
                match choice {
                    Choice::Close => Ok(()),
                    Choice::Vote(yes) => client.vote(yes),
                    Choice::Call(index) => client.call_vote(index, &panel.reason),
                    Choice::Player(kind, id, name) => {
                        client.call_player_vote(kind, id, &name, &panel.reason)
                    }
                }
            } else {
                Ok(())
            };
            match result {
                Ok(()) => {
                    self.keys.vote_open = false;
                    self.keys.reset();
                    return;
                }
                Err(e) => panel.error = e.to_string(),
            }
        }
        self.voting = panel;
    }
}
impl Panel {
    fn show(&mut self, c: &Canvas, client: &Client, k: &Keys, ru: bool) -> Option<Choice> {
        let tr = language(ru);
        c.screen_layout();
        c.clear_background(BLACK.with_alpha(0.40));
        let mouse = c.menu_layout(k.cursor);
        c.rounded(Rect::new(94., 55., 836., 610.), 14., BLACK.with_alpha(0.70));
        text(c, tr("Server", "Сервер"), 122., 111., 30, WHITE);
        if button(
            k,
            c,
            Rect::new(758., 78., 144., 42.),
            tr("Close  Esc", "Закрыть  Esc"),
            mouse,
            false,
        ) || k.pressed(KeyCode::Escape)
        {
            if self.pending.take().is_none() {
                return Some(Choice::Close);
            }
            return None;
        }
        if button(
            k,
            c,
            Rect::new(336., 78., 194., 42.),
            tr("Voting", "Голосования"),
            mouse,
            !self.motd,
        ) {
            self.motd = false;
            self.pending = None;
            self.offset = 0;
            self.row = 0;
        }
        if button(
            k,
            c,
            Rect::new(543., 78., 201., 42.),
            tr("Server message", "Сообщение"),
            mouse,
            self.motd,
        ) {
            self.motd = true;
            self.pending = None;
            self.offset = 0;
        }
        let step = |a, b| isize::from(k.pressed(a)) - isize::from(k.pressed(b));
        let delta = step(KeyCode::ArrowDown, KeyCode::ArrowUp)
            + 3 * (isize::from(k.wheel < 0.) - isize::from(k.wheel > 0.));
        let page = step(KeyCode::PageDown, KeyCode::PageUp);
        if self.motd {
            const N: usize = 16;
            let lines: Vec<_> = client
                .map_description
                .lines()
                .chain(
                    (!client.map_description.is_empty() && !client.motd.is_empty()).then_some(""),
                )
                .chain(client.motd.lines())
                .flat_map(|line| chat::wrap(line, 752., |s| c.width(s, 18)))
                .collect();
            self.offset = self
                .offset
                .saturating_add_signed(delta + page * N as isize)
                .min(lines.len().saturating_sub(N));
            for (i, s) in lines.iter().skip(self.offset).take(N).enumerate() {
                text(c, s, 129., 176. + i as f32 * 27., 18, WHITE);
            }
            if lines.is_empty() {
                center(
                    c,
                    tr("No server message", "Сервер не отправил сообщение"),
                    512.,
                    350.,
                    20,
                    MUTED,
                );
            }
            text(c, &fit(c, &client.map_name, 750., 17), 129., 636., 17, MINT);
            return None;
        }
        if let Some(v) = &client.vote {
            self.pending = None;
            let seconds = v
                .until
                .saturating_duration_since(client.game_now())
                .as_secs_f32()
                .ceil() as usize;
            center(
                c,
                &format!(
                    "{}   ·   {seconds} s",
                    tr("Vote in progress", "Голосование идёт")
                ),
                512.,
                221.,
                22,
                MINT,
            );
            center(c, &fit(c, &v.description, 740., 22), 512., 277., 22, WHITE);
            center(c, &fit(c, &v.reason, 740., 18), 512., 311., 18, MUTED);
            c.draw_rectangle(195., 354., 634., 17., WHITE.with_alpha(0.15));
            let unit = 634. / v.total.max(v.yes + v.no).max(1) as f32;
            c.draw_rectangle(195., 354., unit * v.yes as f32, 17., MINT);
            c.draw_rectangle(
                829. - unit * v.no as f32,
                354.,
                unit * v.no as f32,
                17.,
                Color::from_hex(0xff8679),
            );
            center(
                c,
                &format!(
                    "{}   {}        /        {}   {}",
                    tr("Yes", "За"),
                    v.yes,
                    tr("No", "Против"),
                    v.no
                ),
                512.,
                409.,
                19,
                WHITE,
            );
            if v.choice.is_none() {
                for (yes, x, label, key) in [
                    (true, 268., tr("Yes  F3", "За  F3"), KeyCode::F3),
                    (false, 522., tr("No  F4", "Против  F4"), KeyCode::F4),
                ] {
                    if button(k, c, Rect::new(x, 472., 234., 48.), label, mouse, yes)
                        || k.pressed(key)
                    {
                        return Some(Choice::Vote(yes));
                    }
                }
            } else {
                center(
                    c,
                    tr("Vote submitted", "Голос отправлен"),
                    512.,
                    501.,
                    20,
                    MINT,
                );
            }
            return None;
        }
        if mode_restriction(client, self.mode, ru).is_some() {
            self.pending = None;
        }
        if let Some(proposal) = &self.pending {
            if let Some(choice) = proposal.resolve(client) {
                let name = proposal.label(ru);
                center(
                    c,
                    tr("Call this vote?", "Начать голосование?"),
                    512.,
                    241.,
                    25,
                    WHITE,
                );
                center(c, &fit(c, &name, 742., 21), 512., 308., 21, MINT);
                center(c, &fit(c, &self.reason, 742., 18), 512., 348., 18, MUTED);
                if matches!(proposal, Proposal::Player(PlayerVote::Kick, _, _)) {
                    center(
                        c,
                        tr(
                            "Server rules may include a temporary ban",
                            "По правилам сервера возможна временная блокировка",
                        ),
                        512.,
                        397.,
                        17,
                        Color::from_hex(0xffbf89),
                    );
                }
                if button(
                    k,
                    c,
                    Rect::new(268., 440., 234., 48.),
                    tr("Confirm  Enter", "Подтвердить  Enter"),
                    mouse,
                    true,
                ) || k.enter()
                {
                    return Some(choice);
                }
                if button(
                    k,
                    c,
                    Rect::new(522., 440., 234., 48.),
                    tr("Cancel  Esc", "Отмена  Esc"),
                    mouse,
                    false,
                ) {
                    self.pending = None;
                }
                text(
                    c,
                    &fit(c, &self.error, 746., 17),
                    132.,
                    595.,
                    17,
                    Color::from_hex(0xff8679),
                );
                return None;
            }
            self.pending = None;
            self.error = tr(
                "List changed. Select again",
                "Список изменился. Повторите выбор",
            )
            .into();
            return None;
        }
        for (i, (mode, label, key)) in [
            (None, tr("Options  F5", "Варианты  F5"), KeyCode::F5),
            (
                Some(PlayerVote::Spectate),
                tr("Spectators  F6", "В зрители  F6"),
                KeyCode::F6,
            ),
            (
                Some(PlayerVote::Kick),
                tr("Kick  F7", "Исключить  F7"),
                KeyCode::F7,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            if mode.is_some_and(|kind| !client.player_vote_enabled(kind)) {
                let rect = Rect::new(122. + 262. * i as f32, 137., 256., 38.);
                c.rounded(rect, 7., WHITE.with_alpha(0.035));
                center(c, label, rect.x + rect.w * 0.5, 162., 17, MUTED);
                if k.pressed(key) || k.clicked() && rect.contains(mouse) {
                    self.error = tr(
                        "Vote disabled by the server",
                        "Сервер отключил это голосование",
                    )
                    .into();
                }
                continue;
            }
            if (button(
                k,
                c,
                Rect::new(122. + 262. * i as f32, 137., 256., 38.),
                label,
                mouse,
                self.mode == mode,
            ) || k.pressed(key))
                && mode != self.mode
            {
                self.mode = mode;
                self.filter.clear();
                self.reason.clear();
                self.reason_focus = false;
                self.select = false;
                self.error.clear();
                self.row = 0;
                self.offset = 0;
            }
        }
        if let Some(reason) = mode_restriction(client, self.mode, ru) {
            center(c, &reason, 512., 357., 21, MUTED);
            return None;
        }
        let search = Rect::new(122., 186., 780., 41.);
        let reason = Rect::new(122., 540., 780., 41.);
        if k.pressed(KeyCode::Tab) {
            self.reason_focus = !self.reason_focus;
            self.select = false;
        }
        if k.clicked() && (reason.contains(mouse) || search.contains(mouse)) {
            self.reason_focus = reason.contains(mouse);
            self.select = false;
        }
        let old = self.filter.clone();
        if self.reason_focus {
            k.edit(&mut self.reason, Client::VOTE_REASON_MAX, &mut self.select);
        } else {
            k.edit(&mut self.filter, 80, &mut self.select);
        }
        if old != self.filter {
            self.row = 0;
            self.offset = 0;
        }
        for (r, value, focused, hint) in [
            (
                search,
                &self.filter,
                !self.reason_focus,
                if self.mode.is_some() {
                    tr(
                        "Search teammates by name or ID",
                        "Поиск по имени или ID в своей команде",
                    )
                } else {
                    tr("Search options", "Поиск по списку")
                },
            ),
            (
                reason,
                &self.reason,
                self.reason_focus,
                tr("Reason (optional)", "Причина (необязательно)"),
            ),
        ] {
            c.rounded(r, 6., WHITE.with_alpha(0.13));
            if focused {
                c.draw_rectangle(r.x, r.y + r.h - 2., r.w, 2., MINT);
            }
            let (s, color) = if value.is_empty() {
                (hint, MUTED)
            } else {
                (value.as_str(), WHITE)
            };
            text(c, &fit(c, s, 752., 18), r.x + 14., r.y + 27., 18, color);
        }
        text(
            c,
            &format!("{} / {}", self.reason.len(), Client::VOTE_REASON_MAX),
            820.,
            567.,
            16,
            MUTED,
        );
        const N: usize = 9;
        let needle = self.filter.to_lowercase();
        let players = if self.mode.is_some() {
            client.vote_players()
        } else {
            Vec::new()
        };
        let labels: Vec<_> = players
            .iter()
            .map(|(id, name)| format!("{id}     {name}"))
            .collect();
        let source = if self.mode.is_some() {
            &labels
        } else {
            &client.vote_options
        };
        let matches: Vec<_> = source
            .iter()
            .enumerate()
            .filter(|(_, name)| needle.is_empty() || name.to_lowercase().contains(&needle))
            .collect();
        let count = matches.len();
        self.row = self
            .row
            .saturating_add_signed(delta + page * N as isize)
            .min(count.saturating_sub(1));
        self.offset = self
            .offset
            .clamp((self.row + 1).saturating_sub(N), self.row);
        for (j, (_, name)) in matches.iter().skip(self.offset).take(N).enumerate() {
            let row = self.offset + j;
            let y = 235. + j as f32 * 33.;
            let r = Rect::new(122., y, 780., 32.);
            if r.contains(mouse) && k.clicked() {
                self.row = row;
            }
            let active = self.row == row;
            c.draw_rectangle(
                r.x,
                y,
                r.w,
                r.h,
                if active {
                    MINT.with_alpha(0.18)
                } else {
                    WHITE.with_alpha(if r.contains(mouse) { 0.14 } else { 0.045 })
                },
            );
            text(
                c,
                &fit(c, name, 747., 17),
                137.,
                y + 22.,
                17,
                if active { MINT } else { WHITE },
            );
        }
        let loading = self.mode.is_none() && client.receiving_vote_options;
        if let Some(&(index, name)) = matches.get(self.row) {
            if button(
                k,
                c,
                Rect::new(604., 597., 298., 44.),
                tr("Review vote  Enter", "Проверить выбор  Enter"),
                mouse,
                true,
            ) || k.enter()
            {
                self.pending = Some(if let Some(kind) = self.mode {
                    let (id, player) = &players[index];
                    Proposal::Player(kind, *id, player.clone())
                } else {
                    Proposal::Option(name.clone())
                });
                self.error.clear();
            }
        } else {
            let empty = if self.mode.is_some() {
                tr("No eligible teammates", "Нет подходящих игроков в команде")
            } else if loading {
                tr("Loading options…", "Загрузка вариантов…")
            } else {
                tr("No options", "Нет вариантов")
            };
            center(c, empty, 512., 357., 22, MUTED);
        }
        if !self.error.is_empty() {
            text(
                c,
                &fit(c, &self.error, 453., 17),
                129.,
                626.,
                17,
                Color::from_hex(0xff8679),
            );
            return None;
        }
        text(
            c,
            &format!(
                "{} / {}     Tab   {}",
                (self.row + 1).min(count),
                count,
                if loading {
                    tr("Loading options…", "Загрузка вариантов…")
                } else {
                    tr("Search / reason", "Поиск / причина")
                }
            ),
            129.,
            626.,
            17,
            MUTED,
        );
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vote_restrictions_cover_enable_disable_and_kick_minimum() {
        use PlayerVote::{Kick, Spectate};
        assert_eq!(vote_restriction(false, false, Some(3), None, false), None);
        assert_eq!(
            vote_restriction(false, true, Some(3), Some(Kick), false).as_deref(),
            Some("Vote disabled by the server")
        );
        assert_eq!(
            vote_restriction(true, false, None, Some(Spectate), false).as_deref(),
            Some("Vote disabled by the server")
        );
        assert_eq!(
            vote_restriction(true, true, Some(3), Some(Kick), false).as_deref(),
            Some("Minimum number of players 3")
        );
        assert_eq!(
            vote_restriction(true, true, Some(3), Some(Spectate), false),
            None
        );
        assert_eq!(vote_restriction(true, true, None, Some(Kick), false), None);
        assert_eq!(
            vote_restriction(true, true, Some(4), Some(Kick), true).as_deref(),
            Some("Минимум игроков 4")
        );
    }

    #[test]
    #[cfg(target_os = "linux")]
    #[ignore = "requires DDNET_SERVER, maps7, Linux FIFO and loopback UDP"]
    fn voting_restrictions_follow_cl_dummy_on_seven_server() -> Result<()> {
        use PlayerVote::{Kick, Spectate};
        let (server, addr) = crate::test_server::start_with(&[
            "sv_sixup 1",
            "sv_vote_kick 0",
            "sv_vote_spectate 0",
            "sv_vote_kick_min 3",
        ])?;
        let mut a = App::new(
            vec2(1280., 800.),
            Config {
                cache: None,
                https: false,
                ..Config::default()
            },
            None,
            true,
        );
        a.keys.focused = true;
        a.command(&format!("connect tw-0.7+udp://{addr}"))?;
        let view = View::new(Vec2::ZERO, 1., a.keys.size);
        let until = |a: &mut App, label: &str, done: &dyn Fn(&App) -> bool| -> Result<()> {
            let start = Instant::now();
            while !done(a) {
                anyhow::ensure!(
                    start.elapsed() < Duration::from_secs(10),
                    "timeout waiting for {label}"
                );
                a.update_players(view)?;
                std::thread::sleep(Duration::from_millis(3));
            }
            Ok(())
        };
        until(&mut a, "main online", &|a| {
            a.client
                .as_ref()
                .is_some_and(|c| c.state() == State::Online)
        })?;
        a.command("dummy_connect")?;
        until(&mut a, "dummy online", &|a| {
            let main_ready = a
                .client
                .as_ref()
                .is_some_and(|c| c.state() == State::Online && !c.vote_players().is_empty());
            let dummy_ready = a.dummy.as_ref().is_some_and(|d| {
                d.client.state() == State::Online && !d.client.vote_players().is_empty()
            });
            main_ready && dummy_ready
        })?;

        for cmd in ["cl_dummy 0", "cl_dummy 1"] {
            a.command(cmd)?;
            let active = a.active_client();
            assert_eq!(mode_restriction(active, None, false), None);
            assert_eq!(
                mode_restriction(active, Some(Kick), false).as_deref(),
                Some("Vote disabled by the server")
            );
            assert_eq!(
                mode_restriction(active, Some(Spectate), false).as_deref(),
                Some("Vote disabled by the server")
            );
        }

        std::fs::write(
            server.1.join("test.fifo"),
            "sv_vote_kick 1\nsv_vote_spectate 1\n",
        )?;
        until(&mut a, "votes enabled", &|a| {
            [
                a.client.as_ref().unwrap(),
                &a.dummy.as_ref().unwrap().client,
            ]
            .into_iter()
            .all(|c| c.player_vote_enabled(Kick) && c.player_vote_enabled(Spectate))
        })?;
        for cmd in ["cl_dummy 0", "cl_dummy 1"] {
            a.command(cmd)?;
            let active = a.active_client();
            assert_eq!(
                mode_restriction(active, Some(Kick), false).as_deref(),
                Some("Minimum number of players 3")
            );
            assert_eq!(mode_restriction(active, Some(Spectate), false), None);
        }

        std::fs::write(server.1.join("test.fifo"), "sv_vote_kick_min 0\n")?;
        until(&mut a, "kick min cleared", &|a| {
            [
                a.client.as_ref().unwrap(),
                &a.dummy.as_ref().unwrap().client,
            ]
            .into_iter()
            .all(|c| c.server_settings7().is_some_and(|s| s.kick_min == 0))
        })?;
        for cmd in ["cl_dummy 0", "cl_dummy 1"] {
            a.command(cmd)?;
            assert_eq!(mode_restriction(a.active_client(), Some(Kick), false), None);
        }

        a.disconnect();
        Ok(())
    }
}
