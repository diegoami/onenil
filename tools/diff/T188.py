"""[designed: T188] The European knockout round (`06E8:1384`) against the listing run as machine code.

The oracle runs `06E8:1384` with `1081`, `102E`, `08A3`, `1B55:1ADA` (`17F9`, `1A8B`, `1A1C`, `19CD`), `3B99`, `4B1C`, `4A8F`, `34B1`,
`232A:01E3`, `24BC:0203/01C2` and the long multiply `26C9:0A2A` from archaeology's committed listing bytes under Unicorn. Only the generator `232A:076D`
(the game's LCG, seeded by the payload) and the draw screen `06E8:1B31` (text and a key) are stubbed.

  groups <hex of the order DS:DCAE (8) and the table rows [DS:DCB6] (8 x 12)>   -> the order after `01EF:41EC` (the group sort)
  round <kind> <week> <hex of the world blob>
  blob: seed(2) human1 human2 managers(1) game state(16)  list(176)  48 club records (62)  48 calendars (174)  48 score rows (58)
        64 staff entries (4)  the two managers' records (188)
  answer: the seed and a 32-bit FNV-1a of the game state's first 16 bytes, the records, calendars, staff entries and managers' records.
"""
import importlib.util
import random
from pathlib import Path
import traps  # the shared trap helper (tools/diff/traps.py)

TASK = "T188"
RULE = "week::european"
# one comparison of the port flipped, for `diff_rules.py --mutate`: equal away goals now advance (1B40 `jg` -> `jge`)
MUTATION = ("season/src/week/european.rs", "if self.score(club, away) & 0xF > self.score(club, home) >> 4 {", "if self.score(club, away) & 0xF >= self.score(club, home) >> 4 {")

DS, SS = 0x2864, 0x9000
SEG = {"recs": 0x4000, "cal": 0x5000, "score": 0x6000, "state": 0x7000, "dcc8": 0x8000, "mgr": 0xA000}
FAR_HOLE = 0xF000
NC = 48
ROUNDS = {20: (16, 10, 12), 27: (8, 20, 22), 39: (4, 27, 33), 48: (2, 39, 43)}   # n, first week, second week by the round's week


def _adv(cal, score, c, w1, w2):
    """The advance test, as the listing reads it, on the python world (club c, 1-based)."""
    def sc(club, w):
        return score[club][w - 1]
    gf = ((sc(c, w1) & 15) + (sc(c, w2) & 15)) & 255
    ga = ((sc(c, w1) >> 4) + (sc(c, w2) >> 4)) & 255
    if gf > ga:
        return True
    home = w1 if cal[c][w1 - 1][2] & 15 == 1 else w2
    away = w1 if cal[c][w1 - 1][2] & 15 == 0 else w2
    if gf == ga and (sc(c, away) & 15) > (sc(c, home) >> 4):
        return True
    return gf == ga and (sc(c, away) & 15) == (sc(c, home) >> 4) and cal[c][w2 - 1][2] >> 4 == 8


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset); `tools/test_diff_traps.py` checks them against the listing."""
    return [(FAR_HOLE, 0)]


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for i in range(n):
        kind, week = rng.choice([(6, 20), (7, 20), (7, 27), (7, 39), (7, 48), (8, 20), (8, 27), (8, 39), (8, 48)])
        size, w1, w2 = ROUNDS[week]
        clubs = rng.sample(range(1, NC + 1), 2 * size)
        cal = {c: [[0, 0, 0] for _ in range(58)] for c in range(1, NC + 1)}
        score = {c: [0] * 58 for c in range(1, NC + 1)}
        for c in range(1, NC + 1):                      # noise in the weeks nobody reads
            for w in rng.sample(range(1, 59), 6):
                if w not in (w1, w2, week, {20: 22, 27: 33, 39: 43, 48: 53}[week]):
                    cal[c][w - 1] = [rng.choice([0, 3, 4, 5]), rng.randrange(0, NC + 1), rng.randrange(256)]
        for t in range(size):
            a, b = clubs[2 * t], clubs[2 * t + 1]
            if rng.random() < 0.5:
                a, b = b, a
            x1, y1, x2, y2 = (rng.choice([0, 0, 1, 1, 2, 3]) for _ in range(4))
            tie = rng.random() < 0.35
            if tie:                                     # a level aggregate: a's goals x1 + y2 = y1 + x2
                y2 = y1 + x2 - x1
                if y2 < 0:
                    x2, y2 = x2 - y2, 0
            cal[a][w1 - 1] = [kind, b, 1 + rng.choice([0, 0x40])]
            cal[b][w1 - 1] = [kind, a, 0 + rng.choice([0, 0x40])]
            cal[b][w2 - 1] = [kind, a, 1 + rng.choice([0, 0x40])]
            cal[a][w2 - 1] = [kind, b, 0 + rng.choice([0, 0x40])]
            score[a][w1 - 1] = (x1 & 15) | ((y1 & 15) << 4)       # a scores x1, b scores y1 at a's home
            score[b][w1 - 1] = (y1 & 15) | ((x1 & 15) << 4)
            score[b][w2 - 1] = (x2 & 15) | ((y2 & 15) << 4)       # b hosts: b scores x2, a scores y2
            score[a][w2 - 1] = (y2 & 15) | ((x2 & 15) << 4)
            wa, wb = _adv(cal, score, a, w1, w2), _adv(cal, score, b, w1, w2)
            if not wa and not wb:                       # a full tie: the decider marks one club's second leg with 8
                loser = rng.choice([a, b])
                cal[loser][w2 - 1][2] = (cal[loser][w2 - 1][2] & 15) | 0x80
            elif wa and wb:                              # cannot happen through the rules; break it by the aggregate
                score[b][w1 - 1] = 0
                score[b][w2 - 1] = 0
                score[a][w1 - 1] = 0x11
                score[a][w2 - 1] = 0x11
        lst = [c for c in range(1, NC + 1)]
        rng.shuffle(lst)
        lst = lst + [0] * (176 - NC)
        humans = [rng.choice(clubs + [0]), rng.choice(clubs + [0])]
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
        state = bytearray(rng.randrange(256) for _ in range(16))
        blob = (rng.randrange(65536).to_bytes(2, "little") + bytes([humans[0], humans[1], rng.choice([0, 1, 2, 2])]) + bytes(state) + bytes(lst) +
                bytes(recs) + calb + scb + bytes(staff) + bytes(rng.randrange(256) for _ in range(188)))
        out.append("round %d %d %s" % (kind, week, blob.hex()))
        if i % 3 == 0:                                  # the group table: heavy ties on points, goal difference and goals for
            order = list(range(1, 9))
            rng.shuffle(order)
            rows = bytearray()
            for _ in range(8):
                gf = rng.choice([0, 3, 5, 5, 8, 12])
                ga = rng.choice([0, 3, 5, 5, 8, 12, 300]) if rng.random() < 0.9 else 65535 - rng.randrange(3)
                rows += bytes([6, rng.choice([0, 3, 4, 6, 6, 9]), 0, 0, 0, 0, 0, 0]) + gf.to_bytes(2, "little") + ga.to_bytes(2, "little")
            out.append("groups %s" % (bytes(order) + bytes(rows)).hex())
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
        for seg, parts in ((0x1EF, ["seg_01EF_06.asm"]), (0x6E8, ["seg_06E8_01.asm", "seg_06E8_02.asm"]),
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
        uc.hook_add(unicorn.UC_HOOK_CODE, self._hook, begin=self.rng_at, end=self.rng_at)
        uc.hook_add(unicorn.UC_HOOK_CODE, self._hook, begin=self.screen, end=self.screen)
        self.uc = uc

    def _hook(self, uc, address, size, user):
        X = self.X
        if address == self.rng_at:
            n = int.from_bytes(uc.mem_read(SS * 16 + uc.reg_read(X.UC_X86_REG_SP) + 4, 2), "little")
            self.seed = (self.seed * 0x7ABD + 0x1B0F) & 0xFFFF
            uc.reg_write(X.UC_X86_REG_AX, ((self.seed * n) >> 16) + 1)
        else:                                          # 06E8:1B31 called with `push cs`: `retf 4`
            sp = uc.reg_read(X.UC_X86_REG_SP)
            ip = int.from_bytes(uc.mem_read(SS * 16 + sp, 2), "little")
            cs = int.from_bytes(uc.mem_read(SS * 16 + sp + 2, 2), "little")
            uc.reg_write(X.UC_X86_REG_SP, sp + 4 + 4)
            uc.reg_write(X.UC_X86_REG_CS, cs)
            uc.reg_write(X.UC_X86_REG_IP, ip)

    def groups(self, b):
        uc, X = self.uc, self.X
        ds = DS * 16
        uc.mem_write(ds, bytes(0x10000))
        uc.mem_write(ds + 0xDCAE, bytes(b[:8]))
        uc.mem_write(ds + 0xDCB6, (0).to_bytes(2, "little") + SEG["state"].to_bytes(2, "little"))
        uc.mem_write(SEG["state"] * 16, bytes(b[8:104]).ljust(0x10000, b"\0"))
        uc.mem_write(SS * 16, bytes(0x10000))
        hole = 0x1EF * 16 + 0x7000
        uc.mem_write(hole, b"\xf4")
        sp = 0xFFF0 - 2
        uc.mem_write(SS * 16 + sp, (0x7000).to_bytes(2, "little"))
        for reg, v in ((X.UC_X86_REG_SS, SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_DS, DS), (X.UC_X86_REG_ES, DS),
                       (X.UC_X86_REG_CS, 0x1EF), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, v)
        uc.emu_start(0x1EF * 16 + 0x41EC, hole, count=2_000_000)
        return " ".join(str(x) for x in uc.mem_read(ds + 0xDCAE, 8))

    def run(self, kind, week, b):
        uc, X = self.uc, self.X
        self.seed = int.from_bytes(b[0:2], "little")
        h1, h2, mgrs = b[2], b[3], b[4]
        state = b[5:21]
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
        for ptr, seg in ((0xD7C2, "recs"), (0xD7CA, "cal"), (0xD7CE, "score"), (0xD7D2, "state"), (0xDCC8, "dcc8"), (0xDCC4, "mgr")):
            uc.mem_write(ds + ptr, (0).to_bytes(2, "little") + SEG[seg].to_bytes(2, "little"))
        st = bytearray(0x10000)
        st[:16] = state
        st[3] = mgrs
        for seg, mem in (("recs", recs), ("cal", cal), ("score", score), ("state", st), ("dcc8", dcc8), ("mgr", mgr)):
            uc.mem_write(SEG[seg] * 16, bytes(mem).ljust(0x10000, b"\0"))
        uc.mem_write(SS * 16, bytes(0x10000))
        sp = 0xFFF0
        for w in (week, kind, FAR_HOLE, 0):
            sp -= 2
            uc.mem_write(SS * 16 + sp, w.to_bytes(2, "little"))
        for reg, v in ((X.UC_X86_REG_SS, SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_DS, DS), (X.UC_X86_REG_ES, DS),
                       (X.UC_X86_REG_CS, 0x6E8), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, v)
        uc.emu_start(0x6E8 * 16 + 0x1384, FAR_HOLE * 16, count=20_000_000)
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
        parts = p.split()
        if parts[0] == "groups":
            res.append(_M[key].groups(bytes.fromhex(parts[1])))
            continue
        _op, kind, week, hexed = parts
        res.append(_M[key].run(int(kind), int(week), bytes.fromhex(hexed)))
    return res
