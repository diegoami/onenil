#!/usr/bin/env python3
"""[designed: T210] Which listing instructions watched weeks execute, as counts per routine.

The logs come from a local build with `records/T210/coverage-hook.patch` applied: run `season/examples/week.rs` with
`--watch 1` and `COVLOG=<file>`, and every listing address the generated engine executes is appended once to the file.

    python3 tools/t210_coverage.py --research-root <archaeology> --out records/T210/coverage-r0001.json \\
        --set recorded=<log>,<log> --set A=<log> ...

Sets are compared in the order given: each set's `adds` are the addresses no earlier set executed. The season crate's own
ports are not counted. Only counts and routine addresses are written (rule 14).
"""
import argparse
import bisect
import collections
import json
import re
from pathlib import Path


def routines(root):
    starts = collections.defaultdict(list)
    for p in sorted((root / "static/1-0-exe/code").glob("seg_*.asm")):
        seg = p.name.split("_")[1].upper()
        for line in p.read_text().splitlines():
            m = re.match(r"^; ---- routine ([0-9A-F]{4}):([0-9A-F]{4})", line)
            if m:
                starts[m[1]].append(int(m[2], 16))
    for s in starts:
        starts[s].sort()
    return starts


def routine(starts, address):
    seg, ip = address.split(":")
    known = starts.get(seg, [])
    i = bisect.bisect_right(known, int(ip, 16)) - 1
    return f"{seg}:{known[i]:04X}" if i >= 0 else f"{seg}:?"


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--research-root", type=Path, required=True)
    ap.add_argument("--out", type=Path, required=True)
    ap.add_argument("--set", action="append", required=True, metavar="NAME=LOG[,LOG]")
    args = ap.parse_args()
    starts = routines(args.research_root)
    covered, sets, rows = set(), [], collections.defaultdict(dict)
    for spec in args.set:
        name, logs = spec.split("=", 1)
        seen = set()
        for log in logs.split(","):
            seen |= set(Path(log).read_text().split())
        adds = seen - covered
        covered |= seen
        sets.append({"set": name, "runs": len(logs.split(",")), "executed": len(seen), "adds": len(adds)})
        for r, n in collections.Counter(routine(starts, a) for a in adds).items():
            rows[r][name] = n
    args.out.write_text(json.dumps({"schema": "onenil-t210-coverage-1", "unit": "listing instructions", "sets": sets,
                                    "routines": dict(sorted(rows.items()))}, indent=1) + "\n")
    print(json.dumps(sets))


if __name__ == "__main__":
    main()
