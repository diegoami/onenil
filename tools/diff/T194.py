"""[designed: T194] The season end's ageing pass of one list (`06E8:3123`) against the listing run as machine code.

The oracle runs `06E8:3123` with its helpers `1B55:54A6`, `5284`, `6170` (`5B7E`, `5E5C`, `535B`, `5C2F`, `6557`, `6507`, `53FB`, `4E0C`),
`678A`, `67BD`, `24BC:0222/04C0/04FA` and `232A:00D5/00F8` from archaeology's committed listing bytes under Unicorn. Only the generator `232A:076D`
(the game's LCG, seeded by the payload) and the notice screen `06E8:2FB1` (a screen with no state; `ret 0xA`) are stubbed; the yes/no prompt
`06E8:3082` of the contract decision `30CB` answers N (the key the week oracles press), so `30CB` releases the player through `67BD`.

  pass seed human club  rank b1 b2 b3 (x4 clubs)  20 squad words  80 x (8 + 15 record bytes)
        -> the 20 squad words, the stray byte (`[recs - 12]`), the seed, a 32-bit FNV-1a of the two player records, the initials and the club records
"""
import importlib.util
import random
from pathlib import Path
import traps  # the shared trap helper (tools/diff/traps.py)

TASK = "T194"
RULE = "season_end::players"
# one comparison of the port flipped, for `diff_rules.py --mutate`: a player whose age reaches r + 6 stays instead of retiring (31B5-31CA)
MUTATION = ("season/src/season_end/players.rs", "if i32::from(age) < i32::from(r) + 6 {", "if i32::from(age) <= i32::from(r) + 6 {")

DS, SS = 0x2864, 0x9000
SEG = {"p8": 0x4000, "p15": 0x5000, "recs": 0x6000, "init": 0x7000}
CALLER_BP = 0x8000


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset); `tools/test_diff_traps.py` checks them against the listing."""
    return [(0x06E8, traps.near(root, 0x06E8))]


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for _ in range(n):
        human = rng.choice([0, 0, 1])
        club = rng.randrange(1, 5)
        clubs = []
        for _c in range(4):
            clubs += [rng.randrange(256)] + [rng.randrange(1, 5) for _ in range(3)]
        full = rng.random() < 0.15               # every id of the four blocks taken: 5B7E's random fallback
        recs = []
        ids = []
        for i in range(1, 81):
            kind = rng.random()
            if kind < (0.0 if full else 0.3):
                recs.append([0] * 23)            # a free id
                continue
            r = rng.randrange(22, 38)
            age = max(0, r + rng.choice([-9, -6, -3, 0, 1, 2, 3, 4, 4, 5, 5, 5, 6, 6, 7, 8]))
            pos = rng.randrange(0, 14)
            p8 = [rng.randrange(1, 5), age, r, rng.randrange(256), rng.randrange(256), rng.randrange(16), pos, rng.choice([pos, rng.randrange(14)])]
            p15 = [rng.randrange(256) for _ in range(15)]
            p15[0xD] = rng.choice([0, 0, 2, 1] if human else [0, 1, 2])
            recs.append(p8 + p15)
        pool = [i for i in range(1, 81) if recs[i - 1][0]]
        words = [rng.choice(pool + [0]) if pool else 0 for _ in range(20)]
        words = list(dict.fromkeys(words)) if rng.random() < 0.5 else words
        words = (words + [0] * 20)[:20]
        flat = [x for r in recs for x in r]
        out.append("pass %d %d %d %s %s %s" % (rng.randrange(65536), human, club, " ".join(map(str, clubs)),
                                              " ".join(map(str, words)), " ".join(map(str, flat))))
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
        for seg, parts in ((0x6E8, ["seg_06E8_05.asm"]), (0x1B55, ["seg_1B55_08.asm", "seg_1B55_09.asm", "seg_1B55_10.asm"]),
                           (0x232A, ["seg_232A_01.asm"]), (0x24BC, ["seg_24BC_01.asm"])):
            image.update(t.listing_bytes(seg, parts))
        self.data = t.data_bytes(0x1200, 0x1330)
        uc = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_16)
        uc.mem_map(0, 0x100000)
        for a, b in image.items():
            uc.mem_write(a, bytes([b]))
        self.ret = traps.near(root, 0x6E8)   # a near return into 06E8 where nothing is listed
        self.hole = 0x6E8 * 16 + self.ret
        uc.mem_write(self.hole, b"\xf4")
        rng_at = 0x232A * 16 + 0x076D
        uc.mem_write(rng_at, b"\xca\x02\x00")
        uc.hook_add(unicorn.UC_HOOK_CODE, self._hook, begin=0, end=0xFFFFF)
        self.uc = uc
        self.rng_at, self.screen_at, self.prompt_at = rng_at, 0x6E8 * 16 + 0x2FB1, 0x6E8 * 16 + 0x3082

    def _hook(self, uc, address, size, user):
        X = self.X
        if address == self.rng_at:
            n = int.from_bytes(uc.mem_read(SS * 16 + uc.reg_read(X.UC_X86_REG_SP) + 4, 2), "little")
            self.seed = (self.seed * 0x7ABD + 0x1B0F) & 0xFFFF
            uc.reg_write(X.UC_X86_REG_AX, ((self.seed * n) >> 16) + 1)
        elif address == self.screen_at:                # 06E8:2FB1: a screen, `ret 0xA`
            sp = uc.reg_read(X.UC_X86_REG_SP)
            ret = int.from_bytes(uc.mem_read(SS * 16 + sp, 2), "little")
            uc.reg_write(X.UC_X86_REG_SP, sp + 2 + 0xA)
            uc.reg_write(X.UC_X86_REG_IP, ret)
        elif address == self.prompt_at:                # 06E8:3082: N, `retf 0xA` (near-called after `push cs`)
            sp = uc.reg_read(X.UC_X86_REG_SP)
            ret = int.from_bytes(uc.mem_read(SS * 16 + sp, 2), "little")
            uc.reg_write(X.UC_X86_REG_SP, sp + 4 + 0xA)
            uc.reg_write(X.UC_X86_REG_IP, ret)
            uc.reg_write(X.UC_X86_REG_AX, 0)

    def run(self, v):
        uc, X = self.uc, self.X
        seed, human, club = v[:3]
        clubs, words, flat = v[3:19], v[19:39], v[39:]
        self.seed = seed
        ds = DS * 16
        uc.mem_write(ds, bytes(0x10000))
        uc.mem_write(ds + 0x1200, bytes(self.data))
        for ptr, seg in ((0xD7BA, "p8"), (0xD7BE, "p15"), (0xD7C2, "recs"), (0xD7AA, "init")):
            uc.mem_write(ds + ptr, (0).to_bytes(2, "little") + SEG[seg].to_bytes(2, "little"))
        p8, p15, recs = bytearray(0x10000), bytearray(0x10000), bytearray(0x10000)
        for i in range(80):
            rec = flat[23 * i:23 * i + 23]
            p8[8 * (i + 1):8 * (i + 1) + 8] = bytes(rec[:8])
            p15[15 * (i + 1):15 * (i + 1) + 15] = bytes(rec[8:])
        for c in range(4):
            recs[62 * c + 0x33] = clubs[4 * c]
            for j in range(3):
                recs[62 * c + 0x3B + j] = clubs[4 * c + 1 + j]
        for k in range(20):
            recs[62 * (club - 1) + 2 * k:62 * (club - 1) + 2 * k + 2] = words[k].to_bytes(2, "little")
        for seg, mem in (("p8", p8), ("p15", p15), ("recs", recs), ("init", bytearray(0x10000))):
            uc.mem_write(SEG[seg] * 16, bytes(mem))
        uc.mem_write(SS * 16, bytes(0x10000))
        uc.mem_write(SS * 16 + CALLER_BP - 3, bytes([human]))
        sp = 0xFFF0
        for w in (SEG["recs"], 62 * (club - 1), CALLER_BP, self.ret):
            sp -= 2
            uc.mem_write(SS * 16 + sp, (w & 0xFFFF).to_bytes(2, "little"))
        for reg, val in ((X.UC_X86_REG_SS, SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_DS, DS), (X.UC_X86_REG_ES, DS),
                         (X.UC_X86_REG_CS, 0x6E8), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, val)
        uc.emu_start(0x6E8 * 16 + 0x3123, self.hole, count=20_000_000)
        mem = lambda seg, off, n: bytes(uc.mem_read(SEG[seg] * 16 + off, n))
        r = mem("recs", 0, 176 * 62)
        out = [int.from_bytes(r[62 * (club - 1) + 2 * k:62 * (club - 1) + 2 * k + 2], "little") for k in range(20)]
        out.append(mem("recs", 0xFFF4, 1)[0])
        out.append(self.seed)
        out.append(fnv(mem("p8", 0, 3921 * 8) + mem("p15", 0, 3921 * 15) + mem("init", 0, 3921) + r))
        return " ".join(map(str, out))


_M = {}


def oracle(research_root, payloads):
    key = str(research_root)
    if key not in _M:
        _M[key] = Machine(research_root)
    return [_M[key].run([int(x) for x in p.split()[1:]]) for p in payloads]
