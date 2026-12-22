#!/usr/bin/env python3
"""T182: the keys the week oracle feeds at each key wait of weeks 1..N (Watch 0): per wait the screen's digest, the key(s) pressed by
`runtime/emul/match.py`'s screen policy, the draws made so far, the wait's caller, DS:DE88 (the menu key cell) and the highlighted menu item.

    python3 tools/key_script_probe.py [--weeks 4] [--record records/T182/key-script-r0001.json]

Original bytes stay in .cache; the record holds digests, key names, counts and addresses (never screen text beyond the highlighted item's
first word, which is a decoded menu label).
"""
import argparse
import json
import os
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import week_oracle as wo  # noqa: E402


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--source", default="One-Nil96/SAVE1.1-0")
    ap.add_argument("--weeks", type=int, default=4)
    ap.add_argument("--research-root", default=os.environ.get("ONENIL_RESEARCH", str(wo.REPO / ".cache/research")))
    ap.add_argument("--record")
    a = ap.parse_args()
    root = wo.research_root(a.research_root)
    wo.link_cache(root)
    sys.path[:0] = [str(root / "runtime/emul"), str(root / "tools/data")]
    import configuration as cfg
    import oracle
    import screens
    o = oracle.Oracle((wo.CACHE / a.source).read_bytes())
    cfg.set_watch(o, 0)
    g = o.g
    pressed = []
    real_press = g.press

    def classify(sc):
        """Which branch of match.py's screen policy answers this wait (labels only, no screen text) and the highlighted item's first word."""
        text = sc.text()
        low = text.lower()
        hi = [t for _, t in screens.highlighted(sc)]
        first = hi[0].split()[0] if hi and hi[0].split() else None
        if "GAME NAME" in text and "PLAY NEXT GAME" in text:
            return "main menu", first
        if "commentary" in text and "any other key to exit" in low:
            return "watched full-time", first
        if "commentary" in text and ("versus" in text or "spacebar-commentary" in text):
            return "watched pitch", first
        if "PLAY GAME" in text and "Change tactics" in text:
            return "team screen (PLAY GAME / Change tactics)", first
        if "press any key" in low or "hit any key" in low or "any other key to continue" in low:
            return "press any key", first
        if "PLAYER CONTRACT" in text:
            return "player contract", first
        if "(y/n)" in low:
            return "y/n", first
        return "other", first

    def press(*keys):
        label, item = classify(g.screen())
        pressed.append({"keys": list(keys), "screen": label, "highlighted_first_word": item, "de88_before": g.rd(0xDE88, 1),
                        "wait_caller": g.wait_caller, "draws": o.w.draws})
        return real_press(*keys)

    g.press = press
    calls = []
    # `0AB9:D5D6` (the human's team screen): each entry with its near return address, argument and draws so far
    g.code_hook("0AB9:D5D6", lambda _g: calls.append({"return": g.image_address(g.reg("cs"), g.stack_word(0)), "arg": g.stack_word(2) & 0xFF, "draws": o.w.draws}))
    weeks = []
    for week in range(1, a.weeks + 1):
        start = len(o.w.events)
        first_press = len(pressed)
        first_call = len(calls)
        o.week()
        screens_ev = [e for e in o.w.events[start:] if e["kind"] == "screen"]
        weeks.append({"week": week, "waits": len(screens_ev),
                      "keys": [{"i": e["i"], "action": e.get("action"), "draws": e["draws"], "digest": e["digest"][:12]} for e in screens_ev],
                      "presses": pressed[first_press:], "d5d6_entries": calls[first_call:]})
        print(f"week {week}: {len(screens_ev)} key waits, {len(pressed) - first_press} presses", flush=True)
    out = {"source": a.source, "pin": wo.PIN, "watch": 0, "weeks": weeks}
    if a.record:
        Path(a.record).parent.mkdir(parents=True, exist_ok=True)
        Path(a.record).write_text(json.dumps(out, indent=1) + "\n")
    print(json.dumps([[w["week"], w["waits"], [k["action"] for k in w["keys"]][:12]] for w in weeks]))


if __name__ == "__main__":
    main()
