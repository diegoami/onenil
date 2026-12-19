#!/usr/bin/env python3
"""T237: the player's own `1-0.EXE`, unpacked by `campaign/src/exe.rs`, against archaeology's pins.

    python3 tools/exe_check.py --research-root .cache/research --check [--exe PATH]

Needs the player's `1-0.EXE` (ONENIL_ORIGINALS, else `.cache/One-Nil96/1-0.EXE`); without it prints
`skipped` and exits 0. Checks: the packed file's sha256 and the unpacked file's sha256 and size as
`static/1-0-exe/README.md` pins them, and `ds(0, n)` equal, byte for byte, to archaeology's committed
`static/1-0-exe/data/ds_2864_*.hex` (the initialised data segment, read here as digests only).
"""
import argparse
import hashlib
import os
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
CACHE = Path(os.environ.get("ONENIL_ORIGINALS") or REPO / ".cache")
PACKED = "89ff9c5f238f24e81a0c2440a46cdd8997280a65fc3cc3d97cb974f55280a80a"
UNPACKED = "887ed2a92767950e5309b2052409f875668605939b69e00737aa3047022b9f51"
UNPACKED_LEN = 218480


def ds_bytes(root):
    """The data segment's initialised bytes from the hex listings ('*' repeats the row above); `None`-free."""
    rows, pend, prev, top = {}, False, None, 0
    for path in sorted((Path(root) / "static/1-0-exe/data").glob("ds_2864_*.hex")):
        prev, pend = None, False
        for line in path.read_text().splitlines():
            if line.startswith(";") or not line.strip():
                continue
            if line.startswith("*"):
                pend = True
                continue
            m = re.match(r"^([0-9A-F]{4})  ((?:[0-9A-F]{2} ?)+)", line)
            if not m:
                continue
            addr, row = int(m.group(1), 16), bytes.fromhex(m.group(2).replace(" ", ""))
            if pend and prev is not None:
                for a in range(prev[0] + 32, addr, 32):
                    rows[a] = prev[1]
            pend = False
            rows[addr], prev = row, (addr, row)
            top = max(top, addr + len(row))
    out = bytearray(top)
    for a, row in rows.items():
        out[a:a + len(row)] = row
    return bytes(out)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--research-root", default=str(REPO / ".cache/research"))
    ap.add_argument("--exe")
    ap.add_argument("--check", action="store_true")
    a = ap.parse_args()
    exe = Path(a.exe) if a.exe else CACHE / "One-Nil96/1-0.EXE"
    if not exe.is_file():
        print(f"skipped: {exe} is not there (ONENIL_ORIGINALS)")
        return 0
    if hashlib.sha256(exe.read_bytes()).hexdigest() != PACKED:
        print("FAIL: the packed file is not One-Nil 96's 1-0.EXE")
        return 1
    ds = ds_bytes(a.research_root)
    subprocess.run(["cargo", "build", "--release", "--locked", "--manifest-path", str(REPO / "campaign/Cargo.toml"),
                    "--example", "exe_probe"], check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    out = subprocess.run([str(REPO / "campaign/target/release/examples/exe_probe"), str(exe), str(len(ds))],
                         capture_output=True, text=True, check=True).stdout.split()
    unpacked = (out[1], out[2])
    ok = unpacked == (str(UNPACKED_LEN), UNPACKED) and out[4:6] == [str(len(ds)), hashlib.sha256(ds).hexdigest()]
    print(("PASS" if ok else "FAIL") + f": unpacked {unpacked[0]} bytes sha256 {unpacked[1][:12]}…; "
          f"ds(0, {len(ds)}) {'equals' if ok else 'differs from'} archaeology's data segment hex")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
