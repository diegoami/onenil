#!/usr/bin/env python3
"""Check startup with actual X11 input and pixels. Use xvfb-run and a 1600x1000 display.

Requires xdotool, ImageMagick import, Tesseract, Pillow and the original 96 assets.
Original files, observer snapshots and screenshots stay in a temporary directory.
"""

import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import time

from PIL import Image, ImageChops, ImageOps


def check(args, folder, saves, new_game=False, palette=True):
    if new_game:
        for league in args.originals.glob("*.DAT"):
            shutil.copyfile(league, folder / league.name)
    for name in ("1-0.EXE", "ENGL-95.DAT"):
        shutil.copyfile(args.originals / name, folder / name)
    if palette:
        shutil.copyfile(args.originals / "1-0.PAL", folder / "1-0.PAL")
    for name in saves:
        shutil.copyfile(args.originals / "SAVE1.1-0", folder / f"{name}.1-0")
    (folder / "NATIVE.json").write_text("{}")
    observer = folder / "state.json"
    command = [
        args.binary, "--save", folder / "SAVE1.1-0", "--league", folder / "ENGL-95.DAT",
        "--font", args.font, "--observe", observer,
    ]
    if args.egui:
        command.append("--egui")

    with subprocess.Popen(command, env=dict(os.environ, ONENIL_EXE=str(folder / "1-0.EXE"))) as game:
        def read():
            return json.loads(observer.read_text()) if observer.exists() else {}

        def wait(predicate, label):
            deadline = time.monotonic() + 15
            while time.monotonic() < deadline:
                state = read()
                if state and predicate(state):
                    return state
                assert game.poll() is None, f"window exited while waiting for {label}"
                time.sleep(0.06)
            raise AssertionError(f"window did not show {label}")

        def screen(name):
            return wait(lambda state: state["screen"] == name, name)

        def selection(index):
            return wait(
                lambda state: state["screen"] == "SavedGames" and state["load_index"] == index,
                f"save choice {index + 1}",
            )

        def key(name):
            subprocess.run(["xdotool", "key", name], check=True)
            time.sleep(0.12)

        def frame():
            path = folder / "window.png"
            for _ in range(30):
                expected = read()["raster_sha256"]
                subprocess.run(["import", "-window", window, path], check=True)
                with Image.open(path) as capture:
                    assert capture.size == (1440, 900), capture.size
                    body = capture.convert("RGB").crop((0, 50, 1440, 850))
                raster = body.resize((720, 400), Image.Resampling.NEAREST)
                if hashlib.sha256(raster.tobytes()).hexdigest() == expected:
                    return body
                time.sleep(0.06)
            raise AssertionError("the sampled X11 pixels did not match the latest frame")

        def footer():
            red, green, blue = frame().crop((0, 768, 1440, 800)).split()
            bright = ImageChops.lighter(ImageChops.lighter(red, green), blue)
            path = folder / "footer.png"
            ImageOps.expand(ImageOps.invert(bright), border=16, fill=255).save(path)
            return subprocess.check_output(
                ["tesseract", path, "stdout", "--psm", "7"], text=True,
            ).strip().lower()

        try:
            screen("Startup")
            window = subprocess.check_output(
                ["xdotool", "search", "--sync", "--onlyvisible", "--name", "^One-Nil"],
                text=True, timeout=15,
            ).splitlines()[0]
            subprocess.run(["xdotool", "windowfocus", window], check=True)
            if new_game:
                hint = footer()
                assert "new game" in hint and "esc" in hint and "not implemented" not in hint, hint
                key("Escape")
                wait(lambda state: str(state["new_game"]).startswith("GameName"), "new game name")
                key("Return")
                next_stage = wait(
                    lambda state: str(state["new_game"]).startswith(("Seasons", "Players")),
                    "season list or player count",
                )
                if next_stage["new_game"].startswith("Seasons"):
                    key("Return")
                wait(lambda state: str(state["new_game"]).startswith("Players"), "player count")
                key("End")
                wait(lambda state: "two: true" in str(state["new_game"]), "two players selected")
                before = frame()
                key("Return")
                assert "choose one" in footer(), "the two-manager refusal was not drawn"
                assert frame() != before
                return

            key("y")
            if not saves:
                wait(lambda state: state["message"] == "Cannot find any saved games", "no-save notice")
                screen("Startup")
                assert "cannot find any saved games" in footer()
                assert not (folder / "SAVE1.1-0").exists()
                return
            if len(saves) == 1:
                assert screen("Main")["game_name"] == saves[0]
                return

            assert selection(0)["load_entries"] == sorted(saves)
            first = frame()
            key("End")
            selection(len(saves) - 1)
            end = frame()
            assert first != end
            key("Escape")
            selection(len(saves) - 1)
            assert frame() == end
            if len(saves) > 9:
                key("Up")
                selection(len(saves) - 2)
                key("Home")
                selection(0)
                key("Page_Down")
                selection(len(saves) - 9)
                assert frame() != first
                key("Page_Up")
                selection(0)
            key("Home")
            selection(0)
            key("Down")
            chosen = selection(1)["load_entries"][1]
            assert frame() != first
            key("Return")
            assert screen("Main")["game_name"] == chosen
            if not palette:
                assert "fallback colors" in footer()
        finally:
            game.terminate()
            game.wait(timeout=10)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--originals", type=Path, required=True, help="directory of the One-Nil 96 files")
    parser.add_argument("--font", type=Path, required=True)
    parser.add_argument("--egui", action="store_true")
    args = parser.parse_args()
    args.binary = args.binary.resolve()
    cases = (
        ("several saves", ["SAVE1", *(f"OTHER{n:02}" for n in range(12))], {}),
        ("missing palette", ["SAVE1", "OTHER"], {"palette": False}),
        ("one save", ["OTHER"], {}),
        ("no saves", [], {}),
        ("new game", [], {"new_game": True}),
    )
    for label, saves, options in cases:
        with tempfile.TemporaryDirectory(prefix="onenil-startup-") as folder:
            check(args, Path(folder), saves, **options)
        print(f"passed: {label}", flush=True)


if __name__ == "__main__":
    main()
