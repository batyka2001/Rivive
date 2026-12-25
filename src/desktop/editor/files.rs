use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    New,
    SaveAs,
    Copy,
}

pub(super) struct Dialog {
    mode: Mode,
    fields: [String; 3],
    focused: usize,
    cursor: usize,
    selected: bool,
    discard: bool,
    error: String,
}

impl Dialog {
    pub(super) fn new(editor: &Editor, save_as: bool, copy: bool) -> Self {
        let mode = if !save_as {
            Mode::New
        } else if copy {
            Mode::Copy
        } else {
            Mode::SaveAs
        };
        let mut title = if save_as {
            editor.name.clone()
        } else {
            String::new()
        };
        if mode == Mode::Copy {
            while title.len() > 55 {
                title.pop();
            }
            title.push_str("_copy");
        }
        Self {
            mode,
            cursor: title.len(),
            fields: [title, "36".into(), "16".into()],
            focused: 0,
            selected: true,
            discard: false,
            error: String::new(),
        }
    }

    fn focus(&mut self, field: usize) {
        self.focused = field;
        self.selected = true;
        self.cursor = self.fields[field].len();
    }

    fn submit(&mut self, e: &mut Editor) -> Result<bool> {
        let title = self.fields[0].trim();
        ensure!(!title.is_empty(), "enter a map name");
        if self.mode != Mode::New {
            e.write_map(Some(title), self.mode == Mode::Copy)?;
            return Ok(false);
        }
        let title = name(title)?;
        ensure!(!path(title)?.try_exists()?, "map already exists");
        let w = self.fields[1].parse::<usize>()?;
        let h = self.fields[2].parse::<usize>()?;
        ensure!(
            (16..=2048).contains(&w) && (8..=2048).contains(&h),
            "16–2048 × 8–2048"
        );
        if e.dirty && !self.discard {
            self.discard = true;
            return Ok(true);
        }
        *e = Editor::new(Document::new(w, h)?, title.to_owned(), None);
        Ok(false)
    }

    pub(super) fn show(
        &mut self,
        c: &Canvas,
        k: &Keys,
        mouse: Vec2,
        e: &mut Editor,
        ru: bool,
    ) -> bool {
        let tr = language(ru);
        c.draw_rectangle(0., 0., 1024., 720., BLACK.with_alpha(0.65));
        c.rounded(Rect::new(227., 172., 570., 376.), 14., INK);
        let title = match self.mode {
            Mode::New => tr("New map", "Новая карта"),
            Mode::SaveAs => tr("Save as", "Сохранить как"),
            Mode::Copy => tr("Save a copy", "Сохранить копию"),
        };
        text(c, title, 259., 218., 26, WHITE);
        let count = if self.mode == Mode::New { 3 } else { 1 };
        if k.pressed(KeyCode::Tab) {
            let step = if k.shift_pressed(KeyCode::Tab) {
                count - 1
            } else {
                1
            };
            self.focus((self.focused + step) % count);
        }
        for (i, (x, y, w, label)) in [
            (259., 264., 506., tr("Name", "Имя")),
            (259., 347., 244., tr("Width", "Ширина")),
            (521., 347., 244., tr("Height", "Высота")),
        ]
        .into_iter()
        .take(count)
        .enumerate()
        {
            let rect = Rect::new(x, y, w, 42.);
            if k.clicked() && rect.contains(mouse) {
                self.focus(i);
            }
            let active = self.focused == i;
            text(c, label, x, y - 9., 16, if active { MINT } else { MUTED });
            c.rounded(rect, 5., WHITE.with_alpha(if active { 0.15 } else { 0.07 }));
            if active {
                let old = self.fields[i].clone();
                k.edit_at(
                    &mut self.fields[i],
                    &mut self.cursor,
                    if i == 0 { 60 } else { 4 },
                    &mut self.selected,
                );
                if self.fields[i] != old {
                    self.error.clear();
                    self.discard = false;
                }
            }
            let value = &self.fields[i];
            let (line, offset) = c.visible_input(
                value,
                if active { self.cursor } else { value.len() },
                19,
                w - 22.,
            );
            if active && self.selected {
                c.draw_rectangle(
                    x + 11.,
                    y + 7.,
                    c.width(line, 19),
                    27.,
                    MINT.with_alpha(0.3),
                );
            } else if active && c.start.elapsed().as_millis() % 1000 < 650 {
                c.draw_rectangle(x + 11. + offset, y + 9., 2., 24., MINT);
            }
            text(c, line, x + 11., y + 28., 19, WHITE);
        }
        if self.mode == Mode::Copy {
            text(
                c,
                tr(
                    "Keep editing the original map.",
                    "Редактор останется на исходной карте.",
                ),
                259.,
                353.,
                17,
                MUTED,
            );
        }
        let hint = if !self.error.is_empty() {
            &self.error
        } else if self.discard {
            tr(
                "Discard unsaved changes and create a map?",
                "Сбросить изменения и создать карту?",
            )
        } else {
            ""
        };
        text(c, &fit(c, hint, 506., 17), 259., 432., 17, PINK);
        if button(
            k,
            c,
            Rect::new(259., 469., 200., 46.),
            tr("Cancel   Esc", "Отмена   Esc"),
            mouse,
            false,
        ) || k.pressed(KeyCode::Escape)
        {
            return false;
        }
        let confirm = if self.discard {
            tr("Discard and create", "Сбросить и создать")
        } else if self.mode == Mode::New {
            tr("Create   Enter", "Создать   Enter")
        } else {
            tr("Save   Enter", "Сохранить   Enter")
        };
        if button(k, c, Rect::new(471., 469., 294., 46.), confirm, mouse, true) || k.enter() {
            match self.submit(e) {
                Ok(keep) => return keep,
                Err(err) => self.error = format!("{err:#}"),
            }
        }
        true
    }
}
