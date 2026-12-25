//! Spectator targets are scoped to one connection. Keep a stable roster while
//! the key is held and recheck identity before sending a selection.
use super::{
    ui::{INK, MINT, MUTED, center, fit, text},
    *,
};
use anyhow::ensure;
use rivive::snapshot::{CHARACTER, Flag, Snapshot};

mod locations;
pub(super) use locations::Locations;
mod multiview;
pub(super) use multiview::MultiView;
const PAGE: usize = 16;

// UI-only IDs, never sent as player IDs.
const RED_FLAG: i32 = -3;
const BLUE_FLAG: i32 = -4;

fn flag_id(flag: Flag) -> i32 {
    match flag {
        Flag::Red => RED_FLAG,
        Flag::Blue => BLUE_FLAG,
    }
}
pub(super) fn flag_for(id: i32) -> Option<Flag> {
    match id {
        RED_FLAG => Some(Flag::Red),
        BLUE_FLAG => Some(Flag::Blue),
        _ => None,
    }
}
pub(super) fn flag_label(flag: Flag, ru: bool) -> &'static str {
    let tr = language(ru);
    match flag {
        Flag::Red => tr("Red flag", "Красный флаг"),
        Flag::Blue => tr("Blue flag", "Синий флаг"),
    }
}
pub(super) fn parse_target(arg: &str) -> Result<i32> {
    match arg.trim() {
        "red" => Ok(RED_FLAG),
        "blue" => Ok(BLUE_FLAG),
        arg => {
            let id = arg.parse().context("spectate <id|red|blue>")?;
            ensure!((-2..128).contains(&id), "invalid spectator id");
            Ok(id)
        }
    }
}
pub(super) fn target_command(id: i32) -> String {
    match id {
        RED_FLAG => "spectate red".into(),
        BLUE_FLAG => "spectate blue".into(),
        _ => format!("spectate {id}"),
    }
}

pub(super) fn flag_center(c: &Client, s: &Snapshot, flag: Flag, now: Instant) -> Option<Vec2> {
    let team = flag.team();
    // Object IDs need not match team numbers. Some recordings omit off-screen flags.
    s.objects(5)
        .find(|(_, v)| v.get(2) == Some(&(team as i32)))
        .and_then(|(id, _)| c.flag_position(id, now))
        .map(Vec2::from)
        .or_else(|| position(c, s, s.flag_carriers()?[team], now))
        .or_else(|| {
            if s.spectator_flag() != Some(flag) {
                return None;
            }
            Some(Vec2::from(s.spectator_view()?.1.map(|x| x as f32)))
        })
}

pub(super) fn position(c: &Client, s: &Snapshot, id: i32, now: Instant) -> Option<Vec2> {
    if !(0..128).contains(&id) {
        return None;
    }
    c.render_pose(id, now)
        .map(|p| p.position)
        .or_else(|| s.paused_position(id))
        .map(Vec2::from)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Target {
    id: i32,
    name: String,
}
impl Target {
    fn valid(&self, s: &Snapshot, demo: bool) -> bool {
        self.id == -1
            || (demo && self.id == -2)
            || (flag_for(self.id).is_some() && s.with_flags())
            || (eligible(s, self.id, demo) && s.name(self.id) == self.name)
    }
}
fn eligible(s: &Snapshot, id: i32, demo: bool) -> bool {
    (0..128).contains(&id)
        && (demo || s.local_id() != Some(id))
        && s.get(PLAYER_INFO, id).is_some_and(|p| p[2] >= 0)
}
fn roster(c: &Client, s: &Snapshot) -> Vec<Target> {
    let demo = c.playback().is_some();
    let mut list: Vec<_> = s
        .objects(PLAYER_INFO)
        .filter(|(id, _)| eligible(s, *id, demo))
        .map(|(id, _)| Target {
            id,
            name: s.name(id),
        })
        .collect();
    list.sort_by_cached_key(|t| (c.race_team(t.id), t.name.to_lowercase(), t.id));
    list
}
fn cycle(list: &[Target], id: i32, reverse: bool) -> Option<&Target> {
    let at = list.iter().position(|t| t.id == id);
    if reverse {
        at.and_then(|i| i.checked_sub(1))
            .and_then(|i| list.get(i))
            .or_else(|| list.last())
    } else {
        at.and_then(|i| list.get(i + 1)).or_else(|| list.first())
    }
}
fn rect(i: usize) -> Rect {
    let i = i % PAGE;
    Rect::new(
        120. + (i % 2) as f32 * 396.,
        145. + (i / 2) as f32 * 55.,
        388.,
        50.,
    )
}

pub(super) struct Picker {
    list: Vec<Target>,
    selected: usize,
    mouse: Vec2,
    absolute: Option<Vec2>,
    group: Vec<Target>,
    changed: bool,
    auto: bool,
}
impl Picker {
    fn new(mut list: Vec<Target>, id: i32) -> Self {
        list.insert(
            0,
            Target {
                id: -1,
                name: String::new(),
            },
        );
        let selected = list.iter().position(|t| t.id == id).unwrap_or(0);
        let mut picker = Self {
            list,
            selected,
            mouse: Vec2::ZERO,
            absolute: None,
            group: Vec::new(),
            changed: false,
            auto: false,
        };
        picker.point_at(selected);
        picker
    }
    fn inset(&self) -> f32 {
        (8 - self.list.len().min(PAGE).div_ceil(2)) as f32 * 27.5
    }
    fn row(&self, i: usize) -> Rect {
        let mut r = rect(i);
        r.y += self.inset();
        r
    }
    fn auto_button(&self) -> Rect {
        Rect::new(464., 88. + self.inset(), 298., 40.)
    }
    fn point_at(&mut self, i: usize) {
        self.selected = i.min(self.list.len() - 1);
        let r = self.row(self.selected);
        self.mouse = vec2(r.x + 32., r.y + 25.);
    }
    fn move_cursor(&mut self, k: &Keys, demo: bool) {
        let delta = if k.pressed(KeyCode::PageUp) {
            -(PAGE as i32)
        } else if k.pressed(KeyCode::PageDown) {
            PAGE as i32
        } else if k.pressed(KeyCode::ArrowLeft) || k.wheel > 0. {
            -1
        } else if k.pressed(KeyCode::ArrowRight) || k.wheel < 0. {
            1
        } else if k.pressed(KeyCode::ArrowUp) {
            -2
        } else if k.pressed(KeyCode::ArrowDown) {
            2
        } else {
            0
        };
        if delta != 0 {
            self.point_at((self.selected as i32 + delta).max(0) as usize);
        } else {
            let scale = (k.size / vec2(1024., 720.)).min_element().max(0.001);
            if demo || k.pointer_fallback() {
                let position = (k.cursor - k.size * 0.5) / scale + vec2(512., 360.);
                if self.absolute.replace(position) == Some(position) {
                    return;
                }
                self.mouse = position;
            } else if k.motion_delta != Vec2::ZERO {
                self.mouse = (self.mouse + k.motion_delta / scale).clamp(
                    vec2(120., 90. + self.inset()),
                    vec2(903., 579. - self.inset()),
                );
            } else {
                return;
            }
            let start = self.selected / PAGE * PAGE;
            if let Some(i) = (start..(start + PAGE).min(self.list.len()))
                .find(|i| self.row(*i).contains(self.mouse))
            {
                self.selected = i;
            }
        }
    }
    pub fn draw(&self, app: &App, renderer: &Renderer) {
        let c = &renderer.canvas;
        let client = app.active_client();
        let Some(s) = client.snapshot() else { return };
        let demo = client.playback().is_some();
        let tr = language(app.ru);
        c.menu_layout(Vec2::ZERO);
        let inset = self.inset();
        c.draw_rectangle(
            98.,
            75. + inset,
            828.,
            570. - inset * 2.,
            INK.with_alpha(0.97),
        );
        text(
            c,
            tr("Spectate", "Наблюдение"),
            120.,
            120. + inset,
            30,
            WHITE,
        );
        let page = self.selected / PAGE;
        let pages = self.list.len().div_ceil(PAGE);
        let auto = self.auto_button();
        let hover = auto.contains(self.mouse);
        c.rounded(
            auto,
            7.,
            MINT.with_alpha(if self.auto || hover { 0.24 } else { 0.09 }),
        );
        center(
            c,
            tr("Auto multi-view", "Автовыбор группы"),
            auto.x + auto.w / 2.,
            auto.y + 27.,
            19,
            if self.auto || hover { MINT } else { WHITE },
        );
        text(
            c,
            &format!("{} / {}", page + 1, pages),
            810.,
            118. + inset,
            20,
            MUTED,
        );
        for (i, t) in self.list.iter().enumerate().skip(page * PAGE).take(PAGE) {
            let r = self.row(i);
            let active = self.selected == i;
            let valid = t.valid(s, demo);
            let marked = self.group.contains(t);
            let color = if !valid {
                MUTED
            } else if active || marked {
                MINT
            } else {
                WHITE
            };
            c.draw_rectangle(
                r.x,
                r.y,
                r.w,
                r.h,
                color.with_alpha(if active { 0.17 } else { 0.055 }),
            );
            if active {
                c.draw_rectangle(r.x, r.y, 3., r.h, MINT);
            }
            if t.id < 0 {
                let label = if let Some(flag) = flag_for(t.id) {
                    renderer.flag_icon(flag.team(), vec2(r.x + 32., r.y + 25.), 38.);
                    flag_label(flag, app.ru)
                } else if t.id == -2 {
                    tr("Recorded camera", "Камера записи")
                } else {
                    tr("Free view", "Свободная камера")
                };
                text(c, label, r.x + 62., r.y + 32., 19, color);
                continue;
            }
            if valid {
                renderer.player_tee(
                    (s, t.id, 1.),
                    vec2(r.x + 32., r.y + 25.),
                    0.79,
                    0.,
                    Default::default(),
                    0,
                );
            }
            let name = if valid {
                &t.name
            } else {
                tr("Left", "Вышел")
            };
            text(
                c,
                &fit(
                    c,
                    &if app.hud.cl_show_ids != 0 {
                        format!("{}  {}", t.id, name)
                    } else {
                        name.to_string()
                    },
                    240.,
                    18,
                ),
                r.x + 62.,
                r.y + 31.,
                18,
                color,
            );
            if marked {
                text(c, "+", r.x + 360., r.y + 32., 22, MINT);
            }
            if valid && let Some(team) = client.race_team(t.id).filter(|n| *n > 0) {
                text(c, &format!("#{team}"), r.x + 315., r.y + 31., 17, MUTED);
            }
        }
        center(
            c,
            tr(
                "Release to select    ·    Right click to group    ·    PgUp / PgDn    ·    Esc  Cancel",
                "Отпустите для выбора    ·    ПКМ в группу    ·    PgUp / PgDn    ·    Esc  Отмена",
            ),
            512.,
            621. - inset,
            17,
            MUTED,
        );
        if !demo && !app.keys.pointer_fallback() {
            c.draw_circle(self.mouse.x, self.mouse.y, 5., INK);
            c.draw_circle(self.mouse.x, self.mouse.y, 3., MINT);
        }
        c.screen_layout();
    }
}

impl Controls {
    pub(super) fn observed_id(&self, c: &Client, s: &Snapshot) -> Option<i32> {
        if self.multi.count() > 0 {
            return self.multi.solo();
        }
        if c.playback().is_some() {
            if self.camera.is_some() {
                return None;
            }
            if let Some(id) = self.demo_id(s) {
                return (id >= 0).then_some(id);
            }
        }
        if let Some((id, _)) = s.spectator_view() {
            return (id >= 0).then_some(id);
        }
        s.local_id()
    }
    pub(super) fn current_id(&self, c: &Client, s: &Snapshot) -> i32 {
        if c.playback().is_some() {
            self.demo_id(s)
                .unwrap_or(if self.camera.is_some() { -1 } else { -2 })
        } else {
            s.spectator_flag()
                .map(flag_id)
                .unwrap_or_else(|| s.spectator_view().map_or(-1, |v| v.0))
        }
    }
    pub(super) fn demo_id(&self, s: &Snapshot) -> Option<i32> {
        self.demo_target
            .as_ref()
            .filter(|t| t.valid(s, true))
            .map(|t| t.id)
    }
    fn apply_target(&mut self, c: &mut Client, target: Target) -> Result<()> {
        let demo = c.playback().is_some();
        let s = c.snapshot().context("missing player state")?;
        ensure!(
            demo || s.spectating() || s.spectator_view().is_some(),
            "Not spectating"
        );
        let flag = flag_for(target.id);
        ensure!(
            flag.is_none() || c.can_follow_flag(),
            "Flag view requires 0.7 CTF or a CTF demo"
        );
        ensure!(target.valid(s, demo), "Player has left");
        let free = (demo && target.id == -1).then(|| self.center(c, Instant::now()));
        self.multi = MultiView::default();
        self.spec_lock = false;
        self.demo_drag = None;
        if demo || target.id >= 0 || flag.is_some() {
            self.camera = free;
        }
        if demo {
            self.demo_target = (target.id >= 0 || flag.is_some()).then_some(target);
        } else if self.current_id(c, s) != target.id {
            if let Some(flag) = flag {
                c.follow_flag(flag)?;
            } else {
                c.follow((target.id >= 0).then_some(target.id))?;
            }
        }
        Ok(())
    }
    pub(super) fn spectate(
        &mut self,
        c: &mut Client,
        action: Action,
        id: Option<i32>,
    ) -> Result<()> {
        let s = c.snapshot().context("missing player state")?;
        let current = self.current_id(c, s);
        let list = roster(c, s);
        let next = match action {
            Action::Spectate => {
                let id = id.context("spectate <id>")?;
                if id == -1 || flag_for(id).is_some() || (id == -2 && c.playback().is_some()) {
                    return self.apply_target(
                        c,
                        Target {
                            id,
                            name: String::new(),
                        },
                    );
                }
                Some(list.iter().find(|t| t.id == id).context("Unknown player")?)
            }
            Action::SpecClosest => {
                let now = Instant::now();
                let origin = self.center(c, now);
                list.iter()
                    .filter(|t| t.id != current)
                    .filter_map(|t| {
                        let d = position(c, s, t.id, now)?.distance_squared(origin);
                        Some((t, d))
                    })
                    .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.id.cmp(&b.0.id)))
                    .map(|p| p.0)
            }
            _ => cycle(&list, current, action == Action::SpecPrevious),
        };
        if let Some(t) = next {
            self.apply_target(c, t.clone())?;
        }
        Ok(())
    }
    pub(super) fn lock_view(&mut self, c: &mut Client, lock: bool) -> Result<()> {
        if lock {
            let at = self.center(c, Instant::now());
            self.spectate(c, Action::Spectate, Some(-1))?;
            self.camera = Some(at);
        }
        self.spec_lock = lock;
        Ok(())
    }
    pub(super) fn select_spectator(&mut self, c: &mut Client, k: &Keys) -> Result<bool> {
        let Some(s) = c.snapshot() else {
            self.picker = None;
            return Ok(false);
        };
        let demo = c.playback().is_some();
        if !demo && !s.spectating() && s.spectator_view().is_none() {
            self.picker = None;
            return Ok(false);
        }
        if k.pressed(KeyCode::Escape) {
            self.picker = None;
            return Ok(true);
        }
        if k.hit(Action::SpecLock) && self.picker.is_none() {
            self.lock_view(c, !self.spec_lock)?;
            return Ok(true);
        }
        if k.hit(Action::SpecMenu) && !k.held(Action::Scoreboard) && !k.board.active {
            let mut players = roster(c, s);
            if c.can_follow_flag() {
                players.splice(
                    0..0,
                    [RED_FLAG, BLUE_FLAG].map(|id| Target {
                        id,
                        name: String::new(),
                    }),
                );
            }
            if demo {
                players.insert(
                    0,
                    Target {
                        id: -2,
                        name: String::new(),
                    },
                );
            }
            let mut p = Picker::new(players, self.current_id(c, s));
            p.group = self.multi.targets.clone();
            self.picker = Some(p);
        }
        if let Some(p) = &mut self.picker {
            p.move_cursor(k, demo);
            if p.auto_button().contains(p.mouse) && k.clicked() {
                p.auto = !p.auto;
            } else if k.button_pressed(winit::event::MouseButton::Right)
                && !p.auto_button().contains(p.mouse)
                && p.list[p.selected].id >= -1
                && p.list[p.selected].valid(s, demo)
            {
                multiview::toggle(&mut p.group, p.list[p.selected].clone());
                p.changed = true;
                p.auto = false;
            }
            if !k.held(Action::SpecMenu) {
                let p = self.picker.take().unwrap();
                let t = p.list[p.selected].clone();
                if p.auto || (!p.changed && p.auto_button().contains(p.mouse)) {
                    if !self.auto_multiview(c, k)? {
                        c.echo("No group in view");
                    }
                } else if p.changed {
                    if p.group.iter().all(|t| t.valid(s, demo)) {
                        self.set_multiview(c, p.group)?;
                    }
                } else if t.valid(s, demo) {
                    self.apply_target(c, t)?;
                }
            }
            return Ok(true);
        }
        let mut group = None;
        for action in k.actions() {
            match *action {
                Action::SpecAuto => {
                    if !self.auto_multiview(c, k)? {
                        c.echo("No group in view");
                    }
                }
                Action::SpecGroup(id) => {
                    if id >= 0 && !eligible(s, id, demo) {
                        c.echo("Unknown player");
                        return Ok(true);
                    }
                    let targets = group.get_or_insert_with(|| self.multi.targets.clone());
                    multiview::toggle(
                        targets,
                        Target {
                            id,
                            name: s.name(id),
                        },
                    );
                    continue;
                }
                Action::SpecPlayer(id) => {
                    if flag_for(id).is_some() && !c.can_follow_flag() {
                        c.echo("Flag view requires 0.7 CTF or a CTF demo");
                    } else if id == -2 && !demo {
                        c.echo("Recorded camera is available only in demos");
                    } else if id >= 0 && !eligible(s, id, demo) {
                        c.echo("Unknown player");
                    } else {
                        self.spectate(c, Action::Spectate, Some(id))?;
                    }
                }
                _ => continue,
            }
            return Ok(true);
        }
        if let Some(mut targets) = group {
            targets.retain(|t| t.valid(s, demo));
            self.set_multiview(c, targets)?;
            return Ok(true);
        }
        for action in [Action::SpecNext, Action::SpecPrevious, Action::SpecClosest] {
            if k.hit(action.clone()) {
                self.spectate(c, action, None)?;
                return Ok(true);
            }
        }
        Ok(false)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flag_commands_round_trip_and_stay_out_of_groups() {
        for (command, flag) in [("spectate red", Flag::Red), ("spectate blue", Flag::Blue)] {
            let action = Action::parse(command).unwrap();
            assert_eq!(action, Action::SpecPlayer(flag_id(flag)));
            assert_eq!(action.command(), command);
        }
        for bad in [
            "spectate -3",
            "spectate 128",
            "spectate_multiview blue",
            "spectate_multiview -2",
        ] {
            assert!(Action::parse(bad).is_err(), "{bad}");
        }
    }
    #[test]
    fn stable_cycle_and_empty_roster() {
        let list = [9, 1, 7].map(|id| Target {
            id,
            name: String::new(),
        });
        assert_eq!(cycle(&list, -1, false).unwrap().id, 9);
        assert_eq!(cycle(&list, -1, true).unwrap().id, 7);
        assert_eq!(cycle(&list, 7, false).unwrap().id, 9);
        assert_eq!(cycle(&list, 1, true).unwrap().id, 9);
        assert!(cycle(&[], 1, false).is_none());
    }
    #[test]
    fn picker_tracks_selected_player_across_pages() {
        let mut p = Picker::new(
            (0..128)
                .map(|id| Target {
                    id,
                    name: String::new(),
                })
                .collect(),
            127,
        );
        assert_eq!(p.selected, 128);
        p.point_at(500);
        assert_eq!(p.selected, 128);
        assert!(rect(0).contains(p.mouse));
        p.point_at(15);
        assert!(rect(PAGE - 1).contains(p.mouse));
    }
}
