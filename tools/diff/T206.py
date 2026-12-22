"""[designed: T206] A new game's staff table against the listing run as machine code (F183).

The oracle runs `01EF:3CB1` (with `3B5C`, and `24BC:04C0`) from archaeology's committed listing bytes under Unicorn; only the
generator `232A:076D` is a stub (the game's LCG, seeded by the payload).

  staff <hex of the blob>     blob: seed(2) club records(176 x 62) staff table(1001 x 4)
  answer: the seed and a 32-bit FNV-1a of the club records and the staff table afterwards
  players <hex of the blob>   `1B55:6284` with `56E7`, `5516`, `535B`, `5284`, `53FB`, `54A6`, `6557`, `6507`, `24BC:0CDC`, `0D1C`, `0D3F`,
                              `232A:00D5`; blob: seed(2) per club level, rank, formation byte (176 x 3), per id age and base rating (3520 x 2)
  answer: the seed and a 32-bit FNV-1a of the club records, the 8-byte and the 15-byte player records afterwards
"""
import importlib.util
import random
from pathlib import Path
import traps  # the shared trap helper (tools/diff/traps.py)

TASK = "T206"
RULE = "new_game"
# one comparison of the port flipped, for `diff_rules.py --mutate`: a club of kind 1 is no longer 32 lower
MUTATION = ("season/src/new_game.rs", "if kind == 1 { 0x20 } else { 0 }", "if kind == 2 { 0x20 } else { 0 }")

DS, SS = 0x2864, 0x9000
SEG = {"recs": 0x4000, "dcc8": 0x6000, "p8": 0x7000, "p15": 0x8000}
FAR_HOLE = 0xF000
SEED_AT = 0xE000          # the seed word the pointer DS:DE84 names
IDS = 3520
TABLES = ((0x0D80, 0x0DA8), (0x12C0, 0x12E8), (0x1310, 0x1320), (0x9400, 0x95D0), (0xA260, 0xA270))
STAFF = 1001


def players_state(rng):
    blob = bytearray(rng.randrange(65536).to_bytes(2, "little"))
    for _c in range(176):
        blob += bytes([rng.choice([0, 1, 2, 3, 4, 5, 6, rng.randrange(7)]), rng.randrange(1, 177), rng.randrange(1, 27)])
    for _i in range(IDS):
        age = rng.choice([0, 0, rng.randrange(16, 40), rng.randrange(16, 40), rng.randrange(1, 255)])
        blob += bytes([age, rng.randrange(1, 256)])
    return "players %s" % bytes(blob).hex()


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset); `tools/test_diff_traps.py` checks them against the listing."""
    return [(0x01EF, traps.near(root, 0x01EF)), (FAR_HOLE, 0)]


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for i in range(n):
        if i % 4 == 3:
            out.append(players_state(rng))
            continue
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
        for seg, parts in ((0x1EF, ["seg_01EF_06.asm"]), (0x24BC, ["seg_24BC_01.asm", "seg_24BC_02.asm"]),
                           (0x1B55, ["seg_1B55_08.asm", "seg_1B55_09.asm", "seg_1B55_10.asm"]), (0x232A, ["seg_232A_01.asm"])):
            image.update(t.listing_bytes(seg, parts))
        self.data = {lo: bytes(t.data_bytes(lo, hi)) for lo, hi in TABLES}
        uc = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_16)
        uc.mem_map(0, 0x100000)
        for a, b in image.items():
            uc.mem_write(a, bytes([b]))
        self.near_hole = traps.near(root, 0x01EF)
        uc.mem_write(0x1EF * 16 + self.near_hole, b"\xf4")
        uc.mem_write(FAR_HOLE * 16, b"\xf4")
        self.rng_at = 0x232A * 16 + 0x076D
        uc.mem_write(self.rng_at, b"\xca\x02\x00")
        uc.hook_add(unicorn.UC_HOOK_CODE, self._hook, begin=self.rng_at, end=self.rng_at)
        self.uc = uc

    def _hook(self, uc, address, size, user):
        n = int.from_bytes(uc.mem_read(SS * 16 + uc.reg_read(self.X.UC_X86_REG_SP) + 4, 2), "little")
        if self.in_memory:
            seed = int.from_bytes(uc.mem_read(DS * 16 + SEED_AT, 2), "little")
            seed = (seed * 0x7ABD + 0x1B0F) & 0xFFFF
            uc.mem_write(DS * 16 + SEED_AT, seed.to_bytes(2, "little"))
        else:
            self.seed = (self.seed * 0x7ABD + 0x1B0F) & 0xFFFF
            seed = self.seed
        uc.reg_write(self.X.UC_X86_REG_AX, ((seed * n) >> 16) + 1)

    def run_players(self, b):
        uc, X = self.uc, self.X
        self.in_memory = True
        ds = DS * 16
        uc.mem_write(ds, bytes(0x10000))
        for lo, data in self.data.items():
            uc.mem_write(ds + lo, data)
        recs, p8, p15 = bytearray(176 * 62), bytearray(8 * (IDS + 1)), bytearray(15 * (IDS + 1))
        for c in range(176):
            level, rank, formation = b[2 + 3 * c: 5 + 3 * c]
            recs[62 * c + 0x37], recs[62 * c + 0x33] = level, rank
            uc.mem_write(ds + 0xD886 + c, bytes([formation]))
        for i in range(IDS):
            p8[8 * (i + 1) + 1], p8[8 * (i + 1) + 3] = b[2 + 3 * 176 + 2 * i: 4 + 3 * 176 + 2 * i]
        for ptr, off, seg in ((0xD7C2, 0, SEG["recs"]), (0xD7BA, 0, SEG["p8"]), (0xD7BE, 0, SEG["p15"]), (0xDE84, SEED_AT, DS)):
            uc.mem_write(ds + ptr, off.to_bytes(2, "little") + seg.to_bytes(2, "little"))
        uc.mem_write(ds + SEED_AT, b[0:2])
        for seg, mem in (("recs", recs), ("p8", p8), ("p15", p15)):
            uc.mem_write(SEG[seg] * 16, bytes(mem).ljust(0x10000, b"\0"))
        uc.mem_write(SS * 16, bytes(0x10000))
        sp = 0xFFF0
        for w in (FAR_HOLE, 0):
            sp -= 2
            uc.mem_write(SS * 16 + sp, w.to_bytes(2, "little"))
        for reg, v in ((X.UC_X86_REG_SS, SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_DS, DS), (X.UC_X86_REG_ES, DS),
                       (X.UC_X86_REG_CS, 0x1B55), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, v)
        uc.emu_start(0x1B55 * 16 + 0x6284, FAR_HOLE * 16, count=400_000_000)
        out = bytes(uc.mem_read(SEG["recs"] * 16, 176 * 62)) + bytes(uc.mem_read(SEG["p8"] * 16, 8 * (IDS + 1)))
        out += bytes(uc.mem_read(SEG["p15"] * 16, 15 * (IDS + 1)))
        seed = int.from_bytes(uc.mem_read(ds + SEED_AT, 2), "little")
        return "%d %d" % (seed, fnv(out))

    def run(self, b):
        uc, X = self.uc, self.X
        self.in_memory = False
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
        uc.mem_write(SS * 16 + sp, self.near_hole.to_bytes(2, "little"))
        for reg, v in ((X.UC_X86_REG_SS, SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_DS, DS), (X.UC_X86_REG_ES, DS),
                       (X.UC_X86_REG_CS, 0x1EF), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, v)
        uc.emu_start(0x1EF * 16 + 0x3CB1, 0x1EF * 16 + self.near_hole, count=60_000_000)
        out = bytes(uc.mem_read(SEG["recs"] * 16, 176 * 62)) + bytes(uc.mem_read(SEG["dcc8"] * 16, 4 * STAFF))
        return "%d %d" % (self.seed, fnv(out))


_M = {}


def oracle(research_root, payloads):
    key = str(research_root)
    if key not in _M:
        _M[key] = Machine(research_root)
    out = []
    for p in payloads:
        op, hexed = p.split()
        m = _M[key]
        out.append(m.run_players(bytes.fromhex(hexed)) if op == "players" else m.run(bytes.fromhex(hexed)))
    return out
