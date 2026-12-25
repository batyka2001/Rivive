//! Defaults are taken from the same types as the settings menus. Reset goes
//! through the ordinary setter so the running clients also get the change.
use super::*;
use serde_json::{Value, json};
use std::{collections::BTreeMap, sync::OnceLock};

pub(super) fn values() -> &'static BTreeMap<String, String> {
    static VALUES: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    VALUES.get_or_init(|| {
        let cfg = Config::default();
        let levels = audio::Levels::default();
        let mut v = json!({});
        hud::Settings::default().save(&mut v);
        settings::Options::default().save(&mut v);
        settings::Packs::default().save(&mut v);
        chat::Settings::default().save(&mut v);
        camera::Settings::default().save(&mut v);
        reports::Reports::default().save(&mut v);
        browser::Filters::default().save(&mut v);
        browser::Browser::default().save_order(&mut v);
        browser::Browser::default().save_pages(&mut v);
        v["cl_map_download_url"]=json!(cfg.map_download.base());
        v["cl_menu_map"] = json!(settings::Theme::default().name);
        v["cl_background_entities"] = json!("");
        v["cl_languagefile"] = json!("");
        v["gfx_backend"] = json!("Vulkan");
        v["gfx_gpu_name"] = json!("auto");
        v["ui_server_address"] = json!("127.0.0.1:8303");
        v["password"] = json!("");
        // DDNet 20.4 config_variables.h. A per-part reset must leave the
        // other five textures and their custom colors intact.
        let colors: [u32; 6] = [0x1b6f74, 0xff0000ff, 0x1b6f74, 0x1b759e, 0x1c873e, 0xff];
        for prefix in ["player7", "dummy7"] {
            v[format!("{prefix}_skin")] = json!("auto");
            for (i, part) in rivive::Skin7::NAMES.iter().enumerate() {
                v[format!("{prefix}_skin_{part}")] = json!(rivive::Skin7::DEFAULTS[i]);
                v[format!("{prefix}_color_{part}")] = json!(colors[i]);
                v[format!("{prefix}_use_custom_color_{part}")] = json!(1);
            }
        }
        library::Options::default().save(&mut v);
        export::Settings::default().save(&mut v);
        skin::online::Settings::default().save(&mut v);
        for &key in rivive::ConnectionSettings::NAMES {
            v[key]=json!(cfg.connection.field(key).unwrap().0);
        }
        for &key in rivive::PredictionOptions::NAMES {
            v[key] = json!(cfg.prediction_options.get(key));
        }
        for name in settings_bind::names() {
            if let Some(field) = dummy::Settings::default().field(name) {
                v[name] = json!(*field);
            }
        }
        for (prefix, colors) in [("player", cfg.colors), ("dummy", cfg.dummy_colors)] {
            v[format!("{prefix}_use_custom_color")] = json!(colors.enabled);
            v[format!("{prefix}_color_body")] = json!(colors.body);
            v[format!("{prefix}_color_feet")] = json!(colors.feet);
        }
        let extra = json!({
            "snd_enable":1,"snd_volume":levels.master,"snd_game_volume":levels.game,
            "snd_chat_volume":levels.chat,"snd_ambient_volume":levels.ambient,
            "snd_background_music_volume":levels.music,
            "inp_mousesens":input::MOUSE_SENS_DEFAULT,"inp_controller_guid":"auto","gfx_fullscreen":0,
            "cl_antiping_preinput":cfg.preinput,"cl_antiping_weapons":cfg.predict_weapons,
            "cl_eye_duration":cfg.join.eye_duration,"cl_eye_wheel":cfg.join.eye_wheel,
            "cl_run_on_join":cfg.join.run_on_join,"player_default_eyes":cfg.join.eyes[0],
            "dummy_default_eyes":cfg.join.eyes[1],
            "cl_dummy_port":0,"cl_port":0,"cl_contact_port":0,"bindaddr":"","cl_dummy":0,"cl_dummy_hammer":0,"cl_dummy_copy_moves":0,
            "dbg_tuning":0,"dbg_graphs":0,
        });
        let profile = json!({
            "player_skin":cfg.skin,"dummy_skin":cfg.dummy_skin,
            "player_country":cfg.country,"player_name":cfg.name,"dummy_name":cfg.dummy_name,
            "player_clan":cfg.clan,"cl_skin_filter_string":"",
            "cl_auto_demo_record":cfg.auto_demo_dir.is_some(),"cl_auto_demo_max":cfg.auto_demo_max,
            "cl_auto_demo_on_connect":cfg.auto_demo_on_connect,"cl_replays":cfg.replays,
            "cl_replay_length":cfg.replay_length,"cl_auto_race_record":cfg.race_demo_dir.is_some(),
            "cl_race_record_server_control":cfg.race_server_control,"cl_demo_name":cfg.demo_name,
            "cl_race_ghost":cfg.ghosts,"cl_race_show_ghost":1,"cl_race_save_ghost":1,
            "cl_race_ghost_alpha":40,"cl_reconnect_full":5,"cl_reconnect_timeout":120,
            "br_indicate_finished":0,"cl_friends_ignore_clan":0
        });
        v.as_object()
            .unwrap()
            .iter()
            .chain(extra.as_object().unwrap())
            .chain(profile.as_object().unwrap())
            .map(|(k, v)| {
                (
                    k.clone(),
                    match v {
                        Value::Bool(b) => u8::from(*b).to_string(),
                        Value::String(s) if !s.is_empty() && !s.contains(char::is_whitespace) => {
                            s.clone()
                        }
                        _ => v.to_string(),
                    },
                )
            })
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reset_and_toggle_complete_the_registered_settings() {
        let mut c = Console::default();
        for (prefix, expected) in [
            ("reset inp_mous", "reset inp_mousesens "),
            ("toggle cl_hud_sc", "toggle cl_hud_scale "),
            ("bind v +toggle cl_hud_sc", "bind v +toggle cl_hud_scale "),
        ] {
            c.replace(prefix.into());
            c.complete();
            assert_eq!(c.input, expected);
        }
    }
    #[test]
    fn reset_defaults_have_setters() -> Result<()> {
        let mut a = super::super::tests::app();
        for name in settings_bind::names() {
            assert!(values().contains_key(name), "{name}");
        }
        for name in values().keys() {
            if matches!(
                name.as_str(),
                "cl_dummy" | "cl_dummy_copy_moves" | "cl_dummy_hammer"
            ) {
                continue;
            }
            a.command(&format!("reset {name}"))
                .with_context(|| format!("reset {name}"))?;
        }
        eprintln!(
            "{} reset defaults, {} numeric bindings",
            values().len(),
            settings_bind::names().count()
        );
        Ok(())
    }
    #[test]
    fn resetting_one_sixup_part_preserves_the_other_tee_and_alpha() -> Result<()> {
        let mut a = super::super::tests::app();
        for line in [
            "player7_skin fox",
            "dummy7_skin bluekitty",
            "player7_color_marking 7",
            "player7_color_feet 19",
        ] {
            a.command(line)?;
        }
        let dummy = a.config.dummy_skin7.clone();
        a.command("reset player7_color_marking")?;
        let player = a.config.skin7.as_ref().unwrap();
        assert_eq!(player.colors[1] as u32, 0xff0000ff);
        assert_eq!(player.colors[4], 19);
        assert_eq!(a.config.dummy_skin7, dummy);
        a.command("reset player7_skin")?;
        assert!(a.config.skin7.is_none());
        assert_eq!(a.config.dummy_skin7, dummy);
        Ok(())
    }

    #[test]
    fn reset_is_scoped_and_reapplies_effects() -> Result<()> {
        let mut a = super::super::tests::app();
        for line in [
            "inp_mousesens 4",
            "snd_volume 7",
            "cl_hud_scale 195",
            "cl_default_zoom 14",
            "br_filter_string map",
            "cl_run_on_join /showall",
            "cl_antiping_weapons 0",
            "reset CL_DEFAULT_ZOOM",
            "reset snd_volume",
            "reset cl_run_on_join",
            "reset cl_antiping_weapons",
        ] {
            a.command(line)?;
        }
        assert_eq!(a.zoom, 1.);
        assert_eq!(a.levels, audio::Levels::default());
        assert!(a.muted && a.config.join.run_on_join.is_empty() && a.config.predict_weapons);
        assert_eq!(a.keys.sensitivity, 0.04);
        assert_eq!(a.keys.camera.cl_hud_scale, 195);
        for bad in [
            "reset",
            "reset quit",
            "reset snd_volume 8",
            "reset exec",
            "reset settings.json",
        ] {
            assert!(a.command(bad).is_err());
        }
        assert!(!a.console.quit);
        Ok(())
    }
}
