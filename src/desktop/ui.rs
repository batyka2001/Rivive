mod communities;
mod friends;
use super::*;

pub const MINT: Color = Color::from_hex(0x71edcc);
pub const INK: Color = Color::from_hex(0x0d1b32);
pub const MUTED: Color = Color::from_hex(0xacc4d9);
const FIELD: Color = Color::from_hex(0x223650);

pub fn text(canvas: &Canvas, s: &str, x: f32, y: f32, size: u16, c: Color) {
    canvas.text(s, x, y, size, c);
}
pub fn center(canvas: &Canvas, s: &str, x: f32, y: f32, size: u16, c: Color) {
    text(canvas, s, x - canvas.width(s, size) / 2., y, size, c);
}
pub fn fit(canvas: &Canvas, s: &str, width: f32, size: u16) -> String {
    let mut line = s.chars().take(128).collect::<String>();
    if canvas.width(&line, size) <= width {
        return line;
    }
    while !line.is_empty() && canvas.width(&line, size) > width - 20. {
        line.pop();
    }
    line.push('…');
    line
}
pub(super) fn checkbox(c: &Canvas, center: Vec2, half: f32, checked: bool) {
    let Vec2 { x, y } = center;
    c.rounded(
        Rect::new(x - half, y - half, half * 2., half * 2.),
        half * 0.35,
        WHITE.with_alpha(if checked { 0.9 } else { 0.16 }),
    );
    if checked {
        let w = (half * 0.21).max(1.5);
        c.draw_line(x - half * 0.7, y, x - half * 0.2, y + half * 0.5, w, BLACK);
        c.draw_line(
            x - half * 0.25,
            y + half * 0.5,
            x + half * 0.7,
            y - half * 0.5,
            w,
            BLACK,
        );
    }
}

pub(super) struct StartArt {
    logo: Texture,
    buttons: Vec<[Texture; 2]>,
}

impl StartArt {
    pub(super) fn load(c: &Canvas) -> Result<Self> {
        let images: [&[u8]; 5] = [
            include_bytes!("../../assets/menuimages/play_game.png"),
            include_bytes!("../../assets/menuimages/demos.png"),
            include_bytes!("../../assets/menuimages/editor.png"),
            include_bytes!("../../assets/menuimages/local_server.png"),
            include_bytes!("../../assets/menuimages/settings.png"),
        ];
        let buttons = images
            .into_iter()
            .map(|bytes| -> Result<_> {
                let rgba = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)?
                    .into_rgba8();
                let mono = image::imageops::grayscale_with_type_alpha::<image::Rgba<u8>, _>(&rgba);
                let upload = |pixels: &[u8]| {
                    c.gpu
                        .texture(rgba.width(), rgba.height(), Some(pixels), false)
                };
                Ok([upload(&mono), upload(&rgba)])
            })
            .collect::<Result<_>>()?;
        Ok(Self {
            logo: c.png(include_bytes!("../../assets/gui_logo.png"))?,
            buttons,
        })
    }
}
pub(super) fn button(
    keys: &Keys,
    c: &Canvas,
    r: Rect,
    label: &str,
    mouse: Vec2,
    active: bool,
) -> bool {
    let hot = r.contains(mouse);
    let fill = match (hot, active) {
        (true, _) => WHITE.with_alpha(0.35),
        (_, true) => WHITE.with_alpha(0.22),
        _ => BLACK.with_alpha(0.34),
    };
    c.rounded(r, 7., fill);
    let size = (14..=18)
        .rev()
        .find(|&n| c.width(label, n) <= r.w - 10.)
        .unwrap_or(14);
    let label = fit(c, label, r.w - 8., size);
    c.outlined(
        &label,
        r.x + (r.w - c.width(&label, size)) * 0.5,
        r.y + r.h * 0.5 + f32::from(size) * 0.34,
        size,
        WHITE,
    );
    hot && keys.clicked()
}
impl Renderer {
    fn start_menu(&self, app: &mut App, m: Vec2) -> bool {
        let c = &self.canvas;
        let tr = language(app.ru);
        let art = |t: &Texture, p: Vec2, size: Vec2| {
            c.sprite(
                t,
                Rect::new(0., 0., t.size.x, t.size.y),
                p,
                size,
                0.,
                false,
                WHITE,
            )
        };
        art(&self.start_art.logo, vec2(512., 95.), vec2(436., 125.));
        let version = concat!(
            "Rivive  ",
            env!("CARGO_PKG_VERSION"),
            "    ·    Rust / Vulkan"
        );
        c.outlined(version, 512. - c.width(version, 15) * 0.5, 179., 15, WHITE);
        let mut clicked = None;
        for (i, (label, key)) in [
            (tr("Play", "Играть"), "F2 / P"),
            (tr("Demos", "Демо"), "F3 / D"),
            (tr("Editor", "Редактор"), "F4 / E"),
            (tr("Local game", "Своя игра"), "F5"),
            (tr("Settings", "Настройки"), "S"),
            (tr("Quit", "Выход"), "Esc"),
        ]
        .into_iter()
        .enumerate()
        {
            let r = Rect::new(284., 205. + i as f32 * 56., 456., 49.);
            let hot = r.contains(m);
            c.rounded(r, 11., BLACK.with_alpha(if hot { 0.64 } else { 0.33 }));
            if app.options.cl_show_start_menu_images != 0
                && let Some(pair) = self.start_art.buttons.get(i)
            {
                art(
                    &pair[usize::from(hot)],
                    vec2(r.x + r.w - 98., r.y + 24.5),
                    vec2(196., 49.),
                );
            }
            let mid = if i == 5 || app.options.cl_show_start_menu_images == 0 {
                512.
            } else {
                r.x + 131.
            };
            c.outlined(label, mid - c.width(label, 23) * 0.5, r.y + 32., 23, WHITE);
            c.outlined(key, r.x + 13., r.y + 30., 14, WHITE.with_alpha(0.78));
            if hot && app.keys.clicked() {
                clicked = Some(i);
            }
        }
        if app.keys.pressed(KeyCode::Escape) && app.field.take().is_some() {
            app.selected = false;
            return true;
        }
        if app.keys.clicked() && !Rect::new(227., 622., 548., 42.).contains(m) {
            app.field = None;
        }
        let shortcuts = app.field.is_none();
        if clicked == Some(5) || app.keys.pressed(KeyCode::Escape) {
            return false;
        }
        if clicked == Some(4) || shortcuts && app.keys.pressed(KeyCode::KeyS) {
            app.open_settings();
            return true;
        }
        if clicked == Some(0)
            || app.keys.pressed(KeyCode::F2)
            || shortcuts && (app.keys.pressed(KeyCode::KeyP) || app.keys.enter())
        {
            app.browsing = true;
            if app.browser.entries.is_empty() {
                app.browser.refresh();
            } else {
                app.browser.probe_favorites();
            }
            return true;
        }
        if clicked == Some(1)
            || app.keys.pressed(KeyCode::F3)
            || shortcuts && app.keys.pressed(KeyCode::KeyD)
        {
            app.library = Some(super::library::Library::open());
        }
        if (clicked == Some(2)
            || app.keys.pressed(KeyCode::F4)
            || shortcuts && app.keys.pressed(KeyCode::KeyE))
            && let Err(e) = app.editor_command("editor", "")
        {
            app.error = e.to_string();
        }
        if clicked == Some(3) || app.keys.pressed(KeyCode::F5) {
            app.practice = Some(super::practice::Practice::new(app));
            app.error.clear();
        }
        if app.keys.pressed(KeyCode::F6) {
            app.skin_picker = Some(skin::Picker::default());
        }
        if button(
            &app.keys,
            c,
            Rect::new(831., 495., 147., 38.),
            tr("Русский   F8", "English   F8"),
            m,
            false,
        ) {
            app.ru = !app.ru;
        }
        if !app.error.is_empty() {
            let msg = fit(c, &app.error, 915., 17);
            c.outlined(
                &msg,
                (1024. - c.width(&msg, 17)) * 0.5,
                564.,
                17,
                Color::from_hex(0xffb397),
            );
        }
        self.quick_connect(app, m);
        true
    }

    fn quick_connect(&self, app: &mut App, mouse: Vec2) {
        let canvas = &self.canvas;
        let tr = language(app.ru);
        canvas.rounded(
            Rect::new(46., 582., 932., 105.),
            13.,
            BLACK.with_alpha(0.45),
        );
        if button(
            &app.keys,
            canvas,
            Rect::new(63., 649., 146., 30.),
            if app.edit_dummy {
                tr("Main   F7", "Основной   F7")
            } else {
                "Dummy   F7"
            },
            mouse,
            false,
        ) || app.keys.pressed(KeyCode::F7)
        {
            app.edit_dummy = !app.edit_dummy;
            app.field = Some(1);
            app.selected = false;
        }
        if self.flags.button(
            canvas,
            app,
            app.edit_dummy,
            Rect::new(560., 588., 53., 30.),
            mouse,
        ) {
            app.selected = false;
            app.flag_picker = Some(country::Picker::new(app, &self.flags, app.edit_dummy));
        }
        let use_seven = app.use_skin7();
        let (skin, name, name_label) = if app.edit_dummy {
            (
                &mut app.config.dummy_skin,
                &mut app.config.dummy_name,
                tr("Dummy name", "Имя Dummy"),
            )
        } else {
            (
                &mut app.config.skin,
                &mut app.config.name,
                tr("Player name", "Имя игрока"),
            )
        };
        let native = if app.edit_dummy {
            &mut app.config.dummy_skin7
        } else {
            &mut app.config.skin7
        };
        let colors = if app.edit_dummy {
            app.config.dummy_colors
        } else {
            app.config.colors
        };
        let pos = vec2(136., 618.);
        let angle = (mouse - pos).to_angle();
        let eye = i32::from(app.config.join.eyes[usize::from(app.edit_dummy)]);
        if use_seven {
            let fallback;
            let style = if let Some(s) = native.as_ref() {
                s
            } else {
                fallback = rivive::Skin7::from_legacy(skin, colors);
                &fallback
            };
            self.preview7(style, pos, 1.2, angle, eye);
        } else {
            self.tee(
                (skin, colors.packed(), 1.),
                pos,
                1.2,
                angle,
                Default::default(),
                eye,
            );
        }
        let left = button(
            &app.keys,
            canvas,
            Rect::new(63., 599., 32., 36.),
            "‹",
            mouse,
            false,
        );
        let right = button(
            &app.keys,
            canvas,
            Rect::new(177., 599., 32., 36.),
            "›",
            mouse,
            false,
        );
        if left
            || right
            || app.field.is_none()
                && (app.keys.pressed(KeyCode::ArrowLeft) || app.keys.pressed(KeyCode::ArrowRight))
        {
            if use_seven {
                let presets = rivive::Skin7::presets();
                let i = native
                    .as_ref()
                    .and_then(|s| presets.iter().position(|(_, p)| s == p))
                    .unwrap_or_else(|| presets.iter().position(|(n, _)| *n == skin).unwrap_or(0));
                let n = presets.len();
                let delta = if left || app.keys.pressed(KeyCode::ArrowLeft) {
                    n - 1
                } else {
                    1
                };
                if let Some((_, preset)) = (1..=n)
                    .map(|step| &presets[(i + step * delta) % n])
                    .find(|(name, _)| !name.starts_with("x_"))
                {
                    *native = Some(preset.clone());
                }
            } else {
                let i = app
                    .skin_names
                    .iter()
                    .position(|name| name == skin)
                    .unwrap_or(0);
                let delta = if left || app.keys.pressed(KeyCode::ArrowLeft) {
                    app.skin_names.len().saturating_sub(1)
                } else {
                    1
                };
                let count = app.skin_names.len();
                if let Some(next) = (1..=count)
                    .map(|k| &app.skin_names[(i + k * delta) % count])
                    .find(|n| app.skin_settings.allows(n))
                {
                    skin.clone_from(next);
                }
            }
        }
        let skin_hit = Rect::new(96., 588., 80., 60.);
        if skin_hit.contains(mouse) && app.keys.clicked() {
            app.skin_picker = Some(skin::Picker::default());
        }
        if app.keys.pressed(KeyCode::Tab) {
            app.field = Some(if app.keys.shift_pressed(KeyCode::Tab) {
                (app.field.unwrap_or(0) + 2) % 3
            } else {
                (app.field.unwrap_or(2) + 1) % 3
            });
        }
        let old_address = app.address.clone();
        for (i, (label, s, max)) in [
            (tr("Server address", "Адрес сервера"), &mut app.address, 160),
            (name_label, name, 15),
            (tr("Password", "Пароль"), &mut app.config.password, 128),
        ]
        .into_iter()
        .enumerate()
        {
            let (x, w) = [(227., 199.), (436., 177.), (623., 152.)][i];
            let y = 622.;
            let r = Rect::new(x, y, w, 42.);
            if app.keys.clicked() && r.contains(mouse) {
                app.field = Some(i);
            }
            text(canvas, label, x + 2., y - 9., 16, WHITE);
            canvas.rounded(r, 6., BLACK.with_alpha(0.46));
            if app.field == Some(i) {
                app.keys.edit(s, max, &mut app.selected);
                canvas.draw_rectangle(r.x + 5., r.y + r.h - 2., r.w - 10., 2., WHITE);
            }
            let mut field = if i == 2 {
                "•".repeat(s.chars().count())
            } else {
                s.clone()
            };
            while canvas.width(&field, 17) > r.w - 30. {
                field.remove(0);
            }
            if app.field == Some(i) {
                if app.selected {
                    canvas.draw_rectangle(x + 9., y + 8., canvas.width(&field, 17), 25., BLUE);
                } else {
                    field.push('│');
                }
            }
            if i == 1 && app.edit_dummy && s.is_empty() {
                text(
                    canvas,
                    tr("Auto (+2)", "Авто (+2)"),
                    x + 17.,
                    y + 26.,
                    14,
                    MUTED,
                );
            }
            text(canvas, &field, x + 10., y + 27., 17, WHITE);
        }
        if app.address != old_address {
            app.config.password.clear();
        }

        if button(
            &app.keys,
            canvas,
            Rect::new(788., 620., 173., 46.),
            tr("Connect   ↵", "Подключиться   ↵"),
            mouse,
            true,
        ) || app.keys.enter()
        {
            app.start_settings = false;
            app.connect();
        }
    }
}
impl Renderer {
    fn backdrop(&self) {
        let t = self.canvas.start.elapsed().as_secs_f64();
        let zoom = 0.7;
        let v = View::new(self.menu_camera.center, zoom, self.canvas.size);
        if let Some(theme) = &self.theme {
            theme.draw(&self.canvas, v, zoom, (t * 1000.) as i64, false);
            theme.draw(&self.canvas, v, zoom, (t * 1000.) as i64, true);
        }
    }
    pub(super) fn menu(&mut self, app: &mut App) -> bool {
        if let Err(e) = app.menu_theme.update(self) {
            app.console.error(e.to_string());
            app.settings.error = e.to_string();
        }
        self.menu_camera.advance(app);
        self.backdrop();
        if app.keys.overlay_open() {
            return true;
        }
        let mouse = self.canvas.menu_layout(app.keys.cursor);
        let canvas = &self.canvas;
        let tr = language(app.ru);
        if let Some(p) = &app.pending {
            let seconds =
                p.at.saturating_duration_since(Instant::now())
                    .as_secs_f64()
                    .ceil() as u64;
            let reason = match p.reason {
                rivive::RetryReason::Full => tr("Server full", "Сервер заполнен"),
                rivive::RetryReason::Timeout => {
                    tr("Connection timed out", "Связь с сервером потеряна")
                }
            };
            canvas.rounded(
                Rect::new(236., 219., 552., 267.),
                14.,
                BLACK.with_alpha(0.73),
            );
            center(canvas, reason, 512., 275., 29, WHITE);
            center(
                canvas,
                &fit(canvas, &app.address, 480., 18),
                512.,
                312.,
                18,
                MUTED,
            );
            center(
                canvas,
                &format!(
                    "{}  {} {}",
                    tr("Trying again in", "Повторный вход через"),
                    seconds,
                    tr("s", "с")
                ),
                512.,
                364.,
                21,
                MINT,
            );
            let retry = button(
                &app.keys,
                canvas,
                Rect::new(267., 401., 252., 50.),
                tr("Retry now   ↵", "Войти сейчас   ↵"),
                mouse,
                true,
            );
            let cancel = button(
                &app.keys,
                canvas,
                Rect::new(535., 401., 221., 50.),
                tr("Cancel   Esc", "Отмена   Esc"),
                mouse,
                false,
            );
            if cancel || app.keys.pressed(KeyCode::Escape) {
                app.disconnect();
                app.error.clear();
            } else if (retry || app.keys.enter() || seconds == 0)
                && let Err(e) = app.retry_now()
            {
                app.error = e.to_string();
            }
            return true;
        }
        let mut open = true;
        if app.keys.clicked() || app.keys.pressed(KeyCode::Tab) || app.keys.pressed(KeyCode::F2) {
            app.selected = false;
        }
        if let Some(mut picker) = app.flag_picker.take() {
            if picker.show(app, self, mouse) {
                app.flag_picker = Some(picker);
            } else {
                app.selected = false;
                app.keys.reset();
            }
        } else if let Some(mut picker) = app.skin_picker.take() {
            if picker.show(self, app, mouse) {
                app.skin_picker = Some(picker);
            }
        } else if app.start_settings {
            app.settings_menu(self, mouse);
        } else if let Some(mut practice) = app.practice.take() {
            if practice.show(canvas, app, mouse) {
                app.practice = Some(practice);
            }
        } else if let Some(mut library) = app.library.take() {
            if library.show(canvas, app, mouse) {
                app.library = Some(library);
            }
        } else if app.browsing {
            browser(self, app, mouse);
        } else {
            open = self.start_menu(app, mouse);
        }

        open
    }
    pub(super) fn loading(&self, c: &Client, ru: bool) {
        let tr = language(ru);
        self.backdrop();
        self.canvas.menu_layout(Vec2::ZERO);
        let canvas = &self.canvas;
        canvas.rounded(
            Rect::new(262., 254., 500., 212.),
            14.,
            BLACK.with_alpha(0.73),
        );
        center(
            canvas,
            match c.state() {
                State::Connecting => tr("Connecting", "Подключение"),
                State::Negotiating => tr("Negotiating", "Согласование протокола"),
                State::WaitingForMap => tr("Waiting for map", "Ожидание карты"),
                State::Downloading => tr("Downloading map", "Загрузка карты"),
                State::Ready => tr("Map loaded", "Карта загружена"),
                State::Entering | State::AwaitingSnapshot | State::Online => {
                    tr("Entering game", "Вход в игру")
                }
            },
            512.,
            310.,
            31,
            WHITE,
        );
        center(
            canvas,
            &fit(canvas, &c.map_name, 430., 22),
            512.,
            349.,
            22,
            MINT,
        );
        if let Some((n, len)) = c.progress() {
            canvas.draw_rectangle(302., 374., 420., 6., FIELD);
            canvas.draw_rectangle(302., 374., 420. * n as f32 / len as f32, 6., MINT);
            center(
                canvas,
                &format!(
                    "{}    {} / {} KiB",
                    if c.map_download_https() {
                        "HTTPS"
                    } else {
                        "UDP"
                    },
                    n / 1024,
                    len.div_ceil(1024)
                ),
                512.,
                406.,
                16,
                MUTED,
            );
        }
        center(
            canvas,
            tr("Esc   Disconnect", "Esc   Отключиться"),
            512.,
            439.,
            16,
            MUTED,
        );
    }
}

fn browser(renderer: &Renderer, app: &mut App, mouse: Vec2) {
    let canvas = &renderer.canvas;
    let tr = language(app.ru);
    let b = &mut app.browser;
    b.poll();
    b.update_ranks(&app.config.name);
    b.groups.icons.upload(canvas);
    if b.groups.open {
        communities::panel(renderer, app, mouse);
        return;
    }
    if app.keys.ctrl_pressed(KeyCode::Tab) {
        let step = if app.keys.shift_pressed(KeyCode::Tab) {
            2
        } else {
            1
        };
        let mut tab = (b.pages.toolbox + step) % 3;
        if tab == 1 && b.filtered.is_empty() {
            tab = (tab + step) % 3;
        }
        b.tool(tab);
        app.selected = false;
        return;
    }
    if b.pages.contacts.open {
        friends::panel(renderer, app, mouse);
        return;
    }
    if b.filter_field.is_none() && app.keys.ctrl_pressed(KeyCode::KeyC) {
        b.copy_selected(app.keys.shift_pressed(KeyCode::KeyC));
    }
    if let Some(field) = b.filter_field {
        server_filters(renderer, app, mouse, field);
        return;
    }
    if b.details.is_some() {
        server_details(renderer, b, &app.keys, mouse, app.ru);
        return;
    }
    const ROWS: usize = 12;
    if b.filter.is_empty()
        || app.keys.alt_pressed(KeyCode::ArrowLeft)
        || app.keys.alt_pressed(KeyCode::ArrowRight)
    {
        let step = isize::from(app.keys.pressed(KeyCode::ArrowRight))
            - isize::from(app.keys.pressed(KeyCode::ArrowLeft));
        if step != 0 {
            b.cycle_page(step);
        }
    }
    canvas.rounded(Rect::new(34., 34., 956., 652.), 14., BLACK.with_alpha(0.73));
    let title = match b.page() {
        7 => "LAN".into(),
        8 => tr("Favorites", "Избранное").into(),
        _ => b
            .groups
            .active
            .as_deref()
            .map_or_else(|| tr("Servers", "Серверы").into(), |id| b.groups.name(id)),
    };
    text(canvas, &fit(canvas, &title, 179., 28), 62., 85., 28, WHITE);
    text(
        canvas,
        &format!("{} {}", tr("Found", "Найдено"), b.filtered.len()),
        247.,
        86.,
        15,
        MINT,
    );
    use super::browser::{Filter, Sort};
    if button(
        &app.keys,
        canvas,
        Rect::new(379., 54., 123., 40.),
        tr("★ Only F3", "★ Мои F3"),
        mouse,
        b.favorites_only,
    ) || app.keys.pressed(KeyCode::F3)
    {
        b.set_page(if b.favorites_only { 6 } else { 8 }, true);
    }
    let category = match b.category {
        Filter::All => tr("All   F4", "Все   F4"),
        Filter::Available => tr("Open   F4", "Войти   F4"),
        Filter::Playing => tr("Playing   F4", "С игрой   F4"),
        Filter::Friends => tr("Friends  F4", "Друзья  F4"),
    };
    if button(
        &app.keys,
        canvas,
        Rect::new(512., 54., 146., 40.),
        category,
        mouse,
        b.category != Filter::All,
    ) || app.keys.pressed(KeyCode::F4)
    {
        b.category = b.category.next();
        b.search();
    }
    if button(
        &app.keys,
        canvas,
        Rect::new(669., 54., 139., 40.),
        tr("Refresh   F5", "Обновить F5"),
        mouse,
        false,
    ) || app.keys.pressed(KeyCode::F5)
    {
        b.refresh();
    }
    if button(
        &app.keys,
        canvas,
        Rect::new(820., 54., 140., 40.),
        tr("Back   Esc", "Назад   Esc"),
        mouse,
        false,
    ) || app.keys.pressed(KeyCode::Escape)
        || app.keys.pressed(KeyCode::F2)
    {
        b.cancel_probes();
        app.selected = false;
        app.browsing = false;
        return;
    }
    if button(
        &app.keys,
        canvas,
        Rect::new(688., 115., 134., 42.),
        if b.lan { "Internet F10" } else { "LAN F10" },
        mouse,
        b.lan,
    ) || app.keys.pressed(KeyCode::F10)
    {
        b.set_page(if b.lan { 6 } else { 7 }, true);
    }
    if button(
        &app.keys,
        canvas,
        Rect::new(831., 115., 129., 42.),
        tr("Ping F7", "Пинг F7"),
        mouse,
        false,
    ) || app.keys.pressed(KeyCode::F7)
    {
        b.measure();
    }
    if button(
        &app.keys,
        canvas,
        Rect::new(531., 115., 148., 42.),
        tr("Filters  Tab", "Фильтры  Tab"),
        mouse,
        b.filters != browser::Filters::default(),
    ) || app.keys.pressed(KeyCode::Tab)
    {
        b.tool(0);
        return;
    }
    if !b.lan {
        let label = b.groups.active.as_deref().map_or_else(
            || tr("Communities", "Сообщества").into(),
            |id| b.groups.name(id),
        );
        if button(
            &app.keys,
            canvas,
            Rect::new(369., 115., 153., 42.),
            &label,
            mouse,
            b.groups.filtered(),
        ) || app.keys.ctrl_pressed(KeyCode::KeyG)
        {
            app.selected = false;
            b.groups.open = true;
            return;
        }
    }
    let width = if b.lan { 460. } else { 298. };
    canvas.rounded(Rect::new(62., 115., width, 42.), 6., WHITE.with_alpha(0.12));
    let prev = b.filter.clone();
    app.keys.edit(&mut b.filter, 72, &mut app.selected);
    if prev != b.filter {
        b.search();
    }
    if app.selected {
        canvas.draw_rectangle(
            75.,
            123.,
            canvas.width(&b.filter, 19).min(width - 30.),
            24.,
            BLUE,
        );
    }
    let query = if b.filter.is_empty() {
        tr("Server, map or player…", "Сервер, карта или игрок…").into()
    } else {
        format!("{}│", b.filter)
    };
    text(
        canvas,
        &fit(canvas, &query, width - 30., 19),
        76.,
        143.,
        19,
        if b.filter.is_empty() { MUTED } else { WHITE },
    );
    for (x, width, label, sort) in [
        (65., 28., "★", Sort::Favorites),
        (94., 69., tr("Region", "Страна"), Sort::Country),
        (166., 220., tr("Server", "Сервер"), Sort::Name),
        (388., 100., tr("Friends", "Друзья"), Sort::Friends),
        (493., 177., tr("Map", "Карта"), Sort::Map),
        (677., 137., tr("Mode", "Режим"), Sort::Mode),
        (816., 60., tr("Ping", "Пинг"), Sort::Latency),
        (876., 84., tr("Players", "Игроки"), Sort::Players),
    ] {
        let hover = Rect::new(x, 162., width, 35.).contains(mouse);
        if hover && app.keys.clicked() {
            b.sort_by_header(sort);
        }
        let mixed = b.order == 2 && b.sort.combined() && sort.combined();
        let title = if mixed {
            format!("{label} ↕")
        } else if b.sort == sort {
            let desc = matches!(sort, Sort::Players | Sort::Favorites | Sort::Friends);
            format!(
                "{} {}",
                label,
                if (b.order != 0) == desc { "↑" } else { "↓" }
            )
        } else {
            label.into()
        };
        text(
            canvas,
            &title,
            x,
            189.,
            15,
            if hover || b.sort == sort || mixed {
                MINT
            } else {
                MUTED
            },
        );
    }
    let wheel = app.keys.wheel;
    let mut delta = 0;
    for (key, n) in [
        (KeyCode::ArrowUp, -1),
        (KeyCode::ArrowDown, 1),
        (KeyCode::PageUp, -12),
        (KeyCode::PageDown, 12),
    ] {
        if app.keys.pressed(key) {
            delta = n;
        }
    }
    if wheel != 0. {
        delta = -3 * wheel.signum() as isize;
    }
    b.select(delta, ROWS);
    if app.keys.pressed(KeyCode::Home) {
        b.select(isize::MIN, ROWS);
    }
    if app.keys.pressed(KeyCode::End) {
        b.select(isize::MAX, ROWS);
    }
    let track = Rect::new(964., 200., 17., ROWS as f32 * 32. - 1.);
    if b.filtered.len() > ROWS {
        let knob = (track.h * ROWS as f32 / b.filtered.len() as f32).max(26.);
        let travel = track.h - knob;
        let over = track.contains(mouse);
        b.scrolling = app.keys.left_down() && (b.scrolling || (over && app.keys.clicked()));
        if b.scrolling || (over && app.keys.clicked()) {
            b.scroll_to((mouse.y - track.y - knob * 0.5) / travel, ROWS);
        }
        let y = track.y + travel * b.first as f32 / (b.filtered.len() - ROWS) as f32;
        canvas.rounded(track, 7., BLACK.with_alpha(0.4));
        canvas.rounded(
            Rect::new(track.x + 3., y, track.w - 6., knob),
            5.,
            WHITE.with_alpha(if over || b.scrolling { 0.85 } else { 0.46 }),
        );
    } else {
        b.scrolling = false;
    }

    if b.filtered.is_empty() && !b.entries.is_empty() {
        center(
            canvas,
            tr("No matching servers", "Нет подходящих серверов"),
            512.,
            361.,
            24,
            WHITE,
        );
        if button(
            &app.keys,
            canvas,
            Rect::new(399., 385., 226., 43.),
            tr("Reset all filters", "Сбросить все фильтры"),
            mouse,
            true,
        ) {
            b.reset_filters();
            return;
        }
    }
    let mut choose = app.keys.enter();
    let mut favorite = None;
    if app.keys.ctrl_pressed(KeyCode::KeyD) {
        favorite = b.filtered.get(b.selected).copied();
    }
    let ms = if b.scrolling
        || delta == 0 && (app.keys.pressed(KeyCode::Home) || app.keys.pressed(KeyCode::End))
    {
        0
    } else {
        app.options.ui_smooth_scroll_time
    };
    let top = b.motion.advance(b.first, ms, app.keys.dt);
    let first = top.floor() as usize;
    let list = Rect::new(62., 200., 898., ROWS as f32 * 32.);
    canvas.menu_clip(Some(list));
    for (i, &id) in b.filtered.iter().skip(first).take(ROWS + 1).enumerate() {
        let s = &b.entries[id];
        let index = first + i;
        let y = 200. + (index as f32 - top) * 32.;
        let hover = list.contains(mouse) && Rect::new(62., y, 898., 31.).contains(mouse);
        let star_hover = hover && mouse.x < 94.;
        if star_hover && app.keys.clicked() {
            favorite = Some(id);
        } else if hover && app.keys.clicked() {
            choose = index == b.selected;
            b.selected = index;
        }
        let active = index == b.selected;
        if active || hover || i % 2 == 0 {
            canvas.draw_rectangle(
                62.,
                y,
                898.,
                31.,
                if active {
                    WHITE.with_alpha(0.23)
                } else if hover {
                    WHITE.with_alpha(0.15)
                } else {
                    WHITE.with_alpha(0.055)
                },
            );
        }
        if active {
            canvas.draw_rectangle(62., y, 3., 31., MINT);
        }
        let starred = s.starred(&b.favorites);
        center(
            canvas,
            if starred { "★" } else { "☆" },
            79.,
            y + 22.,
            20,
            if starred || star_hover {
                Color::from_hex(0xffcd46)
            } else {
                MUTED
            },
        );
        if let Some(code) = renderer.flags.code(&s.country) {
            renderer.flags.draw(canvas, code, vec2(123., y + 15.5), 46.);
        } else {
            text(
                canvas,
                &fit(canvas, &s.country, 60., 16),
                99.,
                y + 21.,
                16,
                MUTED,
            );
        }
        let name = if s.locked {
            format!("• {}", s.name)
        } else {
            s.name.clone()
        };
        let logo = b
            .groups
            .icons
            .draw(canvas, &s.group.id, vec2(183., y + 15.5), true, 35.);
        let left = if logo { 208. } else { 166. };
        let friends = s
            .clients
            .iter()
            .filter(|p| b.friends.contains(&p.name, &p.clan))
            .count();
        let room = if friends > 0 { 394. } else { 483. } - left;
        text(
            canvas,
            &fit(canvas, &name, room, 17),
            left,
            y + 21.,
            17,
            if friends > 0 { MINT } else { WHITE },
        );
        if friends > 0 {
            center(canvas, &format!("♥ {friends}"), 432., y + 21., 16, MINT);
        }
        let finished = !b.lan && b.ranks.finished(&s.group.id, &s.map);
        if finished {
            canvas.draw_rectangle(493., y + 7., 1.5, 18., WHITE);
            for row in 0..3 {
                for col in 0..4 {
                    canvas.draw_rectangle(
                        494. + col as f32 * 3.,
                        y + 7. + row as f32 * 3.,
                        3.,
                        3.,
                        if (row + col) % 2 == 0 { WHITE } else { BLACK },
                    );
                }
            }
        }
        let map_left = if finished { 511. } else { 493. };
        text(
            canvas,
            &fit(canvas, &s.map, 670. - map_left, 16),
            map_left,
            y + 21.,
            16,
            WHITE,
        );
        text(
            canvas,
            &fit(canvas, &s.mode, 133., 15),
            677.,
            y + 21.,
            15,
            if app.options.ui_colorize_gametype != 0 {
                s.mode_color
            } else {
                WHITE
            },
        );
        use super::browser::Ping;
        let latency = match s.ping {
            Ping::Unknown => "–".into(),
            Ping::Estimated(ms) => format!("~{ms}"),
            Ping::Pending => "…".into(),
            Ping::Timeout => "×".into(),
            Ping::Measured(ms) => ms.to_string(),
        };
        let tint = app.hud.browser_ping(s.ping);
        text(canvas, &latency, 818., y + 21., 15, tint);
        text(
            canvas,
            &format!("{}/{}", b.filters.count(s), b.filters.slots(s).1),
            882.,
            y + 21.,
            16,
            MINT,
        );
    }
    canvas.menu_clip(None);
    if let Some(id) = favorite {
        b.favorite(id);
    }
    if button(
        &app.keys,
        canvas,
        Rect::new(495., 608., 137., 45.),
        tr("Friends Ctrl+F", "Друзья Ctrl+F"),
        mouse,
        false,
    ) || app.keys.ctrl_pressed(KeyCode::KeyF)
    {
        b.tool(2);
        return;
    }
    if (button(
        &app.keys,
        canvas,
        Rect::new(640., 608., 137., 45.),
        tr("Players  F6", "Игроки  F6"),
        mouse,
        false,
    ) || app.keys.pressed(KeyCode::F6))
        && b.filtered.get(b.selected).is_some()
    {
        b.tool(1);
        return;
    }
    let dual = b
        .filtered
        .get(b.selected)
        .is_some_and(|&id| b.entries[id].dual());
    if dual {
        let seven = b.entries[b.filtered[b.selected]].sixup;
        if button(
            &app.keys,
            canvas,
            Rect::new(367., 610., 120., 40.),
            if seven { "0.7  Ctrl+P" } else { "0.6  Ctrl+P" },
            mouse,
            seven,
        ) || app.keys.ctrl_pressed(KeyCode::KeyP)
        {
            b.switch_protocol();
        }
    }
    let status_width = if dual { 290. } else { 424. };
    if let Some((_, map, ok)) = b
        .pages
        .copied
        .filter(|(t, _, _)| t.elapsed() < Duration::from_secs(2))
    {
        let message = if !ok {
            tr("Clipboard unavailable", "Буфер обмена недоступен")
        } else if map {
            tr("Map name copied", "Название карты скопировано")
        } else {
            tr("Server address copied", "Адрес сервера скопирован")
        };
        text(
            canvas,
            &fit(canvas, message, status_width, 17),
            68.,
            638.,
            17,
            MINT,
        );
    } else if !b.status.is_empty() {
        let status = if b.status == "Loading servers…" {
            tr("Loading servers…", "Загрузка списка…")
        } else {
            &b.status
        };
        text(
            canvas,
            &fit(canvas, status, status_width, 16),
            68.,
            638.,
            16,
            MUTED,
        );
    } else if b.lan && b.entries.is_empty() {
        text(
            canvas,
            tr(
                "No LAN servers on ports 8303–8310",
                "Нет локальных серверов на портах 8303–8310",
            ),
            68.,
            638.,
            16,
            MUTED,
        );
    } else if let Some(&id) = b.filtered.get(b.selected) {
        let server = &b.entries[id];
        use super::browser::Ping;
        if !b.lan && server.group.id != "none" {
            let t = &server.group;
            let description = format!("{}    ·    {}    ·    {}", t.name, t.region, t.kind);
            text(
                canvas,
                &fit(canvas, &description, status_width, 15),
                68.,
                658.,
                15,
                MINT,
            );
        }
        let timing = match server.ping {
            Ping::Unknown => String::new(),
            Ping::Estimated(ms) => format!("    ·    ~{ms} {}", tr("ms", "мс")),
            Ping::Pending => "    ·    …".into(),
            Ping::Timeout => format!("    ·    {}", tr("Timeout", "Нет ответа")),
            Ping::Measured(ms) => format!("    ·    {ms} {}", tr("ms", "мс")),
        };
        let status = if server.login {
            tr("Login required", "Нужен аккаунт")
        } else if server.locked {
            tr("Password required", "Нужен пароль")
        } else {
            tr("Open", "Без пароля")
        };
        let endpoint = fit(
            canvas,
            &server.endpoint(),
            (status_width - canvas.width(&timing, 17)).max(90.),
            17,
        );
        text(canvas, &endpoint, 68., 638., 17, MUTED);
        let x = 68. + canvas.width(&endpoint, 17);
        text(
            canvas,
            &timing,
            x,
            638.,
            17,
            app.hud.browser_ping(server.ping),
        );
        let end = x + canvas.width(&timing, 17);
        if end < 68. + status_width - 34. {
            text(
                canvas,
                &fit(
                    canvas,
                    &format!("    ·    {status}"),
                    68. + status_width - end,
                    17,
                ),
                end,
                638.,
                17,
                MUTED,
            );
        }
    }
    if (button(
        &app.keys,
        canvas,
        Rect::new(785., 608., 175., 45.),
        tr("Select    ↵", "Выбрать    ↵"),
        mouse,
        true,
    ) || choose)
        && let Some(&id) = b.filtered.get(b.selected)
    {
        select_server(app, id);
    }
}

fn select_server(app: &mut App, id: usize) {
    let b = &mut app.browser;
    let Some(s) = b.entries.get(id) else {
        return;
    };
    app.address = s.endpoint();
    app.config.password.clear();
    app.field = Some(if s.locked { 2 } else { 1 });
    app.error.clear();
    b.cancel_probes();
    b.close_tools();
    app.selected = false;
    app.browsing = false;
}

fn server_details(
    renderer: &Renderer,
    b: &mut super::browser::Browser,
    keys: &Keys,
    mouse: Vec2,
    ru: bool,
) {
    let tr = language(ru);
    let canvas = &renderer.canvas;
    let Some(&id) = b.filtered.get(b.selected) else {
        b.details = None;
        return;
    };
    let server = &b.entries[id];
    let capacity = server.capacity;
    let count = server.clients.len();
    let skill = match server.meta.as_ref().and_then(|m| m.skill) {
        Some(0) => tr("Casual", "Лёгкий"),
        Some(1) => tr("Normal", "Обычный"),
        Some(2) => tr("Competitive", "Соревновательный"),
        _ => "",
    };
    let mut first = b.details.unwrap_or(0);
    const ROWS: usize = 13;
    let delta = if keys.pressed(KeyCode::PageUp) {
        -(ROWS as isize)
    } else if keys.pressed(KeyCode::PageDown) {
        ROWS as isize
    } else {
        isize::from(keys.pressed(KeyCode::ArrowDown))
            - isize::from(keys.pressed(KeyCode::ArrowUp))
            - 3 * (isize::from(keys.wheel > 0.) - isize::from(keys.wheel < 0.))
    };
    first = first
        .saturating_add_signed(delta)
        .min(count.saturating_sub(ROWS));
    b.details = Some(first);
    canvas.rounded(
        Rect::new(118., 34., 788., 652.),
        14.,
        BLACK.with_alpha(0.73),
    );
    text(
        canvas,
        &fit(canvas, &server.name, 580., 25),
        145.,
        83.,
        25,
        WHITE,
    );
    text(
        canvas,
        &fit(
            canvas,
            &format!(
                "{}   ·   {}   ·   {}   ·   {}/{capacity}   {}   {}",
                server.endpoint(),
                server.map,
                server.mode,
                server.players,
                skill,
                server.version
            ),
            730.,
            17,
        ),
        145.,
        114.,
        17,
        MINT,
    );
    if button(
        keys,
        canvas,
        Rect::new(738., 55., 140., 40.),
        tr("Back   Esc", "Назад   Esc"),
        mouse,
        false,
    ) || keys.pressed(KeyCode::Escape)
        || keys.pressed(KeyCode::F6)
    {
        b.details = None;
        b.search_preserving_selection();
        return;
    }
    for (x, title) in [
        (183., tr("Player", "Игрок")),
        (500., tr("Clan", "Клан")),
        (
            715.,
            if server.timed() {
                tr("Time", "Время")
            } else {
                tr("Score", "Счёт")
            },
        ),
    ] {
        text(canvas, title, x, 163., 17, MUTED);
    }
    let mut toggle = None;
    for (i, p) in server.clients.iter().skip(first).take(ROWS).enumerate() {
        let y = 176. + i as f32 * 32.;
        let hover = Rect::new(143., y, 736., 31.).contains(mouse);
        if hover && keys.clicked() {
            toggle = Some((p.name.clone(), p.clan.clone()));
        }
        if hover || i % 2 == 0 {
            canvas.draw_rectangle(
                143.,
                y,
                736.,
                31.,
                WHITE.with_alpha(if hover { 0.17 } else { 0.06 }),
            );
        }
        renderer
            .flags
            .draw(canvas, p.country, vec2(848., y + 15.5), 46.);
        let friend = b.friends.contains(&p.name, &p.clan);
        let color = if friend { MINT } else { WHITE };
        center(
            canvas,
            if friend { "★" } else { "☆" },
            161.,
            y + 22.,
            19,
            color,
        );
        text(
            canvas,
            &fit(canvas, &p.name, 300., 17),
            183.,
            y + 21.,
            17,
            color,
        );
        text(
            canvas,
            &fit(canvas, &p.clan, 200., 16),
            500.,
            y + 21.,
            16,
            MUTED,
        );
        let value = if !p.playing {
            tr("Spectator", "Зритель").into()
        } else {
            server.score_label(p.score)
        };
        text(
            canvas,
            &fit(canvas, &value, 103., 16),
            715.,
            y + 21.,
            16,
            color,
        );
    }
    if let Some((name, clan)) = toggle {
        b.toggle_friend(&name, &clan);
    }
    let hint = if count == 0 {
        tr("No players", "Нет игроков")
    } else {
        tr(
            "Click a name to add or remove a friend",
            "Нажмите на имя, чтобы добавить в друзья или убрать из списка",
        )
    };
    text(canvas, hint, 145., 638., 16, MUTED);
    if count > ROWS {
        text(
            canvas,
            &format!("{}–{} / {count}", first + 1, first + ROWS),
            752.,
            638.,
            16,
            MINT,
        );
    }
}

fn server_filters(renderer: &Renderer, app: &mut App, mouse: Vec2, mut field: usize) {
    let c = &renderer.canvas;
    let tr = language(app.ru);
    let b = &mut app.browser;
    let k = &app.keys;
    c.rounded(Rect::new(34., 34., 956., 652.), 14., BLACK.with_alpha(0.75));
    text(
        c,
        tr("Server filters", "Фильтры серверов"),
        62.,
        88.,
        32,
        WHITE,
    );
    if button(
        k,
        c,
        Rect::new(782., 54., 178., 42.),
        tr("Back   Esc", "Назад   Esc"),
        mouse,
        false,
    ) || k.pressed(KeyCode::Escape)
        || k.enter()
    {
        b.filter_field = None;
        app.selected = false;
        return;
    }
    if k.pressed(KeyCode::Tab) {
        field = (field + 1) % 4;
    }
    let mut changed = false;
    let f = &mut b.filters;
    for (i, (label, hint, value)) in [
        (
            tr(
                "Server, map, player or clan",
                "Сервер, карта, игрок или клан",
            ),
            "Novice; \"Tutorial\"",
            &mut f.br_filter_string,
        ),
        (
            tr(
                "Exclude server, map or mode",
                "Исключить сервер, карту или режим",
            ),
            "Block; DM",
            &mut f.br_exclude_string,
        ),
        (
            tr("Game type", "Режим игры"),
            "DDRace",
            &mut f.br_filter_gametype,
        ),
        (
            tr("Server address", "Адрес сервера"),
            "127.0.0.1",
            &mut f.br_filter_serveraddress,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 148. + i as f32 * 95.;
        text(c, label, 64., y - 10., 17, WHITE);
        let r = Rect::new(62., y, 431., 44.);
        let hot = r.contains(mouse);
        if hot && k.clicked() {
            field = i;
        }
        let active = field == i;
        c.rounded(
            r,
            6.,
            WHITE.with_alpha(if active {
                0.24
            } else if hot {
                0.17
            } else {
                0.1
            }),
        );
        if active {
            let old = value.clone();
            k.edit(value, 127, &mut app.selected);
            changed |= *value != old;
            c.draw_rectangle(r.x + 5., r.y + r.h - 2., r.w - 10., 2., MINT);
        }
        let mut line = value.as_str();
        while c.width(line, 18) > 392. && !line.is_empty() {
            line = &line[line.ceil_char_boundary(1)..];
        }
        let width = c.width(line, 18);
        if active && app.selected {
            c.draw_rectangle(76., y + 10., width, 24., BLUE);
        }
        if value.is_empty() {
            text(c, hint, 79., y + 29., 18, MUTED.with_alpha(0.7));
        } else {
            text(c, line, 76., y + 29., 18, WHITE);
        }
        if active {
            c.draw_rectangle(76. + width, y + 11., 1.5, 23., WHITE);
        }
    }
    b.filter_field = Some(field);
    text(
        c,
        tr(
            "Separate alternatives with ; and quote exact matches.",
            "Варианты через «;», точное совпадение в кавычках.",
        ),
        63.,
        498.,
        15,
        MUTED,
    );
    let ranks = b.ranks.enabled;
    let mut toggle_ranks = false;
    if !b.lan {
        let caption = tr(
            "Finishes · send name to info.ddnet.org",
            "Финиши · отправить ник на info.ddnet.org",
        );
        let r = Rect::new(62., 510., 431., 34.);
        toggle_ranks = r.contains(mouse) && k.clicked();
        c.rounded(
            r,
            5.,
            WHITE.with_alpha(if r.contains(mouse) { 0.2 } else { 0.08 }),
        );
        checkbox(c, vec2(81., 527.), 8., ranks);
        text(c, caption, 98., 533., 16, WHITE);
        if ranks {
            let sub = Rect::new(62., 549., 249., 31.);
            if sub.contains(mouse) && k.clicked() {
                f.br_filter_unfinished_map ^= true;
                changed = true;
            }
            c.rounded(
                sub,
                5.,
                WHITE.with_alpha(if sub.contains(mouse) { 0.2 } else { 0.08 }),
            );
            checkbox(c, vec2(81., 564.), 8., f.br_filter_unfinished_map);
            text(
                c,
                tr("Unfinished maps only", "Только непройденные"),
                98.,
                570.,
                15,
                WHITE,
            );
            let value = if b.ranks.loading() {
                tr("Loading…", "Загрузка…").into()
            } else if b.ranks.failed {
                tr("Unavailable", "Нет данных").into()
            } else if let Some(n) = b.ranks.points() {
                format!("{n} {}", tr("points", "очк."))
            } else {
                String::new()
            };
            text(c, &value, 329., 570., 16, MINT);
        }
    }
    let code = f.br_filter_country_index;
    for (i, (label, value)) in [
        (
            tr("Hide empty servers", "Скрыть пустые серверы"),
            &mut f.br_filter_empty,
        ),
        (
            tr("Hide full servers", "Скрыть заполненные серверы"),
            &mut f.br_filter_full,
        ),
        (tr("No password", "Без пароля"), &mut f.br_filter_pw),
        (
            tr("No login required", "Без входа в аккаунт"),
            &mut f.br_filter_login,
        ),
        (
            tr("Friends only", "Только с друзьями"),
            &mut f.br_filter_friends,
        ),
        (
            tr("Exclude spectators from counts", "Не считать зрителей"),
            &mut f.br_filter_spectators,
        ),
        (
            tr("Ignore connecting players", "Не считать подключающихся"),
            &mut f.br_filter_connecting_players,
        ),
        (
            tr("Exact game type", "Точное название режима"),
            &mut f.br_filter_gametype_strict,
        ),
        (
            tr("Player country", "Страна игрока"),
            &mut f.br_filter_country,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 117. + i as f32 * 50.;
        let r = Rect::new(530., y, if i == 8 { 270. } else { 430. }, 43.);
        let hot = r.contains(mouse);
        if hot && k.clicked() {
            *value = !*value;
            changed = true;
        }
        c.rounded(r, 6., WHITE.with_alpha(if hot { 0.18 } else { 0.058 }));
        checkbox(c, vec2(554., y + 21.5), 10., *value);
        text(c, label, 579., y + 28., 17, WHITE);
    }
    let flag = Rect::new(808., 517., 152., 43.);
    let hot = flag.contains(mouse);
    c.rounded(flag, 6., WHITE.with_alpha(if hot { 0.31 } else { 0.15 }));
    renderer.flags.draw(c, code, vec2(849., 538.5), 68.);
    center(c, &code.to_string(), 921., 545., 17, WHITE);
    if hot && k.clicked() {
        app.flag_picker = Some(country::Picker::browser(&renderer.flags, code));
    }
    if toggle_ranks {
        b.indicate_finished(!ranks);
    } else if changed {
        b.search();
    }
    c.draw_rectangle(62., 588., 898., 1., WHITE.with_alpha(0.19));
    text(
        c,
        &format!(
            "{}   {} / {}",
            tr("Servers", "Серверы"),
            b.filtered.len(),
            b.entries.len()
        ),
        63.,
        639.,
        20,
        MINT,
    );
    if button(
        k,
        c,
        Rect::new(530., 609., 205., 45.),
        tr("Reset all filters", "Сбросить всё"),
        mouse,
        false,
    ) {
        b.reset_filters();
    }
    if button(
        k,
        c,
        Rect::new(745., 609., 215., 45.),
        tr("Show   Enter", "Показать   Enter"),
        mouse,
        true,
    ) {
        b.filter_field = None;
        app.selected = false;
    }
}
