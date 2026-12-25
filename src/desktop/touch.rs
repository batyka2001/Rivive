//! Default DDNet touch layout. Fingers own actions until release, even when
//! another finger changes the selected action or crosses a button boundary.
use super::*;
use anyhow::Context as _;
mod layout;
use layout::{BUNDLED, Layout, Mode};
use std::sync::Arc;
use winit::event::{Touch, TouchPhase};

enum Behavior {
    Bind(Action),
    Extra(u8),
    Toggle(Vec<(String, Action)>),
    Swap,
    Menu,
    Use,
    Stick(Mode),
}
struct Control {
    origin: Vec2,
    size: Vec2,
    circle: bool,
    visible: Vec<String>,
    kind: Behavior,
    label: String,
    localized: bool,
}
#[derive(Default, Clone, Copy, PartialEq)]
struct Context {
    ingame: bool,
    dummy: bool,
    vote: bool,
    demo: bool,
    allow_dummy: bool,
    zoom: bool,
    rcon: bool,
}
impl Control {
    fn bounds(&self, screen: Vec2) -> Rect {
        let mut size = self.size * screen;
        let mut p = self.origin * screen;
        if self.circle {
            let diameter = Vec2::splat(size.min_element());
            p += (size - diameter) * 0.5;
            size = diameter;
        }
        Rect::new(p.x, p.y, size.x, size.y)
    }
    fn visible(&self, ctx: Context, extra: u8) -> bool {
        self.visible.iter().all(|v| {
            let bit = match v.trim_start_matches('-') {
                "ingame" => ctx.ingame,
                "dummy-connected" => ctx.dummy,
                "vote-active" => ctx.vote,
                "demo-player" => ctx.demo,
                "extra-menu" => extra & 1 != 0,
                "extra-menu-2" => extra & 2 != 0,
                "extra-menu-3" => extra & 4 != 0,
                "extra-menu-4" => extra & 8 != 0,
                "extra-menu-5" => extra & 16 != 0,
                "zoom-allowed" => ctx.zoom,
                "rcon-authed" => ctx.rcon,
                "dummy-allowed" => ctx.allow_dummy,
                _ => false,
            };
            bit != v.starts_with('-')
        })
    }
    fn contains(&self, screen: Vec2, pos: Vec2) -> bool {
        let b = self.bounds(screen);
        if !self.circle {
            return b.contains(pos);
        }
        (pos - center(b)).length_squared() <= (b.w * 0.5).powi(2)
    }
}
fn center(b: Rect) -> Vec2 {
    vec2(b.x + b.w * 0.5, b.y + b.h * 0.5)
}
struct Finger {
    id: u64,
    button: Option<usize>,
    action: Option<Action>,
    start: Vec2,
    since: Instant,
    position: Vec2,
}
#[derive(Default)]
pub(super) struct Panel {
    fingers: Vec<Finger>,
    pub pressed: Vec<Action>,
    extra: u8,
    custom: Option<Arc<Layout>>,
    toggles: Vec<usize>,
    hook: bool,
    menu: Option<u64>,
    pub click: bool,
    context: Option<Context>,
}
impl Panel {
    pub fn held(&self, action: &Action) -> bool {
        self.fingers
            .iter()
            .any(|f| f.action.as_ref() == Some(action))
    }
    pub fn finish(&mut self) {
        self.pressed.clear();
        self.click = false;
    }
    pub fn clear(&mut self) {
        self.finish();
        self.fingers.clear();
        self.menu = None;
        self.extra = 0;
        self.context = None;
    }
    pub fn dragging(&self) -> bool {
        self.menu.is_some()
    }
    fn selected(&self) -> Action {
        if self.hook {
            Action::Hook
        } else {
            Action::Fire
        }
    }
    fn layout(&self) -> &Layout {
        self.custom.as_deref().unwrap_or(&BUNDLED)
    }
    fn hit(&self, ctx: Context, screen: Vec2, p: Vec2) -> Option<usize> {
        self.layout()
            .buttons
            .iter()
            .position(|b| b.visible(ctx, self.extra) && b.contains(screen, p))
    }
    fn set_context(&mut self, ctx: Option<Context>, keys: &mut Keys) {
        if self.context == ctx {
            return;
        }
        // Voting, RCON or a dummy joining only change button visibility.
        // Keep actions owned by fingers that haven't moved or lifted.
        if let (Some(old), Some(next)) = (self.context, ctx)
            && old.ingame == next.ingame
            && old.demo == next.demo
        {
            self.context = ctx;
            self.release_hidden(keys);
            return;
        }
        for f in self.fingers.drain(..) {
            if let Some(a) = f.action {
                keys.released_actions.push(a);
            }
        }
        self.clear();
        self.context = ctx;
    }
    fn release_hidden(&mut self, keys: &mut Keys) {
        let Some(ctx) = self.context else { return };
        for i in (0..self.fingers.len()).rev() {
            if self.fingers[i]
                .button
                .is_some_and(|b| !self.layout().buttons[b].visible(ctx, self.extra))
            {
                self.lift(i, keys);
            }
        }
    }
    fn lift(&mut self, index: usize, keys: &mut Keys) -> Finger {
        let f = self.fingers.swap_remove(index);
        if let Some(action) = &f.action
            && !self.held(action)
        {
            keys.released_actions.push(action.clone());
        }
        f
    }
    fn event(&mut self, keys: &mut Keys, id: u64, phase: TouchPhase, p: Vec2) {
        if !p.is_finite() {
            return;
        }
        let Some(ctx) = self.context else {
            if phase == TouchPhase::Started && self.menu.is_none() {
                self.menu = Some(id);
                self.click = true;
            }
            if self.menu == Some(id) {
                keys.cursor = p;
                if matches!(phase, TouchPhase::Ended | TouchPhase::Cancelled) {
                    self.menu = None;
                }
            }
            return;
        };
        let existing = self.fingers.iter().position(|f| f.id == id);
        if matches!(phase, TouchPhase::Ended | TouchPhase::Cancelled) {
            if let Some(index) = existing {
                let f = self.lift(index, keys);
                if phase == TouchPhase::Ended
                    && let Some(i) = f.button
                {
                    match self.layout().buttons[i].kind {
                        Behavior::Menu => keys.touch_menu(),
                        Behavior::Extra(_) if f.since.elapsed() >= Duration::from_millis(500) => {
                            keys.touch_menu()
                        }
                        Behavior::Extra(bit) => {
                            self.extra ^= bit;
                            self.release_hidden(keys);
                        }
                        _ => {}
                    }
                }
            }
            return;
        }
        let custom = self.custom.clone();
        let layout = custom.as_deref().unwrap_or(&BUNDLED);
        let buttons = &layout.buttons;
        let direct = layout.mode(ctx);
        let begin = phase == TouchPhase::Started;
        let index = if begin {
            if existing.is_some() || self.fingers.len() >= 16 {
                return;
            }
            let button = self.hit(ctx, keys.size, p);
            if button.is_none() && direct == Mode::Off
                || self.fingers.iter().any(|f| f.button == button)
            {
                return;
            }
            let action = match button.map(|i| &buttons[i].kind) {
                Some(Behavior::Bind(a)) => Some(a.clone()),
                Some(Behavior::Stick(mode)) => mode.action(self.selected()),
                Some(Behavior::Use) => Some(self.selected()),
                Some(Behavior::Toggle(entries)) => {
                    self.toggles.resize(buttons.len(), 0);
                    let index = &mut self.toggles[button.unwrap()];
                    let result = entries[*index].1.clone();
                    *index = (*index + 1) % entries.len();
                    Some(result)
                }
                Some(Behavior::Swap) => {
                    if self.fingers.iter().any(|f| {
                        f.button
                            .is_some_and(|i| matches!(buttons[i].kind, Behavior::Stick(_)))
                    }) {
                        Some(if self.hook {
                            Action::Fire
                        } else {
                            Action::Hook
                        })
                    } else {
                        self.hook = !self.hook;
                        None
                    }
                }
                Some(Behavior::Extra(_) | Behavior::Menu) => None,
                None => direct.action(self.selected()),
            };
            self.fingers.push(Finger {
                id,
                button,
                action,
                start: p,
                since: Instant::now(),
                position: p,
            });
            self.fingers.len() - 1
        } else if let Some(i) = existing {
            i
        } else {
            return;
        };
        let f = &mut self.fingers[index];
        let delta = p - f.position;
        f.position = p;
        match f.button.map(|i| &buttons[i]) {
            Some(Control {
                kind: Behavior::Stick(_),
                ..
            }) if !ctx.ingame => keys.motion_delta -= delta,
            Some(Control {
                kind: Behavior::Stick(Mode::Relative),
                ..
            }) => {
                let scale = View::new(Vec2::ZERO, 1., keys.size).scale;
                keys.aim = keys.camera.clamp(keys.aim + delta / scale);
            }
            Some(Control {
                kind: Behavior::Stick(_),
                ..
            }) => {
                let b = buttons[f.button.unwrap()].bounds(keys.size);
                let axis = ((p - center(b)) / (0.5 * b.w)).clamp_length_max(1.);
                let (min, max) = keys.camera.limits();
                keys.aim = keys
                    .camera
                    .clamp(axis * (max - min).max(0.) + axis.normalize_or_zero() * min);
            }
            Some(Control {
                kind: Behavior::Bind(Action::Emote),
                ..
            }) => keys.emote_cursor = (p - f.start).clamp_length_max(170.),
            Some(Control {
                kind: Behavior::Bind(Action::SpecMenu),
                ..
            }) => keys.cursor = p,
            Some(Control {
                kind: Behavior::Bind(Action::Left | Action::Right),
                ..
            }) if !begin => {
                if let Some((i, b)) = buttons.iter().enumerate().find(|(_, b)| {
                    matches!(b.kind, Behavior::Bind(Action::Left | Action::Right))
                        && b.visible(ctx, self.extra)
                        && b.contains(keys.size, p)
                }) && f.button != Some(i)
                    && let Behavior::Bind(action) = &b.kind
                {
                    if let Some(old) = f.action.replace(action.clone()) {
                        keys.released_actions.push(old);
                    }
                    self.pressed.push(action.clone());
                    f.button = Some(i);
                }
            }
            None if ctx.ingame => {
                let view = View::new(Vec2::ZERO, 1., keys.size);
                keys.aim = keys.camera.clamp(if direct == Mode::Relative {
                    keys.aim + delta / view.scale
                } else {
                    (p - view.half) / view.scale
                });
            }
            None => {
                keys.motion_delta -= delta;
            }
            _ => {}
        }
        if begin && let Some(action) = &f.action {
            if matches!(action, Action::Fire | Action::Hook) {
                keys.action_target = Some(keys.aim);
            }
            self.pressed.push(action.clone());
        }
    }
    fn draw(&self, c: &Canvas, ctx: Context, ru: bool) {
        let tr = language(ru);
        let layout = self.layout();
        for (i, b) in layout.buttons.iter().enumerate() {
            if !b.visible(ctx, self.extra) {
                continue;
            }
            let rect = b.bounds(c.size);
            let mid = center(rect);
            let finger = self.fingers.iter().find(|f| f.button == Some(i));
            let active =
                finger.is_some() || matches!(b.kind,Behavior::Extra(bit) if self.extra&bit!=0);
            let bg = layout.colors[usize::from(active)];
            if b.circle {
                c.draw_circle(mid.x, mid.y, rect.w * 0.5, bg);
                if let Some(f) = finger {
                    let p = mid + (f.position - mid).clamp_length_max(rect.w * 0.38);
                    c.draw_circle(p.x, p.y, rect.w * 0.12, WHITE.with_alpha(0.52));
                }
            } else {
                c.rounded(
                    Rect::new(
                        rect.x + 1.,
                        rect.y + 1.,
                        (rect.w - 2.).max(1.),
                        (rect.h - 2.).max(1.),
                    ),
                    7.,
                    bg,
                );
            }
            let label = match &b.kind {
                Behavior::Extra(_)
                    if finger.is_some_and(|f| f.since.elapsed() >= Duration::from_millis(500)) =>
                {
                    tr("Menu", "Меню")
                }
                Behavior::Extra(bit) => {
                    if self.extra & bit != 0 {
                        "×"
                    } else {
                        "…"
                    }
                }
                Behavior::Swap => {
                    if self.hook {
                        tr("Fire", "Огонь")
                    } else {
                        tr("Hook", "Хук")
                    }
                }
                Behavior::Menu => tr("Menu", "Меню"),
                Behavior::Toggle(entries) => &entries[self.toggles.get(i).copied().unwrap_or(0)].0,
                Behavior::Stick(Mode::Aim | Mode::Relative) => tr("Aim", "Прицел"),
                Behavior::Stick(Mode::Fire) => tr("Fire", "Огонь"),
                Behavior::Stick(Mode::Hook) => tr("Hook", "Хук"),
                Behavior::Stick(_) | Behavior::Use => {
                    if self.hook {
                        tr("Hook", "Хук")
                    } else {
                        tr("Fire", "Огонь")
                    }
                }
                Behavior::Bind(_) if !b.localized && !b.label.is_empty() => &b.label,
                Behavior::Bind(a) => match a {
                    Action::Left => "←",
                    Action::Right => "→",
                    Action::Jump => tr("Jump", "Прыжок"),
                    Action::Previous => tr("Prev", "Назад"),
                    Action::Next => tr("Next", "Далее"),
                    Action::ZoomOut => "−",
                    Action::ZoomIn => "+",
                    Action::ZoomReset => "1×",
                    Action::Scoreboard => tr("Scores", "Счёт"),
                    Action::Emote => tr("Emote", "Эмоции"),
                    Action::SpecMenu => tr("Watch", "Спек"),
                    Action::Chat => tr("Chat", "Чат"),
                    Action::TeamChat => tr("Team", "Команда"),
                    Action::Yes => tr("Yes", "Да"),
                    Action::No => tr("No", "Нет"),
                    Action::Swap => "Dummy",
                    _ => &b.label,
                },
            };
            if matches!(b.kind, Behavior::Extra(_)) && label == "…" {
                let radius = (rect.h * 0.04).clamp(2., 6.);
                for dx in [-3.5, 0., 3.5] {
                    c.draw_circle(mid.x + dx * radius, mid.y, radius, WHITE);
                }
                continue;
            }
            let size = (rect.h * 0.34)
                .min(rect.w * 1.6 / label.chars().count().max(1) as f32)
                .clamp(10., 28.) as u16;
            ui::center(c, label, mid.x, mid.y + size as f32 * 0.34, size, WHITE);
        }
    }
}
impl App {
    pub(super) fn load_touch(&mut self, default: bool) -> Result<usize> {
        let layout = if default {
            None
        } else {
            let path = prefs::path()
                .context("missing configuration directory")?
                .with_file_name("touch_controls.json");
            if !path.try_exists()? {
                None
            } else {
                Some(Arc::new(Layout::read(&path)?))
            }
        };
        let mut panel = std::mem::take(&mut self.keys.touch);
        panel.set_context(None, &mut self.keys);
        panel.clear();
        panel.custom = layout;
        panel.toggles.clear();
        panel.hook = false;
        let count = panel.layout().buttons.len();
        self.keys.touch = panel;
        Ok(count)
    }
    fn touch_context(&self) -> Option<Context> {
        if self.exporting
            || self.keys.camera.cl_touch_controls == 0
            || !self.keys.focused
            || self.keys.overlay_open()
            || self.controls.chat.is_some()
            || self.client.is_none()
        {
            return None;
        }
        let client = self.active_client();
        let s = client.snapshot()?;
        Some(Context {
            ingame: !s.spectating() && s.spectator_view().is_none() && client.playback().is_none(),
            dummy: self.dummy.is_some(),
            vote: client.vote.is_some(),
            demo: client.playback().is_some(),
            allow_dummy: client.dummy_allowed(),
            rcon: client.rcon.authenticated,
            zoom: client.playback().is_some()
                || s.spectating()
                || s.spectator_view().is_some()
                || s.extended(rivive::snapshot::GAME_INFO_EX)
                    .find_map(|(_, v)| match v {
                        [flags, version, ..] if *version >= 2 => Some(flags & (1 << 16) != 0),
                        _ => None,
                    })
                    .unwrap_or_else(|| s.time_score()),
        })
    }
    pub(super) fn update_touch(&mut self) {
        if self.keys.camera.cl_touch_controls == 0 {
            if self.keys.touch.context.is_some() || self.keys.touch.dragging() {
                let mut panel = std::mem::take(&mut self.keys.touch);
                panel.set_context(None, &mut self.keys);
                panel.clear();
                self.keys.touch = panel;
            }
            return;
        }
        let ctx = self.touch_context();
        if ctx != self.keys.touch.context {
            let mut panel = std::mem::take(&mut self.keys.touch);
            panel.set_context(ctx, &mut self.keys);
            self.keys.touch = panel;
        }
    }
    pub(super) fn touch_event(&mut self, t: &Touch) {
        if self.keys.camera.cl_touch_controls == 0 || !self.keys.focused {
            return;
        }
        self.update_touch();
        let holds = dummy::Holds::read(&self.keys);
        let mut panel = std::mem::take(&mut self.keys.touch);
        panel.event(
            &mut self.keys,
            t.id,
            t.phase,
            vec2(t.location.x as f32, t.location.y as f32),
        );
        if panel.pressed.contains(&Action::Swap) && self.keys.swap_input.is_none() {
            self.keys.swap_input = Some(holds);
        }
        self.keys.touch = panel;
    }
    // Reserve only the occupied corners. The same scaled geometry feeds
    // input, the world overlay and the HUD.
    pub(super) fn touch_margin(&self, right: bool, bottom: bool) -> f32 {
        let panel = &self.keys.touch;
        let Some(ctx) = panel.context.filter(|_| !self.exporting) else {
            return 0.;
        };
        let size = self.keys.size;
        let mut margin = 0f32;
        for b in &panel.layout().buttons {
            if !b.visible(ctx, panel.extra) {
                continue;
            }
            let rect = b.bounds(size);
            if (right && rect.x + rect.w < size.x * 0.62) || (!right && rect.x > size.x * 0.38) {
                continue;
            }
            let height = if bottom {
                size.y - rect.y
            } else {
                rect.y + rect.h
            };
            if height <= size.y * 0.45 {
                margin = margin.max(height + 4.);
            }
        }
        margin
    }
    pub(super) fn draw_touch(&self, c: &Canvas) {
        if let Some(ctx) = self.touch_context() {
            self.keys.touch.draw(c, ctx, self.ru);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use TouchPhase::*;
    fn live() -> (Keys, Panel) {
        let mut k = Keys::new(vec2(1280., 800.));
        k.focused = true;
        k.camera.cl_touch_controls = 1;
        let mut panel = Panel::default();
        panel.set_context(
            Some(Context {
                ingame: true,
                ..Default::default()
            }),
            &mut k,
        );
        (k, panel)
    }
    fn at(index: usize) -> Vec2 {
        center(BUNDLED.buttons[index].bounds(vec2(1280., 800.)))
    }
    #[test]
    fn default_buttons_respect_visibility_and_aspect() {
        let (k, mut p) = live();
        let ctx = p.context.unwrap();
        assert_eq!(BUNDLED.buttons.len(), 19);
        for (i, b) in BUNDLED.buttons.iter().enumerate() {
            let bounds = b.bounds(k.size);
            assert!(bounds.w > 0. && bounds.h > 0.);
            assert!(b.contains(k.size, center(bounds)));
            if b.circle {
                assert_eq!(bounds.w, bounds.h);
                assert!(!b.contains(k.size, vec2(bounds.x, bounds.y)));
            }
            assert_eq!(b.visible(ctx, 0), matches!(i, 0..=5 | 17 | 18));
        }
        p.extra = 1;
        assert_eq!(p.hit(ctx, k.size, at(10)), Some(10));
        assert_eq!(p.hit(Context::default(), k.size, at(11)), Some(11));
        assert!(BUNDLED.buttons[14].visible(Context { vote: true, ..ctx }, 1));
        assert!(!BUNDLED.buttons[14].visible(ctx, 1));
    }
    #[test]
    fn simultaneous_move_jump_hook_and_fire() {
        let (mut k, mut p) = live();
        p.event(&mut k, 0, Started, at(1));
        p.event(&mut k, 1, Started, at(2));
        p.event(&mut k, 2, Started, at(17));
        p.event(&mut k, 2, Ended, at(17));
        p.event(&mut k, 3, Started, at(18) + vec2(80., 0.));
        assert!(p.held(&Action::Hook) && p.held(&Action::Jump) && p.held(&Action::Right));
        assert!(k.aim.x > 0. && k.aim.y.abs() < 0.1);
        p.event(&mut k, 4, Started, at(17));
        assert!(p.held(&Action::Fire));
        p.event(&mut k, 4, Ended, at(17));
        assert!(!p.held(&Action::Fire) && p.held(&Action::Hook));
        p.event(&mut k, 0, Moved, at(0));
        assert!(p.held(&Action::Left) && !p.held(&Action::Right));
        p.event(&mut k, 3, Cancelled, at(18));
        assert!(!p.held(&Action::Hook));
        assert!(k.released_actions.contains(&Action::Hook));
        p.set_context(None, &mut k);
        assert!(p.fingers.is_empty());
    }
    #[test]
    fn direct_aim_pan_and_single_menu_pointer() {
        let (mut k, mut p) = live();
        p.event(&mut k, 0, Started, vec2(640., 240.));
        assert!(p.held(&Action::Fire));
        assert!(k.aim.y < 0. && k.aim.x.abs() < 0.1);
        p.set_context(Some(Context::default()), &mut k);
        p.event(&mut k, 5, Started, vec2(500., 250.));
        p.event(&mut k, 5, Moved, vec2(550., 200.));
        assert_eq!(k.motion_delta, vec2(-50., 50.));
        assert!(!p.held(&Action::Fire));
        p.set_context(None, &mut k);
        p.event(&mut k, 3, Started, vec2(40., 70.));
        p.event(&mut k, 4, Started, vec2(500., 100.));
        assert_eq!(k.cursor, vec2(40., 70.));
        assert!(p.click && p.dragging());
        p.finish();
        assert!(!p.click);
        p.event(&mut k, 3, Ended, vec2(45., 70.));
        assert!(!p.dragging());
    }
    #[test]
    fn vote_visibility_only_releases_hidden_keys() {
        let (mut k, mut p) = live();
        let ctx = p.context.unwrap();
        p.event(&mut k, 1, Started, at(18));
        p.event(&mut k, 2, Started, at(5));
        p.event(&mut k, 2, Ended, at(5));
        p.set_context(Some(Context { vote: true, ..ctx }), &mut k);
        p.event(&mut k, 3, Started, at(14));
        assert!(p.held(&Action::Yes) && p.held(&Action::Fire));
        p.set_context(Some(ctx), &mut k);
        assert!(!p.held(&Action::Yes));
        assert!(k.released_actions.contains(&Action::Yes));
        assert!(p.held(&Action::Fire));
        assert!(!k.released_actions.contains(&Action::Fire));
    }
    #[test]
    fn long_press_opens_menu_once_unless_cancelled() {
        let (mut k, mut p) = live();
        for phase in [Cancelled, Ended] {
            p.event(&mut k, 7, Started, at(5));
            p.fingers[0].since -= Duration::from_millis(510);
            p.event(&mut k, 7, phase, at(5));
            assert_eq!(k.take_escape(), phase == Ended);
            assert_eq!(p.extra, 0);
            assert!(!k.take_escape());
        }
        p.event(&mut k, 7, Started, at(5));
        p.event(&mut k, 7, Ended, at(5));
        assert_eq!(p.extra, 1);
        assert!(!k.take_escape());
    }
    #[test]
    fn relative_aim_and_toggle_commands() {
        let (mut k, mut p) = live();
        let mut data: serde_json::Value = serde_json::from_str(layout::DEFAULT).unwrap();
        data["direct-touch-ingame"] = "aim-relative".into();
        data["touch-buttons"][0]["behavior"] = serde_json::json!({
            "type":"bind-toggle","commands":[
                {"label":"A","command":"+jump"},{"label":"B","command":"+hook"}
            ]
        });
        p.custom = Some(Arc::new(Layout::parse(&data.to_string()).unwrap()));
        k.aim = vec2(120., 0.);
        p.event(&mut k, 0, Started, vec2(650., 260.));
        assert_eq!(k.aim, vec2(120., 0.));
        p.event(&mut k, 0, Moved, vec2(670., 260.));
        assert!(k.aim.x > 120. && !p.held(&Action::Fire));
        for action in [Action::Jump, Action::Hook, Action::Jump] {
            p.event(&mut k, 2, Started, at(0));
            assert!(p.held(&action));
            p.event(&mut k, 2, Ended, at(0));
            assert!(!p.held(&action));
        }
    }
    #[test]
    fn reject_invalid_layout_entries() {
        use serde_json::json;
        for (field, value) in [
            ("x", json!(1000000)),
            ("w", json!(0)),
            ("visibilities", json!(["ingame", "-ingame"])),
            (
                "behavior",
                json!({"type":"predefined","id":"extra-menu","number":6}),
            ),
            ("behavior", json!({"type":"bind-toggle","commands":[]})),
            (
                "behavior",
                json!({"type":"bind","label":"?","command":"unknown-command"}),
            ),
        ] {
            let mut data: serde_json::Value = serde_json::from_str(layout::DEFAULT).unwrap();
            data["touch-buttons"][0][field] = value;
            assert!(Layout::parse(&data.to_string()).is_err(), "{field}");
        }
    }
    #[test]
    #[ignore = "requires DDNET_SERVER and loopback UDP"]
    fn touch_run_on_original_server() -> Result<()> {
        use rivive::{map::Document, snapshot::CHARACTER};
        let (_server, addr) = crate::test_server::start_map(
            &[],
            Some(("Touch", &Document::new(28, 16)?.playtest()?)),
        )?;
        let mut client = Client::connect(
            addr,
            Config {
                maps: None,
                cache: None,
                ..Default::default()
            },
        )?;
        let (mut k, mut panel) = live();
        let mut controls = Controls::default();
        let start = Instant::now();
        let mut online = None;
        let mut jumped = false;
        let mut hook = false;
        let mut script = vec![
            (150, 0, Started, at(17)),
            (230, 0, Ended, at(17)),
            (260, 1, Started, at(18) + vec2(0., 80.)),
            (420, 1, Ended, at(18)),
            (530, 2, Started, at(1)),
            (750, 3, Started, at(2)),
            (880, 3, Ended, at(2)),
        ]
        .into_iter()
        .peekable();
        while start.elapsed() < Duration::from_secs(8) {
            if client.snapshots >= 5 {
                let ms = online
                    .get_or_insert_with(Instant::now)
                    .elapsed()
                    .as_millis();
                while let Some((_, id, phase, pos)) = script.next_if(|v| v.0 <= ms) {
                    panel.event(&mut k, id, phase, pos);
                }
            }
            k.touch = panel;
            controls.movement(&k);
            controls.send(&mut client)?;
            k.finish();
            panel = std::mem::take(&mut k.touch);
            if let Some(s) = client.snapshot()
                && let Some(id) = s.local_id()
                && let Some(ch) = s.get(CHARACTER, id)
            {
                hook |= ch[9] == 5;
                jumped |= ch[4] < -500;
                if client.stats(id).is_some_and(|st| st.finishes > 0) {
                    anyhow::ensure!(hook && jumped, "missing touch hook or jump");
                    return Ok(());
                }
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        anyhow::bail!("touch run did not finish")
    }
}
