#!/usr/bin/env python3
"""T182: who writes the seed bytes DS:A51C-A51F before the first draw of week 1 (a memory-write hook in the oracle's run).

    python3 tools/seed_write_probe.py [--source One-Nil96/SAVE1.1-0] [--record records/T182/seed-writer-r0001.json]

Prints each write to DS:A51C..A51F until the first draw of the week: CS:IP, the bytes before and after, and the
return addresses of the near/far stack above the writer. Original bytes stay in .cache; the record holds addresses and values.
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
    ap.add_argument("--research-root", default=os.environ.get("ONENIL_RESEARCH", str(wo.REPO / ".cache/research")))
    ap.add_argument("--record")
    a = ap.parse_args()
    root = wo.research_root(a.research_root)
    wo.link_cache(root)
    sys.path[:0] = [str(root / "runtime/emul"), str(root / "tools/data")]
    import configuration as cfg
    import oracle
    from unicorn import UC_HOOK_MEM_WRITE
    o = oracle.Oracle((wo.CACHE / a.source).read_bytes())
    cfg.set_watch(o, 0)
    g = o.g
    base = g.DS * 16 + 0xA51C
    writes = []

    def on_write(uc, access, address, size, value, data):
        if o.w.draws > first_draw[0] or len(writes) > 40:
            return
        before = bytes(uc.mem_read(base, 4))
        cs, ip = g.reg("cs"), g.reg("ip")
        chain = [f"{g.stack_word(2 * i + 2):04X}" for i in range(6)]
        writes.append({"cs_ip": f"{cs:04X}:{ip:04X}", "address": f"DS:{address - g.DS * 16:04X}", "size": size,
                       "value": value & ((1 << 8 * size) - 1), "before": before.hex(), "stack": chain, "draws": o.w.draws})

    first_draw = [o.w.draws]
    g.mu.hook_add(UC_HOOK_MEM_WRITE, on_write, begin=base, end=base + 3)
    o.week()
    out = {"source": a.source, "pin": wo.PIN, "writes_before_first_draw": writes}
    text = json.dumps(out, indent=1)
    print(text)
    if a.record:
        Path(a.record).parent.mkdir(parents=True, exist_ok=True)
        Path(a.record).write_text(text + "\n")


if __name__ == "__main__":
    main()
