"""[designed: T189] The European Cup's group draw (`06E8:120B`), final (`117C`) and group table rows (`1B55:24C3`) against the listing run as machine code.

The oracle runs `06E8:1384(0x1B, 6)` (the group draw and the round's tail), `06E8:1384(0x39, 6)` (the final's draw and the group payments) and `1B55:24C3` with their callees (`1ADA`, `3B99`, `4B1C`,
`4A8F`, `34B1`, `232A:01E3`, `24BC:0203/01C2`, `26C9:0A2A`) from archaeology's committed listing bytes under Unicorn. Only `232A:076D` and the draw screen `06E8:1B31` are stubbed.

  draw <hex> | final <hex> | result <club> <week> <hex>
  blob: T188's world blob (seed, humans, managers, game state, list, 48 clubs' records, calendars and score rows, staff, managers' records), then DS:DCA6 (8), DS:DCAE (8), the rows [DS:DCB6] (96)
"""
import importlib.util
import random
from pathlib import Path
import traps  # the shared trap helper (tools/diff/traps.py)

TASK = "T189"
RULE = "week::european_groups"
# one comparison of the port flipped, for `diff_rules.py --mutate`: a win is worth three points in the table row (25D5: two)
MUTATION = ("season/src/week/european_groups.rs", "        bump(world, a, 1, 2);\n        bump(world, b, 7, 1);", "        bump(world, a, 1, 3);\n        bump(world, b, 7, 1);")

_here = Path(__file__).resolve().parent
_spec = importlib.util.spec_from_file_location("diff_T188", _here / "T188.py")
T188 = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(T188)
DS, SS, SEG, FAR_HOLE, NC = T188.DS, T188.SS, T188.SEG, T188.FAR_HOLE, T188.NC
BASE = 2 + 2 + 1 + 16 + 176 + NC * (62 + 174 + 58) + 256 + 188


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset); `tools/test_diff_traps.py` checks them against the listing."""
    return [(FAR_HOLE, 0)]


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for i in range(n):
        kind = ("draw", "final", "result")[i % 3]
        base = bytearray(bytes.fromhex(T188.states(1, rng.randrange(1 << 30))[0].split()[3]))
        assert len(base) == BASE
        cal_at = 21 + 176 + NC * 62
        score_at = cal_at + NC * 174
        state_at = 5
        if kind == "draw":                              # eight winners of the second round, kind 6, weeks 20 / 22
            clubs = rng.sample(range(1, NC + 1), 14)
            for j, c in enumerate(clubs):
                win = j < 8
                for w, venue in ((20, 1), (22, 0)):
                    a = cal_at + 174 * (c - 1) + 3 * (w - 1)
                    base[a:a + 3] = bytes([6, rng.randrange(1, 177), rng.choice([0x40, 0x41, 0x00 + venue, 0x80 | venue])])
                    s = score_at + 58 * (c - 1) + w - 1
                    base[s] = (rng.randrange(1, 4) if win else 0) | (0 if win else rng.randrange(3, 6) << 4)
        dca6 = bytes(rng.sample(range(1, NC + 1), 8))
        dcae = bytes(rng.sample(range(1, 9), 8))
        rows = bytearray()
        for _ in range(8):
            rows += bytes([rng.randrange(7), rng.randrange(0, 19), rng.randrange(4), rng.randrange(4), rng.randrange(4), rng.randrange(4), rng.randrange(4), rng.randrange(4)]) + \
                rng.randrange(0, 30).to_bytes(2, "little") + rng.randrange(0, 30).to_bytes(2, "little")
        blob = bytes(base) + dca6 + dcae + bytes(rows)
        if kind == "result":
            home = rng.choice(list(dca6))
            opp = rng.choice(list(dca6))
            week = rng.choice([27, 33, 39, 43, 48, 53])
            a = 21 + 176 + NC * 62 + 174 * (home - 1) + 3 * (week - 1)
            blob = bytearray(blob)
            blob[a + 1] = opp
            blob[score_at + 58 * (home - 1) + week - 1] = rng.randrange(256) & 0x77 if rng.random() < 0.8 else 0x11
            out.append("result %d %d %s" % (home, week, bytes(blob).hex()))
        else:
            out.append("%s %s" % (kind, blob.hex()))
    return out


class Machine(T188.Machine):
    def __init__(self, root):
        import unicorn
        t = T188._t256(root)
        super().__init__(root)
        extra = t.listing_bytes(0x1B55, ["seg_1B55_04.asm"])
        for a, b in extra.items():
            self.uc.mem_write(a, bytes([b]))

    def run2(self, op, club, week, b):
        uc, X = self.uc, self.X
        k = BASE
        dca6, dcae, rows = b[k:k + 8], b[k + 8:k + 16], b[k + 16:k + 112]
        self.seed = int.from_bytes(b[0:2], "little")
        h1, h2, mgrs, state = b[2], b[3], b[4], b[5:21]
        at = 21
        lst = b[at:at + 176]; at += 176
        recs = b[at:at + NC * 62]; at += NC * 62
        cal = b[at:at + NC * 174]; at += NC * 174
        score = b[at:at + NC * 58]; at += NC * 58
        dcc8 = b[at:at + 256]; at += 256
        mgr = b[at:at + 188]
        ds = DS * 16
        uc.mem_write(ds, bytes(0x10000))
        for lo, data in self.data.items():
            uc.mem_write(ds + lo, data)
        uc.mem_write(ds + 0xA52A, bytes([2]))
        uc.mem_write(ds + 0xD7D6, bytes(lst))
        uc.mem_write(ds + 0xDCBA, bytes([h1, h2]))
        uc.mem_write(ds + 0xDCA6, bytes(dca6))
        uc.mem_write(ds + 0xDCAE, bytes(dcae))
        # the group tables, DS:0327 and DS:A25B, are read from the data segment dump
        for lo, data in self.groups.items():
            uc.mem_write(ds + lo, data)
        for ptr, seg in ((0xD7C2, "recs"), (0xD7CA, "cal"), (0xD7CE, "score"), (0xD7D2, "state"), (0xDCC8, "dcc8"), (0xDCC4, "mgr"), (0xDCB6, "dcb6")):
            uc.mem_write(ds + ptr, (0).to_bytes(2, "little") + (SEG[seg] if seg in SEG else 0xB000).to_bytes(2, "little"))
        st = bytearray(0x10000)
        st[:16] = state
        st[3] = mgrs
        for seg, mem in (("recs", recs), ("cal", cal), ("score", score), ("state", st), ("dcc8", dcc8), ("mgr", mgr)):
            uc.mem_write(SEG[seg] * 16, bytes(mem).ljust(0x10000, b"\0"))
        uc.mem_write(0xB000 * 16, bytes(rows).ljust(0x10000, b"\0"))
        uc.mem_write(SS * 16, bytes(0x10000))
        sp = 0xFFF0
        if op == "result":
            words, cs, ip = [club, week, FAR_HOLE, 0], 0x1B55, 0x24C3
        else:
            words, cs, ip = [(0x1B if op == "draw" else 0x39), 6, FAR_HOLE, 0], 0x6E8, 0x1384
        for w in words:
            sp -= 2
            uc.mem_write(SS * 16 + sp, w.to_bytes(2, "little"))
        for reg, v in ((X.UC_X86_REG_SS, SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_DS, DS), (X.UC_X86_REG_ES, DS),
                       (X.UC_X86_REG_CS, cs), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, v)
        uc.emu_start(cs * 16 + ip, FAR_HOLE * 16, count=20_000_000)
        rd = lambda seg, off, n: bytes(uc.mem_read(SEG[seg] * 16 + off, n))
        out = rd("state", 0, 16) + rd("recs", 0, NC * 62) + rd("cal", 0, NC * 174) + rd("dcc8", 0, 256) + rd("mgr", 0, 188)
        out += bytes(uc.mem_read(ds + 0xDCA6, 8)) + bytes(uc.mem_read(ds + 0xDCAE, 8)) + bytes(uc.mem_read(0xB000 * 16, 96))
        return "%d %d" % (self.seed, T188.fnv(out))


_M = {}


def oracle(research_root, payloads):
    key = str(research_root)
    if key not in _M:
        m = Machine(research_root)
        t = T188._t256(research_root)
        m.groups = {lo: bytes(t.data_bytes(lo, hi)) for lo, hi in ((0x327, 0x33C), (0xA25A, 0xA262))}
        _M[key] = m
    res = []
    for p in payloads:
        parts = p.split()
        if parts[0] == "result":
            res.append(_M[key].run2("result", int(parts[1]), int(parts[2]), bytes.fromhex(parts[3])))
        else:
            res.append(_M[key].run2(parts[0], 0, 0, bytes.fromhex(parts[1])))
    return res
