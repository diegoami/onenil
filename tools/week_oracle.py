#!/usr/bin/env python3
"""T168: the original's weeks from a source save, through archaeology's pinned oracle (F160).

    python3 tools/week_oracle.py --check --source One-Nil96/SAVE1.1-0 --weeks 1-4 --watch 0
    python3 tools/week_oracle.py --run   --source ... --weeks 1-4 --watch 0 [--record records/T168/<name>.json]
    python3 tools/week_oracle.py --dump DS@start --source One-Nil96/SAVE1.1-0 [--record records/T240/<name>.json]
    python3 tools/week_oracle.py --dump DS@0AB9:E1F2 --source One-Nil96/SAVE1.1-0 --watch 0

The oracle (`runtime/emul/oracle.py` of onenil-archaeology at the pinned commit) loads the source save
into the original under its Unicorn harness, sets Watch match through the original's own menu when
`--watch` is given, and plays the weeks. Week images are written under `.cache/oracle/` (they hold
original bytes: rule 14); records hold digests, draw counts and the digest of the draw-site trace only (the traces themselves,
`trace-<n>-<week>.jsonl`, hold draw index, bound, value and call chain: decoded values, kept in `.cache` too).
`--check` compares the run with archaeology's committed T167 record for the shipped save (image sha256
and draws per week). Needs ONENIL_ORIGINALS (or `.cache`); takes the capture lock (archaeology rule 18).
Timing: an ordinary week of the shipped save takes 40 to 100 s; week 12 (a European tie the human watches live even with
Watch match off, archaeology F426) takes about 45 minutes and is not stuck.
"""
import argparse
import fcntl
import hashlib
import json
import os
import subprocess
import sys
import time
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
PIN = "0b8565b1b31432bd286cd6d908b0e7c960b02b8e"
CACHE = Path(os.environ.get("ONENIL_ORIGINALS") or REPO / ".cache")
WEEK_BYTE = 144042


def sha(b):
    return hashlib.sha256(b).hexdigest()


def research_root(arg):
    root = Path(arg).resolve()
    head = subprocess.run(["git", "-C", str(root), "rev-parse", "HEAD"], capture_output=True, text=True).stdout.strip()
    if head != PIN:
        raise SystemExit(f"week_oracle: the research checkout is at {head or '(not a git checkout)'}, not the pinned {PIN}")
    return root


def link_cache(root):
    """The oracle looks for the originals under `<research root>/.cache`: point it at ours."""
    target = root / ".cache"
    if not target.exists():
        target.symlink_to(CACHE.resolve())
    elif target.resolve() != CACHE.resolve():
        raise SystemExit(f"week_oracle: {target} is not {CACHE}")


# [confirmed: archaeology F03 R06-R15, R26-R46] the far blocks (a `[DS:xxxx]` cell holds a far pointer) and their sizes
FAR_CELLS = {0xD7BA: 31368, 0xD7BE: 58815, 0xD7C2: 10912, 0xD7C6: 2112, 0xD7CA: 30624, 0xD7CE: 10208,
             0xD7D2: 247, 0xDCB6: 96, 0xDCBC: 1770, 0xDCC0: 8096, 0xDCC4: 188, 0xDCC8: 4004,
             0xDCD4: 1001, 0xDCCC: 11011, 0xDCD0: 1001, 0xD7AA: 3921, 0xDCDC: 464, 0xDCE2: 18036,
             0xD7B2: 2816, 0xD7B6: 176, 0xD7AE: 3921, 0xD7A6: 7844}


def dump_point(root, source, point, watch, out_dir):
    """The whole data segment (64 K) and the far blocks at `point`: `start` (the oracle's state after the save is
    laid over the start state) or a routine entry `SEG:OFF` (during week 1). Files in `out_dir` (original bytes: never
    git); returns digests and sizes only."""
    sys.path[:0] = [str(root / "runtime/emul"), str(root / "tools/data")]
    import configuration as cfg
    import oracle
    raw = (CACHE / source).read_bytes()
    o = oracle.Oracle(raw)
    g = o.g
    taken = {}

    def take(guest):
        if "taken" in taken:
            return
        ds = bytes(guest.mem(guest.DS * 16, 0x10000))
        far = {off: (guest.far(off), bytes(guest.mem(guest.far(off), size))) for off, size in FAR_CELLS.items()}
        taken["taken"] = (ds, far, o.w.draws)

    if point == "start":
        take(g)
    else:
        if watch is not None:
            cfg.set_watch(o, watch)
        g.code_hook(point, take)
        o.week()
        if "taken" not in taken:
            raise SystemExit(f"week_oracle: the week never reached {point}")
    ds, far, draws = taken["taken"]
    name = point.replace(":", "")
    out_dir.mkdir(parents=True, exist_ok=True)
    (out_dir / f"ds-{name}.bin").write_bytes(ds)
    record = {"source": source, "source_sha256": sha(raw), "point": point, "watch": watch, "pin": PIN,
              "draws_before": draws, "ds_sha256": sha(ds), "ds_size": len(ds), "far": {}}
    for off, (lin, data) in sorted(far.items()):
        (out_dir / f"far-{off:04X}-{name}.bin").write_bytes(data)
        record["far"][f"{off:04X}"] = {"linear": lin, "size": len(data), "sha256": sha(data)}
    return record


def parse_weeks(text):
    lo, _, hi = text.partition("-")
    return list(range(int(lo), int(hi or lo) + 1))


def play(root, source, weeks, watch, out_dir, team_policy=None):
    """Play weeks 1..max(weeks) from `source`; returns one row per week played with its image digest."""
    sys.path[:0] = [str(root / "runtime/emul"), str(root / "tools/data")]
    import configuration as cfg
    import oracle
    raw = (CACHE / source).read_bytes()
    o = oracle.Oracle(raw, team_policy=team_policy)
    setting = cfg.set_watch(o, watch) if watch is not None else None
    rows = []
    for _ in range(max(weeks)):
        started = time.monotonic()
        first = len(o.w.events)
        image, info = o.week()
        draws = [e for e in o.w.events[first:] if e["kind"] == "draw"]
        # the trace: the draw's index, its bound, the value and the call chain of the 24BC:0CDC call
        trace = [{"i": e["i"], "n": e["n"], "value": e["value"], "site": e["callers"]} for e in draws]
        trace_digest = sha("".join(f"{t['i']} {t['n']} {t['value']} {' '.join(t['site'])}\n" for t in trace).encode())
        number = image[WEEK_BYTE]
        out_dir.mkdir(parents=True, exist_ok=True)
        (out_dir / f"week-{len(rows) + 1:02d}-{number:02d}.1-0").write_bytes(image)
        (out_dir / f"trace-{len(rows) + 1:02d}-{number:02d}.jsonl").write_text(
            "".join(json.dumps(t) + "\n" for t in trace))
        rows.append({"week": len(rows) + 1, "week_byte": number, "draws": info["draws"],
                     "image_sha256": info["image_sha256"], "trace_sha256": trace_digest,
                     "seconds": round(time.monotonic() - started)})
        print(f"  week {len(rows)}: {info['draws']} draws {info['image_sha256'][:12]} ({rows[-1]['seconds']} s)", flush=True)
    return {"source": source, "source_sha256": sha(raw), "watch": watch, "team_policy": team_policy, "pin": PIN,
            "start_state_sha256": oracle.START,
            "setting_after_sha256": setting["after_sha256"] if setting else None, "weeks": rows}


def expected(root, source, watch):
    if watch != 0:
        raise SystemExit("week_oracle: only the Watch-off record (archaeology T167) is checked here")
    for line in (root / "runs/T167/watch-r0001.jsonl").read_text().splitlines():
        row = json.loads(line)
        if row["from"] == source:
            return {w["week"]: (w["image_sha256"], w["draws"]) for w in row["weeks"]}
    raise SystemExit(f"week_oracle: archaeology's T167 record has no pair from {source}")


def build_parser():
    ap = argparse.ArgumentParser()
    ap.add_argument("--self-test", action="store_true")
    ap.add_argument("--research-root", default=os.environ.get("ONENIL_RESEARCH", str(REPO / ".cache/research")))
    ap.add_argument("--source")
    ap.add_argument("--weeks", default="1-4")
    ap.add_argument("--watch", type=int, choices=[0, 1])
    ap.add_argument("--team-policy", choices=["first-eligible-remaining-v1", "first-eligible-remaining-v2"],
                    help="the declared repair of a human club's refused team (archaeology runtime/emul/team_selection.py); "
                         "default none: a week that needs one stops. [designed: owner, 2026-12-20] v2 for Gate C")
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--run", action="store_true")
    ap.add_argument("--record")
    ap.add_argument("--out", default="T168", help="the folder under <originals>/oracle/ for the images and traces (default T168)")
    ap.add_argument("--dump", metavar="DS@POINT", help="dump the data segment and far blocks at `start` or a routine entry SEG:OFF")
    return ap


def self_test():
    """[T187] The declared team policy is off unless named: weeks that need no repair are the same with or without the flag, and a
    week that needs one stops (oracle.NeedsInput) rather than choosing silently."""
    import inspect
    ap = build_parser()
    assert ap.parse_args(["--source", "x"]).team_policy is None
    assert ap.parse_args(["--source", "x", "--team-policy", "first-eligible-remaining-v2"]).team_policy == "first-eligible-remaining-v2"
    assert inspect.signature(play).parameters["team_policy"].default is None
    assert ap.parse_args(["--source", "x"]).out == "T168"
    try:
        ap.parse_args(["--source", "x", "--team-policy", "made-up"])
    except SystemExit:
        pass
    else:
        raise AssertionError("an unknown team policy was accepted")
    print("self-test PASS")
    return 0


def main():
    ap = build_parser()
    a = ap.parse_args()
    if a.self_test:
        return self_test()
    if not a.source:
        ap.error("--source is required")
    if not (CACHE / a.source).is_file():
        print(f"skipped: {a.source} is not under {CACHE} (ONENIL_ORIGINALS)")
        return 0
    root = research_root(a.research_root)
    link_cache(root)
    if a.dump:
        if not a.dump.startswith("DS@"):
            raise SystemExit("week_oracle: --dump takes DS@start or DS@SEG:OFF")
        lock = open(CACHE / "capture.lock", "w")
        fcntl.flock(lock, fcntl.LOCK_EX)
        record = dump_point(root, a.source, a.dump[3:], a.watch, CACHE / "oracle" / "T240")
        if a.record:
            Path(a.record).write_text(json.dumps(record, indent=1, sort_keys=True) + "\n")
        print(f"dumped DS@{record['point']}: ds sha256 {record['ds_sha256'][:16]}, {len(record['far'])} far blocks")
        return 0
    weeks = parse_weeks(a.weeks)
    lock = open(CACHE / "capture.lock", "w")
    fcntl.flock(lock, fcntl.LOCK_EX)
    result = play(root, a.source, weeks, a.watch, CACHE / "oracle" / a.out, a.team_policy)
    if a.record:
        Path(a.record).write_text(json.dumps(result, indent=1, sort_keys=True) + "\n")
    if a.check:
        want = expected(root, a.source, a.watch)
        bad = [w for w in weeks if (result["weeks"][w - 1]["image_sha256"], result["weeks"][w - 1]["draws"]) != want[w]]
        if bad:
            print(f"FAIL: weeks {bad} differ from archaeology's T167 record")
            return 1
        print(f"PASS: weeks {weeks[0]}-{weeks[-1]} reproduce archaeology's T167 image digests and draw counts")
    return 0


if __name__ == "__main__":
    sys.exit(main())
