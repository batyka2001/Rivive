use super::*;

pub(super) struct Row {
    pub key: &'static str,
    pub label: &'static str,
    pub min: i32,
    pub max: i32,
}
impl Row {
    fn new(key: &'static str, label: &'static str, min: i32, max: i32) -> Self {
        Self {
            key,
            label,
            min,
            max,
        }
    }
}
pub(super) fn rows(a: &mut App, tab: i32, sub: usize) -> Vec<Row> {
    let tr = language(a.ru);
    let mut result = Vec::new();
    macro_rules! fields {
        ($($key:ident, $en:literal, $ru:literal $(,$lo:expr,$hi:expr)?;)+) => {
            $(result.push(Row::new(stringify!($key),tr($en,$ru),fields!(@lo $($lo)?),fields!(@hi $($hi)?)));)+
        };
        (@lo)=>{0}; (@hi)=>{1}; (@lo $n:expr)=>{$n}; (@hi $n:expr)=>{$n};
    }
    match tab {
        1 => {
            fields! {
                cl_skip_start_menu,"Skip start menu","Сразу к списку серверов";
                cl_streamer_mode,"Streamer mode (hide codes)","Режим стримера (скрывать коды)";
                console_enable_colors,"Console text colors","Цвета текста консоли";
                cl_show_start_menu_images,"Start menu images","Рисунки на кнопках главного меню";
                cl_rotation_radius,"Menu camera radius","Радиус движения камеры меню",1,500;
                cl_rotation_speed,"Menu orbit duration (s)","Время оборота камеры меню (с)",1,120;
                cl_camera_speed,"Menu camera travel speed","Скорость переходов камеры меню",1,40;
                ui_colorize_gametype,"Color game types","Цвета режимов в списке серверов";
                cl_autoswitch_weapons,"Switch weapon on pickup","Смена оружия при подборе";
                cl_autoswitch_weapons_out_of_ammo,"Switch weapon when out of ammo","Смена оружия без патронов";
                cl_dyncam,"Dynamic camera","Динамическая камера";
                cl_dyncam_smoothness,"Camera smoothness","Плавность камеры",0,100;
                cl_dyncam_stabilizing,"Camera stabilization","Стабилизация камеры",0,100;
                cl_mouse_followfactor,"Camera follow factor","Следование за мышью",0,200;
                cl_refresh_rate,"Update limit (0 = unlimited)","Лимит обновления (0 = без лимита)",0,10000;
                cl_refresh_rate_inactive,"Inactive window limit","Лимит в фоне",0,10000;
                gfx_backgroundrender,"Render in background","Отрисовка в фоне";
                ui_smooth_scroll_time,"Server list scrolling (ms)","Прокрутка серверов (мс)",0,5000;
                cl_auto_demo_record,"Automatically record demos","Автозапись демо";
                cl_auto_demo_max,"Maximum demos (0 = unlimited)","Лимит демо (0 = без лимита)",0,1000;
                cl_auto_demo_on_connect,"Record on connect","Запись при подключении";
                cl_auto_screenshot,"Auto scoreboard screenshot","Снимок таблицы после игры";
                cl_auto_screenshot_max,"Scoreboard screenshot limit","Лимит снимков таблицы",0,1000;
                cl_auto_statboard_screenshot,"Auto statistics screenshot","Снимок статистики после игры";
                cl_auto_statboard_screenshot_max,"Statistics screenshot limit","Лимит снимков статистики",0,1000;
                cl_auto_csv,"Automatically save CSV","Сохранять статистику в CSV";
                cl_auto_csv_max,"CSV file limit","Лимит файлов CSV",0,1000;
                cl_map_download_connect_timeout_ms,"Map connection timeout (ms)","Ожидание сервера карт (мс)",0,100000;
                cl_map_download_low_speed_limit,"Minimum map speed (B/s)","Мин. скорость загрузки (байт/с)",0,100000;
                cl_map_download_low_speed_time,"Slow map timeout (s)","Ожидание при низкой скорости (с)",0,100000;
                cl_confirm_disconnect_time,"Confirm disconnect after (min)","Подтверждать отключение через (мин)",-1,1440;
                cl_confirm_quit_time,"Confirm quit after (min)","Подтверждать выход через (мин)",-1,1440;
                cl_save_settings,"Save settings on exit","Сохранять настройки при выходе";
                cl_reconnect_full,"Retry full server after (s)","Повтор при заполнении (с)",0,600;
                cl_reconnect_timeout,"Retry after timeout (s)","Повтор после таймаута (с)",0,600;
                conn_timeout,"Connection timeout (s)","Таймаут соединения (с)",5,1000;
                conn_resend_requests_per_second,"Resend replies per second (0 = unlimited)","Ответы на запрос повтора в секунду (0 — без лимита)",0,1000;
                cl_port,"Player UDP port (0 = auto)","UDP-порт игрока (0 — авто)",0,65535;
                cl_dummy_port,"Dummy UDP port (0 = auto)","UDP-порт Dummy (0 — авто)",0,65535;
                cl_contact_port,"Browser UDP port (0 = auto)","UDP-порт браузера (0 — авто)",0,65535;
                cl_shownotifications,"Desktop notifications when unfocused","Уведомления в фоне";
                cl_demo_keyboard_shortcuts,"Demo keyboard shortcuts","Клавиши проигрывателя";
                cl_demo_show_pause,"Show play and pause in demos","Значки паузы и запуска демо";
                cl_demo_show_speed,"Show speed changes in demos","Изменения скорости демо";
                cl_video_pausewithdemo,"Pause video with demo","Ставить запись на паузу вместе с демо";
                ed_autosave_interval,"Editor autosave (minutes, 0 = off)","Автосохранение карт (мин, 0 — выкл.)",0,240;
                ed_autosave_max,"Backups per map (0 = unlimited)","Копий на карту (0 — без лимита)",0,1000;
                cl_editor_max_history,"Editor undo limit","Действий для отмены в редакторе",1,500;
                ed_smooth_zoom_time,"Editor zoom duration (ms)","Плавность зума редактора (мс)",0,5000;
                ed_limit_max_zoom_level,"Limit editor zoom","Ограничивать зум редактора";
                ed_zoom_target,"Zoom towards cursor in editor","Зум к курсору в редакторе";
                ed_showkeys,"Show pressed keys in editor","Нажатые клавиши в редакторе";
                ed_layer_selector,"Ctrl + RMB selects layer","Ctrl + ПКМ выбирает слой";
                ed_show_ingame_entities,"Preview items as in game","Предметы в редакторе как в игре";
                cl_text_entities_editor,"Show entity values in editor","Параметры тайлов в редакторе";
            }
        }
        3 => {
            let dummy = a.edit_dummy;
            let keys = if dummy {
                [
                    "dummy_use_custom_color",
                    "dummy_color_body",
                    "dummy_color_feet",
                    "dummy_default_eyes",
                ]
            } else {
                [
                    "player_use_custom_color",
                    "player_color_body",
                    "player_color_feet",
                    "player_default_eyes",
                ]
            };
            result.push(Row::new(keys[0], tr("Custom colors", "Свои цвета"), 0, 1));
            result.push(Row::new(keys[1], tr("Body", "Тело"), 0, 0xffffff));
            result.push(Row::new(keys[2], tr("Feet", "Ноги"), 0, 0xffffff));
            result.push(Row::new(
                keys[3],
                tr("Default eyes", "Выражение глаз"),
                0,
                5,
            ));
            fields! {
                cl_fat_skins,"Fat skins","Широкие скины";
                cl_download_skins,"Download skins","Загружать скины";
                cl_download_community_skins,"Community skins","Скины сообщества";
                cl_vanilla_skins_only,"Vanilla skins only","Только стандартные скины";
                cl_eye_wheel,"Eye selector","Выбор глаз в меню эмоций";
                cl_eye_duration,"Eye duration (s)","Длительность эмоции глаз (с)",1,999999;
            }
        }
        4 => {
            if sub == 0 {
                fields! {cl_hud_scale,"HUD size (%)","Размер HUD (%)",75,200;
                cl_spec_cursor,"Spectator cursor","Прицел при наблюдении";}
            }
            if sub == 0 {
                fields! {
                    cl_authed_player_color,"Authenticated players","Цвет имён администраторов",0,0xffffff;
                    cl_same_clan_color,"Your clan in scoreboard","Цвет своего клана в таблице",0,0xffffff;
                }
            }
            if sub == 1 {
                fields! {
                    cl_chat_size,"Text size","Размер текста",10,100;
                    cl_chat_width,"Chat width","Ширина чата",140,400;
                    cl_message_friend,"Mark friends","Отметка друзей";
                }
            }
            for (&key, &(en, ru)) in hud::NAMES.iter().zip(hud::LABELS) {
                let group = if key.starts_with("cl_nameplates") {
                    2
                } else if key.contains("chat") {
                    1
                } else if matches!(
                    key,
                    "cl_show_broadcasts"
                        | "cl_showkillmessages"
                        | "cl_motd_time"
                        | "cl_print_motd"
                        | "cl_print_broadcasts"
                ) {
                    4
                } else {
                    0
                };
                if group == sub {
                    let max = a.hud.field(key).unwrap().1;
                    result.push(Row::new(key, tr(en, ru), 0, i32::from(max)));
                }
            }
            for (&key, &(en, ru)) in hud::PLATES.iter().zip(hud::PLATE_LABELS) {
                if (if key.contains("hook_coll") { 3 } else { 2 }) == sub {
                    let (_, lo, hi) = a.hud.plates.field(key).unwrap();
                    result.push(Row::new(key, tr(en, ru), lo, hi));
                }
            }
            if sub == 1 {
                fields! {
                    cl_chat_background_color,"Chat background (HSLA)","Фон чата (HSLA)",i32::MIN,i32::MAX;
                    cl_message_color,"Normal","Обычные сообщения",0,0xffffff;
                    cl_message_friend_color,"Friends","Друзья",0,0xffffff;
                    cl_message_system_color,"Server","Сервер",0,0xffffff;
                    cl_message_client_color,"Client","Клиент",0,0xffffff;
                    cl_message_highlight_color,"Highlights","Упоминания",0,0xffffff;
                    cl_message_team_color,"Team","Команда",0,0xffffff;
                }
            }
            if sub == 3 {
                fields! {
                    cl_hook_coll_color_no_coll,"Unhookable","Нельзя зацепиться",0,0xffffff;
                    cl_hook_coll_color_hookable_coll,"Hookable","Можно зацепиться",0,0xffffff;
                    cl_hook_coll_color_tee_coll,"Tee collision","Попадание в игрока",0,0xffffff;
                    cl_hook_coll_tip_color,"Line tip (HSLA)","Кончик линии (HSLA)",i32::MIN,i32::MAX;
                }
            }
            if sub == 4 {
                fields! {
                    cl_show_finish_messages,"Finish messages","Сообщения о финише";
                    cl_kill_message_normal_color,"Kill messages","Обычная смерть",0,0xffffff;
                    cl_kill_message_highlight_color,"Own kills and deaths","Свои убийства и смерти",0,0xffffff;
                }
            }
            if sub == 5 {
                fields! {
                    cl_laser_rifle_inner_color,"Laser · center","Лазер · центр",0,0xffffff;
                    cl_laser_rifle_outline_color,"Laser · outline","Лазер · контур",0,0xffffff;
                    cl_laser_sg_inner_color,"Shotgun · center","Дробовик · центр",0,0xffffff;
                    cl_laser_sg_outline_color,"Shotgun · outline","Дробовик · контур",0,0xffffff;
                    cl_laser_door_inner_color,"Door · center","Дверь · центр",0,0xffffff;
                    cl_laser_door_outline_color,"Door · outline","Дверь · контур",0,0xffffff;
                    cl_laser_freeze_inner_color,"Freeze · center","Заморозка · центр",0,0xffffff;
                    cl_laser_freeze_outline_color,"Freeze · outline","Заморозка · контур",0,0xffffff;
                    cl_laser_dragger_inner_color,"Dragger · center","Притягиватель · центр",0,0xffffff;
                    cl_laser_dragger_outline_color,"Dragger · outline","Притягиватель · контур",0,0xffffff;
                }
            }
        }
        5 => {
            fields! {
                inp_mousesens,"Mouse sensitivity (%)","Чувствительность мыши (%)",1,input::MOUSE_SENS_MAX;
                ui_mousesens,"Scoreboard cursor speed (%)","Скорость курсора таблицы (%)",1,100000;
                cl_mouse_deadzone,"Mouse dead zone","Мёртвая зона мыши",0,3000;
                cl_mouse_followfactor,"Camera follow factor","Следование за мышью",0,200;
                cl_mouse_min_distance,"Minimum distance","Минимальная дистанция",0,5000;
                cl_mouse_max_distance,"Maximum distance","Максимальная дистанция",0,5000;
                cl_dyncam_mousesens,"Dynamic camera sensitivity","Чувствительность динамической камеры",0,100000;
                cl_dyncam_deadzone,"Dynamic dead zone","Мёртвая зона камеры",1,1300;
                cl_dyncam_follow_factor,"Dynamic follow factor","Смещение камеры",0,200;
                cl_dyncam_min_distance,"Dynamic minimum distance","Ближняя граница камеры",0,2000;
                cl_dyncam_max_distance,"Dynamic maximum distance","Дальняя граница камеры",0,2000;
                cl_spectator_mouseclicks,"Click to change spectator target","Смена цели кликом мыши";
                cl_dummy_resetonswitch,"Reset after swap","Сброс при переключении",0,2;
                cl_dummy_restore_weapon,"Restore dummy weapon","Вернуть оружие Dummy";
                cl_touch_controls,"Touch controls","Сенсорное управление";
                cl_back_button,"Draggable back button","Плавающая кнопка «Назад»";
                inp_translated_keys,"Use current layout for bindings","Учитывать раскладку в привязках";
                inp_ignored_modifiers,"Ignored modifier mask","Маска игнорируемых модификаторов",0,65536;
                inp_controller_enable,"Enable controller","Включить геймпад";
                inp_controller_absolute,"Absolute aim","Абсолютное прицеливание";
                inp_controller_sens,"Controller sensitivity (%)","Чувствительность геймпада (%)",1,100000;
                ui_controller_sens,"Controller menu speed (%)","Скорость курсора в меню (%)",1,100000;
                inp_controller_tolerance,"Stick dead zone","Мёртвая зона стика",0,50;
                inp_controller_x,"Horizontal aim axis","Ось прицела по горизонтали",0,12;
                inp_controller_y,"Vertical aim axis","Ось прицела по вертикали",0,12;
            }
        }
        6 => {
            fields! {
                gfx_fullscreen,"Window mode   F11","Режим окна   F11",0,3;
                gfx_borderless,"Borderless window","Окно без рамки";
                gfx_vsync,"Vertical sync","Вертикальная синхронизация";
                gfx_refresh_rate,"FPS limit (0 = unlimited)","Лимит FPS (0 = без лимита)",0,10000;
                cl_showfps,"Show FPS","Показывать FPS";
                gfx_high_detail,"High detail","Высокая детализация";
                cl_showquads,"Background quads","Фоновые четырёхугольники";
                gfx_display_all_video_modes,"Show all video modes","Все видеорежимы";
                gfx_fsaa_samples,"MSAA after restart","Сглаживание после перезапуска",0,64;
                gfx_text_overlay,"Minimum tile label size (px)","Порог подписей тайлов (пкс)",1,100;
                gfx_noclip,"Ignore map group clipping","Без обрезки групп карты";
                dbg_render_group_clips,"Show group clipping bounds","Границы обрезки групп";
            }
        }
        7 => {
            fields! {
                snd_enable,"Use sounds","Включить звук";
                snd_enable_music,"Play background music","Фоновая музыка";
                snd_nonactive_mute,"Mute when inactive","Без звука в фоне";
                snd_game,"Game sounds","Игровые звуки";
                snd_gun,"Gun sound","Звук пистолета";
                snd_long_pain,"Long pain sound in freeze","Стрельба в заморозке";
                snd_servermessage,"Server messages","Сообщения сервера";
                snd_chat,"Regular chat","Общий чат";
                snd_team_chat,"Team chat","Командный чат";
                snd_highlight,"Highlighted messages","Упоминания";
                snd_volume,"Master volume","Общая громкость",0,100;
                snd_game_volume,"Game volume","Громкость игры",0,100;
                snd_chat_volume,"Chat volume","Громкость чата",0,100;
                snd_ambient_volume,"Map volume","Звуки карты",0,100;
                snd_background_music_volume,"Music volume","Громкость музыки",0,100;
                cl_threadsoundloading,"Load map sounds in background","Загружать звуки карты в фоне";
                snd_rate,"Sample rate after restart (Hz)","Частота после перезапуска (Гц)",5512,384000;
                snd_buffer_size,"Buffer after restart (frames)","Буфер после перезапуска (кадры)",128,32768;
            }
        }
        8 => {
            fields! {
                cl_predict,"Predict movement","Предсказание движения";
                cl_background_show_tiles_layers,"Tiles in entity background","Тайлы на фоне режима сущностей";
                cl_predict_dummy,"Predict Dummy movement","Предсказание движения Dummy";
                cl_antiping,"AntiPing","Антипинг";
                cl_sub_tick_aiming,"Aim at the instant of fire or hook","Прицел в момент выстрела или хука";
                cl_antiping_players,"Predict players","Предсказание игроков",0,3;
                cl_antiping_grenade,"Predict grenades","Предсказание гранат";
                cl_antiping_weapons,"Predict weapons","Предсказание оружия";
                cl_antiping_gunfire,"Predict gunfire","Предсказание выстрелов";
                cl_predict_events,"Predict item and weapon effects","Ранние звуки и эффекты оружия и предметов";
                cl_antiping_preinput,"Use preinputs","Предварительный ввод";
                cl_antiping_smooth,"Smooth corrections","Сглаживание поправок";
                cl_prediction_margin,"Prediction margin (ms)","Запас предсказания (мс)",1,300;
                cl_antiping_limit,"Prediction delay (ms)","Задержка предсказания (мс)",0,500;
                cl_antiping_percent,"Prediction (%)","Предсказание (%)",0,100;
                cl_predict_freeze,"Predict freeze","Предсказание заморозки",0,2;
                cl_overlay_entities,"Overlay entities (%)","Видимость игровых тайлов (%)",0,100;
                cl_text_entities,"Show text entities","Подписи игровых тайлов";
                cl_text_entities_size,"Text size (%)","Размер подписей (%)",20,100;
                cl_background_color,"Background","Цвет фона",0,0xffffff;
                cl_background_entities_color,"Entities background","Фон игровых тайлов",0,0xffffff;
                cl_default_zoom,"Default zoom","Масштаб камеры",0,20;
                cl_smooth_zoom_time,"Zoom time (ms)","Плавность зума (мс)",0,5000;
                cl_limit_max_zoom_level,"Limit zoom out","Ограничить отдаление камеры";
                cl_show_others,"Show other teams","Показывать другие команды",0,2;
                cl_show_others_alpha,"Other teams opacity","Видимость других команд",0,100;
                cl_spec_auto_sync,"Sync spectator camera","Следовать за камерой игрока";
                cl_smooth_spectating_time,"Camera transition (ms)","Переход между игроками (мс)",0,5000;
                cl_multiview_sensitivity,"Multi-view camera speed","Скорость общей камеры",0,200;
                cl_multiview_zoom_smoothness,"Multi-view zoom time (ms)","Зум общей камеры (мс)",50,5000;
                cl_race_ghost,"Enable ghosts","Включить призраков";
                cl_race_show_ghost,"Show ghosts","Показывать призраков";
                cl_race_save_ghost,"Save ghosts","Сохранять призраков";
                cl_race_ghost_save_best,"Save only faster ghosts","Сохранять только улучшения";
                cl_race_ghost_strict_map,"Require exact map version","Призраки только для этой версии карты";
                cl_race_ghost_server_control,"Let server start ghosts","Запуск призраков по сигналу сервера";
                gh_sort,"Sort ghosts (player, time, date)","Сортировка призраков (ник, время, дата)",0,2;
                gh_sort_order,"Reverse ghost order","Обратный порядок призраков";
                cl_race_ghost_alpha,"Ghost opacity","Видимость призраков",0,100;
                cl_auto_race_record,"Record races","Записывать заезды";
                cl_replays,"Enable replays","Включить повторы";
                cl_replay_length,"Replay length (seconds)","Длина повтора (с)",10,600;
            }
        }
        _ => {}
    }
    result
}

impl Row {
    fn logarithmic(&self) -> bool {
        matches!(
            self.key,
            "inp_mousesens" | "ui_mousesens" | "inp_controller_sens" | "ui_controller_sens"
        ) || self.key.starts_with("snd_") && self.key.ends_with("volume")
    }

    // DDNet CLogarithmicScrollbarScale(25). The UI slider ends at 500%,
    // but manually entered UI sensitivities can exceed the slider range.
    fn scale(&self) -> (f32, f32) {
        let max = if matches!(
            self.key,
            "inp_mousesens" | "ui_mousesens" | "inp_controller_sens" | "ui_controller_sens"
        ) {
            500
        } else {
            self.max
        };
        ((self.min as f32 + 25.).ln(), (max as f32 + 25.).ln())
    }
    pub(super) fn fraction(&self, value: i32) -> f32 {
        if self.logarithmic() {
            let (low, high) = self.scale();
            (((value as f32 + 25.).ln() - low) / (high - low)).clamp(0., 1.)
        } else {
            (value - self.min) as f32 / (self.max - self.min) as f32
        }
    }
    pub(super) fn absolute(&self, fraction: f32) -> i32 {
        let t = fraction.clamp(0., 1.);
        if self.logarithmic() {
            let (low, high) = self.scale();
            (low + t * (high - low)).exp().round() as i32 - 25
        } else {
            self.min + (t * (self.max - self.min) as f32).round() as i32
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_logarithmic_scales() {
        for (key, min, max, end) in [
            ("snd_volume", 0, 100, 100),
            ("snd_ambient_volume", 0, 100, 100),
            ("inp_mousesens", 1, input::MOUSE_SENS_MAX, 500),
            ("ui_mousesens", 1, 100000, 500),
            ("cl_nameplates_size", -50, 100, 100),
        ] {
            let row = Row::new(key, "", min, max);
            assert_eq!(row.absolute(-0.2), min);
            assert_eq!(row.absolute(1.2), end);
            assert_eq!(row.fraction(max), 1.);
            for n in min..=end {
                assert_eq!(row.absolute(row.fraction(n)), n);
            }
        }
        assert_eq!(Row::new("snd_volume", "", 0, 100).absolute(0.5), 31);
    }
}
