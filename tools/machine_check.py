#!/usr/bin/env python3
"""T240: the native machine's data segment against the original's, region by region.

    python3 tools/machine_check.py --check [--source One-Nil96/SAVE1.1-0] [--record records/T240/machine-r0001.json]

Needs the player's files (ONENIL_ORIGINALS) and `tools/week_oracle.py --dump DS@start` (run here when the dump is
missing). The native side is `season/examples/machine_dump.rs`. Every byte that differs must lie in a region of
`tools/diff/machine_regions.json` (what it is, who writes it, the archaeology prerequisite); a difference outside
them, or a listed region that no longer differs, FAILS. The record holds digests and region bounds only (rule 14).
"""
import argparse
import hashlib
import json
import os
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
CACHE = Path(os.environ.get("ONENIL_ORIGINALS") or REPO / ".cache")
REGIONS = REPO / "tools/diff/machine_regions.json"
GAP = 8
# [confirmed: F03] the far blocks the oracle's dump takes (`week_oracle.FAR_CELLS`)
FAR_BLOCKS = 22
# [confirmed: F03, F167] what the machine builds from the league and the save, which must equal the original's byte for byte
EXACT = {"R04 pool size": (0xD790, 2), "R05 division names": (0xDCE6, 112), "R16": (0xD886, 176), "R18": (0xDA96, 528),
         "R24": (0xDCD8, 1), "R25": (0xDCDA, 2), "R33 table order": (0xD7D6, 176), "R34": (0xDCA6, 8), "R35": (0xDCAE, 8),
         "R37 humans": (0xDCBA, 2), "R47": (0xD936, 176), "R48": (0xD9E6, 176), "R50": (0xDCE0, 1),
         "R38 seed (DS:A51C)": (0xA51C, 2), "the initialised segment outside the listed regions": None}


def sha(b):
    return hashlib.sha256(b).hexdigest()


def clusters(a, b, gap=GAP):
    """Maximal runs of differing offsets, joined when closer than `gap`."""
    out, start, last = [], None, None
    for i, (x, y) in enumerate(zip(a, b)):
        if x != y:
            if start is None:
                start = last = i
            elif i - last > gap:
                out.append((start, last + 1))
                start = i
            last = i
    if start is not None:
        out.append((start, last + 1))
    return out


def native(source, out):
    league = next(p for p in (CACHE / "One-Nil96").glob("*.DAT")
                  if p.read_bytes()[:3] == (CACHE / source).read_bytes()[:3])
    subprocess.run(["cargo", "build", "--release", "--locked", "--manifest-path", str(REPO / "season/Cargo.toml"),
                    "--example", "machine_dump"], check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    for old in out.parent.glob("far-*.bin"):
        old.unlink()
    subprocess.run([str(REPO / "season/target/release/examples/machine_dump"), str(CACHE / source), str(league), str(out),
                    str(out.parent)], check=True)
    return out.read_bytes()


def far_compare(oracle, native):
    """`oracle` and `native` map a cell (hex) to its far block's bytes (None: not there). Returns one row per cell
    of either side and whether every block is on both sides and equal."""
    rows = []
    for cell in sorted(set(oracle) | set(native)):
        a, b = oracle.get(cell), native.get(cell)
        rows.append({"cell": cell, "oracle_size": None if a is None else len(a), "native_size": None if b is None else len(b),
                     "oracle_sha256": None if a is None else sha(a), "native_sha256": None if b is None else sha(b),
                     "equal": a is not None and a == b})
    return rows, all(r["equal"] for r in rows)


def self_test():
    a = {"D7BA": b"abc", "DCB6": b"de"}
    assert far_compare(a, dict(a))[1]
    rows, ok = far_compare(a, {"D7BA": b"abd", "DCB6": b"de"})
    assert not ok and [r["cell"] for r in rows if not r["equal"]] == ["D7BA"]
    assert not far_compare(a, {"D7BA": b"abc"})[1] and not far_compare({"D7BA": b"abc"}, a)[1]
    assert not far_compare(a, {"D7BA": b"ab", "DCB6": b"de"})[1]
    print("self-test PASS")
    return 0


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--source", default="One-Nil96/SAVE1.1-0")
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    ap.add_argument("--record")
    ap.add_argument("--research-root", default=str(REPO / ".cache/research"))
    a = ap.parse_args()
    if a.self_test:
        return self_test()
    if not (CACHE / a.source).is_file() or not (CACHE / "One-Nil96/1-0.EXE").is_file():
        print("skipped: no originals (ONENIL_ORIGINALS)")
        return 0
    dump = CACHE / "oracle/T240/ds-start.bin"
    if not dump.is_file():
        subprocess.run([sys.executable, str(REPO / "tools/week_oracle.py"), "--research-root", a.research_root,
                        "--dump", "DS@start", "--source", a.source], check=True)
    oracle = dump.read_bytes()
    out_dir = CACHE / "oracle/T240-native"
    out_dir.mkdir(parents=True, exist_ok=True)
    mine = native(a.source, out_dir / "ds-start.bin")
    found = clusters(oracle, mine)
    listed = json.loads(REGIONS.read_text())["regions"]
    bounds = [(int(r["from"], 16), int(r["to"], 16)) for r in listed]
    stray = [(s, e) for s, e in found if not any(lo <= s and e <= hi for lo, hi in bounds)]
    quiet = [r["from"] for r, (lo, hi) in zip(listed, bounds) if not any(s < hi and e > lo for s, e in found)]
    total = sum(e - s for s, e in found)
    covered = sum(1 for i in range(len(oracle)) if oracle[i] != mine[i] and any(lo <= i < hi for lo, hi in bounds))
    differing = sum(1 for x, y in zip(oracle, mine) if x != y)
    wrong = [name for name, span in EXACT.items() if span and oracle[span[0]:span[0] + span[1]] != mine[span[0]:span[0] + span[1]]]
    for name in wrong:
        print(f"MISMATCH in {name}")
    for s, e in stray:
        print(f"UNLISTED difference DS:{s:04X}-{e:04X} ({e - s} bytes)")
    for f in quiet:
        print(f"listed region DS:{f} no longer differs: remove it from machine_regions.json")
    # [confirmed: F160 section 1] the far blocks: the save's and the league's, byte for byte, with no listed exception
    theirs = {p.name[4:8]: p.read_bytes() for p in (CACHE / "oracle/T240").glob("far-*-start.bin")}
    ours = {p.name[4:8]: p.read_bytes() for p in out_dir.glob("far-*.bin")}
    far, far_ok = far_compare(theirs, ours)
    for r in far:
        if not r["equal"]:
            print(f"FAR block [DS:{r['cell']}] differs: original {r['oracle_size']} bytes, native {r['native_size']}")
    far_ok = far_ok and len(far) == FAR_BLOCKS
    print(f"far blocks: {sum(r['equal'] for r in far)} of {FAR_BLOCKS} equal byte for byte")
    ok = not stray and not quiet and not wrong
    ok = ok and far_ok
    print(("PASS" if ok else "FAIL") + f": {differing} bytes of the 64 K segment differ from the original's start state, "
          f"all in {len(listed)} listed regions" if ok else f"FAIL: {differing} bytes differ")
    if a.record:
        Path(a.record).write_text(json.dumps({
            "source": a.source, "oracle_ds_sha256": sha(oracle), "native_ds_sha256": sha(mine),
            "bytes_differing": differing, "clusters": [[f"{s:04X}", f"{e:04X}"] for s, e in found],
            "listed_regions": len(listed), "far": far, "verdict": "pass" if ok else "fail"}, indent=1) + "\n")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
