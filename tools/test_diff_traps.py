#!/usr/bin/env python3
"""[designed: the trap hardening] Every rule-differential spec's trap lies in a paragraph no listing part occupies.

    python3 tools/test_diff_traps.py [--research-root .cache/research]

Each `tools/diff/T<nn>.py` declares `trap_addresses(root)`, the return addresses its Unicorn oracle halts on; this checks every one
against the union of the listing parts (`tools/diff/traps.py`), and checks the checker: a listed address and the old traps are refused.
"""
import argparse
import glob
import importlib.util
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE / "diff"))
import traps  # noqa: E402


def specs():
    for path in sorted(glob.glob(str(HERE / "diff/T*.py"))):
        spec = importlib.util.spec_from_file_location("spec_" + Path(path).stem, path)
        mod = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(mod)
        yield Path(path).stem, mod


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--research-root", default=str(HERE.parent / ".cache/research"))
    root = ap.parse_args().research_root
    failures = 0
    # the checker itself: a listed byte, and the traps the specs used before, are refused; the helper's choices are accepted
    held = sorted(traps.occupied(root))
    for seg, off in ((held[len(held) // 2] >> 4, 0), (0x0AB9, 0xF000), (0x01EF, 0x3000), (0x06E8, 0x7FF0)):
        try:
            traps.check(root, seg, off)
        except ValueError:
            continue
        print(f"FAIL self-test: {seg:04X}:{off:04X} is on a listed paragraph and was accepted")
        failures += 1
    for cs in (0x0AB9, 0x01EF, 0x06E8, 0x1B55):
        traps.check(root, cs, traps.near(root, cs))
    checked = 0
    for name, mod in specs():
        if name.startswith("_"):
            continue
        if not hasattr(mod, "trap_addresses"):
            # a spec that runs the listing as machine code (Unicorn's `emu_start`) must declare its traps; a model oracle has none
            if "emu_start" in (HERE / "diff" / f"{name}.py").read_text():
                print(f"FAIL {name}: runs `emu_start` and declares no trap_addresses(root)")
                failures += 1
            continue
        for seg, off in mod.trap_addresses(root):
            checked += 1
            try:
                traps.check(root, seg, off)
            except ValueError as error:
                print(f"FAIL {name}: {error}")
                failures += 1
    if failures:
        return 1
    print(f"PASS: {checked} traps of the specs lie outside every listing paragraph and the data segment")
    return 0


if __name__ == "__main__":
    sys.exit(main())
