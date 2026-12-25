#!/usr/bin/env python3
"""Play native Rivive recordings with the original headless DDNet on Linux."""
import os
import subprocess
import tempfile
import time
from pathlib import Path


def wait_for(proc, log, predicate):
    until = time.monotonic() + 15
    while time.monotonic() < until and proc.poll() is None:
        if predicate(log.read_text(errors="replace")):
            return
        time.sleep(0.1)
    raise RuntimeError(log.read_text(errors="replace")[-2800:])


def main():
    client = Path(os.environ["DDNET_CLIENT"]).resolve(strict=True)
    server = Path(os.environ["DDNET_SERVER"]).resolve(strict=True)
    root = Path(__file__).resolve().parent.parent
    with tempfile.TemporaryDirectory(prefix="rivive-native-") as tmp:
        work = Path(tmp)
        demos = work / "demos"
        env = dict(os.environ, RIVIVE_TEST_DEMO_DIR=str(demos), DDNET_SERVER=str(server))
        subprocess.run(["cargo", "test", "--release", "--locked", "--offline", "--no-default-features", "--test",
                        "sixup", "connect_seven", "--", "--ignored", "--exact"],
                       cwd=root, env=env, check=True)
        env.update(HOME=tmp, XDG_CONFIG_HOME=str(work / "cfg"), XDG_CACHE_HOME=str(work / "cache"),
                   XDG_DATA_HOME=str(work / "data"), XDG_RUNTIME_DIR=tmp, SDL_AUDIODRIVER="dummy",
                   SDL_VIDEODRIVER="dummy", https_proxy="http://127.0.0.1:1",
                   http_proxy="http://127.0.0.1:1", no_proxy="127.0.0.1")
        (work / "storage.cfg").write_text("add_path $CURRENTDIR\nadd_path $DATADIR\n")
        log = work / "reference.log"
        fifo = work / "command.fifo"
        args = [client, "cl_input_fifo command.fifo", "cl_show_welcome 0", "cl_auto_demo_record 0",
                "cl_replays 0", "cl_download_skins 0", "snd_enable 0", "gfx_refresh_rate 100",
                "cl_skip_start_menu 1"]
        with log.open("wb") as out, subprocess.Popen(
                args, cwd=work, env=env, stdout=out, stderr=subprocess.STDOUT) as p:
            try:
                wait_for(p, log, lambda _: fifo.is_fifo())
                for name in ["manual", "auto", "replay"]:
                    filename = f"demos/{name}.demo"
                    assert (work / filename).read_bytes()[8:11] == b"0.7"
                    start = log.stat().st_size
                    fifo.write_text(f"play {filename}\n")
                    wait_for(p, log, lambda _: b"joined the spectators" in log.read_bytes()[start:])
                    output = log.read_bytes()[start:].decode(errors="replace")
                    assert "Rust tee: Testing seven" in output, output
                    assert "Rust tee (2)" in output, output
                    assert "Snapshot invalid" not in output, output
                    print(f"DDNet played {filename}, chat, Dummy and spectator event")
                    fifo.write_text("disconnect\n")
                    wait_for(p, log, lambda _: b"Stopped playback" in log.read_bytes()[start:])
                fifo.write_text("quit\n")
                assert p.wait(timeout=8) == 0
            finally:
                if p.poll() is None:
                    p.terminate()
                    try:
                        p.wait(timeout=2)
                    except subprocess.TimeoutExpired:
                        p.kill()


if __name__ == "__main__":
    main()
