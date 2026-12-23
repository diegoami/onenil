#!/usr/bin/env python3
"""T212: the native new game beside archaeology's recorded ones (F318, `runs/T323`).

    python3 tools/newgame_check.py --research-root DIR [--record records/T212/weeks-r0001.json]

For each declared answer set (A, B, C) the native build and weeks 1-4 (`season/examples/new_game.rs`) are compared with the
record: the draws (count, and for the build the sequence of bound, seed and value) and the week images (digest; per save block
where it differs). Needs the player's files (ONENIL_ORIGINALS); images stay under .cache (rule 14), the record holds digests.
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


def sha(b):
    return hashlib.sha256(b).hexdigest()


def blocks_differing(image, blocks):
    at, out = 0, []
    for b in blocks:
        if sha(image[at:at + b["size"]]) != b["sha256"]:
            out.append(b["dest"])
        at += b["size"]
    return out


def parse(text):
    """[(draws, status)] for the build and then each week; a draw is (bound, seed, value)."""
    parts, draws = [], []
    for line in text.splitlines():
        tag, _, rest = line.partition(" ")
        if tag == "D":
            n, seed, value, _ = rest.split(" ", 3)
            draws.append((n, seed, value))
        elif tag == "W":
            draws = []
        elif tag in ("OK", "S"):
            parts.append((draws, "ok" if tag == "OK" else rest))
            draws = []
    return parts


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--research-root", required=True)
    ap.add_argument("--record")
    a = ap.parse_args()
    run = Path(a.research_root) / "runs/T323"
    rows = [json.loads(x) for x in (run / "newgame-r0001.jsonl").read_text().splitlines()]
    blocks = {r["set"]: r["images"] for r in map(json.loads, (run / "blocks-r0001.jsonl").read_text().splitlines())}
    subprocess.run(["cargo", "build", "--release", "--locked", "--manifest-path", str(REPO / "season/Cargo.toml"),
                    "--example", "new_game"], check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    results, ok = [], True
    for row in rows:
        d = row["declared"]
        out = CACHE / "oracle/T212-native" / d["id"]
        nationality = "-" if d["nationality"] == "ENGLAND" else d["nationality"]
        text = subprocess.run([str(REPO / "season/target/release/examples/new_game"), str(CACHE / "One-Nil96" / d["league"]),
                               str(CACHE / "One-Nil96/1-0.EXE"), str(out), d["club"], nationality, "--weeks", "4"],
                              check=True, capture_output=True, text=True).stdout
        parts = parse(text)
        made = next(s["made"] for s in row["stages"] if s.get("made", {}).get("sequence_sha256"))
        wanted = [(row["week0"]["draws"], row["week0"]["image_sha256"])] + [(w["draws"], w.get("image_sha256")) for w in row["weeks"]]
        images = {i["week"]: i for i in blocks[d["id"]]}
        for week, (draws, digest) in enumerate(wanted):
            if week >= len(parts):
                results.append({"set": d["id"], "week": week, "reached": False, "equal": False})
                ok = False
                break
            mine, status = parts[week]
            image = (out / f"week-{week}.1-0").read_bytes()
            digest = digest or images[week]["image_sha256"]
            r = {"set": d["id"], "week": week, "reached": True, "status": status, "native_draws": len(mine),
                 "original_draws": draws, "native_image_sha256": sha(image), "original_image_sha256": digest,
                 "blocks_differing": blocks_differing(image, images[week]["blocks"])}
            if week == 0:
                r["draw_sequence_equal"] = sha(";".join(f"{n}:{s}:{v}" for n, s, v in mine).encode()) == made["sequence_sha256"]
            r["equal"] = status == "ok" and len(mine) == draws and r["native_image_sha256"] == digest and r.get("draw_sequence_equal", True)
            ok = ok and r["equal"]
            results.append(r)
            print(f"set {d['id']} week {week}: draws {len(mine)}/{draws} image {r['native_image_sha256'][:8]}/{digest[:8]} "
                  + ("EQUAL" if r["equal"] else f"DIFFERS {r['blocks_differing']} {status}"))
    print("PASS" if ok else "FAIL")
    if a.record:
        head = subprocess.check_output(["git", "-C", a.research_root, "rev-parse", "HEAD"], text=True).strip()
        Path(a.record).parent.mkdir(parents=True, exist_ok=True)
        Path(a.record).write_text(json.dumps({"archaeology_commit": head, "rows": results}, indent=1) + "\n")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
