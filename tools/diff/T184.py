"""[designed: T184] The league week's random events `0AB9:9840` against the listing run as machine code (F199, F317).

The oracle runs `0AB9:9840` (with `973E`, `9804`, `97E6`), `1B55:0E7A`, `1998:1B99`, `1998:12BE`, `1998:1394`, `1B55:4E0C` and `232A:00D5` from
archaeology's committed listing bytes under Unicorn; only the generator `232A:076D` is a stub (the game's LCG, seeded by the payload).

  events <hex of the blob>   blob: seed(2) week(1) human1 human2  list(176)  per club byte +0x3A and eleven squad words (23 bytes) (176)
                             opponent byte of the week's calendar entry per club (176)  per id age, p8[3], p8[5], p15[0xB] (3520 x 4)
  answer: the seed and a 32-bit FNV-1a of the 15-byte player records afterwards
"""
import importlib.util
import random
from pathlib import Path

TASK = "T184"
RULE = "week::league_tail"
# one comparison of the port flipped, for `diff_rules.py --mutate`: a sending-off sets bit 5 instead of bit 6 (n = 6 -> 5)
MUTATION = ("season/src/week/league_tail.rs", "card(world, rng, level, 6)?;", "card(world, rng, level, 5)?;")

DS, SS = 0x2864, 0x9000
SEG = {"recs": 0x4000, "p8": 0x5000, "p15": 0x6000, "cal": 0x7000, "state": 0xA000}
NEAR_HOLE = 0x3000
SEED_AT = 0xE000
IDS = 3520
TABLES = ((0x0BE0, 0x0C00),)


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for _ in range(n):
        week = rng.randrange(1, 59)
        humans = rng.sample(range(1, 177), 2)
        if rng.random() < 0.2:
            humans[1] = 0
        perm = list(range(1, 177))
        rng.shuffle(perm)
        blob = bytearray(rng.randrange(65536).to_bytes(2, "little"))
        blob += bytes([week, humans[0], humans[1]]) + bytes(perm)
        for c in range(1, 177):
            blob.append(rng.choice([0, 0, 1, 0x3A]))
            for k in range(1, 12):
                blob += (20 * (c - 1) + k if rng.random() < 0.93 else 0).to_bytes(2, "little")
        for _c in range(176):
            blob.append(rng.choice([0, rng.randrange(1, 177), rng.randrange(1, 177), humans[0], humans[1]]))
        for _i in range(IDS):
            blob += bytes([rng.choice([0, 14, rng.randrange(16, 40), rng.randrange(16, 40), 255]), rng.randrange(256), rng.randrange(256),
                           rng.choice([0, 0, 0x10, 0x20, 0x04, 0x80, 0x30, rng.randrange(256)])])
        out.append("events %s" % bytes(blob).hex())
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
        for seg, parts in ((0xAB9, ["seg_0AB9_15.asm"]), (0x1998, ["seg_1998_02.asm", "seg_1998_03.asm"]),
                           (0x1B55, ["seg_1B55_02.asm", "seg_1B55_08.asm"]), (0x232A, ["seg_232A_01.asm"]),
                           (0x24BC, ["seg_24BC_01.asm", "seg_24BC_02.asm", "seg_24BC_03.asm", "seg_24BC_04.asm"])):
            image.update(t.listing_bytes(seg, parts))
        self.data = {lo: bytes(t.data_bytes(lo, hi)) for lo, hi in TABLES}
        uc = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_16)
        uc.mem_map(0, 0x100000)
        for a, b in image.items():
            uc.mem_write(a, bytes([b]))
        uc.mem_write(0xAB9 * 16 + NEAR_HOLE, b"\xf4")
        self.rng_at = 0x232A * 16 + 0x076D
        uc.mem_write(self.rng_at, b"\xca\x02\x00")
        uc.hook_add(unicorn.UC_HOOK_CODE, self._hook, begin=self.rng_at, end=self.rng_at)
        self.uc = uc

    def _hook(self, uc, address, size, user):
        n = int.from_bytes(uc.mem_read(SS * 16 + uc.reg_read(self.X.UC_X86_REG_SP) + 4, 2), "little")
        seed = int.from_bytes(uc.mem_read(DS * 16 + SEED_AT, 2), "little")
        seed = (seed * 0x7ABD + 0x1B0F) & 0xFFFF
        uc.mem_write(DS * 16 + SEED_AT, seed.to_bytes(2, "little"))
        uc.reg_write(self.X.UC_X86_REG_AX, ((seed * n) >> 16) + 1)

    def run(self, b):
        uc, X = self.uc, self.X
        ds = DS * 16
        week, h1, h2 = b[2], b[3], b[4]
        uc.mem_write(ds, bytes(0x10000))
        for lo, data in self.data.items():
            uc.mem_write(ds + lo, data)
        uc.mem_write(ds + 0xD7D6, bytes(b[5:181]))
        uc.mem_write(ds + 0xDCBA, bytes([h1, h2]))
        recs, cal = bytearray(176 * 62), bytearray(0x10000)
        at = 181
        for c in range(176):
            recs[62 * c + 0x3A] = b[at]
            recs[62 * c:62 * c + 22] = b[at + 1:at + 23]
            recs[62 * c + 0x3A] = b[at]
            at += 23
        for c in range(176):
            cal[174 * c + 3 * (week - 1) + 1] = b[at + c]
        at += 176
        p8, p15 = bytearray(8 * (IDS + 1)), bytearray(15 * (IDS + 1))
        for i in range(IDS):
            r = at + 4 * i
            p8[8 * (i + 1) + 1], p8[8 * (i + 1) + 3], p8[8 * (i + 1) + 5], p15[15 * (i + 1) + 0xB] = b[r:r + 4]
        state = bytearray(0x10000)
        state[0] = week
        for ptr, seg in ((0xD7C2, "recs"), (0xD7BA, "p8"), (0xD7BE, "p15"), (0xD7CA, "cal"), (0xD7D2, "state")):
            uc.mem_write(ds + ptr, (0).to_bytes(2, "little") + SEG[seg].to_bytes(2, "little"))
        uc.mem_write(ds + SEED_AT, b[0:2])
        for seg, mem in (("recs", recs), ("p8", p8), ("p15", p15), ("cal", cal), ("state", state)):
            uc.mem_write(SEG[seg] * 16, bytes(mem).ljust(0x10000, b"\0"))
        uc.mem_write(SS * 16, bytes(0x10000))
        sp = 0xFFF0 - 2
        uc.mem_write(SS * 16 + sp, NEAR_HOLE.to_bytes(2, "little"))
        for reg, v in ((X.UC_X86_REG_SS, SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_DS, DS), (X.UC_X86_REG_ES, DS),
                       (X.UC_X86_REG_CS, 0xAB9), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, v)
        uc.emu_start(0xAB9 * 16 + 0x9840, 0xAB9 * 16 + NEAR_HOLE, count=60_000_000)
        out = bytes(uc.mem_read(SEG["p15"] * 16, 15 * (IDS + 1)))
        seed = int.from_bytes(uc.mem_read(ds + SEED_AT, 2), "little")
        return "%d %d" % (seed, fnv(out))


_M = {}


def oracle(research_root, payloads):
    key = str(research_root)
    if key not in _M:
        _M[key] = Machine(research_root)
    return [_M[key].run(bytes.fromhex(p.split()[1])) for p in payloads]
