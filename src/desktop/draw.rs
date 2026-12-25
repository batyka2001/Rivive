use super::{
    assets::SKINS,
    ui::{INK, MINT, MUTED, center, fit, text},
    *,
};
use rivive::{
    map::Map,
    snapshot::{CHARACTER, DDNET_CHARACTER, DDNET_LASER, DDNET_PLAYER, GAME_INFO_EX, Snapshot},
};
use std::collections::HashMap;

mod entities;
mod entity_grid;
mod hook_preview;
mod particles;
mod pickup;
mod plates;
mod tee;
mod tee7;
mod weapon;
use tee::Stance;
struct Nameplate {
    movement: (i32, bool),
    id: i32,
    position: Vec2,
    freeze: i32,
    freeze_start: i32,
    tick: i32,
    alpha: f32,
}

// Do not flash the counter for someone cycling through spectator targets.
// The server tick follows demo playback speed, including pauses and seeks.
#[derive(Default, Clone, Copy)]
struct WatchDelay {
    owner: Option<i32>,
    start: i32,
    last: i32,
}

impl WatchDelay {
    fn visible(&mut self, owner: Option<i32>, tick: i32, count: u8) -> bool {
        if count == 0
            || self.owner != owner
            || tick < self.last
            || tick.saturating_sub(self.last) > 50
        {
            self.start = tick;
        }
        self.owner = owner;
        self.last = tick;
        count > 0 && tick.saturating_sub(self.start) >= 50
    }
}

pub(super) struct Renderer {
    fx: particles::System,
    pub(super) canvas: Canvas,
    pub(super) theme: Option<Scene>,
    pub(super) menu_camera: settings::MenuCamera,
    pub(super) start_art: ui::StartArt,
    pub(super) flags: country::Flags,
    pub(super) gui_icons: Texture,
    pub(super) gui_cursor: Texture,
    pub(super) downloads: skin::online::Downloads,
    parts: tee7::Textures,
    pub(super) skins: HashMap<&'static str, skin::Sheets>,
    pub(super) local_skins: HashMap<String, skin::Sheets>,
    pub(super) game: Texture,
    pub(super) hud_sheet: Texture,
    pub(super) entities: Texture,
    entity_grid: entity_grid::Grid,
    trap_icons: std::cell::OnceCell<Option<Texture>>,
    pub(super) particles: Texture,
    pub(super) extras: Texture,
    pub(super) icons: Texture,
    direction: Texture,
    priority: Texture,
    spec_cursor: cursor::Samples,
    watch_delay: std::cell::Cell<WatchDelay>,
}
pub(super) fn game_rect(x: i32, y: i32, w: i32, h: i32) -> Rect {
    Rect::new(
        (x * 32) as f32,
        (y * 32) as f32,
        (w * 32) as f32,
        (h * 32) as f32,
    )
}
pub(super) fn weapon(id: i32) -> Rect {
    match id {
        0 => game_rect(2, 1, 4, 3),
        2 => game_rect(2, 6, 8, 2),
        3 => game_rect(2, 8, 7, 2),
        4 => game_rect(2, 12, 7, 3),
        5 => game_rect(2, 10, 8, 2),
        _ => game_rect(2, 4, 4, 2),
    }
}
pub(super) fn race_time(ms: i64, precise: bool) -> String {
    rivive::snapshot::format_race_time(ms, if precise { 2 } else { 0 })
}
fn visible_split(c: &Client, show_diff: bool) -> Option<&rivive::Split> {
    c.race.split.as_ref().filter(|split| {
        (show_diff || split.time.is_some())
            && c.game_now()
                .saturating_duration_since(split.received)
                .as_secs()
                < 6
    })
}
fn split_text(label: &str, split: &rivive::Split, show_diff: bool, digits: usize) -> String {
    let mut msg = label.to_owned();
    if let Some(time) = split.time {
        msg.push_str(&format!(
            "   {}",
            rivive::snapshot::format_race_time(time, digits)
        ));
    }
    if show_diff {
        let precision = if split.time.is_some() {
            digits.min(3)
        } else {
            3
        };
        let diff = split.difference.unsigned_abs();
        let sign = if split.difference < 0 { '-' } else { '+' };
        msg.push_str(&format!("   {sign}{}", diff / 1000));
        if precision > 0 {
            let fraction = format!("{:03}", diff % 1000);
            msg.push('.');
            msg.push_str(&fraction[..precision]);
        }
    }
    msg
}
fn ping_label(reported: Option<i32>, rtt: Option<Duration>) -> String {
    match (reported, rtt) {
        (Some(n), _) if n > 0 => format!("{n} ms"),
        (_, Some(t)) => format!("{} ms", t.as_millis()),
        (Some(0), None) => "0 ms".into(),
        _ => "– ms".into(),
    }
}
impl Renderer {
    pub fn new(canvas: Canvas) -> Result<Self> {
        Ok(Self {
            theme: None,
            menu_camera: Default::default(),
            fx: Default::default(),
            start_art: ui::StartArt::load(&canvas)?,
            flags: country::Flags::load(&canvas)?,
            gui_cursor: canvas.png(include_bytes!("../../assets/gui_cursor.png"))?,
            gui_icons: canvas.png(include_bytes!("../../assets/gui_icons.png"))?,
            local_skins: Default::default(),
            downloads: Default::default(),
            parts: tee7::Textures::new(&canvas)?,
            skins: SKINS
                .iter()
                .map(|&(name, data)| Ok((name, skin::Sheets::load(&canvas, data)?)))
                .collect::<Result<_>>()?,
            direction: canvas.png(include_bytes!("../../assets/arrow.png"))?,
            spec_cursor: Default::default(),
            watch_delay: Default::default(),
            priority: canvas.png(include_bytes!("../../assets/strong_weak.png"))?,
            hud_sheet: canvas.png(include_bytes!("../../assets/hud.png"))?,
            game: canvas.png(include_bytes!("../../assets/game.png"))?,
            extras: canvas.png(include_bytes!("../../assets/extras.png"))?,
            particles: canvas.png(include_bytes!("../../assets/particles.png"))?,
            icons: canvas.png(include_bytes!("../../assets/emoticons.png"))?,
            entities: canvas.png(include_bytes!("../../assets/entities.png"))?,
            entity_grid: Default::default(),
            trap_icons: Default::default(),
            canvas,
        })
    }
    pub(super) fn editor_atlas(&self) -> &Texture {
        self.trap_icons
            .get_or_init(|| {
                self.canvas
                    .png(include_bytes!("../../assets/entities_default.png"))
                    .ok()
            })
            .as_ref()
            .unwrap_or(&self.entities)
    }
    pub(super) fn editor_tile(&self, id: u8, flags: u8, p: Vec2, size: f32, alpha: f32) {
        if id == 192 {
            self.tee(
                ("default", None, alpha),
                p,
                size / 47.,
                0.,
                Stance::default(),
                0,
            );
        } else if id != 0 {
            // Gameplay packs such as Comfort leave map construction markers
            // transparent. Only upload the editor atlas when actually needed.
            let atlas = if id >= 192 {
                self.editor_atlas()
            } else {
                &self.entities
            };
            self.canvas.quad(
                Some(atlas),
                [Vec2::ZERO, Vec2::X, Vec2::Y, Vec2::ONE].map(|v| p + (v - 0.5) * size),
                scene::tile_uv(id, flags),
                [WHITE.with_alpha(alpha); 4],
                None,
            );
        }
    }
    fn entity_view(
        &mut self,
        view: View,
        map: &std::sync::Arc<Map>,
        options: &settings::Options,
        alpha: f32,
    ) {
        let z = view.scale;
        let size = 32. * z;
        let show = options.cl_text_entities != 0 && size >= options.gfx_text_overlay as f32;
        let font =
            (size * 0.49 * options.cl_text_entities_size as f32 / 100.).clamp(4., 48.) as u16;
        let (xs, ys) = view.tiles();
        let (x0, y0) = ((*xs.start()).max(0), (*ys.start()).max(0));
        let (x1, y1) = (
            (*xs.end()).min(map.width as i32 - 1),
            (*ys.end()).min(map.height as i32 - 1),
        );
        if x0 > x1 || y0 > y1 {
            return;
        }
        let (w, h) = (x1 - x0 + 1, y1 - y0 + 1);
        if size < 9. && w * h > 32768 && self.draw_entity_grid(view, map, alpha, [x0, y0, w, h]) {
            return;
        }
        for y in y0..=y1 {
            for x in x0..=x1 {
                let i = y as usize * map.width + x as usize;
                let p = view.screen(vec2(x as f32, y as f32) * 32. + Vec2::splat(16.));
                let label = |n: u8, dy: f32, tint: Color| {
                    if show && n > 0 {
                        let s = n.to_string();
                        let px = if n >= 100 { font * 2 / 3 } else { font };
                        center(
                            &self.canvas,
                            &s,
                            p.x,
                            p.y + dy * size + px as f32 * 0.34,
                            px,
                            tint.with_alpha(alpha),
                        );
                    }
                };
                let sw = map.switch.get(i).copied().unwrap_or_default();
                let tele = map.tele.get(i).copied().unwrap_or_default();
                let tune = map.tune.get(i).copied().unwrap_or_default();
                for [id, flags] in entity_grid::cells(map, i) {
                    if id > 0 && id < 190 {
                        self.editor_tile(id, flags, p, size, alpha);
                    }
                }
                if tele[1] != 0 {
                    label(
                        tele[0],
                        0.,
                        if matches!(tele[1], 27 | 30) {
                            MINT
                        } else {
                            PINK
                        },
                    );
                }
                if sw[1] != 0 {
                    label(sw[0], -0.23, WHITE);
                    label(sw[3], 0.23, MINT);
                }
                if tune[1] != 0 {
                    label(tune[0], 0., WHITE);
                }
                if let Some(t) = map.speedup.get(i)
                    && t[0] > 0
                {
                    self.speedup_arrow(p, z, t, alpha);
                    label(t[0], -0.23, WHITE);
                    label(t[1], 0.23, WHITE);
                }
            }
        }
    }
    fn player_hook(&self, view: View, p: Vec2, endpoint: Option<[f32; 2]>, tint: Color) {
        let z = view.scale;
        if let Some(endpoint) = endpoint {
            let hook = view.screen(endpoint.into());
            let dir = (hook - p).normalize_or_zero();
            let len = (hook - p).length() / z;
            let angle = dir.to_angle();
            for i in 1..((len / 12.) as i32).min(100) {
                self.canvas.sprite(
                    &self.game,
                    game_rect(2, 0, 1, 1),
                    p + dir * i as f32 * 12. * z,
                    Vec2::splat(22. * z),
                    angle,
                    false,
                    tint,
                );
            }
            self.canvas.sprite(
                &self.game,
                game_rect(3, 0, 2, 1),
                hook,
                vec2(32., 16.) * z,
                angle,
                false,
                tint,
            );
        }
    }
    pub(super) fn weapon_icon(&self, id: i32, p: Vec2) {
        let rect = weapon(id);
        self.canvas.sprite(
            &self.game,
            rect,
            p,
            vec2(44., 44. * rect.h / rect.w),
            0.,
            false,
            WHITE,
        );
    }
    fn ghost(
        &self,
        ghost: &rivive::ghost::Ghost,
        pose: rivive::ghost::GhostPose,
        view: View,
        alpha: f32,
    ) {
        let p = view.screen(pose.position.into());
        let z = view.scale;
        let tint = WHITE.with_alpha(alpha);
        self.player_hook(view, p, pose.hook, tint);
        self.player_weapon(p, z, pose.angle, pose.weapon, pose.attack_age as f32, tint);
        let step = Stance::moving(
            pose.position[0],
            if pose.moving { 200 } else { 0 },
            0,
            false,
        );
        self.tee(
            (&ghost.skin(), ghost.colors(), alpha),
            p,
            z,
            pose.angle,
            step,
            0,
        );
        let label = format!(
            "{}   {}",
            ghost.owner,
            race_time(i64::from(ghost.time_ms), true)
        );
        center(
            &self.canvas,
            &label,
            p.x,
            p.y - 42. * z,
            15,
            MINT.with_alpha(alpha.sqrt()),
        );
    }
    fn players(
        &mut self,
        s: &Snapshot,
        c: &Client,
        view: View,
        app: &App,
        now: Instant,
    ) -> Vec<Nameplate> {
        let mut labels = Vec::new();
        let local = s.local_id();
        let z = view.scale;
        let partner = app.partner_client();
        let partner_id = partner
            .and_then(Client::snapshot)
            .and_then(Snapshot::local_id);
        let preview = hook_preview::Overlay::new(app, c, view);
        let render_tick = c.render_tick(now);
        let keep_frozen_skin = s
            .extended(GAME_INFO_EX)
            .any(|(_, data)| matches!(data,[_,version,flags,..] if *version>=9 && flags&(1<<8)!=0));
        for (id, pos) in s.paused_players() {
            let p = view.screen(pos.into());
            if (p - view.half)
                .abs()
                .cmpgt(view.half + Vec2::splat(z * 100.))
                .any()
            {
                continue;
            }
            let alpha = if c.other_team(id) {
                app.keys.camera.cl_show_others_alpha as f32 / 100.
            } else {
                1.
            };
            if alpha > 0. {
                self.tee(("x_spec", None, alpha), p, z, 0., Stance::default(), 5);
                labels.push(Nameplate {
                    id,
                    position: p,
                    alpha: alpha * 0.4,
                    movement: (0, false),
                    freeze: 0,
                    freeze_start: -1,
                    tick: s.tick,
                });
            }
        }
        // Keep the observed tee visible even when several tees overlap.
        let last = app.controls.observed_id(c, s).or(local);
        let others = s.objects(CHARACTER).filter(|(id, _)| Some(*id) != last);
        let own = last.and_then(|id| s.get(CHARACTER, id).map(|ch| (id, ch)));
        for (id, ch) in others.chain(own) {
            let mine = Some(id) == local;
            let alpha = if !mine && c.other_team(id) {
                app.keys.camera.cl_show_others_alpha as f32 / 100.
            } else {
                1.
            };
            if alpha == 0. {
                continue;
            }
            let Some(pose) = c.render_pose(id, now) else {
                continue;
            };
            let p = view.screen(Vec2::from(pose.position));
            if let Some(preview) = &preview {
                preview.draw(
                    &self.canvas,
                    id,
                    pose,
                    ch[15],
                    alpha,
                    Some(id) == partner_id,
                );
            }
            self.player_hook(view, p, pose.hook, WHITE.with_alpha(alpha));
            if (p - view.half)
                .abs()
                .cmpgt(view.half + Vec2::splat(z * 100.))
                .any()
            {
                continue;
            }
            let [tx, ty] = app.controls.input.target;
            let angle = if mine && c.playback().is_none() {
                (ty as f32).atan2(tx as f32)
            } else {
                pose.angle
            };
            let self_client = if mine {
                Some(c)
            } else if Some(id) == partner_id
                && c.prediction_options().get("cl_predict_dummy") == Some(1)
            {
                partner
            } else {
                None
            };
            let active = self_client.and_then(Client::predicted_weapons).map_or(
                ch[19],
                |(weapon, owned)| {
                    // Preserve the server's ninja jetpack skin for the gun.
                    if ch[19] == 5
                        && weapon == 1
                        && owned & (1 << 5) == 0
                        && s.extended_get(DDNET_CHARACTER, id)
                            .is_some_and(|ext| ext.first().is_some_and(|flags| flags & 2 != 0))
                    {
                        5
                    } else {
                        weapon
                    }
                },
            );
            let age = self_client
                .and_then(|client| client.predicted_attack_age(now))
                .unwrap_or_else(|| {
                    if ch[21] <= 0 {
                        f32::INFINITY
                    } else {
                        (render_tick - f64::from(ch[21])).max(0.) as f32
                    }
                });
            let status = s
                .extended_get(DDNET_PLAYER, id)
                .and_then(|v| v.first())
                .copied()
                .unwrap_or(0);
            let step = Stance::player(app, c, pose.position, ch, status & 3 != 0, angle);
            let ext = s.extended_get(DDNET_CHARACTER, id).unwrap_or_default();
            let (freeze_start, freeze, tick) = self_client
                .and_then(Client::predicted_freeze)
                .unwrap_or_else(|| {
                    (
                        ext.get(7).copied().unwrap_or(-1),
                        ext.get(1).copied().unwrap_or_default(),
                        s.tick,
                    )
                });
            let frozen = freeze < 0 || freeze > tick;
            let flags = ext.first().copied().unwrap_or_default();
            let pos = Vec2::from_array(pose.position);
            if frozen || flags & (1 << 20) != 0 {
                self.fx.snow(pos + step.body, alpha);
            }
            if flags & (1 << 25) != 0 {
                self.fx.sparkle(pos + step.body, alpha);
            }
            if self.fx.stepped() && c.skidding(pose.position, ch) {
                self.fx.skid(
                    pos,
                    ch[6].signum() as f32,
                    (ch[3] as f32).hypot(ch[4] as f32) / 256.,
                    alpha,
                );
            }
            let ninja = app.hud.cl_show_ninja != 0 && (active == 5 || frozen && !keep_frozen_skin);
            let style = tee7::Appearance::player(s, id, alpha, ninja);
            if let Some(hook) = pose.hook {
                let dir = (Vec2::from(hook) - Vec2::from(pose.position)).normalize_or_zero();
                self.hand(&style, p, z, dir, -1);
            }
            if !frozen
                && let Some(base) = self.player_weapon(
                    p + (step.weapon_offset() + app.hud.gun_offset(active)) * z,
                    z,
                    angle,
                    active,
                    age,
                    WHITE.with_alpha(alpha),
                )
            {
                if active == 5 {
                    self.fx.shine(
                        pos + (base - p) / z + vec2(angle.cos().signum() * 32., 0.),
                        vec2(32., 12.),
                        alpha,
                    );
                }
                if active == 5 && age <= 50. / 6. {
                    let motion = self_client
                        .unwrap_or(c)
                        .ninja_motion(id)
                        .unwrap_or([1., 0.]);
                    self.ninja_trail(p, z, Vec2::from_array(motion), age, WHITE.with_alpha(alpha));
                }
                self.hand(&style, base, z, Vec2::from_angle(angle), active);
            }
            if let Some(opacity) = app.hud.shadow_alpha(mine)
                && let Some(server) = c.server_position(id, now)
            {
                let shadow = tee7::Appearance::player(s, id, opacity, ninja);
                self.draw_player(
                    &shadow,
                    view.screen(Vec2::from(server)),
                    z,
                    angle,
                    step,
                    ch[20],
                );
            }
            self.draw_player(&style, p, z, angle, step, ch[20]);
            let afk = status & 1 != 0;
            if afk && app.hud.cl_afk_emote != 0 && Some(id) != partner_id || !afk && ch[15] & 4 != 0
            {
                self.icon(
                    if afk { 12 } else { 4 },
                    p + vec2(24., -40.) * z,
                    32. * z,
                    alpha,
                );
            }
            let movement = if c.playback().is_none() && mine {
                app.controls.displayed_move
            } else if c.playback().is_none()
                && Some(id) == partner_id
                && let Some(d) = &app.dummy
            {
                d.other.displayed_move
            } else {
                (ch[6], ch[7] & 1 != 0)
            };
            labels.push(Nameplate {
                movement,
                id,
                position: p,
                freeze,
                freeze_start,
                tick,
                alpha,
            });
        }
        labels
    }

    fn nameplates(&self, labels: Vec<Nameplate>, app: &App, c: &Client, s: &Snapshot, z: f32) {
        let layout = plates::Layout::new(app, c, s, z);
        for label in labels {
            let Nameplate {
                id,
                position: p,
                freeze,
                freeze_start,
                tick,
                alpha,
                ..
            } = label;
            let opt = &app.hud;
            let size = (18. * z).clamp(13., 24.) as u16;
            let y = self.draw_plate(&layout, &label);
            if opt.cl_showemotes != 0
                && let Some(&(icon, time)) = c.emoticons.get(&id)
                && c.chat.show_emoticon(s, id)
            {
                let t = c.game_now().saturating_duration_since(time).as_secs_f32();
                let scale = (t * 8.).min((2. - t) * 5.).clamp(0., 1.);
                self.icon(icon, vec2(p.x, y - 42. * z), 55. * z * scale, alpha);
            }
            if freeze > tick && freeze_start > 0 && freeze_start < freeze {
                let alpha = opt.bar_alpha(
                    s.extended_get(DDNET_CHARACTER, id).unwrap_or_default(),
                    alpha,
                );
                if alpha == 0. {
                    continue;
                }
                {
                    let width = (56. * z).clamp(35., 90.);
                    let left = (i64::from(freeze) - i64::from(tick)) as f32
                        / (freeze - freeze_start) as f32;
                    let top = p.y + 32. * z;
                    self.canvas.draw_rectangle(
                        p.x - width / 2. - 1.,
                        top - 1.,
                        width + 2.,
                        6.,
                        INK.with_alpha(alpha),
                    );
                    self.canvas.draw_rectangle(
                        p.x - width / 2.,
                        top,
                        width * left.clamp(0., 1.),
                        4.,
                        SKYBLUE.with_alpha(alpha),
                    );
                }

                center(
                    &self.canvas,
                    &format!("{:.1}", (i64::from(freeze) - i64::from(tick)) as f32 / 50.),
                    p.x,
                    y,
                    size,
                    SKYBLUE.with_alpha(alpha),
                );
            }
        }
    }
    fn icon(&self, id: i32, p: Vec2, size: f32, alpha: f32) {
        let u = self.icons.width() / 4.;
        self.canvas.sprite(
            &self.icons,
            Rect::new((id % 4) as f32 * u, (id / 4) as f32 * u, u, u),
            p,
            Vec2::splat(size),
            0.,
            false,
            WHITE.with_alpha(alpha),
        );
    }
    pub fn world(&mut self, app: &App, center: Vec2, now: Instant) {
        self.entity_grid.release_unused();
        let c = app.active_client();
        let Some(s) = c.snapshot() else { return };
        let view = View::new(center, app.view_zoom(), self.canvas.size);
        let z = view.scale;
        let overlay = app.options.cl_overlay_entities;
        let map = app.map.as_ref().filter(|m| overlay < 100 && m.has_art());
        let alpha = if map.is_some() {
            overlay as f32 / 100.
        } else {
            1.
        };
        self.canvas.clear_background(settings::color(if alpha > 0. {
            app.options.cl_background_entities_color
        } else {
            app.options.cl_background_color
        }));
        let time = (c.render_tick(now) * 20.) as i64;
        if overlay == 100
            && let Some(bg) = app.entity_background.scene(app.map.as_ref())
        {
            bg.draw_background(&self.canvas, view, app.view_zoom(), time, &app.options);
        }
        if let Some(scene) = map {
            scene.draw(&self.canvas, view, app.view_zoom(), time, false);
        }
        if alpha > 0.
            && let Some(m) = &c.map
        {
            self.entity_view(view, m, &app.options, alpha);
        }
        self.begin_effects(c, s, app);
        self.fx.draw(self, view, true);
        for (id, l) in s
            .objects(3)
            .chain(s.extended(DDNET_LASER).filter(|(_, l)| l.len() >= 5))
        {
            if l.len() >= 7 && c.beam_replaced(id, now) {
                continue;
            }
            if self.map_laser(app, view, id, l, now) {
                continue;
            }
            let to = vec2(l[0] as f32, l[1] as f32);
            let from = vec2(l[2] as f32, l[3] as f32);
            let colors = app.options.laser(l.get(6).copied().unwrap_or_default(), 0);
            let alpha = if l.get(5).is_some_and(|&id| id >= 0 && c.other_team(id)) {
                app.keys.camera.cl_show_others_alpha as f32 / 100.
            } else {
                1.
            };
            let tick = c.render_tick(now);
            let width = c.laser_width(from.into(), tick - f64::from(l[4]));
            self.rifle(
                view,
                [from, to],
                (colors.0.with_alpha(alpha), colors.1.with_alpha(alpha)),
                width,
                tick,
            );
        }
        if let Some(beam) = c.predicted_laser(now) {
            self.rifle(
                view,
                beam.segment.map(Vec2::from_array),
                app.options.laser(i32::from(beam.shotgun), 0),
                beam.width,
                c.render_tick(now),
            );
        }
        for (id, flag) in s.objects(5) {
            let source = game_rect(if flag[2] == 0 { 16 } else { 12 }, 8, 4, 8);
            let Some(pos) = c.flag_position(id, now) else {
                continue;
            };
            let p = view.screen(Vec2::from_array(pos) - vec2(0., 31.5));
            self.canvas
                .sprite(&self.game, source, p, vec2(42., 84.) * z, 0., false, WHITE);
        }
        for shot in c.render_projectiles(now) {
            let kind = shot.weapon;
            let p = view.screen(shot.position.into());
            if (p - view.half)
                .abs()
                .cmpgt(view.half + Vec2::splat(z * 100.))
                .any()
            {
                continue;
            }
            let alpha = if shot.owner.is_some_and(|id| c.other_team(id)) {
                app.keys.camera.cl_show_others_alpha as f32 / 100.
            } else {
                1.
            };
            if alpha <= 0. {
                continue;
            }
            let tint = WHITE.with_alpha(alpha);
            self.fx.trail(&shot, tint);
            self.canvas.sprite(
                &self.game,
                match kind {
                    2 => game_rect(10, 6, 2, 2),
                    3 => game_rect(10, 8, 2, 2),
                    _ => game_rect(6, 4, 2, 2),
                },
                p,
                Vec2::splat(28. * z),
                shot.angle,
                false,
                tint,
            );
        }
        let phase = (time as f64 * 0.002 % std::f64::consts::TAU) as f32;
        for (id, sprite) in pickup::sprites(s, app.hud.cl_freeze_hearts != 0) {
            if sprite.switch > 0
                && !c.super_mode()
                && !c.switch_active(sprite.switch)
                && entities::blinking(s.tick, 0)
            {
                continue;
            }
            let pos = sprite.position + Vec2::from_array(c.pickup_offset(id, now));
            let offset = Vec2::from_angle(phase + (pos.x + pos.y) / 32.) * 2.5;
            let screen = view.screen(pos + offset);
            if (screen - view.half)
                .abs()
                .cmpgt(view.half + Vec2::splat(z * 80.))
                .any()
            {
                continue;
            }
            if sprite.ninja {
                self.fx.shine(pos + offset, sprite.size.abs(), 1.);
            }
            self.canvas.sprite(
                &self.game,
                sprite.source,
                screen,
                sprite.size * z,
                sprite.angle,
                false,
                WHITE,
            );
        }
        if app.show_ghost && app.ghost_alpha > 0 {
            for (ghost, pose) in c.ghost_poses(c.render_tick(now)) {
                self.ghost(ghost, pose, view, f32::from(app.ghost_alpha) / 100.);
            }
        }
        let labels = self.players(s, c, view, app, now);
        self.fx.draw(self, view, false);
        if let Some(scene) = map {
            scene.draw(&self.canvas, view, app.view_zoom(), time, true);
        }
        self.nameplates(labels, app, c, s, z);
        let visible = if app.exporting {
            app.hud.cl_video_showhud != 0
        } else {
            app.hud.cl_showhud != 0
        };
        if (app.keys.game_menu || app.pause.child) && app.reports.drawing.is_none() {
            return;
        }
        if visible {
            self.indicators(app, c, s, now);
        }
        let follow = self.spec_cursor.follow(app, c, s, view, now);
        if let Some((weapon, position, alpha)) = follow
            && app.reports.drawing.is_none()
            && !app.controls.input.scoreboard
            && !app.controls.stats
            && (!app.exporting || visible)
        {
            self.draw_cursor(weapon, position, alpha);
        }
        self.hud(app, c, s);
        app.draw_touch(&self.canvas);
        app.draw_welcome(&self.canvas);
        app.draw_alert(&self.canvas);
    }
    // HUD panels are scaled, event text stays in screen pixels.
    fn below_status(&self, app: &App) -> f32 {
        if app.exporting {
            return 12.;
        }
        let height = if app.dummy.is_some() && app.hud.cl_showhud_dummy_actions != 0 {
            66.
        } else {
            46.
        };
        height * self.canvas.hud_scale(app.keys.camera.cl_hud_scale) + app.touch_margin(true, false)
    }
    fn recording_label(app: &App, c: &Client) -> Option<&'static str> {
        let rec = app
            .client
            .as_ref()
            .is_some_and(|c| c.recording() || c.auto_recording() || c.race_recording());
        match (rec, c.ghost_recording()) {
            (true, true) => Some("REC   GHOST"),
            (true, false) => Some("REC"),
            (false, true) => Some("GHOST"),
            _ => None,
        }
    }
    fn event_top(&self, app: &App, c: &Client) -> f32 {
        let timer = 32. * self.canvas.hud_scale(app.keys.camera.cl_hud_scale);
        (timer
            + if Self::recording_label(app, c).is_some() {
                25.
            } else {
                4.
            })
        .max(46.)
    }
    fn broadcast_height(app: &App, c: &Client) -> f32 {
        c.broadcast
            .as_ref()
            .filter(|_| app.show_broadcasts())
            .map_or(0., |(s, _)| s.lines().take(3).count() as f32 * 23.)
    }
    fn indicators(&self, app: &App, c: &Client, s: &Snapshot, now: Instant) {
        let opt = &app.hud;
        let canvas = &self.canvas;
        let local = s.local_id();
        let tr = language(app.ru);
        let target = app.controls.observed_id(c, s);
        let scale = canvas.hud_scale(app.keys.camera.cl_hud_scale);
        let size = canvas.hud_layout(app.keys.camera.cl_hud_scale);
        let w = size.x;
        let equipment_bottom = target.map_or(0., |id| self.equipment(app, c, s, id));
        let status_bottom = self.round_status(app, c, s, size, equipment_bottom);
        let top = app.touch_margin(true, false) / scale;
        let right = |msg: &str, y: f32, font: u16, tint: Color| {
            canvas.outlined(msg, w - 9. - canvas.width(msg, font), y, font, tint);
        };
        if !app.exporting {
            let reported = local.and_then(|id| s.get(PLAYER_INFO, id)).map(|v| v[4]);
            let measured = c
                .server_latency()
                .or_else(|| app.client.as_ref().and_then(Client::server_latency));
            let mut perf = ping_label(reported, measured);
            if opt.cl_showpred != 0
                && let Some(n) = c.network_stats()
            {
                perf.push_str(&format!("    pred {} ms", n.prediction_ms));
            }
            if opt.cl_showfps != 0 {
                perf.push_str(&format!("    {} FPS", canvas.fps));
            }
            let font = if canvas.width(&perf, 15) > w * 0.39 {
                13
            } else {
                15
            };
            right(&perf, top + 22., font, WHITE);
            let mut map = fit(canvas, &c.map_name, 165., 14);
            let n = s
                .spectator_count_without(app.partner_client().and_then(Client::snapshot))
                .unwrap_or_default();
            let mut delay = self.watch_delay.get();
            let visible = delay.visible(local, s.tick, n);
            self.watch_delay.set(delay);
            if opt.cl_showhud_spectator_count != 0 && visible {
                map.push_str(&format!("    {} {n}", tr("Spec", "Зрит.")));
            }
            right(&map, top + 41., 14, WHITE);
        }
        if !app.exporting
            && (opt.cl_show_local_time_always != 0
                || app.controls.input.scoreboard
                || scoreboard::automatic(app, c, s))
        {
            let clock = chrono::Local::now().format("%H:%M").to_string();
            let x = w * 3. / 7. - 65.;
            canvas.rounded(Rect::new(x, -5., 58., 30.), 7., BLACK.with_alpha(0.4));
            canvas.outlined(
                &clock,
                x + (58. - canvas.width(&clock, 15)) * 0.5,
                17.,
                15,
                WHITE,
            );
        }
        if opt.cl_showrecord != 0 {
            let records = [
                (
                    tr("Server best", "Рекорд сервера"),
                    s.map_best().or(c.race.server_best),
                ),
                (
                    tr("Personal best", "Личный рекорд"),
                    local
                        .and_then(|id| s.player_time(id))
                        .or(c.race.personal_best),
                ),
            ];
            let y = (size.y * 0.25).max(status_bottom + 20.);
            for (i, (label, value)) in records.into_iter().enumerate() {
                if let Some(ms) = value.filter(|&n| n >= 0) {
                    canvas.outlined(
                        &format!(
                            "{label}   {}",
                            rivive::snapshot::format_race_time(ms, s.race_precision())
                        ),
                        10.,
                        y + i as f32 * 18.,
                        15,
                        WHITE,
                    );
                }
            }
        }

        // Stack from the bottom edge in the same coordinate system as the
        // equipment, reserving physical pixels only for the demo and chat UI.
        let mut bottom = size.y
            - app.touch_margin(true, true) / scale
            - if c.playback().is_some() && !app.exporting && !app.demo_panel.hidden {
                138. / scale
            } else if app.controls.chat.is_some() {
                60. / scale
            } else {
                10.
            };
        if opt.cl_showhud_spectator != 0
            && c.playback().is_none()
            && (s.spectating() || s.spectator_view().is_some())
            && app.controls.chat.is_none()
        {
            let (title, action) = match s.spectator_view() {
                _ if app.controls.spec_lock => (
                    tr("Camera locked", "Камера закреплена").to_owned(),
                    format!(
                        "{} {}",
                        app.key(Action::SpecLock),
                        tr("unlock", "отпустить")
                    ),
                ),
                _ if app.controls.multi.count() > 0 => (
                    format!(
                        "{}  {}/{}",
                        tr("Multi-view", "В группе"),
                        app.controls.multi.visible_count(),
                        app.controls.multi.count()
                    ),
                    format!("{} {}", app.key(Action::Hook), tr("free view", "камера")),
                ),
                _ if let Some(flag) = s.spectator_flag() => {
                    let label = spectator::flag_label(flag, app.ru);
                    let title = match s.flag_carriers().map(|ids| ids[flag.team()]) {
                        Some(id @ 0..=127) => format!("{label}  ·  {}", s.name(id)),
                        _ => label.to_owned(),
                    };
                    (
                        title,
                        format!("{} {}", app.key(Action::Hook), tr("free view", "камера")),
                    )
                }
                Some((id, _)) if id >= 0 => (
                    format!("{}  {}", tr("Spectating", "Наблюдение"), s.name(id)),
                    format!(
                        "{} {}   {} {}",
                        app.key(Action::Fire),
                        tr("next", "далее"),
                        app.key(Action::Hook),
                        tr("free view", "камера")
                    ),
                ),
                _ => (
                    tr("Free view", "Свободная камера").to_owned(),
                    format!(
                        "{} {} {} {}   {} {}",
                        app.key(Action::Jump),
                        app.key(Action::Left),
                        app.key(Action::Preview),
                        app.key(Action::Right),
                        app.key(Action::Fire),
                        tr("follow", "следить")
                    ),
                ),
            };
            let hint = format!(
                "{}   {} {}   {} {}",
                action,
                app.key(Action::SpecMenu),
                tr("pick", "выбор"),
                app.key(Action::Spectate),
                tr("play", "играть")
            );
            let title = fit(canvas, &title, w * 0.52, 16);
            let hint = fit(canvas, &hint, w * 0.52, 13);
            let width = canvas.width(&title, 16).max(canvas.width(&hint, 13)) + 24.;
            canvas.rounded(
                Rect::new(w - width, bottom - 48., width + 10., 48.),
                9.,
                BLACK.with_alpha(0.52),
            );
            right(&title, bottom - 28., 16, WHITE);
            right(&hint, bottom - 8., 13, WHITE);
            bottom -= 54.;
        }
        if opt.cl_showhud_score != 0 {
            bottom = self.match_scores(app, s, w, bottom);
        }
        if (opt.cl_showhud_player_position
            | opt.cl_showhud_player_speed
            | opt.cl_showhud_player_angle)
            != 0
        {
            let pos = if opt.cl_showhud_player_position == 0 {
                None
            } else if let Some(id) = target {
                c.server_position(id, now).or_else(|| s.paused_position(id))
            } else if app.controls.multi.count() == 0
                && (app.controls.camera.is_some() || s.spectating() || s.spectator_view().is_some())
            {
                Some(app.controls.center(c, now).to_array())
            } else {
                None
            }
            .map(|pair| pair.map(|p| p / 32.));
            let speed = target
                .filter(|_| opt.cl_showhud_player_speed != 0)
                .and_then(|id| c.hud_speed_at(id, now));
            let angle = target
                .filter(|_| opt.cl_showhud_player_angle != 0)
                .and_then(|id| c.render_pose(id, now));
            let height = 8.
                + 55. * (u8::from(pos.is_some()) + u8::from(speed.is_some())) as f32
                + if angle.is_some() { 20. } else { 0. };
            if height > 8. {
                bottom -= height;
                canvas.rounded(
                    Rect::new(w - 150., bottom, 160., height),
                    9.,
                    BLACK.with_alpha(0.46),
                );
                let mut y = bottom + 17.;
                for (title, pair) in [
                    (tr("Position", "Координаты"), pos),
                    (tr("Speed", "Скорость"), speed),
                ] {
                    if let Some([x, yv]) = pair {
                        canvas.outlined(title, w - 141., y, 14, WHITE);
                        for (axis, value) in [("X", x), ("Y", yv)] {
                            y += 17.;
                            canvas.outlined(axis, w - 141., y, 14, WHITE);
                            right(&format!("{value:.2}"), y, 14, WHITE);
                        }
                        y += 21.;
                    }
                }
                if let Some(pose) = angle {
                    let [x, yv] = app.controls.input.target;
                    let a = if target == local && c.playback().is_none() {
                        (yv as f32).atan2(x as f32)
                    } else {
                        pose.angle
                    };
                    canvas.outlined(tr("Angle", "Угол"), w - 141., y, 14, WHITE);
                    right(
                        &format!("{:.2}°", a.to_degrees().rem_euclid(360.)),
                        y,
                        14,
                        WHITE,
                    );
                }
                bottom -= 6.;
            }
        }
        if opt.cl_showhud_dummy_actions != 0
            && let Some(d) = &app.dummy
        {
            if !app.exporting {
                let name = local.map_or_else(String::new, |id| s.name(id));
                let label = d.status(app, &fit(canvas, &name, 98., 14));
                right(&fit(canvas, &label, w * 0.40, 14), top + 60., 14, WHITE);
            }
            if d.client.state() == State::Online && !s.game_over() {
                // In short windows dock beside the movement box if the score
                // and spectator panels already occupy the lower edge.
                let side = bottom < 135.;
                let edge = if side { w - 156. } else { w };
                let bottom = if side { bottom + 71. } else { bottom };
                canvas.rounded(
                    Rect::new(edge - 38., bottom - 65., if side { 38. } else { 46. }, 65.),
                    8.,
                    BLACK.with_alpha(0.46),
                );
                for (i, active) in d.actions().into_iter().enumerate() {
                    canvas.sprite(
                        &self.hud_sheet,
                        game_rect(6 + 2 * i as i32, 6, 2, 2),
                        vec2(edge - 19., bottom - 48. + i as f32 * 31.),
                        Vec2::splat(27.),
                        0.,
                        false,
                        WHITE.with_alpha(if active { 1. } else { 0.4 }),
                    );
                }
            }
        }
        canvas.screen_layout();
        let w = canvas.size.x;
        let show_diff = opt.cl_showhud_time_cp_diff != 0;
        if let Some(split) = visible_split(c, show_diff) {
            let label = if split.finish {
                tr("Finish", "Финиш")
            } else {
                tr("Checkpoint", "Отсечка")
            };
            let msg = split_text(label, split, show_diff, s.race_precision());
            let width = canvas.width(&msg, 20);
            let y = self.event_top(app, c) + Self::broadcast_height(app, c) + 21.;
            canvas.outlined(
                &msg,
                (w - width) * 0.5,
                y,
                20,
                if split.difference > 0 { PINK } else { MINT },
            );
        }
        if (opt.cl_showkillmessages != 0 || app.options.cl_show_finish_messages != 0) && w >= 790. {
            let own = s.local_id().map(|id| s.name(id));
            let ink = |name: &str| {
                settings::color(if own.as_deref() == Some(name) {
                    app.options.cl_kill_message_highlight_color
                } else {
                    app.options.cl_kill_message_normal_color
                })
            };
            for (row, (_, notice)) in c
                .race
                .notices
                .iter()
                .rev()
                .take_while(|(at, _)| c.game_now().saturating_duration_since(*at).as_secs() < 8)
                .filter(|(_, n)| {
                    if matches!(n, rivive::Notice::Finish { .. }) {
                        app.options.cl_show_finish_messages != 0
                    } else {
                        opt.cl_showkillmessages != 0
                    }
                })
                .enumerate()
            {
                use rivive::Notice;
                let (msg, color) = match notice {
                    Notice::Kill {
                        killer,
                        victim,
                        weapon,
                    } if killer != victim && *weapon >= 0 => {
                        let weapons = [
                            tr("hammer", "молот"),
                            tr("gun", "пистолет"),
                            tr("shotgun", "дробовик"),
                            tr("grenade", "граната"),
                            tr("laser", "лазер"),
                            tr("ninja", "ниндзя"),
                        ];
                        (
                            format!("{killer}   [{}]   {victim}", weapons[*weapon as usize]),
                            if own.as_deref() == Some(killer.as_str()) {
                                ink(killer)
                            } else {
                                ink(victim)
                            },
                        )
                    }
                    Notice::Kill { victim, .. } => {
                        (format!("{}   {victim}", tr("Death", "Смерть")), ink(victim))
                    }
                    Notice::TeamKill(team) => (
                        format!("{}   {team}", tr("Team wipe", "Гибель команды")),
                        PINK,
                    ),
                    Notice::Finish {
                        name,
                        time,
                        personal,
                        server,
                        ..
                    } => {
                        let record = if *server {
                            tr("Record", "Рекорд")
                        } else if *personal {
                            tr("PB", "Личный")
                        } else {
                            tr("Finish", "Финиш")
                        };
                        (
                            format!(
                                "{name}   {record}   {}",
                                rivive::snapshot::format_race_time(*time, s.race_precision())
                            ),
                            MINT,
                        )
                    }
                };
                let msg = fit(canvas, &msg, 330., 16);
                let width = canvas.width(&msg, 16);
                let y = self.below_status(app) + row as f32 * 30.;
                canvas.outlined(&msg, w - width - 12., y + 17., 16, color);
            }
        }
        if app.show_broadcasts()
            && let Some((broadcast, until)) = &c.broadcast
        {
            let remaining = until
                .saturating_duration_since(c.game_now())
                .as_secs_f32()
                .min(1.);
            for (i, line) in broadcast.lines().take(3).enumerate() {
                let label = fit(canvas, line, w * 0.75, 21);
                canvas.outlined(
                    &label,
                    (w - canvas.width(&label, 21)) * 0.5,
                    self.event_top(app, c) + 21. + i as f32 * 23.,
                    21,
                    WHITE.with_alpha(remaining),
                );
            }
        }
        if let Some(v) = &c.vote
            && (v.choice.is_none() || opt.cl_show_votes_after_voting != 0)
        {
            let top = (status_bottom * scale + 6.).max(75.);
            canvas.rounded(Rect::new(-8., top, 390., 108.), 10., BLACK.with_alpha(0.60));
            text(
                canvas,
                &fit(canvas, &v.description, 345., 18),
                23.,
                top + 24.,
                18,
                WHITE,
            );
            text(
                canvas,
                &fit(canvas, &v.reason, 345., 16),
                23.,
                top + 46.,
                16,
                MUTED,
            );
            let remaining = v.until.saturating_duration_since(c.game_now()).as_secs();
            text(
                canvas,
                &format!(
                    "{} {}    {} {}    {} {}     {remaining}s",
                    tr("Yes", "За"),
                    v.yes,
                    tr("No", "Против"),
                    v.no,
                    tr("Total", "Всего"),
                    v.total
                ),
                23.,
                top + 71.,
                17,
                WHITE,
            );
            let choice = match v.choice {
                None => format!(
                    "{}  {}        {}  {}",
                    app.key(Action::Yes),
                    tr("Yes", "За"),
                    app.key(Action::No),
                    tr("No", "Против")
                ),
                Some(true) => tr("Voted yes", "Вы за").into(),
                Some(false) => tr("Voted no", "Вы против").into(),
            };
            text(
                canvas,
                &fit(canvas, &choice, 345., 17),
                23.,
                top + 95.,
                17,
                MINT,
            );
        }
    }
    fn hud(&self, app: &App, c: &Client, s: &Snapshot) {
        let (w, h) = (self.canvas.size.x, self.canvas.size.y);
        let canvas = &self.canvas;
        let local = s.local_id();
        let tr = language(app.ru);
        let report = app.reports.drawing;
        if report.is_none() {
            chat::draw(self, app, c);
        }
        if report == Some(reports::Kind::Stats) || (report.is_none() && app.controls.stats) {
            self.statboard(app, c, s);
        } else if report == Some(reports::Kind::Score)
            || app.controls.input.scoreboard
            || scoreboard::automatic(app, c, s)
        {
            self.scoreboard(app, c, s, report.is_none());
        }
        if report.is_some() {
            return;
        }
        if app.controls.icons {
            let center = vec2(w, h) * 0.5;
            let scale = app.keys.wheel_scale();
            let active = app.keys.selected_icon();
            canvas.draw_circle(center.x, center.y, 190. * scale, INK.with_alpha(0.86));
            for i in 0..16 {
                let p = center
                    + Vec2::from_angle(i as f32 * std::f32::consts::PI / 8.) * (150. * scale);
                let highlight = active == Some(i);
                if highlight {
                    canvas.draw_circle(p.x, p.y, 34. * scale, MINT);
                }
                self.icon(i, p, if highlight { 76. } else { 50. } * scale, 1.);
            }
            if c.eye_wheel_allowed()
                && let Some(id) = local
            {
                canvas.draw_circle(center.x, center.y, 110. * scale, WHITE.with_alpha(0.13));
                for eye in 0..6 {
                    let p = center
                        + Vec2::from_angle(eye as f32 * std::f32::consts::PI / 3.) * (76. * scale);
                    let highlight = app.keys.selected_eye() == Some(eye);
                    if highlight {
                        canvas.draw_circle(p.x, p.y, 32. * scale, MINT);
                    }
                    self.player_tee(
                        (s, id, 1.),
                        p,
                        scale * if highlight { 1. } else { 0.75 },
                        0.,
                        Stance::default(),
                        i32::from(eye),
                    );
                }
            }
        }
        let notice = if app.exporting {
            None
        } else if app.keys.released {
            Some(tr(
                "Mouse released  ·  F10 or click to capture",
                "Мышь свободна  ·  F10 или щелчок для захвата",
            ))
        } else {
            app.notice
                .as_ref()
                .filter(|(_, t)| t.elapsed().as_secs_f32() < 1.6)
                .map(|(s, _)| s.as_str())
        };
        if let Some(label) = notice {
            let label = fit(canvas, label, w - 48., 18);
            let width = canvas.width(&label, 18) + 30.;
            let split = visible_split(c, app.hud.cl_showhud_time_cp_diff != 0).is_some();
            let top = self.below_status(app).max(
                self.event_top(app, c)
                    + Self::broadcast_height(app, c)
                    + if split { 30. } else { 0. },
            );
            canvas.rounded(
                Rect::new((w - width) * 0.5, top, width, 34.),
                8.,
                BLACK.with_alpha(0.55),
            );
            center(canvas, &label, w * 0.5, top + 23., 18, WHITE);
        }
        if let Some(msg) = Self::recording_label(app, c) {
            let x = (w - canvas.width(msg, 14)) * 0.5;
            let y = if app.hud.cl_showhud_timer != 0
                || s.round_info().is_some_and(|g| g.sudden_death)
            {
                32. * canvas.hud_scale(app.keys.camera.cl_hud_scale) + 16.
            } else {
                22.
            };
            canvas.draw_circle(x - 10., y - 5., 4., Color::from_hex(0xff5959));
            canvas.outlined(msg, x, y, 14, WHITE);
        }
        if let Some(info) = c.playback() {
            if !app.exporting {
                demos::draw(canvas, c, app, info);
            }
            return;
        }
        if s.game_over()
            || s.spectating()
            || s.spectator_view().is_some()
            || app.controls.input.scoreboard
            || app.keys.released
            || app.keys.overlay_open()
            || !app.keys.focused
            || app.controls.chat.is_some()
        {
            return;
        }
        let weapon = local
            .and_then(|id| s.get(CHARACTER, id))
            .map_or(1, |ch| ch[19]);
        let position = if app.controls.icons {
            canvas.size * 0.5 + app.keys.emote_cursor * app.keys.wheel_scale()
        } else {
            app.cursor_screen()
        };
        self.draw_cursor(weapon, position, 1.);
    }

    fn draw_cursor(&self, weapon: i32, position: Vec2, alpha: f32) {
        let row = match weapon {
            0 => 0,
            2 => 6,
            3 => 8,
            4 => 12,
            5 => 10,
            _ => 4,
        };
        self.canvas.sprite(
            &self.game,
            game_rect(0, row, 2, 2),
            position,
            Vec2::splat(34.),
            0.,
            false,
            WHITE.with_alpha(alpha),
        );
    }
}

#[cfg(test)]
mod hud_tests {
    use super::*;
    #[test]
    fn hud_waits_one_second_for_watchers_and_resets_after_switches() {
        let mut delay = WatchDelay::default();
        assert!(!delay.visible(Some(1), 200, 1));
        assert!(!delay.visible(Some(1), 249, 2));
        assert!(delay.visible(Some(1), 250, 1));
        assert!(!delay.visible(Some(2), 251, 1));
        assert!(delay.visible(Some(2), 301, 1));
        assert!(!delay.visible(Some(2), 230, 1));
        assert!(!delay.visible(Some(2), 250, 0));
        assert!(!delay.visible(Some(2), 276, 1));
        assert!(delay.visible(Some(2), 300, 1));
    }

    #[test]
    fn checkpoint_hud_keeps_milliseconds_without_making_up_a_time() {
        let mut split = rivive::Split {
            time: None,
            difference: -747,
            finish: false,
            received: Instant::now(),
        };
        assert_eq!(split_text("CP", &split, true, 2), "CP   -0.747");
        split.difference = 1;
        assert_eq!(split_text("CP", &split, true, 2), "CP   +0.001");
        split.time = Some(42010);
        split.difference = 540;
        assert_eq!(split_text("CP", &split, true, 2), "CP   00:42.01   +0.54");
        assert_eq!(split_text("CP", &split, false, 2), "CP   00:42.01");
        split.difference = -1999;
        assert_eq!(split_text("CP", &split, true, 0), "CP   00:42   -1");
        assert_eq!(split_text("CP", &split, true, 2), "CP   00:42.01   -1.99");
        assert_eq!(split_text("CP", &split, true, 3), "CP   00:42.010   -1.999");
    }
    #[test]
    fn prefer_scoreboard_latency_and_fall_back_to_rtt() {
        let rtt = Some(Duration::from_millis(187));
        assert_eq!(ping_label(Some(0), rtt), "187 ms");
        assert_eq!(ping_label(None, rtt), "187 ms");
        assert_eq!(ping_label(Some(131), rtt), "131 ms");
        assert_eq!(ping_label(None, None), "– ms");
        assert_eq!(ping_label(Some(0), None), "0 ms");
    }
}
