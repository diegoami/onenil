"""[designed: T196] The new season's calendar (`1B55:4019`) and the continental cups' entrants (`06E8:0E75`) against the listing run as machine code.

The oracle runs `1B55:4019` (`3F0F`, `3C82`, `3B99`) and `06E8:0E75` (`1B55:74AF`, `0DCC`, `0C68`, `0CD0`, `0C23`, `08A3`) from archaeology's committed listing bytes under Unicorn. Only the generator
`232A:076D` is a stub.

  calendar <hex> | entrants <hex>
  blob: seed(2) game country(1) human1 human2 game state(16) list(176) club countries(176) newest history record(59) 176 club records (62) 176 calendars (174)
  answer: the seed and a 32-bit FNV-1a of the list, the club records, the calendars, the score rows and the group tables
"""
import importlib.util
import random
from pathlib import Path
import traps  # the shared trap helper (tools/diff/traps.py)

TASK = "T196"
RULE = "season_end::head"
# one comparison of the port flipped, for `diff_rules.py --mutate`: a league round is written into the week before (`DS:89FD`)
MUTATION = ("season/src/season_end/head.rs", "self.pair(0, self.tables.league_weeks[r], a, b);", "self.pair(0, self.tables.league_weeks[r] - 1, a, b);")

DS, SS = 0x2864, 0x9000
SEG = {"recs": 0x4000, "cal": 0x5000, "score": 0x6000, "state": 0x7000, "ctry": 0x8000, "hist": 0xA000, "dcdc": 0xB000, "dcb6": 0xC000, "rows": 0xD000}
FAR_HOLE = 0xF000
BLOB = 2 + 1 + 2 + 16 + 176 + 176 + 59 + 176 * (62 + 174)


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset); `tools/test_diff_traps.py` checks them against the listing."""
    return [(FAR_HOLE, 0)]


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for i in range(n):
        op = ("calendar", "entrants")[i % 2]
        home = 9
        perm = list(range(1, 177))
        rng.shuffle(perm)
        ctry = [home] * 176
        for idx, club in enumerate(perm):                # the pool (positions 81 and up) is mostly foreign: three cups need 3 x 32 entrants
            if rng.random() < (0.93 if idx >= 80 else 0.4):
                ctry[club - 1] = rng.randrange(1, 28)
        # the pool (positions 81-176) must hold 16+ foreign clubs per cup: enough with half foreign
        recs = bytearray(rng.randrange(256) for _ in range(176 * 62))
        ranks = list(range(1, 177))
        rng.shuffle(ranks)
        for c in range(176):
            recs[62 * c + 0x33] = ranks[c]
            recs[62 * c + 0x38] = rng.choice([10, 10, 10, 10, 6, 7, 8, rng.randrange(256)]) if rng.random() < 0.15 else 10
            recs[62 * c + 0x3A] = rng.randrange(2)
        state = bytearray(rng.randrange(256) for _ in range(16))
        state[1] = rng.choice([2, 3, 4]) if op == "entrants" else state[1]
        hist = bytearray(rng.randrange(256) for _ in range(59))
        for k in (0, 1, 2, 3):
            hist[k] = rng.randrange(1, 177)
        cal = bytes(rng.randrange(256) for _ in range(176 * 174))
        blob = (rng.randrange(65536).to_bytes(2, "little") + bytes([home, rng.choice([0, rng.randrange(1, 177)]), rng.choice([0, rng.randrange(1, 177)])]) +
                bytes(state) + bytes(perm) + bytes(ctry) + bytes(hist) + bytes(recs) + cal)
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
        for seg, parts in ((0x6E8, ["seg_06E8_01.asm", "seg_06E8_02.asm"]), (0x1B55, ["seg_1B55_03.asm", "seg_1B55_06.asm", "seg_1B55_11.asm"]),
                           (0x232A, ["seg_232A_01.asm"]), (0x24BC, ["seg_24BC_01.asm"])):
            image.update(t.listing_bytes(seg, parts))
        self.data = {lo: bytes(t.data_bytes(lo, hi)) for lo, hi in ((0x1139, 0x1280), (0x89FD, 0x8A1D), (0xA26A, 0xA2A6), (0x113C, 0x1140))}
        uc = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_16)
        uc.mem_map(0, 0x100000)
        for a, b in image.items():
            uc.mem_write(a, bytes([b]))
        uc.mem_write(FAR_HOLE * 16, b"\xf4")
        self.rng_at = 0x232A * 16 + 0x076D
        uc.mem_write(self.rng_at, b"\xca\x02\x00")
        uc.hook_add(unicorn.UC_HOOK_CODE, self._hook, begin=self.rng_at, end=self.rng_at)
        self.uc = uc

    def _hook(self, uc, address, size, user):
        X = self.X
        n = int.from_bytes(uc.mem_read(SS * 16 + uc.reg_read(X.UC_X86_REG_SP) + 4, 2), "little")
        self.seed = (self.seed * 0x7ABD + 0x1B0F) & 0xFFFF
        uc.reg_write(X.UC_X86_REG_AX, ((self.seed * n) >> 16) + 1)

    def run(self, op, b):
        uc, X = self.uc, self.X
        self.seed = int.from_bytes(b[0:2], "little")
        country, h1, h2, state = b[2], b[3], b[4], b[5:21]
        lst, ctry, hist = b[21:197], b[197:373], b[373:432]
        recs, cal = b[432:432 + 176 * 62], b[432 + 176 * 62:]
        ds = DS * 16
        uc.mem_write(ds, bytes(0x10000))
        for lo, data in self.data.items():
            uc.mem_write(ds + lo, data)
        uc.mem_write(ds + 0xD7D6, bytes(lst))
        uc.mem_write(ds + 0xDCBA, bytes([h1, h2]))
        uc.mem_write(ds + 0xDCD8, bytes([country]))
        uc.mem_write(ds + 0xA52A, bytes([2]))
        for ptr, seg in ((0xD7C2, "recs"), (0xD7CA, "cal"), (0xD7CE, "score"), (0xD7D2, "state"), (0xD7B6, "ctry"), (0xDCBC, "hist"), (0xDCDC, "dcdc"),
                         (0xDCB6, "dcb6"), (0xD7C6, "rows")):
            uc.mem_write(ds + ptr, (0).to_bytes(2, "little") + SEG[seg].to_bytes(2, "little"))
        st = bytearray(0x10000)
        st[:16] = state
        for seg, mem in (("recs", recs), ("cal", cal), ("score", bytes([0x5A]) * (176 * 58)), ("state", st), ("ctry", ctry), ("hist", hist),
                         ("dcdc", bytes([0x5A]) * 464), ("dcb6", bytes([0x5A]) * 96), ("rows", bytes([0x5A]) * (176 * 12))):
            uc.mem_write(SEG[seg] * 16, bytes(mem).ljust(0x10000, b"\0"))
        uc.mem_write(ds + 0xDCA6, bytes([0x5A]) * 8)
        uc.mem_write(SS * 16, bytes(0x10000))
        sp = 0xFFF0
        entry = (0x1B55, 0x4019) if op == "calendar" else (0x6E8, 0x0E75)
        for w in (FAR_HOLE, 0):
            sp -= 2
            uc.mem_write(SS * 16 + sp, w.to_bytes(2, "little"))
        for reg, v in ((X.UC_X86_REG_SS, SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_DS, DS), (X.UC_X86_REG_ES, DS),
                       (X.UC_X86_REG_CS, entry[0]), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, v)
        uc.emu_start(entry[0] * 16 + entry[1], FAR_HOLE * 16, count=40_000_000)
        rd = lambda seg, off, n: bytes(uc.mem_read(SEG[seg] * 16 + off, n))
        out = bytes(uc.mem_read(ds + 0xD7D6, 176)) + rd("recs", 0, 176 * 62) + rd("cal", 0, 176 * 174) + rd("score", 0, 176 * 58) + rd("dcb6", 0, 96)
        out += bytes(uc.mem_read(ds + 0xDCA6, 8))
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
