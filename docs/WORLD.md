# Предметы, частицы и звуки карты

Сверка с DDNet 20.4, ревизия `81a2cb137`. Слева перечислены определения методов из шести файлов игрового клиента. Справа указаны точки входа в Rust и проверки отдельных сценариев. Две перегрузки RenderLaser показаны отдельно. Конструкторы и методы в заголовках здесь не учитываются.

Ссылка на проверку показывает, какой сценарий можно повторить. Она не гарантирует совпадения всех ветвей или кадров. Прочерк в среднем столбце означает пробел в переносе. По этой выборке нельзя вычислить общий процент готовности.

Остаётся сравнить полное восстановление следа при запоздалом появлении снаряда, порядок групп частиц, разброс отскоков и поведение нестандартных карт. Отдельное поле скоростей CFlow не перенесено. Встроенные дорожки Opus и внешние файлы из mapres используют общий бюджет памяти. Слои типа 9 преобразуются в тип 10 при сохранении в редакторе.

Для сверки запустите `python3 tests/world_inventory.py --check` в каталоге `rust-client`. Без флага скрипт обновит ссылки.

## effects.cpp

| DDNet | Rust | Проверка сценария |
| --- | --- | --- |
| [`CEffects::AirJump`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/effects.cpp#L26) | [`snapshot_effects`](../src/client/effects.rs#L129) | [`effects_delayed_air_jump_and_finish`](../tests/weapons.rs#L1985) |
| [`CEffects::DamageIndicator`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/effects.cpp#L52) | [`collect`](../src/client/effects.rs#L55) | [`freeze_seconds_jump_edges_damage_and_birthday`](../src/client/effects.rs#L258) |
| [`CEffects::PowerupShine`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/effects.cpp#L57) | [`shine`](../src/desktop/draw/particles.rs#L387) | — |
| [`CEffects::FreezingFlakes`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/effects.cpp#L80) | [`snow`](../src/desktop/draw/particles.rs#L355) | — |
| [`CEffects::SparkleTrail`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/effects.cpp#L107) | [`sparkle`](../src/desktop/draw/particles.rs#L373) | — |
| [`CEffects::SmokeTrail`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/effects.cpp#L127) | [`trail`](../src/desktop/draw/particles.rs#L423) | [`projectile_streams_do_not_bridge_portals`](../src/desktop/draw/particles.rs#L653) |
| [`CEffects::SkidTrail`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/effects.cpp#L147) | [`skid`](../src/desktop/draw/particles.rs#L412) | — |
| [`CEffects::BulletTrail`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/effects.cpp#L176) | [`trail`](../src/desktop/draw/particles.rs#L423) | [`projectile_streams_do_not_bridge_portals`](../src/desktop/draw/particles.rs#L653) |
| [`CEffects::PlayerSpawn`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/effects.cpp#L194) | [`event`](../src/desktop/draw/particles.rs#L215) | [`effects_delayed_air_jump_and_finish`](../tests/weapons.rs#L1985) |
| [`CEffects::PlayerDeath`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/effects.cpp#L218) | [`event`](../src/desktop/draw/particles.rs#L215) | [`effects_delayed_air_jump_and_finish`](../tests/weapons.rs#L1985) |
| [`CEffects::Confetti`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/effects.cpp#L274) | [`event`](../src/desktop/draw/particles.rs#L215) | [`effects_delayed_air_jump_and_finish`](../tests/weapons.rs#L1985) |
| [`CEffects::Explosion`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/effects.cpp#L328) | [`event`](../src/desktop/draw/particles.rs#L215) | [`burst_sizes_and_expiration`](../src/desktop/draw/particles.rs#L601) |
| [`CEffects::HammerHit`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/effects.cpp#L394) | [`event`](../src/desktop/draw/particles.rs#L215) | [`burst_sizes_and_expiration`](../src/desktop/draw/particles.rs#L601) |
| [`CEffects::OnRender`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/effects.cpp#L412) | [`begin`](../src/desktop/draw/particles.rs#L172) | [`emission_frequency_is_game_clock_based`](../src/desktop/draw/particles.rs#L565) |

## particles.cpp

| DDNet | Rust | Проверка сценария |
| --- | --- | --- |
| [`CParticles::OnReset`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/particles.cpp#L26) | [`begin`](../src/desktop/draw/particles.rs#L172) | [`pause_seek_and_switch_clear_only_at_boundaries`](../src/desktop/draw/particles.rs#L581) |
| [`CParticles::Add`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/particles.cpp#L42) | [`emit`](../src/desktop/draw/particles.rs#L345) | [`burst_sizes_and_expiration`](../src/desktop/draw/particles.rs#L601) |
| [`CParticles::Update`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/particles.cpp#L72) | [`step`](../src/desktop/draw/particles.rs#L98) | [`rebound_and_wall_smoke`](../src/desktop/draw/particles.rs#L630) |
| [`CParticles::OnRender`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/particles.cpp#L140) | [`world`](../src/desktop/draw.rs#L663) | — |
| [`CParticles::OnInit`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/particles.cpp#L151) | [`texture`](../src/desktop/draw/particles.rs#L24) | — |
| [`CParticles::ParticleIsVisibleOnScreen`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/particles.cpp#L176) | [`draw`](../src/desktop/draw/particles.rs#L455) | — |
| [`CParticles::RenderGroup`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/particles.cpp#L191) | [`draw`](../src/desktop/draw/particles.rs#L455) | — |

## damageind.cpp

| DDNet | Rust | Проверка сценария |
| --- | --- | --- |
| [`CDamageInd::Create`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/damageind.cpp#L18) | [`event`](../src/desktop/draw/particles.rs#L215) | [`burst_sizes_and_expiration`](../src/desktop/draw/particles.rs#L601) |
| [`CDamageInd::OnRender`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/damageind.cpp#L26) | [`draw`](../src/desktop/draw/particles.rs#L455) | — |
| [`CDamageInd::OnInit`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/damageind.cpp#L66) | [`texture`](../src/desktop/draw/particles.rs#L24) | — |
| [`CDamageInd::OnReset`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/damageind.cpp#L81) | [`begin`](../src/desktop/draw/particles.rs#L172) | [`pause_seek_and_switch_clear_only_at_boundaries`](../src/desktop/draw/particles.rs#L581) |

## items.cpp

| DDNet | Rust | Проверка сценария |
| --- | --- | --- |
| [`CItems::RenderProjectile`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/items.cpp#L22) | [`render_projectiles`](../src/physics/projectile.rs#L705) | [`portal_grenade`](../tests/weapons.rs#L1525) |
| [`CItems::RenderPickup`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/items.cpp#L129) | [`sprites`](../src/desktop/draw/pickup.rs#L21) | [`freeze_heart_visible_before_contact`](../src/desktop/draw/pickup.rs#L122) |
| [`CItems::RenderFlags`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/items.cpp#L219) | [`flag_position`](../src/client/interpolation.rs#L165) | [`flag_drop_and_return_do_not_cross_the_map`](../src/client/interpolation.rs#L477) |
| [`CItems::RenderFlag`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/items.cpp#L228) | [`flag_position`](../src/client/interpolation.rs#L165) | [`flag_drop_and_return_do_not_cross_the_map`](../src/client/interpolation.rs#L477) |
| [`CItems::RenderLaser`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/items.cpp#L262) | [`rifle`](../src/desktop/draw/entities.rs#L50), [`map_laser`](../src/desktop/draw/entities.rs#L70) | [`laser_width_uses_local_bounce_delay`](../src/physics/projectile.rs#L817) |
| [`CItems::RenderLaser`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/items.cpp#L339) | [`rifle`](../src/desktop/draw/entities.rs#L50), [`map_laser`](../src/desktop/draw/entities.rs#L70) | [`laser_width_uses_local_bounce_delay`](../src/physics/projectile.rs#L817) |
| [`CItems::OnRender`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/items.cpp#L455) | [`world`](../src/desktop/draw.rs#L663) | [`switch_blink_matches_game_tick_phase`](../src/desktop/draw/entities.rs#L206) |
| [`CItems::OnInit`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/items.cpp#L654) | [`new`](../src/desktop/draw.rs#L146) | — |
| [`CItems::ReconstructSmokeTrail`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/items.cpp#L720) | [`trail`](../src/desktop/draw/particles.rs#L423) | — |

## mapsounds.cpp

| DDNet | Rust | Проверка сценария |
| --- | --- | --- |
| [`CMapSounds::Play`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/mapsounds.cpp#L21) | [`game_event`](../src/client/events.rs#L198) | [`server_triggered_map_sounds`](../src/client/events.rs#L414) |
| [`CMapSounds::PlayAt`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/mapsounds.cpp#L31) | [`trigger`](../src/desktop/scene/sounds.rs#L229) | [`triggered_map_tracks_are_panned_and_do_not_loop`](../src/desktop/scene/sounds.rs#L391) |
| [`CMapSounds::StopAll`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/mapsounds.cpp#L41) | [`stop_map_sounds`](../src/client.rs#L1368) | [`server_triggered_map_sounds`](../src/client/events.rs#L414) |
| [`CMapSounds::OnMapLoad`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/mapsounds.cpp#L50) | [`read`](../src/desktop/scene/sounds.rs#L80) | [`original_sunny_side_up`](../src/desktop/scene/sounds.rs#L483) |
| [`CMapSounds::OnRender`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/mapsounds.cpp#L150) | [`ambient`](../src/desktop/scene/sounds.rs#L293) | [`loop_seek_and_stop`](../src/desktop/scene/sounds.rs#L429) |
| [`CMapSounds::Clear`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/mapsounds.cpp#L241) | [`stop_map_sounds`](../src/client.rs#L1368) | [`server_triggered_map_sounds`](../src/client/events.rs#L414) |
| [`CMapSounds::OnStateChange`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/mapsounds.cpp#L253) | [`stop_map_sounds`](../src/client.rs#L1368) | [`server_triggered_map_sounds`](../src/client/events.rs#L414) |
| [`CMapSounds::SoundEnabled`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/mapsounds.cpp#L259) | [`play`](../src/desktop/mod.rs#L661) | — |

## flow.cpp

| DDNet | Rust | Проверка сценария |
| --- | --- | --- |
| [`CFlow::DbgRender`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/flow.cpp#L18) | — | — |
| [`CFlow::Init`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/flow.cpp#L39) | — | — |
| [`CFlow::Update`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/flow.cpp#L55) | — | — |
| [`CFlow::Get`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/flow.cpp#L65) | — | — |
| [`CFlow::Add`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/flow.cpp#L78) | — | — |
