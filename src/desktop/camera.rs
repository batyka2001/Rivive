//! Mouse limits and view offset follow CControls and CCamera. The camera
//! never changes the aim vector sent to the server.
use super::*;
use anyhow::ensure;
use rivive::{ViewInfo, snapshot::DDNET_CHARACTER};
use serde_json::{Value, json};

macro_rules! options {
    ($($name:ident,$default:literal,$min:literal,$max:literal;)*)=>{
        pub const NAMES:&[&str]=&[$(stringify!($name)),*];
        #[derive(Debug,PartialEq,Eq)]
        pub struct Settings {$(pub $name:i32,)*}
        impl Default for Settings {
            fn default()->Self {Self{$($name:$default,)*}}
        }
        impl Settings {
            pub fn load(&mut self,v:&Value){
                $(if let Some(value)=v[stringify!($name)].as_i64().and_then(|n|i32::try_from(n).ok()).filter(|n|($min..=$max).contains(n)){self.$name=value;})*
            }
            pub fn save(&self,v:&mut Value){$(v[stringify!($name)]=json!(self.$name);)*}
            pub fn field(&mut self,name:&str)->Option<(&mut i32,i32,i32)>{
                match name {
                    $(stringify!($name)=>Some((&mut self.$name,$min,$max)),)*
                    _=>None,
                }
            }
            pub fn command(&mut self,name:&str,arg:&str)->Result<String>{
                let (field,min,max)=self.field(name).context("unknown camera command")?;
                if !arg.is_empty(){
                    let v=arg.parse::<i32>().with_context(||format!("{name} {min}..{max}"))?;
                    ensure!((min..=max).contains(&v),"{name} {min}..{max}");
                    *field=v;
                }
                Ok(format!("{name}  {field}"))
            }
        }
    }
}
options! {
    ui_mousesens,200,1,100000;
    cl_touch_controls,0,0,1;
    inp_controller_enable,0,0,1;
    inp_controller_absolute,0,0,1;
    inp_controller_sens,100,1,100000;
    ui_controller_sens,100,1,100000;
    inp_controller_x,0,0,12;
    inp_controller_y,1,0,12;
    inp_controller_tolerance,5,0,50;
    cl_mouse_deadzone,0,0,3000;
    cl_mouse_followfactor,0,0,200;
    cl_mouse_max_distance,400,0,5000;
    cl_mouse_min_distance,0,0,5000;
    cl_dyncam,0,0,1;
    cl_dyncam_max_distance,1000,0,2000;
    cl_dyncam_min_distance,0,0,2000;
    cl_dyncam_mousesens,0,0,100000;
    cl_dyncam_deadzone,300,1,1300;
    cl_dyncam_follow_factor,60,0,200;
    cl_dyncam_smoothness,0,0,100;
    cl_dyncam_stabilizing,0,0,100;
    cl_spec_cursor,1,0,1;
    cl_spec_auto_sync,0,0,1;
    cl_smooth_spectating_time,300,0,5000;
    cl_smooth_zoom_time,250,0,5000;
    cl_limit_max_zoom_level,1,0,1;
    cl_default_zoom,10,0,20;
    cl_hud_scale,135,75,200;
    cl_airjumpindicator,1,0,1;
    cl_fat_skins,0,0,1;
    gfx_refresh_rate,0,0,10000;
    gfx_vsync,0,0,1;
    cl_spectator_mouseclicks,1,0,1;
    cl_multiview_sensitivity,100,0,200;
    cl_multiview_zoom_smoothness,1300,50,5000;
    cl_show_others,0,0,2;
    cl_show_others_alpha,40,0,100;
}
impl Settings {
    pub(super) fn max_zoom(&self) -> f32 {
        if self.cl_limit_max_zoom_level != 0 {
            240.
        } else {
            2000.
        }
    }

    fn remote_zoom(&self, zoom: i32) -> f32 {
        (zoom as f32 / 1000.).clamp(MIN_ZOOM, self.max_zoom())
    }
    fn params(&self) -> (i32, i32) {
        if self.cl_dyncam != 0 {
            (self.cl_dyncam_deadzone, self.cl_dyncam_follow_factor)
        } else {
            (self.cl_mouse_deadzone, self.cl_mouse_followfactor)
        }
    }
    pub fn sensitivity(&self, normal: f32) -> f32 {
        if self.cl_dyncam != 0 && self.cl_dyncam_mousesens != 0 {
            self.cl_dyncam_mousesens as f32 / 100.
        } else {
            normal
        }
    }
    pub(super) fn limits(&self) -> (f32, f32) {
        let (min, max) = if self.cl_dyncam != 0 {
            (self.cl_dyncam_min_distance, self.cl_dyncam_max_distance)
        } else {
            (self.cl_mouse_min_distance, self.cl_mouse_max_distance)
        };
        let (dead, follow) = self.params();
        let limit = if follow > 0 {
            (max as f32).min(dead as f32 + 20000. / follow as f32)
        } else {
            max as f32
        };
        (min as f32, limit)
    }
    pub fn absolute_aim(&self, axis: Vec2) -> Vec2 {
        self.clamp(axis * self.limits().1)
    }
    pub fn clamp(&self, aim: Vec2) -> Vec2 {
        let (min, limit) = self.limits();
        let aim = if aim.length_squared() < 1e-6 {
            vec2(0.001, 0.)
        } else {
            aim
        };
        if aim.length_squared() > limit * limit || aim.length_squared() < min.powi(2) {
            aim.normalize_or_zero() * aim.length().max(min).min(limit)
        } else {
            aim
        }
    }
    fn synced(&self, c: &Client) -> Option<[i32; 3]> {
        let s = c.snapshot()?;
        if self.cl_spec_auto_sync == 0 || s.spectator_view()?.0 < 0 {
            return None;
        }
        s.camera_info()
    }
    fn view(&self, zoom: f32, view: View, count: bool) -> ViewInfo {
        let (dead, follow) = self.params();
        ViewInfo {
            size: (view.half * 2. / view.scale)
                .max(Vec2::ONE)
                .as_ivec2()
                .to_array(),
            camera: [(zoom * 1000.).round() as i32, dead, follow],
            show_others: self.cl_show_others as u8,
            spectator_count: count,
        }
    }
}

#[derive(Default)]
pub(super) struct Motion {
    pub offset: Vec2,
    pub goal: Vec2,
    previous: Vec2,
    bias: f32,
    synced: bool,
}
pub(super) fn follow_offset(aim: Vec2, dead: i32, factor: i32) -> Vec2 {
    aim.normalize_or_zero() * (aim.length() - dead as f32).max(0.) * (factor as f32 / 100.)
}
impl Motion {
    pub fn advance(&mut self, c: &Client, k: &Keys, icons: bool) {
        let Some(s) = c.snapshot() else {
            *self = Self::default();
            return;
        };
        if c.playback().is_some() || k.pointer_fallback() {
            *self = Self::default();
            return;
        }
        let options = &k.camera;
        let sync = options.synced(c);
        let (aim, goal, smooth, stabilize) = if let Some([zoom, dead, follow]) = sync {
            let Some((id, _)) = s.spectator_view() else {
                return;
            };
            let aim = s
                .extended(DDNET_CHARACTER)
                .find(|(cid, _)| *cid == id)
                .and_then(|(_, v)| v.get(8..10))
                .map(|v| vec2(v[0] as f32, v[1] as f32))
                .unwrap_or_default();
            (
                aim,
                follow_offset(aim, dead, follow).clamp_length_max(350. * options.remote_zoom(zoom)),
                50,
                50,
            )
        } else if s.spectating() || s.spectator_view().is_some() {
            *self = Self::default();
            return;
        } else {
            if icons {
                return;
            }
            let aim = k.target();
            let (dead, follow) = options.params();
            (
                aim,
                follow_offset(aim, dead, follow),
                options.cl_dyncam_smoothness,
                options.cl_dyncam_stabilizing,
            )
        };
        let dt = k.dt.clamp(0., 1.);
        if smooth > 0 && self.synced == sync.is_some() {
            let speed = (1. - smooth as f32 / 100.) * 9.5 + 0.5;
            self.bias = if options.cl_dyncam != 0 || sync.is_some() {
                let penalty =
                    (aim - self.previous).length() * (1. + stabilize as f32 / 100.).log10() * 0.02;
                (self.bias + speed * dt - penalty).clamp(0.5, speed)
            } else {
                speed.max(5.)
            };
            self.offset = self.offset.lerp(goal, (dt * self.bias).min(1.));
        } else {
            self.offset = goal;
        }
        self.goal = goal;
        self.previous = aim;
        self.synced = sync.is_some();
    }
}
pub(super) const STEP: f32 = 0.866025;
pub(super) const MIN_ZOOM: f32 = 0.01;
pub(super) fn level(zoom: f32) -> f32 {
    10. + zoom.ln() / STEP.ln()
}
pub(super) fn target(current: f32, settings: &Settings, name: &str, arg: &str) -> Result<f32> {
    let current = current.clamp(MIN_ZOOM, settings.max_zoom());
    let value = if arg.is_empty() {
        if name == "zoom" {
            settings.cl_default_zoom as f32
        } else {
            1.
        }
    } else {
        arg.parse::<f32>()?
    };
    ensure!(value.is_finite(), "Invalid zoom");
    let z = match name {
        "zoom+" => current * STEP.powf(value),
        "zoom-" => current * STEP.powf(-value),
        "zoom" => STEP.powf(value - 10.),
        _ => anyhow::bail!("unknown zoom command"),
    };
    // CCamera::ChangeZoom ignores a step that crosses either boundary.
    Ok(if (MIN_ZOOM..=settings.max_zoom()).contains(&z) {
        z
    } else {
        current
    })
}
impl App {
    pub(super) fn change_zoom(&mut self, name: &str, arg: &str) -> Result<()> {
        self.zoom = target(self.zoom, &self.keys.camera, name, arg)?;
        self.controls.manual_zoom = !(name == "zoom" && arg.is_empty());
        Ok(())
    }
    pub(super) fn view_zoom(&self) -> f32 {
        if let Some(f) = self.controls.multi.frame {
            return f.zoom;
        }
        self.controls
            .zoom
            .value
            .unwrap_or_else(|| self.zoom_target())
    }
    pub(super) fn zoom_target(&self) -> f32 {
        if self.client.is_some()
            && !self.controls.manual_zoom
            && self.active_client().playback().is_none()
            && let Some([zoom, _, _]) = self.keys.camera.synced(self.active_client())
        {
            return self.keys.camera.remote_zoom(zoom);
        }
        self.zoom.min(self.keys.camera.max_zoom())
    }
    pub(super) fn sync_view(&mut self, size: Vec2) -> Result<()> {
        let view = View::new(Vec2::ZERO, self.view_zoom(), size);
        let info = self.keys.camera.view(
            self.zoom.min(self.keys.camera.max_zoom()),
            view,
            self.hud.cl_showhud_spectator_count != 0,
        );
        if let Some(client) = &mut self.client {
            client.update_view(info)?;
        }
        if let Some(d) = &mut self.dummy
            && let Err(e) = d.client.update_view(info)
        {
            self.notice = Some((format!("Dummy  {e}"), Instant::now()));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cursor_limits_follow_and_preferences() -> Result<()> {
        let mut s = Settings::default();
        assert_eq!(s.clamp(vec2(800., 0.)), vec2(400., 0.));
        assert_eq!(s.clamp(Vec2::ZERO), vec2(0.001, 0.));
        s.command("cl_dyncam", "1")?;
        s.command("cl_dyncam_mousesens", "75")?;
        assert_eq!(s.sensitivity(1.25), 0.75);
        let (dead, follow) = s.params();
        assert_eq!(follow_offset(vec2(290., 0.), dead, follow), Vec2::ZERO);
        let aim = s.clamp(vec2(0., 900.));
        assert!((aim.y - 633.3333).abs() < 0.01);
        assert!((follow_offset(aim, dead, follow).y - 200.).abs() < 0.01);
        s.command("cl_dyncam_min_distance", "1999")?;
        assert!((s.clamp(Vec2::ZERO).x - aim.y).abs() < 0.01);
        assert!(s.command("cl_dyncam_deadzone", "0").is_err());
        let mut v = json!({});
        s.save(&mut v);
        let mut restored = Settings::default();
        restored.load(&v);
        assert_eq!(restored, s);
        Ok(())
    }
}

fn easing(elapsed: f32, duration_ms: i32) -> f32 {
    if duration_ms <= 0 {
        return 1.;
    }
    let v = (elapsed * 1000. / duration_ms as f32).clamp(0., 1.);
    v * v * (3. - 2. * v)
}
#[derive(Default)]
pub(super) struct Zoom {
    pub value: Option<f32>,
    from: f32,
    derivative: f32,
    target: f32,
    elapsed: f32,
    duration: f32,
}
impl Zoom {
    pub fn advance(&mut self, goal: f32, dt: f32, ms: i32) {
        if ms <= 0 {
            self.value = Some(goal);
            self.from = goal;
            self.derivative = 0.;
            self.target = goal;
            self.elapsed = 0.;
            self.duration = 0.;
            return;
        }
        if goal != self.target {
            if self.duration > 0. && self.elapsed < self.duration {
                let progress = (self.elapsed / self.duration).clamp(0., 1.);
                let old_from = self.from;
                let old_derivative = self.derivative;
                let old_target = self.target;
                self.from = bezier(old_from, old_derivative, old_target, progress);
                self.derivative = bezier_derivative(old_from, old_derivative, old_target, progress);
            } else {
                self.from = self.value.unwrap_or(goal);
                self.derivative = 0.;
            }
            self.target = goal;
            self.elapsed = 0.;
            self.duration = ms as f32 / 1000.;
        }
        self.elapsed = (self.elapsed + dt.max(0.)).min(self.duration);
        let progress = if self.duration > 0. {
            (self.elapsed / self.duration).clamp(0., 1.)
        } else {
            1.
        };
        self.value = Some(if progress >= 1. {
            self.derivative = 0.;
            self.from = goal;
            goal
        } else {
            bezier(self.from, self.derivative, goal, progress)
        });
    }
}

fn bezier(start: f32, derivative: f32, end: f32, t: f32) -> f32 {
    let b = start + derivative / 3.;
    let u = 1. - t;
    u * u * u * start + 3. * u * u * t * b + 3. * u * t * t * end + t * t * t * end
}

fn bezier_derivative(start: f32, derivative: f32, end: f32, t: f32) -> f32 {
    let b = start + derivative / 3.;
    let u = 1. - t;
    3. * u * u * (b - start) + 6. * u * t * (end - b)
}
#[derive(Default)]
pub(super) struct Transition {
    id: Option<i32>,
    last: Option<Vec2>,
    origin: Option<Vec2>,
    time: f32,
}
impl Transition {
    pub fn last_center(&self) -> Option<Vec2> {
        self.last
    }
    // When the target moves, keep the same end time. A second selection starts
    // at the rendered position, even while the first transition is unfinished.
    pub fn advance(&mut self, id: Option<i32>, goal: Vec2, dt: f32, ms: i32) -> Vec2 {
        if self.id != id {
            self.origin = self.last.filter(|_| {
                self.id.is_some()
                    && id.is_some_and(|id| id >= 0 || spectator::flag_for(id).is_some())
            });
            self.time = 0.;
            self.id = id;
        }
        self.time += dt;
        let t = easing(self.time, ms);
        if t >= 1. {
            self.origin = None;
        }
        let center = self.origin.map_or(goal, |start| start.lerp(goal, t));
        self.last = Some(center);
        center
    }
}

#[cfg(test)]
mod transition_tests {
    use super::*;
    #[test]
    fn switch_during_motion_then_cancel() {
        let mut t = Transition::default();
        let a = vec2(100., 100.);
        let b = vec2(500., 300.);
        assert_eq!(t.advance(Some(1), a, 0., 300), a);
        assert_eq!(t.advance(Some(2), b, 0.15, 300), (a + b) * 0.5);
        assert_eq!(t.advance(Some(3), a, 0., 300), (a + b) * 0.5);
        assert_eq!(t.advance(Some(3), a, 0.30, 300), a);
        assert_eq!(t.advance(Some(-1), b, 0., 300), b);
        assert_eq!(t.advance(Some(2), a, 0., 0), a);
        assert_eq!(t.advance(None, b, 0., 300), b);
    }
    #[test]
    fn moving_between_flags_uses_the_rendered_center() {
        let mut t = Transition::default();
        let red = spectator::parse_target("red").unwrap();
        let blue = spectator::parse_target("blue").unwrap();
        assert_eq!(t.last_center(), None);
        let a = vec2(200., 100.);
        let b = vec2(800., 100.);
        t.advance(Some(red), a, 0., 300);
        let middle = t.advance(Some(blue), b, 0.15, 300);
        assert_eq!(middle, (a + b) * 0.5);
        assert_eq!(t.last_center(), Some(middle));
        assert_eq!(t.advance(Some(red), a, 0., 300), middle);
        assert_eq!(t.advance(Some(-1), b, 0., 300), b);
    }
    #[test]
    fn zoom_levels_and_steps() -> Result<()> {
        let s = Settings {
            cl_default_zoom: 8,
            ..Default::default()
        };
        assert_eq!(target(3., &s, "zoom", "10")?, 1.);
        let far = target(1., &s, "zoom-", "2")?;
        assert!(far > 1.);
        assert_eq!(far, target(1., &s, "zoom", "")?);
        assert!((target(far, &s, "zoom+", "2")? - 1.).abs() < 1e-5);
        assert_eq!(target(1., &s, "zoom-", "999")?, 1.);
        assert!(target(1., &s, "zoom", "NaN").is_err());
        Ok(())
    }
    #[test]
    fn buffered_zoom_limits_and_spectator_units() -> Result<()> {
        let mut s = Settings::default();
        assert_eq!(s.remote_zoom(10), MIN_ZOOM);
        assert_eq!(s.remote_zoom(2_000_000), 240.);
        assert_eq!(target(240., &s, "zoom-", "")?, 240.);
        assert_eq!(target(MIN_ZOOM, &s, "zoom+", "")?, MIN_ZOOM);
        assert!(target(1., &s, "zoom", "40")? < 0.02);
        assert!(target(1., &s, "zoom", "-28")? > 230.);
        assert_eq!(target(1., &s, "zoom", "-29")?, 1.);
        s.command("cl_limit_max_zoom_level", "0")?;
        assert!(target(1., &s, "zoom", "-42")? > 1700.);
        assert_eq!(target(1., &s, "zoom", "-43")?, 1.);
        assert_eq!(s.remote_zoom(2_000_000), 2000.);
        Ok(())
    }
    #[test]
    fn zoom_zero_time_and_reverse() {
        let mut z = Zoom::default();
        z.advance(2000., 0., 0);
        z.advance(MIN_ZOOM, 0., 0);
        assert_eq!(z.value, Some(MIN_ZOOM));
        z = Zoom::default();
        z.advance(1., 0., 250);
        z.advance(2., 0.125, 250);
        assert_eq!(z.value, Some(1.5));
        z.advance(1., 0., 250);
        assert_eq!(z.value, Some(1.5));
        z.advance(1., 0., 0);
        assert_eq!(z.value, Some(1.));
    }

    #[test]
    fn zoom_matches_ddnet_bezier_and_keeps_velocity_when_retargeted() {
        let mut z = Zoom::default();
        z.advance(1., 0., 250);
        z.advance(4., 0., 1000);
        z.advance(4., 0.2, 1000);
        assert!((z.value.unwrap() - 1.312).abs() < 0.0001);
        let velocity = bezier_derivative(z.from, z.derivative, z.target, z.elapsed / z.duration);
        assert!(velocity > 1. && z.derivative == 0.);
        let before = z.value.unwrap();
        z.advance(2., 0., 800);
        assert_eq!(z.value, Some(before));
        assert!((z.derivative - velocity).abs() < 0.0001);
        let slope_at_start = z.derivative / z.duration;
        z.advance(2., 0.0001, 800);
        let observed = (z.value.unwrap() - before) / 0.0001;
        assert!((observed - slope_at_start).abs() < 0.03);
        z.advance(2., 1., 800);
        assert_eq!(z.value, Some(2.));
        assert_eq!(z.derivative, 0.);
    }

    #[test]
    fn bezier_zoom_has_zero_end_velocity_and_matches_source_curve() {
        assert_eq!(bezier(5., 0., 5., 0.3), 5.);
        assert!((bezier(1., 0., 2., 0.5) - 1.5).abs() < 0.0001);
        assert!((bezier_derivative(1., 0., 2., 0.)).abs() < 0.0001);
        assert!((bezier_derivative(1., 0., 2., 1.)).abs() < 0.0001);
        let x = bezier(4.9, 1.5, 1., 0.3);
        assert!((x - 4.2781).abs() < 0.001);
        assert!((bezier_derivative(4.9, 1.5, 1., 0.) - 1.5).abs() < 0.0001);
    }
}
