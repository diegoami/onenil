#!/usr/bin/env python3
"""[T182] Every draw site named in `season/src` is the return address of a call to the generator in the listing.

A draw is matched with the original's by its call chain (`tools/compare_week.py`), so its name must be the address
the call returns to; a call's own address or a later instruction shows as a false difference when it is reached.
The check takes every "SSSS:OOOO" string in the crate's code (not comments, `Unported(..)`, `const ROUTINE` or test
modules) and
requires each to be such a return address, from the listing of the research checkout (`ONENIL_RESEARCH`,
`static/1-0-exe/code`). The routine names the code holds are listed one by one. Without the checkout it skips.
"""
import argparse
import os
import re
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
# the calls that draw: Random(n) (`232A:076D`), and the runtime's "one in n" (`24BC:0D1C`) and coin (`24BC:0D3F`), which
# call the generator `24BC:0CDC` and return a flag
DRAW_ROUTINES = {("232A", 0x076D), ("24BC", 0x0D1C), ("24BC", 0x0D3F)}
# [named exceptions] address strings that are not draw sites (a routine an `Unported` or a step names), and the one
# draw site known wrong and owned elsewhere
EXCEPTIONS = {
    "01EF:29CE": "week/mod.rs: the season-end step's routine",
    "01EF:3A66": "week/mod.rs: the jobs step's routine",
    "06E8:15E2": "week/league_round.rs: the cup routine an Unported names",
    "06E8:1615": "week/league_round.rs: the cup routine an Unported names",
    "06E8:1B31": "week/league_round.rs: the cup routine an Unported names",
    "06E8:30CB": "season_end/players.rs: CONTRACT, the routine an Unported names",
    "1B55:1A1C": "week/headless.rs: DECIDER, the routine an Unported names",
    "1998:022B": "week/headless.rs: STALE_LOCAL, the routine an Unported names",
    "26C9:181A": "new_game.rs: RANDOMIZE, the routine an Unported names",
    "1B55:3D6D": "european.rs: a wrong draw site, nothing calls it yet; lane E takes it with the cup weeks",
}

LINE = re.compile(r"^([0-9A-F]{4})  ((?:[0-9A-F]{2} )+)\s*(.*)$")
FAR = re.compile(r"call far ([0-9A-F]{4}):([0-9A-F]{4})")
NEAR = re.compile(r"call 0x([0-9a-f]+)")
LABEL = re.compile(r'"([0-9A-F]{4}):([0-9A-F]{4})"')


def read_listing(files):
    """{return address: called routine} of `{segment: [listing lines]}`."""
    returns = {}
    for seg, lines in files.items():
        for line in lines:
            m = LINE.match(line)
            if not m:
                continue
            at, size, text = int(m[1], 16), len(m[2].split()), m[3].strip()
            far, near = FAR.match(text), NEAR.match(text)
            target = (far[1], int(far[2], 16)) if far else (seg, int(near[1], 16)) if near else None
            if target:
                returns[(seg, at + size)] = target
    return returns


def labels(source):
    """(line number, "SSSS:OOOO") of every address string in Rust code, outside comments, Unported and test modules."""
    out = []
    for number, line in enumerate(source.split("#[cfg(test)]")[0].splitlines(), 1):
        code = re.sub(r'Unported\([^)]*\)', "", line.split("//")[0])
        if "const ROUTINE" in code:
            continue
        out += [(number, f"{m[1]}:{m[2]}") for m in LABEL.finditer(code)]
    return out


def judge(label, returns):
    seg, _, off = label.partition(":")
    return returns.get((seg, int(off, 16))) in DRAW_ROUTINES


def flagged(sources, returns):
    """[(path, line, label)] of the labels that are not such a return address, without the exceptions."""
    return [(path, number, label) for path, source in sources.items() for number, label in labels(source)
            if label not in EXCEPTIONS and not judge(label, returns)]


def self_test():
    listing = {"1B55": ["2700  C8 00 00 00     enter 0, 0", "28BB  6A 32           push 0x32",
                        "28BD  9A 6D 07 2A 23  call far 232A:076D", "28C2  99              cdq",
                        "28CA  E8 33 FE        call 0x2700", "28CD  05 01 00        add ax, 1"]}
    returns = read_listing(listing)
    assert returns[("1B55", 0x28C2)] == ("232A", 0x076D)
    good = 'rng.draw(w, 50, "1B55:28C2"); // "1B55:28BD"\nErr(Unported("1B55:28BD"))\n'
    assert flagged({"a.rs": good}, returns) == []
    # the call's own address, a later instruction, the return of a call that is no draw and a routine's entry
    for bad in ("1B55:28BD", "1B55:28CA", "1B55:28CD", "1B55:2700"):
        assert flagged({"a.rs": f'rng.draw(w, 50, "{bad}");'}, returns) == [("a.rs", 1, bad)], bad
    assert flagged({"a.rs": '"1B55:3D6D"\n#[cfg(test)]\nmod t { "1B55:28BD" }'}, returns) == []
    print("self-test PASS")
    return 0


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--self-test", action="store_true")
    ap.add_argument("--research-root", default=os.environ.get("ONENIL_RESEARCH", str(REPO / ".cache/research")))
    ap.add_argument("--source", default=str(REPO / "season/src"))
    a = ap.parse_args()
    if a.self_test:
        return self_test()
    code = Path(a.research_root) / "static/1-0-exe/code"
    if not code.is_dir():
        print("skipped: no research checkout (ONENIL_RESEARCH)")
        return 0
    files = {}
    for f in sorted(code.glob("seg_*.asm")):
        files.setdefault(f.name.split("_")[1], []).extend(f.read_text(errors="replace").splitlines())
    returns = read_listing(files)
    sources = {str(f): f.read_text() for f in sorted(Path(a.source).rglob("*.rs"))}
    bad = flagged(sources, returns)
    for path, number, label in bad:
        called = returns.get((label[:4], int(label[5:], 16)))
        why = f"returns from {called[0]}:{called[1]:04X}" if called else "no call returns there"
        print(f"{path}:{number}: {label}: {why}")
    print(f"draw sites: {len(bad)} flagged" if bad else "draw sites: ok")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
