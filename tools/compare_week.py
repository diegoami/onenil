#!/usr/bin/env python3
"""T168: the native week beside the original's, and the first place they differ.

    python3 tools/compare_week.py --self-test
    python3 tools/compare_week.py --source One-Nil96/SAVE1.1-0 --weeks 1-4 [--owner T170] [--fields T170]

The original's side is `tools/week_oracle.py`'s output under `.cache/oracle/T168/` (a draw trace and a
week image per week, original bytes: never in git). The native side is `season/examples/week.rs`, which
runs `onenil_season::advance` with a draw trace. For each week the comparison reports the FIRST
divergence: a draw (index, bound, value or site differ, or one side has no draw left) or, with the draws
equal, the first differing byte of the image (F03 block, offset). Each is named by its owning task:
the task whose routine range (`tools/diff/owners.json`) holds the innermost owned return address of the
draw's call chain, and, when the native week stopped at an `Unported` step, the task that owns that stop.
`--owner T<nn>`: exit 0 unless the first divergence is that task's (its routines draw and write as the
original's up to the first divergence); `--fields T<nn>`: compare only the image fields that task writes.
"""
import argparse
import json
import os
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
CACHE = Path(os.environ.get("ONENIL_ORIGINALS") or REPO / ".cache")
OWNERS = json.loads((REPO / "tools/diff/owners.json").read_text())["tasks"]
# F03's save blocks, in order: (label, size)
BLOCKS = [("R24", 1), ("R25", 2), ("R26", 31368), ("R27", 58815), ("R28", 10912), ("R29", 2112),
          ("R30", 30624), ("R31", 10208), ("R32", 247), ("R33", 176), ("R34", 8), ("R35", 8),
          ("R36", 96), ("R37", 2), ("R38", 2), ("R39", 1770), ("R40", 8096), ("R41", 188), ("R42", 4004),
          ("R43", 1001), ("R44", 11011), ("R45", 1001), ("R46", 3921), ("R47", 176), ("R48", 176),
          ("R49", 464), ("R50", 1), ("R51", 18036)]


def owner_of_site(chain):
    """The task owning the innermost routine of the call chain that some task owns."""
    for address in chain:
        seg, _, off = address.partition(":")
        if not off or off == "?":
            continue
        for task, entry in OWNERS.items():
            for s, lo, hi in entry.get("ranges", []):
                if s == seg and int(lo, 16) <= int(off, 16) < int(hi, 16):
                    return task
    return None


def owner_of_routine(routine):
    for task, entry in OWNERS.items():
        if routine in entry["routines"]:
            return task
    return None


def locate(offset):
    at = 0
    for label, size in BLOCKS:
        if offset < at + size:
            return label, offset - at
        at += size
    return "?", offset


def first_image_difference(native, oracle, fields=None):
    if fields is not None:
        spans = []
        for label, off, length in fields:
            base = 0
            for l, size in BLOCKS:
                if l == label:
                    spans.append((base + off, base + off + length))
                base += size
        for lo, hi in sorted(spans):
            for i in range(lo, hi):
                if native[i] != oracle[i]:
                    return i
        return None
    for i, (a, b) in enumerate(zip(native, oracle)):
        if a != b:
            return i
    return None if len(native) == len(oracle) else min(len(native), len(oracle))


def compare(native, oracle, fields=None):
    """native: {'draws': [(i, n, value, site)], 'stop': routine|None, 'image': bytes|None};
    oracle: {'draws': [(i, n, value, [chain])], 'image': bytes|None}. Returns the first divergence or None."""
    nd, od = native["draws"], oracle["draws"]
    stop_owner = owner_of_routine(native["stop"]) if native.get("stop") else None
    for k in range(max(len(nd), len(od))):
        a = nd[k] if k < len(nd) else None
        b = od[k] if k < len(od) else None
        if a is None or b is None or a[1] != b[1] or a[2] != b[2] or a[3] not in b[3]:
            chain = b[3] if b else []
            return {"kind": "draw", "index": k, "bound": b[1] if b else None, "value": b[2] if b else None,
                    "site": chain, "native": a, "site_owner": owner_of_site(chain),
                    "owner": stop_owner if a is None and stop_owner else owner_of_site(chain),
                    "stopped_at": native.get("stop")}
    if native.get("stop") is not None:
        return {"kind": "stop", "index": len(nd), "owner": stop_owner, "stopped_at": native["stop"], "site": []}
    if native.get("image") is not None and oracle.get("image") is not None:
        at = first_image_difference(native["image"], oracle["image"], fields)
        if at is not None:
            block, off = locate(at)
            return {"kind": "image", "block": block, "offset": off, "owner": owner_for_field(block, off), "site": []}
    return None


def owner_for_field(block, off):
    for task, entry in OWNERS.items():
        for label, o, length in entry.get("fields", []):
            if label == block and o <= off < o + length:
                return task
    return None


def describe(week, d):
    if d is None:
        return f"week {week}: no divergence"
    if d["kind"] == "draw":
        return (f"week {week}: first divergence at draw {d['index']} (bound {d['bound']}, value {d['value']}) "
                f"site {' < '.join(d['site'])}: owner {d['owner']}, site owner {d['site_owner']}"
                + (f", the native week stopped at Unported({d['stopped_at']})" if d["stopped_at"] else ""))
    if d["kind"] == "stop":
        return f"week {week}: the native week stopped at Unported({d['stopped_at']}), owner {d['owner']}, after {d['index']} draws"
    return f"week {week}: first differing byte in {d['block']} at offset {d['offset']}, owner {d['owner']}"


def oracle_watch(record, asked=None):
    """[T182] The Watch match setting of the oracle run that made the traces: the record's, never assumed. `asked` (`--watch`) must agree."""
    watch = json.loads(Path(record).read_text())["watch"]
    if watch not in (0, 1):
        raise SystemExit(f"compare_week: {record} names no Watch match setting (watch = {watch!r})")
    if asked is not None and asked != watch:
        raise SystemExit(f"compare_week: --watch {asked} differs from the oracle record's {watch} ({record})")
    return watch


def run_native(source, weeks, out_dir, watch):
    league = next(p for p in (CACHE / "One-Nil96").glob("*.DAT") if p.read_bytes()[:3] == (CACHE / source).read_bytes()[:3])
    subprocess.run(["cargo", "build", "--release", "--locked", "--manifest-path", str(REPO / "season/Cargo.toml"),
                    "--example", "week"], check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    exe = REPO / "season/target/release/examples/week"
    text = subprocess.run([str(exe), str(CACHE / source), str(league), "--weeks", str(max(weeks)), "--image-out", str(out_dir),
                           "--watch", str(watch)],
                          capture_output=True, text=True, check=True).stdout
    result, cur = [], None
    for line in text.splitlines():
        tag, _, rest = line.partition(" ")
        if tag == "W":
            cur = {"draws": [], "stop": None, "image": (out_dir / f"week-{rest}.1-0").read_bytes()}
            result.append(cur)
        elif tag == "D":
            i, n, v, site = rest.split(" ", 3)
            cur["draws"].append((int(i), int(n), int(v), site))
        elif tag == "S":
            cur["stop"] = rest
    return result


def trace_dirs(name, watch):
    """[T182] The oracle's folder under `.cache/oracle` and the native one beside it. T168's holds the Watch-off traces: a Watch 1 run is refused there."""
    if name == "T168" and watch != 0:
        raise SystemExit("compare_week: .cache/oracle/T168 holds Watch-off traces; a Watch 1 run names its own --traces folder")
    return CACHE / "oracle" / name, CACHE / "oracle" / f"{name}-native"


def load_oracle(week, d):
    trace = next(d.glob(f"trace-{week:02d}-*.jsonl"))
    image = next(d.glob(f"week-{week:02d}-*.1-0")).read_bytes()
    draws = [(t["i"], t["n"], t["value"], t["site"]) for t in map(json.loads, trace.read_text().splitlines())]
    return {"draws": draws, "image": image}


def self_test():
    # the matchday's first draw site in the original's week 1 (archaeology T167's trace): inside 0AB9:E1F2
    chain = ["24BC:0D12", "232A:0779", "0AB9:1A01", "0AB9:E24F"]
    oracle = {"draws": [(0, 16, 7, chain), (1, 16, 11, chain)], "image": None}
    native = {"draws": [], "stop": "0AB9:EAB6", "image": None}
    d = compare(native, oracle)
    assert d and d["kind"] == "draw" and d["index"] == 0 and d["site"] == chain, d
    assert d["owner"] == "T170" and d["site_owner"] == "T174" and d["stopped_at"] == "0AB9:EAB6", d
    print(describe(1, d))
    # a native draw names its caller's return address, which is an element of the oracle's chain (24BC:0D12 is the generator itself)
    ok = {"draws": [(0, 16, 7, "0AB9:1A01")], "stop": None, "image": None}
    assert compare(ok, {"draws": [(0, 16, 7, chain)], "image": None}) is None
    wrong = {"draws": [(0, 16, 7, "0AB9:FFFF")], "stop": None, "image": None}
    assert compare(wrong, {"draws": [(0, 16, 7, chain)], "image": None})["index"] == 0
    # equal draws, then a stop: the stop is the divergence, and it names its owner
    same = {"draws": [(0, 16, 7, chain[0])], "stop": "0AB9:EAB6", "image": None}
    d = compare(same, {"draws": [(0, 16, 7, chain)], "image": None})
    assert d["kind"] == "stop" and d["owner"] == "T170"
    # one draw differs in value: reported at its index, owned by the site's task
    a = {"draws": [(0, 16, 7, chain[0]), (1, 16, 99, chain[0])], "stop": None, "image": None}
    d = compare(a, {"draws": [(0, 16, 7, chain), (1, 16, 11, chain)], "image": None})
    assert d["index"] == 1 and d["owner"] == "T174", d
    # equal draws: the first differing image byte, by block and offset; --fields restricts it
    n, o = bytearray(194426), bytearray(194426)
    o[144042 + 4] = 1
    o[31371 + 5] = 9
    d = compare({"draws": [], "stop": None, "image": bytes(n)}, {"draws": [], "image": bytes(o)})
    assert (d["block"], d["offset"]) == ("R27", 5), d
    d = compare({"draws": [], "stop": None, "image": bytes(n)}, {"draws": [], "image": bytes(o)},
                fields=OWNERS["T169"]["fields"])
    assert (d["block"], d["offset"], d["owner"]) == ("R32", 4, "T169"), d
    assert compare({"draws": [], "stop": None, "image": bytes(n)}, {"draws": [], "image": bytes(n)}) is None
    # the Watch setting comes from the oracle record, and a --watch that disagrees is refused
    assert oracle_watch(REPO / "records/T168/week-r0001.json") == 0
    assert oracle_watch(REPO / "records/T168/week-r0001.json", 0) == 0
    try:
        oracle_watch(REPO / "records/T168/week-r0001.json", 1)
    except SystemExit:
        pass
    else:
        raise AssertionError("a --watch that differs from the record was accepted")
    # a Watch 1 run neither reads nor overwrites T168's Watch-off traces
    try:
        trace_dirs("T168", 1)
    except SystemExit:
        pass
    else:
        raise AssertionError("a Watch 1 run was pointed at T168's folders")
    assert not set(trace_dirs("T182-watch-on", 1)) & set(trace_dirs("T168", 0))
    print("self-test PASS")
    return 0


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--self-test", action="store_true")
    ap.add_argument("--source", default="One-Nil96/SAVE1.1-0")
    ap.add_argument("--weeks", default="1-4")
    ap.add_argument("--owner")
    ap.add_argument("--fields")
    ap.add_argument("--watch", type=int, choices=[0, 1],
                    help="Watch match of the oracle's run; default the oracle record's, and it must agree with it")
    ap.add_argument("--oracle-record", default=str(REPO / "records/T168/week-r0001.json"),
                    help="the record of the oracle run whose traces are compared (names its Watch match setting)")
    ap.add_argument("--record", help="write the first divergence (or the equal weeks) as a record, e.g. records/T182/first-divergence-r0001.json")
    ap.add_argument("--traces", default="T168", help="the folder under .cache/oracle that holds the oracle's traces (week_oracle.py --out)")
    a = ap.parse_args()
    if a.self_test:
        return self_test()
    a.watch = oracle_watch(a.oracle_record, a.watch)
    oracle_dir, out = trace_dirs(a.traces, a.watch)
    if not (CACHE / a.source).is_file() or not list(oracle_dir.glob("trace-*.jsonl")):
        print("skipped: no originals, or tools/week_oracle.py has not run (ONENIL_ORIGINALS)")
        return 0
    lo, _, hi = a.weeks.partition("-")
    weeks = list(range(int(lo), int(hi or lo) + 1))
    out.mkdir(parents=True, exist_ok=True)
    native = run_native(a.source, weeks, out, a.watch)
    fields = OWNERS[a.fields]["fields"] if a.fields else None
    worst, rows = None, []
    for w in weeks:
        if w > len(native):
            print(f"week {w}: not reached (the native week stopped earlier)")
            rows.append({"week": w, "reached": False})
            break
        o = load_oracle(w, oracle_dir)
        d = compare(native[w - 1], o, fields)
        print(describe(w, d))
        rows.append({"week": w, "reached": True, "native_draws": len(native[w - 1]["draws"]),
                     "oracle_draws": len(o["draws"]), "divergence": d and {k: v for k, v in d.items() if k != "image"}})
        if d is not None:
            worst = worst or d
            break
    if a.record:
        out = Path(a.record)
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_text(json.dumps({"source": a.source, "watch": a.watch, "weeks": rows}, indent=1, default=str) + "\n")
    if a.owner:
        return 1 if worst and worst["owner"] == a.owner else 0
    return 1 if worst else 0


if __name__ == "__main__":
    sys.exit(main())
