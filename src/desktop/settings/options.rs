use anyhow::{Result, ensure};
use serde_json::{Value, json};

fn minimum(key: &str) -> i32 {
    if matches!(key, "cl_confirm_disconnect_time" | "cl_confirm_quit_time") {
        -1
    } else if key == "snd_rate" {
        5512
    } else if key == "snd_buffer_size" {
        128
    } else if key == "cl_text_entities_size" {
        20
    } else if matches!(
        key,
        "cl_editor_max_history"
            | "cl_rotation_radius"
            | "cl_rotation_speed"
            | "cl_camera_speed"
            | "gfx_text_overlay"
    ) {
        1
    } else {
        0
    }
}

macro_rules! options {
    ($($name:ident, $initial:expr, $max:expr;)+) => {
        pub const NAMES: &[&str] = &[$(stringify!($name),)+];
        #[derive(Clone)]
        pub struct Options { $(pub $name: i32,)+ }
        impl Default for Options {
            fn default() -> Self { Self { $($name: $initial,)+ } }
        }
        impl Options {
            pub fn default_value(key:&str) -> Option<i32> {
                match key { $(stringify!($name)=>Some($initial),)+ _=>None }
            }
            pub fn load(&mut self, data:&Value) {
                $(if stringify!($name)!="cl_save_settings" && let Some(value) = data[stringify!($name)].as_i64().filter(|v| (i64::from(minimum(stringify!($name)))..=$max).contains(v)) {
                    self.$name=value as i32;
                })+
            }
            pub fn save(&self, data:&mut Value) {
                $(data[stringify!($name)]=json!(self.$name);)+
            }
            pub fn field(&mut self,name:&str)->Option<(&mut i32,i32,i32)> {
                match name {
                    $(stringify!($name) => Some((&mut self.$name,minimum(name),$max)),)+
                    _=>None,
                }
            }
            pub fn command(&mut self,name:&str,arg:&str)->Result<String> {
                let (v,min,max) = self.field(name).ok_or_else(||anyhow::anyhow!("Unknown setting"))?;
                if !arg.is_empty() {
                    let n=if let Some(hex)=arg.strip_prefix("0x").filter(|_|max==16777215){i32::from_str_radix(hex,16)?}else{arg.parse()?};
                    ensure!((min..=max).contains(&n),"{name} {min}–{max}");
                    *v=n;
                }
                Ok(format!("{name}  {v}"))
            }
        }
    };
}
options! {
    ui_settings_page,0,10;
    cl_skip_start_menu,0,1;
    cl_streamer_mode,0,1;
    cl_authed_player_color,5898211,16777215;
    cl_same_clan_color,5898211,16777215;
    cl_sub_tick_aiming,1,1;
    cl_show_start_menu_images,1,1;
    cl_rotation_radius,30,500;
    cl_rotation_speed,40,120;
    cl_camera_speed,5,40;
    cl_background_show_tiles_layers,0,1;
    cl_back_button,0,1;
    cl_back_button_x,5000,1000000;
    cl_back_button_y,5000,1000000;
    console_enable_colors,1,1;
    inp_ignored_modifiers,0,65536;
    inp_translated_keys,0,1;
    ui_colorize_gametype,1,1;
    cl_editor_max_history,50,500;
    ed_autosave_interval,10,240;
    ed_autosave_max,10,1000;
    ed_smooth_zoom_time,250,5000;
    ed_limit_max_zoom_level,1,1;
    ed_zoom_target,0,1;
    ed_showkeys,0,1;
    ed_layer_selector,1,1;
    ed_show_ingame_entities,0,1;
    cl_text_entities_editor,1,1;
    gh_sort,1,2;
    gh_sort_order,0,1;
    cl_race_ghost_strict_map,0,1;
    cl_race_ghost_server_control,1,1;
    cl_map_download_connect_timeout_ms,2000,100000;
    cl_map_download_low_speed_limit,4000,100000;
    cl_map_download_low_speed_time,3,100000;
    cl_confirm_quit_time,20,1440;
    cl_confirm_disconnect_time,20,1440;
    cl_save_settings,1,1;
    cl_shownotifications,1,1;
    cl_demo_keyboard_shortcuts,1,1;
    cl_demo_show_pause,1,1;
    cl_demo_show_speed,0,1;
    cl_video_pausewithdemo,1,1;
    cl_race_ghost_save_best,1,1;
    cl_background_color,128,16777215;
    cl_background_entities_color,128,16777215;
    cl_overlay_entities,0,100;
    cl_text_entities,1,1;
    cl_text_entities_size,100,100;
    cl_autoswitch_weapons,1,1;
    cl_autoswitch_weapons_out_of_ammo,0,1;
    cl_refresh_rate,0,10000;
    cl_refresh_rate_inactive,60,10000;
    gfx_screen,0,15;
    gfx_fullscreen,0,3;
    gfx_screen_width,0,65535;
    gfx_screen_height,0,65535;
    gfx_screen_refresh_rate,0,2000;
    gfx_display_all_video_modes,0,1;
    gfx_backgroundrender,1,1;
    gfx_fsaa_samples,0,64;
    gfx_text_overlay,10,100;
    gfx_noclip,0,1;
    dbg_render_group_clips,0,1;
    ui_smooth_scroll_time,500,5000;
    gfx_borderless,0,1;
    gfx_high_detail,1,1;
    cl_showquads,1,1;
    snd_enable_music,0,1;
    cl_threadsoundloading,1,1;
    snd_rate,48000,384000;
    snd_buffer_size,512,32768;
    snd_nonactive_mute,0,1;
    snd_game,1,1;
    snd_gun,1,1;
    snd_long_pain,1,1;
    snd_chat,1,1;
    snd_team_chat,1,1;
    snd_servermessage,1,1;
    snd_highlight,1,1;
    cl_show_finish_messages,1,1;
    cl_message_friend,1,1;
    cl_message_system_color,2817983,16777215;
    cl_message_client_color,9633471,16777215;
    cl_message_highlight_color,65471,16777215;
    cl_message_team_color,5636050,16777215;
    cl_message_color,255,16777215;
    cl_laser_rifle_inner_color,11206591,16777215;
    cl_laser_rifle_outline_color,11176233,16777215;
    cl_laser_sg_inner_color,1467241,16777215;
    cl_laser_sg_outline_color,1866773,16777215;
    cl_laser_door_inner_color,7701379,16777215;
    cl_laser_door_outline_color,7667473,16777215;
    cl_laser_freeze_inner_color,12001153,16777215;
    cl_laser_freeze_outline_color,11613223,16777215;
    cl_laser_dragger_inner_color,42398,16777215;
    cl_laser_dragger_outline_color,57618,16777215;
    cl_kill_message_normal_color,255,16777215;
    cl_kill_message_highlight_color,255,16777215;
    cl_message_friend_color,65425,16777215;

}

impl Options {
    pub fn sound(&self, id: i32) -> bool {
        match id {
            32..=34 => true, // channel-specific filtering happens before enqueue
            0 => self.snd_game != 0 && self.snd_gun != 0,
            12 => self.snd_game != 0 && self.snd_long_pain != 0,
            _ => self.snd_game != 0,
        }
    }
    pub fn rate(&self, active: bool, playing: bool, render: i32) -> i32 {
        if !active {
            return self.cl_refresh_rate_inactive;
        }
        let render = if playing { render } else { 60 };
        match (self.cl_refresh_rate, render) {
            (0, r) | (r, 0) => r,
            (update, r) => update.min(r),
        }
    }
}
use super::{Color, skin};
pub fn color(value: i32) -> Color {
    let part = |shift: u32| ((value >> shift) & 255) as f32 / 255.;
    skin::hsl(part(16), part(8), part(0))
}
impl Options {
    pub fn laser(&self, kind: i32, subtype: i32) -> (Color, Color) {
        let (outer, inner) = match kind {
            1 => (self.cl_laser_sg_outline_color, self.cl_laser_sg_inner_color),
            2 => (
                self.cl_laser_door_outline_color,
                self.cl_laser_door_inner_color,
            ),
            4 => (
                self.cl_laser_dragger_outline_color,
                self.cl_laser_dragger_inner_color,
            ),
            3 => (
                self.cl_laser_freeze_outline_color,
                self.cl_laser_freeze_inner_color,
            ),
            5 | 6 if matches!(subtype, 2 | 3) => (
                self.cl_laser_freeze_outline_color,
                self.cl_laser_freeze_inner_color,
            ),
            _ => (
                self.cl_laser_rifle_outline_color,
                self.cl_laser_rifle_inner_color,
            ),
        };
        (color(outer), color(inner))
    }
}
