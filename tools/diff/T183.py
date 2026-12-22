"""[designed: T183; the rules are archaeology's F41, F153, F158, F159] The league round against the listing run as machine code.

The oracle runs `01EF:4450` (with `4227`, `4305` and `24BC:0203`) and `1B55:2301` (with `223F`, `210F`, `20B1` and `232A:01E3`) from
archaeology's committed listing bytes under Unicorn (docs/handover.md, "Running a routine from the listing's bytes"); nothing is stubbed.
The port answers the same payloads through `league_round::diff`.

  resort  + table order (176) + per club (points, goals for, goals against) x 176    -> the order of the five divisions (80), then byte +0x36 of the 176 records
  result  week club opponent score points  div(club) div(opp)  row(club) row(opp) (12 bytes each)
          counters +0xC..+0x13 of both (8 each)  bytes +0x35 of both  the state bytes +0x2F..+0x57 (41)  -> the same fields after 2301
"""
import importlib.util
import random
from pathlib import Path
import traps  # the shared trap helper (tools/diff/traps.py)

TASK = "T183"
RULE = "week::league_round"
# one comparison of the port flipped, for `diff_rules.py --mutate`: the bubble pass swaps on an equal difference too (F41: strictly)
MUTATION = ("season/src/week/league_round.rs", "gp < gc || (gp == gc && row_word(w, cur, 8) > row_word(w, prev, 8))",
            "gp <= gc || (gp == gc && row_word(w, cur, 8) > row_word(w, prev, 8))")

CLUBS = 176
DS, SS = 0x2864, 0x9000
SEG = {"rows": 0x4000, "cal": 0x5000, "scores": 0x6000, "cnt": 0x7000, "state": 0x8000, "recs": 0xA000}


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset); `tools/test_diff_traps.py` checks them against the listing."""
    return [(0x01EF, traps.near(root, 0x01EF)), traps.far(root)]


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for i in range(n):
        if i % 2 == 0:
            table = list(range(1, CLUBS + 1))
            if rng.random() < 0.7:
                rng.shuffle(table)
            few = rng.choice([2, 3, 5, 40])             # few distinct points: many ties for the bubble pass
            per = []
            for _ in range(CLUBS):
                gf = rng.choice([rng.randrange(0, 70), rng.randrange(0, 4), 140, 300, 0])
                ga = rng.choice([rng.randrange(0, 70), rng.randrange(0, 4), 10, 0])
                per += [rng.randrange(few) * rng.choice([1, 1, 3]), gf, ga]
            out.append("resort " + " ".join(map(str, table + per)))
        else:
            club, opp = rng.sample(range(1, CLUBS + 1), 2)
            week = rng.randrange(1, 59)
            goals = rng.choice([(0, 0), (1, 1), (2, 1), (1, 2), (3, 0), (0, 3), (7, 7), (15, 0), (0, 15), (rng.randrange(16), rng.randrange(16))])
            score = goals[0] | goals[1] << 4

            def rows():
                return [rng.choice([0, 1, 5, 20, 255]) for _ in range(12)]

            def cnt():
                return [rng.choice([0, 0, 1, 2, 5, 255]) for _ in range(8)]

            state = [rng.choice([0, 0, 1, 2, 3, 200]) for _ in range(41)]
            v = [week, club, opp, score, rng.choice([2, 3]), rng.randrange(5), rng.randrange(5)] + rows() + rows() + cnt() + cnt() \
                + [rng.randrange(256), rng.randrange(256)] + state
            out.append("result " + " ".join(map(str, v)))
    return out


def _t256(root):
    spec = importlib.util.spec_from_file_location("archaeology_t256_oracle", Path(root) / "runs/T256/oracle.py")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


class Machine:
    def __init__(self, root):
        import unicorn
        from unicorn import x86_const as X
        self.u, self.X = unicorn, X
        t = _t256(root)
        image = {}
        for seg, part in ((0x01EF, "seg_01EF_06.asm"), (0x1B55, "seg_1B55_04.asm"), (0x232A, "seg_232A_01.asm"), (0x24BC, "seg_24BC_01.asm")):
            image.update(t.listing_bytes(seg, [part]))
        uc = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_16)
        uc.mem_map(0, 0x100000)
        for a, b in image.items():
            uc.mem_write(a, bytes([b]))
        uc.mem_write(0xF000 * 16, b"\xf4")
        self.hole = traps.near(root, 0x01EF)
        uc.mem_write(0x01EF * 16 + self.hole, b"\xf4")
        self.uc = uc

    def far(self, off, seg):
        return off.to_bytes(2, "little") + seg.to_bytes(2, "little")

    def prepare(self, memory):
        uc = self.uc
        ds = DS * 16
        uc.mem_write(ds, bytes(0x10000))
        for name, ptr in (("rows", 0xD7C6), ("recs", 0xD7C2), ("cal", 0xD7CA), ("scores", 0xD7CE), ("cnt", 0xDCC0), ("state", 0xD7D2)):
            uc.mem_write(ds + ptr, self.far(0, SEG[name]))
            uc.mem_write(SEG[name] * 16, memory.get(name, bytes(0x10000)).ljust(0x10000, b"\0"))

    def go(self, entry, args, far, ds_bytes=()):
        uc, X = self.uc, self.X
        for off, data in ds_bytes:
            uc.mem_write(DS * 16 + off, bytes(data))
        uc.mem_write(SS * 16, bytes(0x10000))
        sp = 0xFFF0
        ret = [0xF000, 0] if far else [self.hole]
        for w in list(args) + ret:
            sp -= 2
            uc.mem_write(SS * 16 + sp, (w & 0xFFFF).to_bytes(2, "little"))
        for reg, v in ((X.UC_X86_REG_SS, SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_DS, DS), (X.UC_X86_REG_ES, DS),
                       (X.UC_X86_REG_CS, entry[0]), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, v)
        until = 0xF000 * 16 if far else entry[0] * 16 + self.hole
        uc.emu_start(entry[0] * 16 + entry[1], until, count=3_000_000)

    def read(self, seg, off, n):
        return bytes(self.uc.mem_read(seg * 16 + off, n))

    def resort(self, table, per):
        rows = bytearray(12 * CLUBS)
        for c in range(CLUBS):
            pts, gf, ga = per[3 * c:3 * c + 3]
            rows[12 * c + 1] = pts
            rows[12 * c + 8:12 * c + 10] = gf.to_bytes(2, "little")
            rows[12 * c + 10:12 * c + 12] = ga.to_bytes(2, "little")
        self.prepare({"rows": bytes(rows)})
        self.go((0x01EF, 0x4450), [], False, [(0xD7D6, table)])
        order = list(self.read(DS, 0xD7D6, 80))
        places = [self.read(SEG["recs"], 62 * c + 0x36, 1)[0] for c in range(CLUBS)]
        return " ".join(map(str, order + places))

    def result(self, v):
        week, club, opp, score, ppw, dc, do = v[:7]
        rows, cnt, rec35, state = v[7:31], v[31:47], v[47:49], v[49:90]
        mem = {name: bytearray(0x10000) for name in ("rows", "recs", "cal", "scores", "cnt", "state")}
        mem["cal"][174 * (club - 1) + 3 * (week - 1) + 1] = opp
        mem["scores"][58 * (club - 1) + week - 1] = score
        for k, c in enumerate((club, opp)):
            mem["recs"][62 * (c - 1) + 0x37] = (dc, do)[k]
            mem["recs"][62 * (c - 1) + 0x35] = rec35[k]
            mem["rows"][12 * (c - 1):12 * c] = bytes(rows[12 * k:12 * k + 12])
            mem["cnt"][46 * (c - 1) + 0xC:46 * (c - 1) + 0x14] = bytes(cnt[8 * k:8 * k + 8])
        mem["state"][0x2F:0x2F + 41] = bytes(state)
        self.prepare({k: bytes(x) for k, x in mem.items()})
        self.go((0x1B55, 0x2301), [club, week], True, [(0xDCE0, [ppw])])
        out = []
        for c in (club, opp):
            out += list(self.read(SEG["rows"], 12 * (c - 1), 12))
        for c in (club, opp):
            out += list(self.read(SEG["cnt"], 46 * (c - 1) + 0xC, 8))
        for c in (club, opp):
            out.append(self.read(SEG["recs"], 62 * (c - 1) + 0x35, 1)[0])
        out += list(self.read(SEG["state"], 0x2F, 41))
        return " ".join(map(str, out))


_M = {}


def oracle(research_root, payloads):
    key = str(research_root)
    if key not in _M:
        _M[key] = Machine(research_root)
    m = _M[key]
    out = []
    for p in payloads:
        w = p.split()
        v = [int(x) for x in w[1:]]
        if w[0] == "resort":
            out.append(m.resort(v[:CLUBS], v[CLUBS:]))
        else:
            out.append(m.result(v))
    return out
