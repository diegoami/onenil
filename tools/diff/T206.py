"""[designed: T206] A new game's staff table against the listing run as machine code (F183).

The oracle runs `01EF:3CB1` (with `3B5C`, and `24BC:04C0`) from archaeology's committed listing bytes under Unicorn; only the
generator `232A:076D` is a stub (the game's LCG, seeded by the payload).

  staff <hex of the blob>     blob: seed(2) club records(176 x 62) staff table(1001 x 4)
  answer: the seed and a 32-bit FNV-1a of the club records and the staff table afterwards
"""
import importlib.util
import random
from pathlib import Path

TASK = "T206"
RULE = "new_game"
# one comparison of the port flipped, for `diff_rules.py --mutate`: a club of kind 1 is no longer 32 lower
MUTATION = ("season/src/new_game.rs", "if kind == 1 { 0x20 } else { 0 }", "if kind == 2 { 0x20 } else { 0 }")

DS, SS = 0x2864, 0x9000
SEG = {"recs": 0x4000, "dcc8": 0x6000}
NEAR_HOLE = 0x3000
STAFF = 1001


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for _ in range(n):
        recs = bytearray()
        for _c in range(176):
            r = bytearray(rng.randrange(256) for _ in range(62))
            r[0x33] = rng.choice([rng.randrange(1, 177), rng.randrange(1, 177), 1, 176, 0, 255])
            recs += r
        staff = bytes(rng.randrange(256) for _ in range(4 * STAFF))
        blob = rng.randrange(65536).to_bytes(2, "little") + bytes(recs) + staff
        out.append("staff %s" % blob.hex())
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
        self.unicorn = unicorn
        self.X = __import__("unicorn.x86_const", fromlist=["x"])
        t = _t256(root)
        image = {}
        for seg, parts in ((0x1EF, ["seg_01EF_06.asm"]), (0x24BC, ["seg_24BC_01.asm"])):
            image.update(t.listing_bytes(seg, parts))
        uc = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_16)
        uc.mem_map(0, 0x100000)
        for a, b in image.items():
            uc.mem_write(a, bytes([b]))
        uc.mem_write(0x1EF * 16 + NEAR_HOLE, b"\xf4")
        self.rng_at = 0x232A * 16 + 0x076D
        uc.mem_write(self.rng_at, b"\xca\x02\x00")
        uc.hook_add(unicorn.UC_HOOK_CODE, self._hook, begin=self.rng_at, end=self.rng_at)
        self.uc = uc

    def _hook(self, uc, address, size, user):
        n = int.from_bytes(uc.mem_read(SS * 16 + uc.reg_read(self.X.UC_X86_REG_SP) + 4, 2), "little")
        self.seed = (self.seed * 0x7ABD + 0x1B0F) & 0xFFFF
        uc.reg_write(self.X.UC_X86_REG_AX, ((self.seed * n) >> 16) + 1)

    def run(self, b):
        uc, X = self.uc, self.X
        self.seed = int.from_bytes(b[0:2], "little")
        recs, dcc8 = b[2:2 + 176 * 62], b[2 + 176 * 62:]
        ds = DS * 16
        uc.mem_write(ds, bytes(0x10000))
        for ptr, seg in ((0xD7C2, "recs"), (0xDCC8, "dcc8")):
            uc.mem_write(ds + ptr, (0).to_bytes(2, "little") + SEG[seg].to_bytes(2, "little"))
        for seg, mem in (("recs", recs), ("dcc8", dcc8)):
            uc.mem_write(SEG[seg] * 16, bytes(mem).ljust(0x10000, b"\0"))
        uc.mem_write(SS * 16, bytes(0x10000))
        sp = 0xFFF0 - 2
        uc.mem_write(SS * 16 + sp, NEAR_HOLE.to_bytes(2, "little"))
        for reg, v in ((X.UC_X86_REG_SS, SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_DS, DS), (X.UC_X86_REG_ES, DS),
                       (X.UC_X86_REG_CS, 0x1EF), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, v)
        uc.emu_start(0x1EF * 16 + 0x3CB1, 0x1EF * 16 + NEAR_HOLE, count=60_000_000)
        out = bytes(uc.mem_read(SEG["recs"] * 16, 176 * 62)) + bytes(uc.mem_read(SEG["dcc8"] * 16, 4 * STAFF))
        return "%d %d" % (self.seed, fnv(out))


_M = {}


def oracle(research_root, payloads):
    key = str(research_root)
    if key not in _M:
        _M[key] = Machine(research_root)
    return [_M[key].run(bytes.fromhex(p.split()[1])) for p in payloads]
