#!/usr/bin/env python3
"""Cross-check the world renderer with the supplied DDNet client sources."""
import argparse
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ORIGINAL = ROOT.parent / "ddnet/src/game/client/components"
REPORT = ROOT / "docs/WORLD.md"
DRAW = "src/desktop/draw.rs"
FX = "src/desktop/draw/particles.rs"
MAP = "src/desktop/scene/sounds.rs"
NET = "src/client/effects.rs"
ENT = "src/desktop/draw/entities.rs"
TEST = "tests/weapons.rs"
# The entry names are original methods. A repeated name covers overloads.
# All links below are resolved against the actual definitions by generate().
REVIEWS = {
    "effects": [
        ("AirJump", NET, "snapshot_effects", TEST, "effects_delayed_air_jump_and_finish"),
        ("DamageIndicator", NET, "collect", NET, "freeze_seconds_jump_edges_damage_and_birthday"),
        ("PowerupShine", FX, "shine"),
        ("FreezingFlakes", FX, "snow"),
        ("SparkleTrail", FX, "sparkle"),
        ("SmokeTrail BulletTrail", FX, "trail", FX, "projectile_streams_do_not_bridge_portals"),
        ("SkidTrail", FX, "skid"),
        ("PlayerSpawn PlayerDeath Confetti", FX, "event", TEST, "effects_delayed_air_jump_and_finish"),
        ("Explosion HammerHit", FX, "event", FX, "burst_sizes_and_expiration"),
        ("OnRender", FX, "begin", FX, "emission_frequency_is_game_clock_based"),
    ],
    "particles": [
        ("OnReset", FX, "begin", FX, "pause_seek_and_switch_clear_only_at_boundaries"),
        ("Add", FX, "emit", FX, "burst_sizes_and_expiration"),
        ("Update", FX, "step", FX, "rebound_and_wall_smoke"),
        ("OnRender", DRAW, "world"),
        ("OnInit", FX, "texture"),
        ("ParticleIsVisibleOnScreen RenderGroup", FX, "draw"),
    ],
    "damageind": [
        ("Create", FX, "event", FX, "burst_sizes_and_expiration"),
        ("OnRender", FX, "draw"),
        ("OnInit", FX, "texture"),
        ("OnReset", FX, "begin", FX, "pause_seek_and_switch_clear_only_at_boundaries"),
    ],
    "items": [
        ("RenderProjectile", "src/physics/projectile.rs", "render_projectiles", TEST, "portal_grenade"),
        ("RenderPickup", "src/desktop/draw/pickup.rs", "sprites", "src/desktop/draw/pickup.rs", "freeze_heart_visible_before_contact"),
        ("RenderFlag RenderFlags", "src/client/interpolation.rs", "flag_position", "src/client/interpolation.rs", "flag_drop_and_return_do_not_cross_the_map"),
        ("RenderLaser", ENT, "rifle", "src/physics/projectile.rs", "laser_width_uses_local_bounce_delay"),
        ("OnRender", DRAW, "world", ENT, "switch_blink_matches_game_tick_phase"),
        ("OnInit", DRAW, "new"),
        ("ReconstructSmokeTrail", FX, "trail"),
    ],
    "mapsounds": [
        ("Play", "src/client/events.rs", "game_event", "src/client/events.rs", "server_triggered_map_sounds"),
        ("PlayAt", MAP, "trigger", MAP, "triggered_map_tracks_are_panned_and_do_not_loop"),
        ("StopAll Clear OnStateChange", "src/client.rs", "stop_map_sounds", "src/client/events.rs", "server_triggered_map_sounds"),
        ("OnMapLoad", MAP, "read", MAP, "original_sunny_side_up"),
        ("OnRender", MAP, "ambient", MAP, "loop_seek_and_stop"),
        ("SoundEnabled", "src/desktop/mod.rs", "play"),
    ],
    "flow": [],
}


def link(path, name):
    for line, text in enumerate((ROOT / path).read_text().splitlines(), 1):
        if re.search(rf"\bfn {re.escape(name)}\b", text):
            return f"[`{name}`](../{path}#L{line})"
    raise ValueError(f"missing function {name} in {path}")


def generate():
    output = [
        "# Предметы, частицы и звуки карты", "",
        "Сверка с DDNet 20.4, ревизия `81a2cb137`. Слева перечислены определения методов из шести файлов игрового клиента. Справа указаны точки входа в Rust и проверки отдельных сценариев. Две перегрузки RenderLaser показаны отдельно. Конструкторы и методы в заголовках здесь не учитываются.", "",
        "Ссылка на проверку показывает, какой сценарий можно повторить. Она не гарантирует совпадения всех ветвей или кадров. Прочерк в среднем столбце означает пробел в переносе. По этой выборке нельзя вычислить общий процент готовности.", "",
        "Остаётся сравнить полное восстановление следа при запоздалом появлении снаряда, порядок групп частиц, разброс отскоков и поведение нестандартных карт. Отдельное поле скоростей CFlow не перенесено. Встроенные дорожки Opus и внешние файлы из mapres используют общий бюджет памяти. Слои типа 9 преобразуются в тип 10 при сохранении в редакторе.", "",
        "Для сверки запустите `python3 tests/world_inventory.py --check` в каталоге `rust-client`. Без флага скрипт обновит ссылки.", "",
    ]
    for stem, groups in REVIEWS.items():
        path = ORIGINAL / f"{stem}.cpp"
        methods = {name: args for names, *args in groups for name in names.split()}
        seen = set()
        output += [f"## {path.name}", "", "| DDNet | Rust | Проверка сценария |", "| --- | --- | --- |"]
        for line, text in enumerate(path.read_text().splitlines(), 1):
            match = re.match(r"^(?:void|bool|int|float|vec2) (C\w+)::(\w+)\(", text)
            if not match:
                continue
            cls, name = match.groups()
            seen.add(name)
            cpp = f"[`{cls}::{name}`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/{path.name}#L{line})"
            args = methods.get(name, [])
            rust = link(*args[:2]) if args else "—"
            if name == "RenderLaser":
                rust += ", " + link(ENT, "map_laser")
            test = link(*args[2:]) if len(args) == 4 else "—"
            output.append(f"| {cpp} | {rust} | {test} |")
        assert seen and not methods.keys() - seen, stem
        output.append("")
    return "\n".join(output)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    generated = generate()
    if args.check:
        if REPORT.read_text() != generated:
            raise SystemExit("docs/WORLD.md is stale")
    else:
        REPORT.write_text(generated)
