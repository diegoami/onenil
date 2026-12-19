#!/usr/bin/env python3
"""T169: step 13 of the week advance, `01EF:4F00-4F7D`, run from archaeology's committed listing bytes.

The oracle runs the routine as machine code under Unicorn (archaeology `docs/handover.md`, "Running a
routine from the listing's bytes", the loader of `runs/T256/oracle.py`) on seeded states, and the native port
(`season/examples/step13_probe.rs`) on the same states. `--check` prints PASS when they agree on every state;
`--mutate` flips one comparison of the port in a copy of the crate and must print FAIL.
Nothing of the original game is read: the listings and the data hex are archaeology's committed files (rule 14).
"""
import argparse
import importlib.util
import random
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
DS_SEG = 0x2864
STATE_SEG, CAL_SEG, CLUB_SEG = 0x4000, 0x4100, 0x5000
SS_SEG, BP = 0x9000, 0x8000
START, END = (0x01EF, 0x4F00), (0x01EF, 0x4F7F)
CLUBS = 176


def load_oracle(root):
    path = Path(root) / "runs/T256/oracle.py"
    spec = importlib.util.spec_from_file_location("archaeology_t256_oracle", path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


class Step13:
    """One emulator holding the listing's code; `run` plays step 13 on a state."""

    def __init__(self, root):
        import unicorn
        from unicorn import x86_const as X
        self.unicorn, self.X = unicorn, X
        oracle = load_oracle(root)
        image = oracle.listing_bytes(0x01EF, ["seg_01EF_07.asm"])
        uc = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_16)
        uc.mem_map(0, 0x100000)
        for a, b in image.items():
            uc.mem_write(a, bytes([b]))
        self.uc = uc

    def run(self, week, humans, kinds, stale):
        uc, X = self.uc, self.X
        ds = DS_SEG * 16
        far = lambda off, seg: off.to_bytes(2, "little") + seg.to_bytes(2, "little")
        uc.mem_write(ds + 0xD7D2, far(0, STATE_SEG))
        uc.mem_write(ds + 0xD7CA, far(0, CAL_SEG))
        uc.mem_write(ds + 0xD7C2, far(0, CLUB_SEG))
        uc.mem_write(ds + 0xDCBA, bytes(humans))
        uc.mem_write(STATE_SEG * 16, bytes([week]) + bytes(246))
        cal = bytearray(0x10000)
        for c in range(CLUBS):
            if 174 * c + 3 * week < 174 * CLUBS:
                cal[174 * c + 3 * week] = kinds[c]
        uc.mem_write(CAL_SEG * 16, bytes(cal))
        clubs = bytearray(0x10000)
        for c in range(CLUBS):
            clubs[62 * c + 0x3A] = stale[c]
        uc.mem_write(CLUB_SEG * 16, bytes(clubs))
        uc.mem_write(SS_SEG * 16 + BP - 8, far(0, STATE_SEG))
        for reg, val in ((X.UC_X86_REG_SS, SS_SEG), (X.UC_X86_REG_SP, BP - 0x20), (X.UC_X86_REG_BP, BP),
                         (X.UC_X86_REG_DS, DS_SEG), (X.UC_X86_REG_ES, DS_SEG), (X.UC_X86_REG_CS, START[0])):
            uc.reg_write(reg, val)
        uc.emu_start(START[0] * 16 + START[1], END[0] * 16 + END[1], count=2_000_000)
        out = bytes(uc.mem_read(CLUB_SEG * 16, 62 * CLUBS))
        return [out[62 * c + 0x3A] for c in range(CLUBS)]


def states(n, seed):
    rng = random.Random(seed)
    for i in range(n):
        # finals' neighbours and the table's ends are over-represented
        week = rng.choice([36, 37, 50, 51, 56, 57, 58, 59, 0, 255, rng.randrange(0, 60)])
        h = [rng.choice([0, rng.randrange(1, 177)]) for _ in range(2)]
        kinds = [rng.choice([0, 1, 3, 4, 5, 6, 7, 10, rng.randrange(256)]) for _ in range(CLUBS)]
        stale = [rng.choice([0, 1, rng.randrange(256)]) for _ in range(CLUBS)]
        yield week, h, kinds, stale


def cargo_probe(season_dir, target):
    subprocess.run(["cargo", "build", "--manifest-path", str(season_dir / "Cargo.toml"), "--locked", "--release",
                    "--example", "step13_probe"], check=True, env={**__import__("os").environ, "CARGO_TARGET_DIR": str(target)},
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    return Path(target) / "release/examples/step13_probe"


def mutated_copy(tmp):
    """A copy of the crate with one comparison of step 13 flipped (the final week 57 becomes 58)."""
    dst = Path(tmp) / "season"
    shutil.copytree(REPO / "season", dst, ignore=shutil.ignore_patterns("target"))
    for crate in ("engine", "campaign"):
        (Path(tmp) / crate).symlink_to(REPO / crate)
    src = dst / "src/week/mod.rs"
    text = src.read_text()
    old = "matches!(next, 37 | 51 | 57)"
    assert old in text, "the comparison to flip is gone"
    src.write_text(text.replace(old, "matches!(next, 37 | 51 | 58)"))
    return dst


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--research-root", required=True)
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--mutate", action="store_true")
    ap.add_argument("--states", type=int, default=600)
    ap.add_argument("--seed", type=int, default=169)
    a = ap.parse_args()
    if a.mutate:
        tmp = tempfile.mkdtemp()
        season = mutated_copy(tmp)
        probe = cargo_probe(season, Path(tmp) / "target")
    else:
        probe = cargo_probe(REPO / "season", REPO / "season/target")
    oracle = Step13(a.research_root)
    cases = list(states(a.states, a.seed))
    lines = [" ".join(map(str, [w, *h, *k, *s])) for w, h, k, s in cases]
    got = subprocess.run([str(probe)], input="\n".join(lines) + "\n", capture_output=True, text=True, check=True)
    flagged = 0
    bad = 0
    for (w, h, k, s), line, port in zip(cases, lines, got.stdout.splitlines()):
        want = oracle.run(w, h, k, s)
        flagged += sum(want)
        if [int(x) for x in port.split()] != want:
            bad += 1
            if bad <= 3:
                print(f"DIFF week {w} humans {h}", file=sys.stderr)
    if bad or flagged == 0:
        print(f"FAIL: {bad} of {len(cases)} states differ")
        return 1
    print(f"PASS: {len(cases)} seeded states, {flagged} flags set, the port equals 01EF:4F00-4F7D")
    return 0


if __name__ == "__main__":
    sys.exit(main())
