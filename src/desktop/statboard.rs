use super::{
    ui::{INK, MINT, MUTED, center, fit, text},
    *,
};
use anyhow::ensure;
use rivive::snapshot::Snapshot;
use std::{fs, io::Write, path::PathBuf};

impl App {
    pub(super) fn save_stats(&self, arg: &str) -> Result<PathBuf> {
        ensure!(self.client.is_some(), "not connected");
        let dir = demos::directory()?.with_file_name("stats");
        let stamp = chrono::DateTime::<chrono::Utc>::from(std::time::SystemTime::now());
        let name = if arg.is_empty() {
            stamp.format("%Y-%m-%d_%H-%M-%S").to_string()
        } else {
            arg.strip_suffix(".csv").unwrap_or(arg).to_string()
        };
        ensure!(
            !name.trim().is_empty()
                && name.len() <= 128
                && !name.contains(['/', '\\'])
                && !name.chars().any(char::is_control),
            "invalid CSV name"
        );
        let path = dir.join(format!("{name}.csv"));
        let mut bytes = Vec::new();
        self.active_client().write_stats(&mut bytes)?;
        fs::create_dir_all(dir)?;
        fs::File::create_new(&path)?.write_all(&bytes)?;
        Ok(path)
    }
}
impl Renderer {
    pub(super) fn statboard(&self, app: &App, c: &Client, s: &Snapshot) {
        let tr = language(app.ru);
        let canvas = &self.canvas;
        canvas.menu_layout(Vec2::ZERO);
        let mut players: Vec<_> = s
            .objects(PLAYER_INFO)
            .filter_map(|(id, info)| c.stats(id).map(|p| (id, info, p)))
            .collect();
        let flags = s.with_flags();
        players.sort_by_key(|&(id, info, p)| {
            (
                info[2] < 0,
                std::cmp::Reverse(if flags { p.captures } else { p.finishes }),
                std::cmp::Reverse(p.frags),
                p.deaths,
                id,
            )
        });
        let pages = players.len().div_ceil(16).max(1);
        let page = app.controls.page.min(pages - 1);
        let y = 360. - (168. + players.len().min(16) as f32 * 26.) * 0.5;
        let h = 168. + players.len().min(16) as f32 * 26.;
        canvas.draw_rectangle(30., y, 964., h, INK.with_alpha(0.96));
        canvas.draw_rectangle(30., y, 964., 3., MINT);
        text(
            canvas,
            tr("Match statistics", "Статистика матча"),
            50.,
            y + 35.,
            24,
            WHITE,
        );
        let note = if pages > 1 {
            format!("PgUp / PgDn   {} / {pages}", page + 1)
        } else if c.playback().is_some() {
            tr("Since last seek", "После перемотки").into()
        } else {
            tr("Export   F1   save_stats", "Экспорт   F1   save_stats").into()
        };
        text(
            canvas,
            &note,
            972. - canvas.width(&note, 16),
            y + 34.,
            16,
            MUTED,
        );
        let headings = [
            tr("Kills", "Убито"),
            tr("Deaths", "Смерти"),
            tr("Self", "Сам"),
            "K/D",
            tr("Spree", "Серия"),
            tr("Best", "Макс."),
            tr("Time", "В игре"),
            if flags {
                tr("Grabs", "Взято")
            } else {
                tr("Runs", "Финиши")
            },
            if flags {
                tr("Captures", "Доставлено")
            } else {
                tr("Best time", "Лучшее")
            },
        ];
        let xs = [317., 392., 462., 525., 591., 655., 732., 814., 922.];
        text(canvas, tr("Player", "Игрок"), 52., y + 68., 17, MINT);
        for (x, label) in xs.into_iter().zip(headings) {
            center(canvas, label, x, y + 68., 16, MINT);
        }
        let local = s.local_id();
        for (i, (id, info, p)) in players.into_iter().skip(page * 16).take(16).enumerate() {
            let row = y + 95. + 26. * i as f32;
            let col = if Some(id) == local {
                canvas.draw_rectangle(40., row - 19., 944., 25., MINT.with_alpha(0.13));
                MINT
            } else if info[2] < 0 {
                MUTED
            } else {
                WHITE
            };
            self.player_tee(
                (s, id, 1.),
                vec2(65., row - 4.),
                0.5,
                0.,
                Default::default(),
                0,
            );
            text(
                canvas,
                &fit(canvas, &s.name(id), 190., 17),
                87.,
                row,
                17,
                col,
            );
            let columns = [
                p.frags.to_string(),
                p.deaths.to_string(),
                p.suicides.to_string(),
                format!("{:.2}", p.ratio()),
                p.spree.to_string(),
                p.best.to_string(),
                draw::race_time((p.active_ticks * 20) as i64, false),
                if flags { p.grabs } else { p.finishes }.to_string(),
                if flags {
                    p.captures.to_string()
                } else {
                    p.best_ms.map_or("—".into(), |t| draw::race_time(t, true))
                },
            ];
            for (x, val) in xs.into_iter().zip(columns) {
                center(canvas, &val, x, row, 16, col);
            }
        }
        let base = y + h - 37.;
        if let Some(p) = local.and_then(|id| c.stats(id)) {
            text(
                canvas,
                tr("Weapon kills / deaths", "Убийства / смерти"),
                52.,
                base + 6.,
                17,
                MUTED,
            );
            for i in 0..6 {
                let x = 277. + i as f32 * 119.;
                self.weapon_icon(i as i32, vec2(x, base));
                center(
                    canvas,
                    &format!("{} / {}", p.frags_with[i], p.deaths_from[i]),
                    x + 56.,
                    base + 6.,
                    16,
                    WHITE,
                );
            }
        }
        canvas.screen_layout();
    }
}
