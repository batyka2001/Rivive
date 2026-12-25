use super::*;
use winit::event::MouseButton;

const VISIBLE: usize = 12;

pub(super) fn panel(renderer: &Renderer, app: &mut App, mouse: Vec2) {
    let tr = language(app.ru);
    let c = &renderer.canvas;
    let k = &app.keys;
    let b = &mut app.browser;
    let g = &mut b.groups;
    c.rounded(Rect::new(34., 34., 956., 652.), 14., INK.with_alpha(0.97));
    text(c, tr("Communities", "Сообщества"), 62., 87., 32, WHITE);
    text(
        c,
        &format!("{}  {}", tr("Found", "Найдено"), b.filtered.len()),
        379.,
        84.,
        18,
        MINT,
    );
    if button(
        k,
        c,
        Rect::new(780., 54., 180., 42.),
        tr("Back   Esc", "Назад   Esc"),
        mouse,
        false,
    ) || k.pressed(KeyCode::Escape)
        || k.ctrl_pressed(KeyCode::KeyG)
        || k.enter()
    {
        g.open = false;
        return;
    }
    if button(
        k,
        c,
        Rect::new(596., 54., 172., 42.),
        tr("Reset filters", "Сброс фильтров"),
        mouse,
        g.filtered(),
    ) {
        g.reset();
        b.search();
        return;
    }
    if !g.ready() || b.entries.is_empty() {
        let waiting = g.loading() || b.status == "Loading servers…";
        center(
            c,
            if waiting {
                tr("Loading directory…", "Загрузка списка…")
            } else {
                tr("Directory unavailable", "Справочник недоступен")
            },
            512.,
            326.,
            22,
            WHITE,
        );
        if !waiting
            && button(
                k,
                c,
                Rect::new(412., 356., 200., 42.),
                tr("Retry", "Обновить"),
                mouse,
                true,
            )
        {
            b.refresh();
        }
        return;
    }
    let mut pick = None;
    for i in 0..=g.favorites.len() {
        let id = i.checked_sub(1).map(|n| g.favorites[n].as_str());
        let label = id.map_or_else(|| tr("All", "Все").into(), |s| g.name(s));
        let r = Rect::new(62. + i as f32 * 151., 113., 143., 38.);
        let active = id == g.active.as_deref();
        if button(k, c, r, &label, mouse, active) {
            pick = Some(id.map(str::to_owned));
        }
        if active {
            c.draw_rectangle(r.x + 6., r.y + r.h - 3., r.w - 12., 3., MINT);
        }
    }
    if let Some(active) = pick {
        g.active = active;
        b.favorites_only = false;
        b.cancel_probes();
        b.groups.offsets = [0; 3];
        b.search();
        return;
    }
    let mut action = None;
    let mut hint = None;
    for (col, (x, w, title)) in [
        (62., 376., tr("Community", "Сообщество")),
        (450., 242., tr("Server country", "Страна сервера")),
        (704., 256., tr("Server type", "Тип сервера")),
    ]
    .into_iter()
    .enumerate()
    {
        let rows = &g.rows[col];
        let offset = &mut g.offsets[col];
        let view = Rect::new(x, 166., w, 417.);
        if view.contains(mouse) {
            let step = if k.pressed(KeyCode::PageDown) {
                VISIBLE as isize
            } else if k.pressed(KeyCode::PageUp) {
                -(VISIBLE as isize)
            } else if k.wheel != 0. {
                -3 * k.wheel.signum() as isize
            } else {
                0
            };
            *offset = offset.saturating_add_signed(step);
        }
        *offset = (*offset).min(rows.len().saturating_sub(VISIBLE));
        let start = *offset;
        text(c, title, x + 6., 188., 18, MINT);
        if rows.len() > VISIBLE {
            let count = format!("{}–{} / {}", start + 1, start + VISIBLE, rows.len());
            text(c, &count, x + w - 5. - c.width(&count, 13), 187., 13, MUTED);
            let height = 372. * VISIBLE as f32 / rows.len() as f32;
            c.draw_rectangle(
                x + w - 2.,
                202. + 372. * start as f32 / rows.len() as f32,
                3.,
                height,
                MINT,
            );
        }
        for (n, row) in rows.iter().skip(start).take(VISIBLE).enumerate() {
            let y = 202. + n as f32 * 31.;
            let rect = Rect::new(x, y, w - 4., 29.);
            let hot = rect.contains(mouse);
            let star = col == 0 && mouse.x < x + 35.;
            let selected = if col == 0 && g.active.is_some() {
                g.scope() == row.key
            } else {
                !g.excluded(col, &row.key)
            };
            if hot || selected || n % 2 == 0 {
                c.rounded(
                    rect,
                    4.,
                    WHITE.with_alpha(if hot {
                        0.21
                    } else if selected {
                        0.09
                    } else {
                        0.035
                    }),
                );
            }
            let mut left = x + 16.;
            if col == 0 {
                let fav = g.favorites.contains(&row.key);
                center(
                    c,
                    if fav { "★" } else { "☆" },
                    left,
                    y + 21.,
                    20,
                    if fav || hot && star {
                        Color::from_hex(0xffca54)
                    } else {
                        MUTED
                    },
                );
                left += 33.;
            }
            checkbox(c, vec2(left, y + 14.5), 7., selected);
            left += 17.;
            if col == 0
                && g.icons
                    .draw(c, &row.key, vec2(left + 18., y + 14.5), selected, 36.)
            {
                left += 42.;
            }
            if let Some(flag) = row.flag {
                renderer
                    .flags
                    .draw(c, flag, vec2(left + 17., y + 14.5), 34.);
                left += 43.;
            }
            let label = if row.key == "none" && col == 0 {
                tr("Unlisted", "Без сообщества")
            } else {
                &row.label
            };
            text(
                c,
                &fit(c, label, x + w - left - 59., 16),
                left,
                y + 20.,
                16,
                if selected { WHITE } else { MUTED },
            );
            let count = row.count.to_string();
            text(
                c,
                &count,
                x + w - 15. - c.width(&count, 15),
                y + 20.,
                15,
                MUTED,
            );
            if hot {
                if col == 0 {
                    hint = Some(format!("{}   ·   {}", row.key, row.label));
                }
                let solo = k.button_pressed(MouseButton::Right);
                if k.clicked() || solo {
                    action = Some((col, row.key.clone(), star, solo));
                }
            }
        }
    }
    if let Some((column, key, star, solo)) = action {
        let result = if star {
            g.change(!g.favorites.contains(&key), "favorite_community", key, None)
        } else if solo {
            g.only(column, &key);
            Ok(())
        } else {
            g.toggle(column, &key)
        };
        if let Err(e) = result {
            app.console.error(e.to_string());
        }
        b.search();
        return;
    }
    let help = tr(
        "★  Pin up to five tabs     ·     Right click to isolate     ·     Wheel to scroll",
        "★  До пяти вкладок     ·     ПКМ — оставить один     ·     Колесо — прокрутка",
    );
    text(c, help, 64., 609., 16, MUTED);
    let note = hint.unwrap_or_else(|| {
        tr(
            "Countries and types are saved separately for each tab.",
            "Страны и типы сохраняются отдельно для каждой вкладки.",
        )
        .into()
    });
    text(c, &fit(c, &note, 647., 16), 64., 646., 16, WHITE);
    if button(
        k,
        c,
        Rect::new(742., 616., 218., 44.),
        tr("Show   Enter", "Показать   Enter"),
        mouse,
        true,
    ) {
        g.open = false;
    }
}
