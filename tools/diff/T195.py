"""[designed: T195] The season end's clubs against the listing run as machine code.

The oracle runs, from archaeology's committed listing bytes under Unicorn, `01EF:25FD` (with `22CE`, `21F0`, `25BC`, `1B55:0000`, `1B8E`,
`26C9:0E1F`), `06E8:2B01` (`1C86`, `1C24`, `1BB4`, `1BEE`, `2836`, `27AA`, `2A76`, `28E5`, `2956`, `29E7`), `01EF:2142` (`1EAA`; only the
screens `1FF2` are stubbed), `232F`, `1B55:2A7C`, `24E4` (`23B9`, `24BC:0203`, `04C0`) and `2B18`. Only the generator `232A:076D` is a stub.

  <op> <hex of the world blob>   op: rank reorder levels blend step staff links
  blob: seed(2) country(1) season(1) human1 human2  finalists(6)  list(176)  club country bytes(176)  club records(176 x 62)
        D936(176) D9E6(176)  staff DCC8(64 x 4) DCD4(64) DCCC(64 x 11) DCD0(64)
  answer: the seed and a 32-bit FNV-1a of the list, the club records, the game state's first 0x30 bytes, D936, D9E6 and the staff tables.
"""
import importlib.util
import random
from pathlib import Path
import traps  # the shared trap helper (tools/diff/traps.py)

TASK = "T195"
RULE = "season_end::clubs"
# one comparison of the port flipped, for `diff_rules.py --mutate`: the reorder's promotion swap moves the entry the other way
MUTATION = ("season/src/season_end/clubs.rs", "self.tables.moves[usize::from(e == p8)]", "self.tables.moves[usize::from(e != p8)]")

DS, SS = 0x2864, 0x9000
SEG = {"recs": 0x4000, "state": 0x5000, "ctry": 0x6000, "dcc8": 0x7000, "dcd4": 0x8000, "dccc": 0xA000, "dcd0": 0xB000}
K = 64
FAR_HOLE = 0xF000
OPS = ["rank", "reorder", "levels", "blend", "step", "staff", "links"]


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset); `tools/test_diff_traps.py` checks them against the listing."""
    return [(0x01EF, traps.near(root, 0x01EF)), (FAR_HOLE, 0)]


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for i in range(n):
        op = OPS[i % len(OPS)]
        home = 9
        perm = list(range(1, 177))
        rng.shuffle(perm)
        if op == "reorder" and rng.random() < 0.5:        # a list in the league's own order: levels follow the positions
            perm = sorted(perm)
        share = rng.choice([0.2, 0.55, 0.75]) if op != "reorder" else rng.choice([0.65, 0.75, 0.9])    # 28E5 needs 64 home clubs outside the top 16
        ctry = []
        per = {}
        for c in range(176):
            if rng.random() < share:
                ctry.append(home)
            else:
                g = rng.choice(list(range(1, 9)) + list(range(10, 31)) + [40])
                while per.get(g, 0) >= 20:
                    g = rng.choice(list(range(1, 9)) + list(range(10, 31)))
                per[g] = per.get(g, 0) + 1
                ctry.append(g)
        if op == "reorder":                      # 28E5 ends only when positions 17-80 are all of the home country: keep at most 14 foreign clubs in 17-96
            home_clubs = [c for c in range(1, 177) if ctry[c - 1] == home]
            foreign = [c for c in range(1, 177) if ctry[c - 1] != home]
            rng.shuffle(home_clubs)
            rng.shuffle(foreign)
            f = rng.randrange(0, 15)
            window = home_clubs[16:16 + 80 - f] + foreign[:f]
            rng.shuffle(window)
            rest = home_clubs[16 + 80 - f:] + foreign[f:]
            rng.shuffle(rest)
            perm = home_clubs[:16] + window + rest
        humans = rng.sample(range(1, 177), 2)
        if rng.random() < 0.2:
            humans[1] = 0
        recs = bytearray()
        position = {c: p for p, c in enumerate(perm, 1)}
        for c in range(1, 177):
            r = bytearray(rng.randrange(256) for _ in range(62))
            p = position[c]
            level = 0 if p <= 16 else 1 if p <= 32 else 2 if p <= 48 else 3 if p <= 64 else 4 if p <= 80 else 5 if p <= 96 else 6
            if op in ("levels", "reorder") and rng.random() < 0.6:
                r[0x37] = level
            else:
                r[0x37] = rng.choice([0, 0, 1, 2, 3, 4, 5, 6])
            r[0x33] = rng.randrange(1, 177)
            r[0x34] = rng.choice([0, rng.randrange(256), rng.randrange(256), 255, 200])
            for off in (0x28, 0x2A, 0x30):
                r[off] = rng.choice([0, rng.randrange(1, K)])
                r[off + 1] = 0
            recs += r
        ent = [0] * 6
        if op == "reorder":
            for k in range(6):
                if rng.random() < 0.7:
                    ent[k] = rng.choice([perm[rng.randrange(0, 16)], perm[rng.randrange(0, 176)], perm[rng.randrange(16, 100)]])
        staff = bytearray(rng.randrange(256) for _ in range(K * 4))
        for k in range(K):
            staff[4 * k + 2] = rng.choice([rng.randrange(256), rng.randrange(40, 120)])
        blob = (rng.randrange(65536).to_bytes(2, "little") + bytes([home, rng.choice([2, 2, 3, 7]) if op != "rank" else rng.choice([1, 2, 3]),
                humans[0], humans[1]]) + bytes(ent) + bytes(perm) + bytes(ctry) + bytes(recs) +
                bytes(rng.randrange(256) for _ in range(176)) + bytes(rng.randrange(256) for _ in range(176)) +
                bytes(staff) + bytes(rng.randrange(256) for _ in range(K)) + bytes(rng.randrange(256) for _ in range(K * 11)) +
                bytes(rng.randrange(256) for _ in range(K)))
        out.append("%s %s" % (op, blob.hex()))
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
        for seg, parts in ((0x1EF, ["seg_01EF_03.asm", "seg_01EF_04.asm"]), (0x6E8, ["seg_06E8_03.asm", "seg_06E8_04.asm"]),
                           (0x1B55, ["seg_1B55_01.asm", "seg_1B55_02.asm", "seg_1B55_03.asm", "seg_1B55_04.asm"]), (0x232A, ["seg_232A_01.asm"]),
                           (0x24BC, ["seg_24BC_01.asm"]), (0x26C9, ["seg_26C9_02.asm"])):
            image.update(t.listing_bytes(seg, parts))
        self.data = {lo: bytes(t.data_bytes(lo, hi)) for lo, hi in ((0x200, 0x380), (0xE60, 0xEA0), (0x1080, 0x1090))}
        uc = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_16)
        uc.mem_map(0, 0x100000)
        for a, b in image.items():
            uc.mem_write(a, bytes([b]))
        uc.mem_write(FAR_HOLE * 16, b"\xf4")
        self.near_hole = traps.near(root, 0x01EF)
        uc.mem_write(0x1EF * 16 + self.near_hole, b"\xf4")
        self.rng_at = 0x232A * 16 + 0x076D
        uc.mem_write(self.rng_at, b"\xca\x02\x00")
        self.screens = 0x1EF * 16 + 0x1FF2
        uc.hook_add(unicorn.UC_HOOK_CODE, self._hook, begin=self.rng_at, end=self.rng_at)
        uc.hook_add(unicorn.UC_HOOK_CODE, self._hook, begin=self.screens, end=self.screens)
        self.uc = uc

    def _hook(self, uc, address, size, user):
        X = self.X
        if address == self.rng_at:
            n = int.from_bytes(uc.mem_read(SS * 16 + uc.reg_read(X.UC_X86_REG_SP) + 4, 2), "little")
            self.seed = (self.seed * 0x7ABD + 0x1B0F) & 0xFFFF
            uc.reg_write(X.UC_X86_REG_AX, ((self.seed * n) >> 16) + 1)
        elif address == self.screens:                  # 01EF:1FF2: the movement screens, `ret 0xA`
            sp = uc.reg_read(X.UC_X86_REG_SP)
            ret = int.from_bytes(uc.mem_read(SS * 16 + sp, 2), "little")
            uc.reg_write(X.UC_X86_REG_SP, sp + 2 + 0xA)
            uc.reg_write(X.UC_X86_REG_IP, ret)

    def run(self, op, b):
        uc, X = self.uc, self.X
        self.seed = int.from_bytes(b[0:2], "little")
        country, season, h1, h2 = b[2], b[3], b[4], b[5]
        fin, at = b[6:12], 12
        lst = b[at:at + 176]; at += 176
        ctry = b[at:at + 176]; at += 176
        recs = b[at:at + 176 * 62]; at += 176 * 62
        d936 = b[at:at + 176]; at += 176
        d9e6 = b[at:at + 176]; at += 176
        dcc8 = b[at:at + 4 * K]; at += 4 * K
        dcd4 = b[at:at + K]; at += K
        dccc = b[at:at + 11 * K]; at += 11 * K
        dcd0 = b[at:at + K]
        ds = DS * 16
        uc.mem_write(ds, bytes(0x10000))
        for lo, data in self.data.items():
            uc.mem_write(ds + lo, data)
        uc.mem_write(ds + 0xD7D6, bytes(lst))
        uc.mem_write(ds + 0xDCBA, bytes([h1, h2]))
        uc.mem_write(ds + 0xDCD8, bytes([country]))
        uc.mem_write(ds + 0xD936, bytes(d936))
        uc.mem_write(ds + 0xD9E6, bytes(d9e6))
        for ptr, seg in ((0xD7C2, "recs"), (0xD7D2, "state"), (0xD7B6, "ctry"), (0xDCC8, "dcc8"), (0xDCD4, "dcd4"), (0xDCCC, "dccc"),
                         (0xDCD0, "dcd0")):
            uc.mem_write(ds + ptr, (0).to_bytes(2, "little") + SEG[seg].to_bytes(2, "little"))
        state = bytearray(0x10000)
        state[1] = season
        state[9:15] = fin
        mems = {"recs": recs, "state": state, "ctry": ctry, "dcc8": dcc8, "dcd4": dcd4, "dccc": dccc, "dcd0": dcd0}
        for seg, mem in mems.items():
            uc.mem_write(SEG[seg] * 16, bytes(mem).ljust(0x10000, b"\0"))
        uc.mem_write(SS * 16, bytes(0x10000))
        near = {"rank": 0x25FD, "blend": 0x232F, "staff": 0x24E4, "links": 0x2B18}
        sp = 0xFFF0
        if op in near:
            words, cs, ip, stop = [self.near_hole], 0x1EF, near[op], 0x1EF * 16 + self.near_hole
        else:                                           # far: 06E8:2B01, 01EF:2142 and 1B55:2A7C (the return offset on top, then the segment)
            words, (cs, ip), stop = [FAR_HOLE, 0], {"reorder": (0x6E8, 0x2B01), "levels": (0x1EF, 0x2142), "step": (0x1B55, 0x2A7C)}[op], FAR_HOLE * 16
        for w in words:
            sp -= 2
            uc.mem_write(SS * 16 + sp, w.to_bytes(2, "little"))
        for reg, v in ((X.UC_X86_REG_SS, SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_DS, DS), (X.UC_X86_REG_ES, DS),
                       (X.UC_X86_REG_CS, cs), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, v)
        uc.emu_start(cs * 16 + ip, stop, count=60_000_000)
        rd = lambda seg, off, n: bytes(uc.mem_read(SEG[seg] * 16 + off, n))
        out = bytes(uc.mem_read(ds + 0xD7D6, 176)) + rd("recs", 0, 176 * 62) + rd("state", 0, 0x30)
        out += bytes(uc.mem_read(ds + 0xD936, 176)) + bytes(uc.mem_read(ds + 0xD9E6, 176))
        out += rd("dcc8", 0, 4 * K) + rd("dcd4", 0, K) + rd("dccc", 0, 11 * K) + rd("dcd0", 0, K)
        return "%d %d" % (self.seed, fnv(out))


_M = {}


def oracle(research_root, payloads):
    key = str(research_root)
    if key not in _M:
        _M[key] = Machine(research_root)
    res = []
    for p in payloads:
        op, hexed = p.split()
        res.append(_M[key].run(op, bytes.fromhex(hexed)))
    return res
