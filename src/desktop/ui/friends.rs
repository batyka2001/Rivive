//! Cached contacts are independent of the current text and server filters.
use super::*;
const ROWS: usize = 10;

pub(super) fn panel(renderer: &Renderer, app: &mut App, m: Vec2) {
    let c = &renderer.canvas;
    let k = &app.keys;
    let tr = language(app.ru);
    let b = &mut app.browser;
    b.update_contacts();
    let page = &mut b.pages.contacts;
    c.rounded(Rect::new(34., 34., 956., 652.), 14., BLACK.with_alpha(0.78));
    text(c, tr("Friends", "Друзья"), 62., 85., 32, WHITE);
    let online = page.rows.partition_point(|r| r.server.is_some());
    text(
        c,
        &format!("{}  {online}", tr("Online", "В сети")),
        263.,
        83.,
        18,
        MINT,
    );
    if button(
        k,
        c,
        Rect::new(645., 54., 142., 42.),
        tr("Refresh F5", "Обновить F5"),
        m,
        false,
    ) || k.pressed(KeyCode::F5)
    {
        b.refresh();
        return;
    }
    if button(
        k,
        c,
        Rect::new(798., 54., 162., 42.),
        tr("Back   Esc", "Назад   Esc"),
        m,
        false,
    ) || k.ctrl_pressed(KeyCode::KeyF)
        || k.pressed(KeyCode::Escape)
    {
        if page.confirm.take().is_none() {
            b.close_tools();
            app.selected = false;
        }
        return;
    }
    for (x, label) in [
        (75., tr("Name", "Имя")),
        (266., tr("Clan", "Клан")),
        (417., tr("Server", "Сервер")),
        (750., tr("Map", "Карта")),
    ] {
        text(c, label, x, 133., 16, MUTED);
    }
    let step = if k.pressed(KeyCode::PageDown) {
        ROWS as isize
    } else if k.pressed(KeyCode::PageUp) {
        -(ROWS as isize)
    } else {
        isize::from(k.pressed(KeyCode::ArrowDown))
            - isize::from(k.pressed(KeyCode::ArrowUp))
            - 3 * (isize::from(k.wheel > 0.) - isize::from(k.wheel < 0.))
    };
    if step != 0 {
        page.field = None;
        page.confirm = None;
    }
    page.selected = page
        .selected
        .saturating_add_signed(step)
        .min(page.rows.len().saturating_sub(1));
    page.first = page
        .first
        .min(page.selected)
        .max((page.selected + 1).saturating_sub(ROWS))
        .min(page.rows.len().saturating_sub(ROWS));
    if page.rows.is_empty() {
        center(
            c,
            tr(
                "Add a friend below, or click a player in F6",
                "Добавьте друга внизу или нажмите на игрока в F6",
            ),
            512.,
            300.,
            20,
            MUTED,
        );
    }
    let mut go = None;
    for (i, row) in page.rows.iter().enumerate().skip(page.first).take(ROWS) {
        let y = 146. + (i - page.first) as f32 * 36.;
        let r = Rect::new(62., y, 898., 34.);
        let hot = r.contains(m);
        if hot && k.clicked() {
            if i == page.selected && page.field.is_none() && page.confirm.is_none() {
                go = row.server;
            }
            page.selected = i;
            page.field = None;
            page.confirm = None;
        }
        c.rounded(
            r,
            4.,
            if i == page.selected {
                BLUE.with_alpha(0.64)
            } else {
                WHITE.with_alpha(if hot {
                    0.15
                } else if i.is_multiple_of(2) {
                    0.08
                } else {
                    0.03
                })
            },
        );
        let server = row.server.and_then(|id| b.entries.get(id));
        let tint = if server.is_some() { MINT } else { MUTED };
        let name = if row.name.is_empty() {
            tr("Entire clan", "Весь клан")
        } else {
            &row.name
        };
        text(c, &fit(c, name, 179., 17), 75., y + 23., 17, tint);
        text(c, &fit(c, &row.clan, 142., 16), 266., y + 23., 16, WHITE);
        let label = server.map_or(tr("Offline", "Не в сети"), |s| s.name.as_str());
        text(c, &fit(c, label, 321., 16), 417., y + 23., 16, tint);
        if let Some(s) = server {
            text(c, &fit(c, &s.map, 200., 16), 750., y + 23., 16, WHITE);
        }
    }
    if k.pressed(KeyCode::Tab) {
        page.field = Some(usize::from(page.field == Some(0)));
        app.selected = true;
        page.confirm = None;
    }
    let selected = page.rows.get(page.selected);
    let mut remove = false;
    if let Some((name, clan)) = &page.confirm {
        let label = format!("{}  {}  [{}]?", tr("Remove", "Удалить"), name, clan);
        text(c, &fit(c, &label, 524., 18), 67., 542., 18, WHITE);
        remove = button(
            k,
            c,
            Rect::new(613., 516., 165., 39.),
            tr("Remove ↵", "Удалить ↵"),
            m,
            true,
        ) || k.enter();
        if button(
            k,
            c,
            Rect::new(790., 516., 170., 39.),
            tr("Cancel", "Отмена"),
            m,
            false,
        ) {
            page.confirm = None;
        }
    } else {
        let info = if let Some(row) =
            selected.and_then(|row| row.server.and_then(|id| b.entries.get(id)))
        {
            format!(
                "{}   ·   {}   ·   {}/{}",
                row.endpoint(),
                row.mode,
                row.players,
                row.capacity
            )
        } else {
            tr("Ctrl+Tab   Switch panel", "Ctrl+Tab   Сменить панель").into()
        };
        text(c, &fit(c, &info, 480., 16), 67., 542., 16, MUTED);
        if (button(
            k,
            c,
            Rect::new(566., 516., 182., 39.),
            tr("Remove   Del", "Удалить   Del"),
            m,
            false,
        ) || (page.field.is_none() && k.pressed(KeyCode::Delete)))
            && let Some(row) = selected
        {
            page.confirm = Some(row.saved.clone());
            page.field = None;
        }
        if button(
            k,
            c,
            Rect::new(758., 516., 202., 39.),
            tr("Select server  ↵", "Выбрать сервер  ↵"),
            m,
            selected.is_some_and(|r| r.server.is_some()),
        ) || k.enter() && page.field.is_none()
        {
            go = selected.and_then(|row| row.server);
        }
    }
    if let Some(id) = go {
        select_server(app, id);
        return;
    }
    if remove && let Some((name, clan)) = page.confirm.take() {
        b.friends.remove(&name, &clan);
        b.search();
        return;
    }
    for (i, label) in [tr("Name", "Имя"), tr("Clan", "Клан")]
        .into_iter()
        .enumerate()
    {
        let r = Rect::new(62. + i as f32 * 331., 572., 318., 42.);
        if k.clicked() && r.contains(m) {
            page.field = Some(i);
            page.confirm = None;
            app.selected = true;
        }
        let active = page.field == Some(i);
        let value = &mut page.input[i];
        if active {
            k.edit(value, 63, &mut app.selected);
        }
        c.rounded(r, 6., if active { BLUE.with_alpha(0.6) } else { FIELD });
        let s = if active {
            format!("{value}│")
        } else if value.is_empty() {
            label.into()
        } else {
            value.clone()
        };
        text(
            c,
            &fit(c, &s, 292., 17),
            r.x + 12.,
            r.y + 28.,
            17,
            if active || !value.is_empty() {
                WHITE
            } else {
                MUTED
            },
        );
    }
    if button(
        k,
        c,
        Rect::new(724., 572., 236., 42.),
        tr("Add friend / clan", "Добавить друга / клан"),
        m,
        true,
    ) || k.enter() && page.field.is_some()
    {
        match b.friends.add(&page.input[0], &page.input[1]) {
            Ok(()) => {
                page.input = Default::default();
                page.field = None;
                page.error.clear();
                b.search();
                return;
            }
            Err(e) => page.error = e.to_string(),
        }
    }
    let hint = if !page.error.is_empty() {
        &page.error
    } else if !b.status.is_empty() {
        &b.status
    } else {
        tr(
            "Leave the name empty to follow an entire clan",
            "Оставьте имя пустым, чтобы следить за всем кланом",
        )
    };
    text(c, &fit(c, hint, 700., 16), 68., 651., 16, MUTED);
    if !page.rows.is_empty() {
        center(
            c,
            &format!("{} / {}", page.selected + 1, page.rows.len()),
            870.,
            651.,
            16,
            MINT,
        );
    }
}
