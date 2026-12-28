#!/usr/bin/env python3
"""[designed: T281] Play, save and reload the installed archive with real X11 keys."""

import argparse
from contextlib import contextmanager
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time


@contextmanager
def launch(launcher, work, observation, env):
    observation.unlink(missing_ok=True)
    process = subprocess.Popen(
        [launcher, "--observe", observation], cwd=work, env=env,
    )
    try:
        yield process
    finally:
        if process.poll() is None:
            process.kill()
        process.wait()


def await_state(process, observation, screen, *, saved=False, timeout=15):
    deadline = time.monotonic() + timeout
    last = {}
    while time.monotonic() < deadline:
        if process.poll() is not None:
            raise RuntimeError(f"Launcher exited with {process.returncode} before {screen}")
        if observation.exists():
            last = json.loads(observation.read_text())
            if last["screen"] == screen and (not saved or "saved" in last["message"]):
                return last
        time.sleep(0.05)
    raise RuntimeError(f"Waiting for {screen}, saw {last.get('screen')}: {last.get('message')}")


def focus_game():
    window = subprocess.check_output(
        ["xdotool", "search", "--onlyvisible", "--name", "^One-Nil"], text=True,
    ).strip()
    subprocess.run(["xdotool", "windowfocus", window], check=True)


def key(name, repeat=1):
    subprocess.run(
        ["xdotool", "key", "--repeat", str(repeat), "--delay", "40", name],
        check=True,
    )


def check(launcher, work):
    observation = work / "window.json"
    data_home = work / "player data"
    env = dict(os.environ, XDG_DATA_HOME=str(data_home))
    save = data_home / "onenil/SAVE1.json"

    with launch(launcher, work, observation, env) as game:
        await_state(game, observation, "Startup")
        focus_game()
        key("y")
        main = await_state(game, observation, "Main")
        assert main["save_path"] == str(save)
        assert main["campaign"]["next_fixture"]["opponent"] == 17, "expected PSG"

        key("Return")
        await_state(game, observation, "Preparation")
        key("Return")
        await_state(game, observation, "Pitch", timeout=180)
        key("Right", repeat=24)
        await_state(game, observation, "HalfTime", timeout=90)
        key("Return")
        await_state(game, observation, "Bench")
        key("Return")
        await_state(game, observation, "Pitch", timeout=180)
        await_state(game, observation, "FullTime", timeout=90)
        key("Return")
        await_state(game, observation, "CashFlow")
        key("space")
        await_state(game, observation, "TransferNews")
        key("space")
        advanced = await_state(game, observation, "Main")["campaign"]
        assert advanced["week_index"] == 1
        assert advanced["next_fixture"]["opponent_name"] == "Sevilla"

        key("F7")
        await_state(game, observation, "Main", saved=True)
        saved = save.read_bytes()
        assert json.loads(saved) == advanced

        key("F10")
        await_state(game, observation, "Quit")
        key("y")
        await_state(game, observation, "QuitSave")
        key("n")
        assert game.wait(timeout=10) == 0

    with launch(launcher, work, observation, env) as reloaded:
        await_state(reloaded, observation, "Startup")
        focus_game()
        key("y")
        current = await_state(reloaded, observation, "Main")
        assert current["campaign"] == advanced
        assert save.read_bytes() == saved
        key("F10")
        await_state(reloaded, observation, "Quit")
        key("y")
        await_state(reloaded, observation, "QuitSave")
        key("n")
        assert reloaded.wait(timeout=10) == 0

    print(f"PASS PSG through Sevilla, save and reload SHA-256 {hashlib.sha256(saved).hexdigest()}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("launcher", type=Path)
    arguments = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="onenil-playtest-") as directory:
        check(arguments.launcher.resolve(strict=True), Path(directory))
