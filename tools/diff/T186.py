"""[designed: T186] The domestic cups' draw (`06E8:0AD1`) against the listing run as machine code.

The oracle runs `06E8:0AD1` with `0926`, `0A44`, `09AE`, `08A3`, `1B55:1735`, `3B99`, `4B1C`, `4A8F`, `34B1`, `1B8E`, `232A:01E3`, `24BC:01C2/0203` and `26C9:0A2A` from archaeology's
committed listing bytes under Unicorn. Only the generator `232A:076D` and the draw screen `06E8:1B31` are stubbed; `1B55:3D6D` ends the run with `unported`, as the port does.

  cup <kind> <week> <hex of the blob>
  blob: seed(2) human1 human2 managers(1) game state(16) game country(1) list(176) club countries(176) 48 club records (62) 48 calendars (174) 48 score rows (58)
        64 staff entries (4) the two managers' records (188)
"""
import importlib.util
import random
from pathlib import Path
import traps  # the shared trap helper (tools/diff/traps.py)

TASK = "T186"
RULE = "week::cups"
# one comparison of the port flipped, for `diff_rules.py --mutate`: the final's survivors are paid 1, not 2 (09AE: the weeks 0x25 and 0x33)
MUTATION = ("season/src/week/cups.rs", "let v = if week == 0x25 || week == 0x33 { 2 } else { 1 };", "let v = if week == 0x25 { 2 } else { 1 };")

DS, SS = 0x2864, 0x9000
SEG = {"recs": 0x4000, "cal": 0x5000, "score": 0x6000, "state": 0x7000, "dcc8": 0x8000, "mgr": 0xA000, "ctry": 0xB000}
FAR_HOLE = 0xF000
NC = 48
ROUNDS = {(3, 8): (64, 0), (3, 14): (32, 8), (3, 18): (16, 14), (3, 25): (8, 18), (3, 31): (4, 25), (3, 37): (2, 31),
          (4, 23): (64, 0), (4, 29): (32, 23), (4, 35): (16, 29), (4, 41): (8, 35), (4, 46): (4, 41), (4, 51): (2, 46)}
KEYS = [(3, 8), (3, 14), (3, 18), (3, 25), (3, 31), (3, 37), (4, 0x17), (4, 29), (4, 35), (4, 41), (4, 46), (4, 51)]


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset); `tools/test_diff_traps.py` checks them against the listing."""
    return [(FAR_HOLE, 0)]


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for i in range(n):
        kind, week = rng.choice(KEYS)
        key = (kind, 23 if (kind, week) == (4, 0x17) else week)
        size, prev = ROUNDS[key]
        perm = list(range(1, 177))
        rng.shuffle(perm)
        home = 9
        ctry = [home if rng.random() < rng.choice([0.5, 0.8]) else rng.randrange(1, 30) for _ in range(176)]
        if kind == 4 and week == 0x17:                  # 64 home clubs needed
            for c in rng.sample(range(176), 90):
                ctry[c] = home
        cal = {c: [[0, 0, 0] for _ in range(58)] for c in range(1, NC + 1)}
        score = {c: [0] * 58 for c in range(1, NC + 1)}
        if prev:
            clubs = rng.sample(range(1, NC + 1), min(NC, size + 8))
            winners = clubs[:size] if size <= NC - 8 else clubs[:min(size, NC)]
            for j, c in enumerate(clubs):
                win = j < len(winners) if size <= NC else True
                cal[c][prev - 1] = [kind, rng.randrange(1, 177), rng.choice([0x40, 0x41, 0x10, 0x11])]
                if win:
                    if rng.random() < 0.8:
                        score[c][prev - 1] = rng.randrange(1, 6) | (rng.randrange(0, 1) << 4)
                    else:                                # a level match decided by the mark 8
                        score[c][prev - 1] = 0x11
                        cal[c][prev - 1][2] = 0x80 | (cal[c][prev - 1][2] & 15)
                else:
                    score[c][prev - 1] = rng.randrange(0, 4) | (rng.randrange(4, 8) << 4)
        humans = [rng.choice([0, rng.randrange(1, NC + 1)]), rng.choice([0, rng.randrange(1, NC + 1)])]
        recs = bytearray(rng.randrange(256) for _ in range(NC * 62))
        for c in range(NC):
            for off in (0x28, 0x2A):
                recs[62 * c + off] = rng.choice([0, rng.randrange(1, 64)])
                recs[62 * c + off + 1] = 0
        staff = bytearray(rng.randrange(256) for _ in range(256))
        for k in range(64):
            staff[4 * k + 2] = rng.choice([rng.randrange(256), rng.randrange(150, 180), 0, 255])
        calb = b"".join(bytes(e) for c in range(1, NC + 1) for e in cal[c])
        scb = b"".join(bytes(score[c]) for c in range(1, NC + 1))
        blob = (rng.randrange(65536).to_bytes(2, "little") + bytes([humans[0], humans[1], rng.choice([0, 1, 2, 2])]) +
                bytes(rng.randrange(256) for _ in range(16)) + bytes([home]) + bytes(perm) + bytes(ctry) + bytes(recs) + calb + scb + bytes(staff) +
                bytes(rng.randrange(256) for _ in range(188)))
        out.append("cup %d %d %s" % (kind, week, blob.hex()))
    return out


def _t256(root):
    spec = importlib.util.spec_from_file_location("archaeology_t256_oracle", Path(root) / "runs/T256/oracle.py")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def fnv(data):
    h = 0x811C9DC5
    for b in data:
        h = ((h ^ b) * 0x01000193) & 0xFFFFFFFF
    return h


class Machine:
    def __init__(self, root):
        import unicorn
        from unicorn import x86_const as X
        self.unicorn, self.X = unicorn, X
        t = _t256(root)
        image = {}
        for seg, parts in ((0x6E8, ["seg_06E8_01.asm"]),
                           (0x1B55, ["seg_1B55_03.asm", "seg_1B55_05.asm", "seg_1B55_06.asm", "seg_1B55_07.asm"]),
                           (0x232A, ["seg_232A_01.asm"]), (0x24BC, ["seg_24BC_01.asm"]), (0x26C9, ["seg_26C9_02.asm"])):
            image.update(t.listing_bytes(seg, parts))
        self.data = {lo: bytes(t.data_bytes(lo, hi)) for lo, hi in ((0x108A, 0x109E), (0x113C, 0x1140))}
        uc = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_16)
        uc.mem_map(0, 0x100000)
        for a, b in image.items():
            uc.mem_write(a, bytes([b]))
        uc.mem_write(FAR_HOLE * 16, b"\xf4")
        self.rng_at = 0x232A * 16 + 0x076D
        uc.mem_write(self.rng_at, b"\xca\x02\x00")
        self.screen = 0x6E8 * 16 + 0x1B31
        self.bad = 0x1B55 * 16 + 0x3D6D
        for a in (self.rng_at, self.screen, self.bad):
            uc.hook_add(unicorn.UC_HOOK_CODE, self._hook, begin=a, end=a)
        self.uc = uc

    def _hook(self, uc, address, size, user):
        X = self.X
        if address == self.rng_at:
            n = int.from_bytes(uc.mem_read(SS * 16 + uc.reg_read(X.UC_X86_REG_SP) + 4, 2), "little")
            self.seed = (self.seed * 0x7ABD + 0x1B0F) & 0xFFFF
            uc.reg_write(X.UC_X86_REG_AX, ((self.seed * n) >> 16) + 1)
        elif address == self.bad:
            self.unported = True
            uc.emu_stop()
        else:                                          # 06E8:1B31 called with `push cs`: `retf 4`
            sp = uc.reg_read(X.UC_X86_REG_SP)
            ip = int.from_bytes(uc.mem_read(SS * 16 + sp, 2), "little")
            cs = int.from_bytes(uc.mem_read(SS * 16 + sp + 2, 2), "little")
            uc.reg_write(X.UC_X86_REG_SP, sp + 8)
            uc.reg_write(X.UC_X86_REG_CS, cs)
            uc.reg_write(X.UC_X86_REG_IP, ip)

    def run(self, kind, week, b):
        uc, X = self.uc, self.X
        self.seed, self.unported = int.from_bytes(b[0:2], "little"), False
        h1, h2, mgrs, state, country = b[2], b[3], b[4], b[5:21], b[21]
        lst, ctry = b[22:198], b[198:374]
        at = 374
        recs = b[at:at + NC * 62]; at += NC * 62
        cal = b[at:at + NC * 174]; at += NC * 174
        score = b[at:at + NC * 58]; at += NC * 58
        dcc8 = b[at:at + 256]; at += 256
        mgr = b[at:at + 188]
        ds = DS * 16
        uc.mem_write(ds, bytes(0x10000))
        for lo, data in self.data.items():
            uc.mem_write(ds + lo, data)
        uc.mem_write(ds + 0xD7D6, bytes(lst))
        uc.mem_write(ds + 0xDCBA, bytes([h1, h2]))
        uc.mem_write(ds + 0xDCD8, bytes([country]))
        uc.mem_write(ds + 0xA52A, bytes([2]))
        for ptr, seg in ((0xD7C2, "recs"), (0xD7CA, "cal"), (0xD7CE, "score"), (0xD7D2, "state"), (0xDCC8, "dcc8"), (0xDCC4, "mgr"), (0xD7B6, "ctry")):
            uc.mem_write(ds + ptr, (0).to_bytes(2, "little") + SEG[seg].to_bytes(2, "little"))
        st = bytearray(0x10000)
        st[:16] = state
        st[3] = mgrs
        for seg, mem in (("recs", recs), ("cal", cal), ("score", score), ("state", st), ("dcc8", dcc8), ("mgr", mgr), ("ctry", ctry)):
            uc.mem_write(SEG[seg] * 16, bytes(mem).ljust(0x10000, b"\0"))
        uc.mem_write(SS * 16, bytes(0x10000))
        sp = 0xFFF0
        for w in (week, kind, FAR_HOLE, 0):
            sp -= 2
            uc.mem_write(SS * 16 + sp, w.to_bytes(2, "little"))
        for reg, v in ((X.UC_X86_REG_SS, SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_DS, DS), (X.UC_X86_REG_ES, DS),
                       (X.UC_X86_REG_CS, 0x6E8), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, v)
        uc.emu_start(0x6E8 * 16 + 0x0AD1, FAR_HOLE * 16, count=20_000_000)
        if self.unported:
            return "unported"
        rd = lambda seg, off, n: bytes(uc.mem_read(SEG[seg] * 16 + off, n))
        out = rd("state", 0, 16) + rd("recs", 0, NC * 62) + rd("cal", 0, NC * 174) + rd("dcc8", 0, 256) + rd("mgr", 0, 188)
        return "%d %d" % (self.seed, fnv(out))


_M = {}


def oracle(research_root, payloads):
    key = str(research_root)
    if key not in _M:
        _M[key] = Machine(research_root)
    res = []
    for p in payloads:
        _op, kind, week, hexed = p.split()
        res.append(_M[key].run(int(kind), int(week), bytes.fromhex(hexed)))
    return res
