#!/usr/bin/env python3
"""[T240] Which of the regions in tools/diff/machine_regions.json the original reads while it plays.

Read and write hooks on each region of the oracle's data segment. A read counts when its byte was not
rewritten since the start state (the oracle's state with the save laid over it): the value the native
machine would have to hold. Watch match off, team policy first-eligible-remaining-v2. Records hold
routine addresses, offsets, counts and digests only (rule 14). Needs `.cache` and the research checkout
(ONENIL_RESEARCH, at the oracle pin); takes the capture lock.

    python3 records/T240/reads.py --record records/T240/reads-r0001.json
"""
import argparse, fcntl, hashlib, json, os, sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
CACHE = REPO / ".cache"
RUNS = (("One-Nil96/SAVE1.1-0", 4), ("saves/post-league30/SAVE1.1-0", 2))


def runs_of(offsets):
    """Sorted offsets as inclusive ranges, "D7D2-D7D5 DD60"."""
    spans = []
    for x in sorted(offsets):
        if spans and x == spans[-1][1] + 1:
            spans[-1][1] = x
        else:
            spans.append([x, x])
    return " ".join(f"{a:04X}" if a == b else f"{a:04X}-{b:04X}" for a, b in spans)


def trace(source, calls, regions):
    import configuration as cfg
    import oracle
    from unicorn import UC_HOOK_MEM_READ, UC_HOOK_MEM_WRITE
    raw = (CACHE / source).read_bytes()
    o = oracle.Oracle(raw, team_policy="first-eligible-remaining-v2")
    cfg.set_watch(o, 0)
    g = o.g
    base = g.DS * 16
    written, seen, call = set(), {}, [0]

    def write(uc, access, addr, size, value, _):
        written.update(range(addr - base, addr - base + size))

    def read(uc, access, addr, size, value, bounds):
        lo, hi = bounds
        boot = [b for b in range(addr - base, addr - base + size) if lo <= b < hi and b not in written]
        if boot:
            row = seen.setdefault((lo, g.where()), {"first_call": call[0], "count": 0, "offsets": set()})
            row["count"] += 1
            row["offsets"].update(boot)

    for lo, hi in regions:
        g.mu.hook_add(UC_HOOK_MEM_WRITE, write, begin=base + lo, end=base + hi - 1)
        g.mu.hook_add(UC_HOOK_MEM_READ, read, (lo, hi), begin=base + lo, end=base + hi - 1)
    weeks = []
    for k in range(1, calls + 1):
        call[0] = k
        _, info = o.week()
        weeks.append({"call": k, "week_byte": info["week"], "draws": info["draws"], "image_sha256": info["image_sha256"]})
        print(f"{source} call {k}: {info['draws']} draws {info['image_sha256'][:8]}", flush=True)
    reads = [{"region": f"{lo:04X}", "site": site, "first_call": r["first_call"], "count": r["count"],
              "offsets": runs_of(r["offsets"])} for (lo, site), r in sorted(seen.items())]
    return {"source": source, "source_sha256": hashlib.sha256(raw).hexdigest(), "weeks": weeks, "reads": reads}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--research-root", default=os.environ.get("ONENIL_RESEARCH", str(CACHE / "research")))
    ap.add_argument("--record", required=True)
    a = ap.parse_args()
    root = Path(a.research_root)
    sys.path[:0] = [str(root / "runtime/emul"), str(root / "tools/data")]
    listed = json.loads((REPO / "tools/diff/machine_regions.json").read_text())["regions"]
    regions = [(int(r["from"], 16), int(r["to"], 16)) for r in listed]
    lock = open(CACHE / "capture.lock", "w")
    fcntl.flock(lock, fcntl.LOCK_EX)
    import subprocess
    pin = subprocess.run(["git", "-C", str(root), "rev-parse", "HEAD"], capture_output=True, text=True, check=True).stdout.strip()
    runs = [trace(source, calls, regions) for source, calls in RUNS]
    read_regions = sorted({x["region"] for run in runs for x in run["reads"]})
    for run in runs:
        run["reads"] = [json.dumps(x) for x in run["reads"]]
    text = json.dumps({
        "pin": pin, "watch": 0, "team_policy": "first-eligible-remaining-v2", "regions_listed": len(regions),
        "regions_read": read_regions,
        "regions_not_read": [f"{lo:04X}" for lo, _ in regions if f"{lo:04X}" not in read_regions],
        "runs": runs}, indent=1)
    # one read per line
    for run in runs:
        for row in run["reads"]:
            text = text.replace(json.dumps(row), row)
    Path(a.record).write_text(text + "\n")


if __name__ == "__main__":
    main()
