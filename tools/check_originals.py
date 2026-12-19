#!/usr/bin/env python3
"""[designed: owner, 2026-10-29] No byte of the original game is tracked: refuse any tracked file
with one of its file types (CLAUDE.md, docs/artifacts.md). Exit 0 when clean, 1 otherwise.

    python3 tools/check_originals.py [--research-root .cache/research]
    python3 tools/check_originals.py --self-test --research-root .cache/research

[designed: T237, owner 2026-12-19, CLAUDE.md rule 17] With archaeology's data-segment hex
(`static/1-0-exe/data/ds_2864_*.hex`, from `--research-root`) the check also refuses Rust source in
`season/`, `campaign/` and `engine/` that embeds a table of the data segment: a run of 16 or more
integer literals (decimal or hex, in order) equal to 16 consecutive bytes of the segment that hold
at least four different values. A rule reads such a table from the player's own `1-0.EXE` through
`GuestWorld::ds` (T237); it never carries a copy. Without the hex the table check is skipped.
"""
import argparse
import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
# One-Nil 95/96's files: executables, data, palettes, fonts, PIFs, batch files and its saves.
FORBIDDEN = {".exe", ".dat", ".pif", ".bat", ".pal", ".tfn", ".1-0", ".sav", ".com", ".ovl"}
SOURCE_DIRS = ("season/", "campaign/", "engine/")
RUN = 16
INT = re.compile(r"\b(0[xX][0-9A-Fa-f_]+|\d[\d_]*)(?:u8|i8|u16|i16|u32|i32|usize)?\b")


def ds_bytes(research_root):
    """The data segment's initialised bytes from the hex listings ('*' repeats the row above)."""
    rows, top = {}, 0
    for path in sorted((Path(research_root) / "static/1-0-exe/data").glob("ds_2864_*.hex")):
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


def windows(ds):
    return {ds[i:i + RUN] for i in range(len(ds) - RUN + 1) if len(set(ds[i:i + RUN])) >= 4}


def table_in(text, wins):
    """The line of the first run of RUN consecutive integer literals that equals a window, else None."""
    values = []
    for lineno, line in enumerate(text.splitlines(), 1):
        line = line.split("//")[0]
        for m in INT.finditer(line):
            tok = m.group(1).replace("_", "")
            try:
                v = int(tok, 16) if tok.lower().startswith("0x") else int(tok)
            except ValueError:
                continue
            values.append((v, lineno))
    for i in range(len(values) - RUN + 1):
        chunk = values[i:i + RUN]
        if all(v < 256 for v, _ in chunk) and bytes(v for v, _ in chunk) in wins:
            return chunk[0][1]
    return None


def scan_sources(paths, wins):
    bad = []
    for path in paths:
        line = table_in(Path(path).read_text(errors="replace"), wins)
        if line is not None:
            bad.append(f"{path}:{line}: a run of {RUN}+ literals equals the data segment of 1-0.EXE (read it through GuestWorld::ds)")
    return bad


def tracked():
    return [f.decode() for f in subprocess.run(["git", "ls-files", "-z"], cwd=ROOT, capture_output=True,
                                               check=True).stdout.split(b"\0") if f]


def self_test(wins, ds):
    """A source embedding a run of the segment is refused; one that does not is accepted."""
    start = next(i for i in range(len(ds) - 40) if len(set(ds[i:i + RUN])) >= 4)
    table = ", ".join(str(b) for b in ds[start:start + 20])
    with tempfile.TemporaryDirectory() as d:
        bad, good = Path(d) / "bad.rs", Path(d) / "good.rs"
        bad.write_text(f"const T: [u8; 20] = [{table}];\n")
        good.write_text("const T: [u8; 3] = [1, 2, 3];\nfn f() -> u8 { 7 }\n")
        hit, miss = scan_sources([bad], wins), scan_sources([good], wins)
    ok = len(hit) == 1 and not miss
    print("self-test " + ("PASS: a committed data-segment table is refused" if ok else "FAIL"))
    return 0 if ok else 1


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--research-root", default=str(ROOT / ".cache/research"))
    ap.add_argument("--self-test", action="store_true")
    a = ap.parse_args()
    ds = ds_bytes(a.research_root) if (Path(a.research_root) / "static/1-0-exe/data").is_dir() else b""
    wins = windows(ds)
    if a.self_test:
        return self_test(wins, ds) if ds else (print("self-test needs --research-root") or 1)
    files = tracked()
    bad = [f for f in files if Path(f).suffix.lower() in FORBIDDEN]
    for name in bad:
        print(f"original-game file type tracked: {name}")
    tables = []
    if wins:
        tables = scan_sources([ROOT / f for f in files if f.endswith(".rs") and f.startswith(SOURCE_DIRS)
                               and (ROOT / f).is_file()], wins)
        for line in tables:
            print(line)
    else:
        print("data-segment table check skipped: no archaeology hex (--research-root)")
    print("original-file check: " + ("FAIL" if bad or tables else "ok"))
    return 1 if bad or tables else 0


if __name__ == "__main__":
    sys.exit(main())
