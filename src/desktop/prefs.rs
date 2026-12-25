//! Only explicitly starred server addresses are saved. Never save passwords.
use super::App;
use anyhow::Result;
use serde_json::{Value, json};
use std::{env, fs, path::PathBuf};

pub(super) fn path() -> Option<PathBuf> {
    env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| {
            if cfg!(windows) {
                std::env::var_os("APPDATA")
                    .map(PathBuf::from)
                    .filter(|p| p.is_absolute())
            } else {
                None
            }
        })
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .map(|p| p.join("rivive/settings.json"))
}

fn russian() -> bool {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .filter_map(|key| env::var(key).ok())
        .find(|lang| !lang.is_empty())
        .is_some_and(|lang| lang.starts_with("ru"))
}

pub struct Preferences(Value);
impl Preferences {
    pub(super) fn samples(&self) -> u32 {
        self.0["gfx_fsaa_samples"]
            .as_u64()
            .filter(|n| *n <= 64)
            .unwrap_or_default() as u32
    }
    pub(super) fn gpu_name(&self) -> &str {
        self.0["gfx_gpu_name"]
            .as_str()
            .filter(|n| !n.is_empty() && n.len() <= 255 && !n.chars().any(char::is_control))
            .unwrap_or("auto")
    }
    pub fn load() -> Self {
        let data = path()
            .filter(|p| {
                p.metadata()
                    .is_ok_and(|m| m.is_file() && m.len() <= 128 * 1024)
            })
            .and_then(|p| fs::read(p).ok())
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
            .filter(Value::is_object)
            .unwrap_or_else(|| json!({}));
        Self(data)
    }

    pub fn apply(&self, app: &mut App) {
        let v = &self.0;
        app.hud.load(v);
        app.options.load(v);
        if let Some(url) = v["cl_map_download_url"].as_str() {
            let _ = app.config.map_download.set_base(url);
        }
        app.sync_map_download();
        app.packs.load(v);
        if let Some(name) = v["cl_menu_map"].as_str() {
            let _ = app.menu_theme.select(name);
        }
        if v["gfx_fullscreen"].is_null() && v["fullscreen"].as_bool() == Some(true) {
            app.options.gfx_fullscreen = 2;
        }
        if let Some(name) = v["cl_background_entities"].as_str() {
            let _ = app.entity_background.select(name);
        }
        app.display.gpu_name = self.gpu_name().to_owned();
        app.display.preferred = serde_json::from_value::<(u32, u32)>(v["window_size"].clone())
            .ok()
            .filter(|&(w, h)| (480..=16384).contains(&w) && (320..=16384).contains(&h));
        app.browser.filters.load(v);
        app.browser.groups.load(v);
        app.browser.load_pages(v);
        app.browser.load_order(v);
        app.demo_options.load(v);
        app.browser
            .indicate_finished(v["br_indicate_finished"] == 1);
        let join = &mut app.config.join;
        for (i, key) in ["player_default_eyes", "dummy_default_eyes"]
            .into_iter()
            .enumerate()
        {
            if let Some(n) = v[key].as_u64().filter(|n| *n <= 5) {
                join.eyes[i] = n as u8;
            }
        }
        if let Some(n) = v["cl_eye_duration"]
            .as_u64()
            .filter(|n| (1..=999999).contains(n))
        {
            join.eye_duration = n as u32;
        }
        join.eye_wheel = v["cl_eye_wheel"].as_bool().unwrap_or(true);
        if let Some(text) = v["cl_run_on_join"]
            .as_str()
            .filter(|s| rivive::JoinSettings::valid_command(s))
        {
            join.run_on_join = text.into();
        }
        app.skin_settings.load(v);
        for (key, flag, dest) in [
            ("player7", "--skin7", &mut app.config.skin7),
            ("dummy7", "--dummy-skin7", &mut app.config.dummy_skin7),
        ] {
            if !env::args().any(|arg| arg == flag) {
                *dest = rivive::Skin7::from_json(&v[key]).ok();
            }
        }
        app.skin_filter = v["cl_skin_filter_string"]
            .as_str()
            .filter(|s| s.len() < 25 && !s.chars().any(char::is_control))
            .unwrap_or_default()
            .into();
        app.keys.chat.load(v);
        app.video.load(v);
        app.reports.load(v);
        app.keys.camera.load(v);
        if let Some(guid) = v["inp_controller_guid"]
            .as_str()
            .and_then(super::controller::guid)
        {
            app.keys.controller_guid = guid;
        }
        app.config.dummy_clan = v["dummy_clan"]
            .as_str()
            .filter(|s| s.len() < 12 && !s.chars().any(char::is_control))
            .map(str::to_owned);
        for name in ["cl_port", "cl_dummy_port", "cl_contact_port"] {
            if name == "cl_port" && env::args().any(|arg| arg == "--port") {
                continue;
            }
            if let Some(port) = v[name].as_u64().and_then(|v| u16::try_from(v).ok()) {
                app.set_port(name, port);
            }
        }
        app.config.dummy_country = v["dummy_country"]
            .as_i64()
            .filter(|v| (-1..=999).contains(v))
            .map(|v| v as i32);
        app.dummy_settings.reset = v["cl_dummy_resetonswitch"].as_u64().unwrap_or(0).min(2) as u8;
        app.dummy_settings.restore =
            v["cl_dummy_restore_weapon"].as_u64().unwrap_or(1).min(1) as u8;
        app.keys.bindings.load(&v["binds"]);
        app.browser.favorites.load(v);
        let ignore = v["cl_friends_ignore_clan"].as_bool().unwrap_or(true);
        app.browser.friends = super::contacts::decoded(&v["friends"], ignore);
        app.config.foes = super::contacts::decoded(&v["foes"], ignore);
        for (prefix, colors) in [
            ("player", &mut app.config.colors),
            ("dummy", &mut app.config.dummy_colors),
        ] {
            let color = |k: &str| {
                v[format!("{prefix}_color_{k}")]
                    .as_i64()
                    .filter(|n| (0..=0xffffff).contains(n))
                    .unwrap_or(65408) as i32
            };
            colors.enabled = v[format!("{prefix}_use_custom_color")]
                .as_bool()
                .unwrap_or_default();
            colors.body = color("body");
            colors.feet = color("feet");
        }
        if !env::args().any(|a| a == "--clan")
            && let Some(clan) = v["clan"]
                .as_str()
                .filter(|s| s.len() < 12 && !s.chars().any(char::is_control))
        {
            app.config.clan = clan.into();
        }
        if !env::args().any(|a| a == "--country")
            && let Some(country) = v["country"].as_i64().filter(|n| (-1..=999).contains(n))
        {
            app.config.country = country as i32;
        }
        app.ru = v["ru"].as_bool().unwrap_or_else(russian);
        if let Some(value) = v["conn_timeout"]
            .as_i64()
            .and_then(|v| i32::try_from(v).ok())
        {
            let _ = app.set_connection_value("conn_timeout", value);
        }
        app.reconnect_timeout = v["cl_reconnect_timeout"].as_u64().unwrap_or(120).min(600);
        app.reconnect_full = v["cl_reconnect_full"].as_u64().unwrap_or(5).min(600);
        app.favorite_skins = v["favorite_skins"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|s| s.as_str())
            .filter(|s| s.len() < 24)
            .take(256)
            .map(str::to_owned)
            .collect();
        app.config.ghosts = v["cl_race_ghost"].as_bool().unwrap_or(true);
        app.show_ghost = v["cl_race_show_ghost"].as_bool().unwrap_or(true);
        app.save_ghost = v["cl_race_save_ghost"].as_bool().unwrap_or(true);
        app.ghost_alpha = v["cl_race_ghost_alpha"].as_u64().unwrap_or(40).min(100) as u8;
        if v["cl_auto_race_record"].as_bool().unwrap_or(false) {
            app.config.race_demo_dir = super::demos::directory().ok().map(|d| d.join("auto/race"));
        }
        app.config.race_server_control =
            v["cl_race_record_server_control"].as_bool().unwrap_or(true);
        app.config.demo_name = v["cl_demo_name"].as_bool().unwrap_or(true);
        if v["cl_auto_demo_record"].as_bool().unwrap_or(false) {
            app.config.auto_demo_dir = super::demos::directory().ok().map(|p| p.join("auto"));
        }
        app.config.auto_demo_max = v["cl_auto_demo_max"].as_u64().unwrap_or(10).min(1000) as u32;
        app.config.auto_demo_on_connect = v["cl_auto_demo_on_connect"].as_bool().unwrap_or(false);
        app.config.replays = v["cl_replays"].as_bool().unwrap_or(false);
        app.config.replay_length =
            v["cl_replay_length"].as_u64().unwrap_or(30).clamp(10, 600) as u32;
        for &name in rivive::PredictionOptions::NAMES {
            if let Some(value) = v[name].as_i64().and_then(|v| i32::try_from(v).ok()) {
                let _ = app.config.prediction_options.set(name, value);
            }
        }
        app.config.predict_weapons = v["cl_antiping_weapons"].as_bool().unwrap_or(true);
        app.config.preinput = v["cl_antiping_preinput"].as_bool().unwrap_or(true);
        app.keys.sensitivity = v["sensitivity"]
            .as_f64()
            .unwrap_or(f64::from(super::input::MOUSE_SENS_DEFAULT) / 100.)
            .clamp(0.01, f64::from(super::input::MOUSE_SENS_MAX) / 100.)
            as f32;
        if v["cl_overlay_entities"].is_null() && v["entities"].as_bool() == Some(true) {
            app.options.cl_overlay_entities = 100;
        }
        app.zoom = v["zoom"]
            .as_f64()
            .map(|z| (z as f32).clamp(super::camera::MIN_ZOOM, app.keys.camera.max_zoom()))
            .unwrap_or_else(|| super::camera::STEP.powi(app.keys.camera.cl_default_zoom - 10));
        let level = |key: &str, fallback| v[key].as_u64().map_or(fallback, |n| n.min(100) as u8);
        app.levels.master = level("snd_volume", app.levels.master);
        app.levels.game = level("snd_game_volume", app.levels.game);
        app.levels.ambient = level("snd_ambient_volume", app.levels.ambient);
        app.levels.music = level("snd_background_music_volume", app.levels.music);
        app.levels.chat = level("snd_chat_volume", app.levels.chat);
        if v["snd_enable_music"].is_null() && app.levels.music > 0 {
            app.options.snd_enable_music = 1;
        }
        app.muted |= v["muted"].as_bool().unwrap_or(false);
        for (key, flag, value) in [
            ("name", "--name", &mut app.config.name),
            ("dummy_name", "--dummy-name", &mut app.config.dummy_name),
        ] {
            if !env::args().any(|a| a == flag)
                && let Some(name) = v[key].as_str().filter(|s| {
                    !s.trim().is_empty() && s.len() <= 15 && !s.chars().any(char::is_control)
                })
            {
                *value = name.to_string();
            }
        }
        for (key, flag, value) in [
            ("skin", "--skin", &mut app.config.skin),
            ("dummy_skin", "--dummy-skin", &mut app.config.dummy_skin),
        ] {
            if !env::args().any(|a| a == flag)
                && let Some(skin) = v[key].as_str().filter(|s| super::skin::online::valid(s))
            {
                *value = skin.to_string();
            }
        }
    }

    fn collect(app: &App, v: &mut Value) {
        app.hud.save(v);
        app.options.save(v);
        v["cl_map_download_url"] = json!(app.config.map_download.base());
        app.packs.save(v);
        v["cl_menu_map"] = json!(app.menu_theme.name);
        v["fullscreen"] = json!(app.options.gfx_fullscreen != 0);
        v["cl_background_entities"] = json!(app.entity_background.name);
        v["gfx_gpu_name"] = json!(app.display.gpu_name);
        v["window_size"] = json!(app.display.preferred);
        app.browser.filters.save(v);
        app.browser.groups.save(v);
        app.browser.save_pages(v);
        app.browser.save_order(v);
        app.demo_options.save(v);
        v["br_indicate_finished"] = json!(u8::from(app.browser.ranks.enabled));
        let join = &app.config.join;
        v["player_default_eyes"] = json!(join.eyes[0]);
        v["dummy_default_eyes"] = json!(join.eyes[1]);
        v["cl_eye_duration"] = json!(join.eye_duration);
        v["cl_eye_wheel"] = json!(join.eye_wheel);
        v["cl_run_on_join"] = json!(join.run_on_join);
        app.skin_settings.save(v);
        for (key, flag, skin) in [
            ("player7", "--skin7", &app.config.skin7),
            ("dummy7", "--dummy-skin7", &app.config.dummy_skin7),
        ] {
            if !env::args().any(|arg| arg == flag) {
                v[key] = skin.as_ref().map_or(Value::Null, rivive::Skin7::json);
            }
        }
        v["cl_skin_filter_string"] = json!(app.skin_filter);
        app.keys.chat.save(v);
        app.video.save(v);
        app.reports.save(v);
        app.keys.camera.save(v);
        v["inp_controller_guid"] = json!(app.keys.controller_guid);
        v["dummy_clan"] = json!(app.config.dummy_clan);
        for name in ["cl_port", "cl_dummy_port", "cl_contact_port"] {
            if name != "cl_port" || !env::args().any(|arg| arg == "--port") {
                v[name] = json!(app.socket_setting(name).port());
            }
        }
        v["dummy_country"] = json!(app.config.dummy_country);
        v["cl_dummy_resetonswitch"] = json!(app.dummy_settings.reset);
        v["cl_dummy_restore_weapon"] = json!(app.dummy_settings.restore);
        v["binds"] = app.keys.bindings.save();
        app.browser.favorites.save(v);
        v["friends"] = super::contacts::encoded(&app.browser.friends);
        v["foes"] = super::contacts::encoded(&app.config.foes);
        v["cl_friends_ignore_clan"] = json!(app.browser.friends.ignore_clan);
        for (prefix, colors) in [
            ("player", app.config.colors),
            ("dummy", app.config.dummy_colors),
        ] {
            v[format!("{prefix}_use_custom_color")] = json!(colors.enabled);
            v[format!("{prefix}_color_body")] = json!(colors.body);
            v[format!("{prefix}_color_feet")] = json!(colors.feet);
        }
        if !env::args().any(|a| a == "--clan") {
            v["clan"] = json!(app.config.clan);
        }
        if !env::args().any(|a| a == "--country") {
            v["country"] = json!(app.config.country);
        }
        v["snd_volume"] = json!(app.levels.master);
        v["snd_game_volume"] = json!(app.levels.game);
        v["snd_ambient_volume"] = json!(app.levels.ambient);
        v["snd_background_music_volume"] = json!(app.levels.music);
        v["snd_chat_volume"] = json!(app.levels.chat);
        v["ru"] = json!(app.ru);
        v["conn_timeout"] = json!(app.config.connection.field("conn_timeout").unwrap().0);
        v["cl_reconnect_timeout"] = json!(app.reconnect_timeout);
        v["cl_reconnect_full"] = json!(app.reconnect_full);
        v["favorite_skins"] = json!(app.favorite_skins);
        v["cl_race_ghost"] = json!(app.config.ghosts);
        v["cl_race_show_ghost"] = json!(app.show_ghost);
        v["cl_race_save_ghost"] = json!(app.save_ghost);
        v["cl_race_ghost_alpha"] = json!(app.ghost_alpha);
        v["cl_auto_race_record"] = json!(app.config.race_demo_dir.is_some());
        v["cl_race_record_server_control"] = json!(app.config.race_server_control);
        v["cl_demo_name"] = json!(app.config.demo_name);
        v["cl_auto_demo_record"] = json!(app.config.auto_demo_dir.is_some());
        v["cl_auto_demo_max"] = json!(app.config.auto_demo_max);
        v["cl_auto_demo_on_connect"] = json!(app.config.auto_demo_on_connect);
        v["cl_replays"] = json!(app.config.replays);
        v["cl_replay_length"] = json!(app.config.replay_length);
        for &name in rivive::PredictionOptions::NAMES {
            v[name] = json!(app.config.prediction_options.get(name));
        }
        v["cl_antiping_weapons"] = json!(app.config.predict_weapons);
        v["cl_antiping_preinput"] = json!(app.config.preinput);
        v["sensitivity"] = json!((app.keys.sensitivity as f64 * 100.).round() / 100.);
        v["zoom"] = json!(app.zoom);
        v.as_object_mut().unwrap().remove("entities");
        if !env::args().any(|a| a == "--mute") {
            v["muted"] = json!(app.muted);
        }
        if !env::args().any(|a| a == "--name") && !app.config.name.trim().is_empty() {
            v["name"] = json!(app.config.name);
        }
        if !env::args().any(|a| a == "--skin") {
            v["skin"] = json!(app.config.skin);
        }
        if !env::args().any(|a| a == "--dummy-name") {
            v["dummy_name"] = json!(app.config.dummy_name);
        }
        if !env::args().any(|a| a == "--dummy-skin") {
            v["dummy_skin"] = json!(app.config.dummy_skin);
        }
    }
    pub(super) fn panel(app: &App) -> Value {
        let mut v = json!({});
        Self::collect(app, &mut v);
        v["cl_port"] = json!(app.config.bind.port());
        v["conn_resend_requests_per_second"] = json!(
            app.config
                .connection
                .field("conn_resend_requests_per_second")
                .unwrap()
                .0
        );
        v["snd_enable"] = json!(!app.muted);
        v["inp_mousesens"] = json!((app.keys.sensitivity * 100.).round() as i32);

        v
    }
    pub fn display(app: &App, name: &str) -> Result<String> {
        let mut current = json!({});
        Self::collect(app, &mut current);
        let value = match name {
            "cl_port" => json!(app.config.bind.port()),
            "conn_resend_requests_per_second" => {
                json!(app.config.connection.field(name).unwrap().0)
            }
            "snd_enable" => json!(!app.muted),
            "inp_mousesens" => json!((app.keys.sensitivity * 100.).round() as i32),
            "player_name" => json!(app.config.name),
            "player_skin" => json!(app.config.skin),
            "player_clan" => json!(app.config.clan),
            "player_country" => json!(app.config.country),
            _ => current[name].take(),
        };
        let text = match value {
            Value::String(s) => s,
            Value::Bool(v) => u8::from(v).to_string(),
            Value::Number(v) => v.to_string(),
            _ => anyhow::bail!("unknown setting {name}"),
        };
        Ok(format!("{name}  {text}"))
    }
    pub fn save(mut self, app: &App) -> Result<()> {
        if app.options.cl_save_settings == 0 {
            return Ok(());
        }
        let Some(path) = path() else { return Ok(()) };
        let v = &mut self.0;
        Self::collect(app, v);
        if let Some(obj) = v.as_object_mut() {
            obj.remove("cl_save_settings");
            obj.remove("password");
            obj.remove("ui_server_address");
        }
        fs::create_dir_all(path.parent().unwrap())?;
        let temp = path.with_extension(uuid::Uuid::new_v4().to_string());
        fs::write(&temp, serde_json::to_vec_pretty(v)?)?;
        if let Err(e) = fs::rename(&temp, path) {
            let _ = fs::remove_file(temp);
            return Err(e.into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desktop::*;
    #[test]
    fn wide_zoom_survives_restart_with_its_limit() -> Result<()> {
        let mut a = App::new(vec2(1280., 800.), Config::default(), None, true);
        a.command("cl_limit_max_zoom_level 0")?;
        a.command("zoom -40")?;
        let far = a.zoom;
        assert!(far > 1000.);
        let mut v = json!({});
        Preferences::collect(&a, &mut v);
        a.command("reset cl_limit_max_zoom_level")?;
        assert_eq!(a.zoom_target(), 240.);
        a.command("zoom")?;
        assert_eq!(a.zoom_target(), 1.);
        Preferences(v).apply(&mut a);
        assert_eq!(a.zoom_target(), far);
        Ok(())
    }
    #[test]
    fn mirror_configuration_survives_restart_and_reset() -> Result<()> {
        let mut a = App::new(vec2(1280., 800.), Config::default(), None, true);
        a.command("cl_map_download_url https://example.org/maps/")?;
        a.command("cl_map_download_connect_timeout_ms 75")?;
        a.command("toggle cl_map_download_low_speed_limit 1234 4000")?;
        a.command("cl_map_download_low_speed_time 0")?;
        assert!(a.command("cl_map_download_url file:///tmp").is_err());
        assert!(a.command("cl_map_download_low_speed_limit 100001").is_err());
        let cfg = a.config.map_download.clone();
        assert_eq!(cfg.base(), "https://example.org/maps");
        assert_eq!(
            (cfg.connect_ms, cfg.low_speed_limit, cfg.low_speed_time),
            (75, 1234, 0)
        );
        let mut v = json!({});
        Preferences::collect(&a, &mut v);
        for name in [
            "url",
            "connect_timeout_ms",
            "low_speed_limit",
            "low_speed_time",
        ] {
            a.command(&format!("reset cl_map_download_{name}"))?;
        }
        assert_eq!(
            a.config.map_download,
            rivive::MapDownloadSettings::default()
        );
        Preferences(v).apply(&mut a);
        assert_eq!(a.config.map_download, cfg);
        Ok(())
    }
    #[test]
    fn only_timeout_survives_restart() -> Result<()> {
        let mut a = App::new(vec2(1280., 800.), Config::default(), None, false);
        a.command("conn_timeout 45")?;
        a.command("conn_resend_requests_per_second 7")?;
        let configured = a.config.connection;
        for cmd in [
            "conn_timeout 4",
            "conn_timeout 1001",
            "conn_resend_requests_per_second -1",
            "conn_resend_requests_per_second 1001",
        ] {
            assert!(a.command(cmd).is_err());
            assert_eq!(a.config.connection, configured);
        }
        let mut v = json!({});
        Preferences::collect(&a, &mut v);
        assert_eq!(v["conn_timeout"], 45);
        assert!(v.get("conn_resend_requests_per_second").is_none());
        a.command("reset conn_timeout")?;
        a.command("reset conn_resend_requests_per_second")?;
        assert_eq!(a.config.connection, rivive::ConnectionSettings::default());
        Preferences(v).apply(&mut a);
        assert_eq!(Preferences::panel(&a)["conn_timeout"], 45);
        assert_eq!(
            Preferences::panel(&a)["conn_resend_requests_per_second"],
            10
        );
        Ok(())
    }
    #[test]
    fn mouse_sensitivity_above_slider_survives_profile_and_reset() -> Result<()> {
        let mut a = App::new(vec2(1280., 800.), Config::default(), None, false);
        assert_eq!(a.keys.sensitivity, 2.);
        for n in [1, 4, 499, 500, 501, 678, 65536, 99999, 100000] {
            a.command(&format!("inp_mousesens {n}"))?;
            let mut v = json!({});
            Preferences::collect(&a, &mut v);
            a.command("reset inp_mousesens")?;
            assert_eq!(a.keys.sensitivity, 2.);
            Preferences(v).apply(&mut a);
            assert_eq!(Preferences::panel(&a)["inp_mousesens"], n);
        }
        a.command("toggle inp_mousesens 100000 3")?;
        assert_eq!(a.keys.sensitivity, 0.03);
        a.command("toggle inp_mousesens 100000 3")?;
        assert_eq!(a.keys.sensitivity, 1000.);
        Ok(())
    }
}
