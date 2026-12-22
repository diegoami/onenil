"""[designed: T197] The season end's history record (`06E8:26C3`) against the listing run as machine code.

The oracle runs `06E8:26C3` with `24E9`, `2207`, `246E`, `25E7`, `2593`, `1D4F`, `1B55:1735`, `1ADA`, `6447`, `6308`, `232A:01E3` and `24BC:01C2/0222` from archaeology's
committed listing bytes under Unicorn; nothing is stubbed (the record draws no number). The seasonal file's name (F240 item 3, [derived]: `<game before the first point>.<year mod 100>`)
is compared with a python rendering of that rule.

  record <hex of the blob>     blob: history block (30 x 59) year word, game state (256), list (176), human clubs (2), 176 x (row 12, club record 46, club 62),
                               48 calendars (174) and score rows (58), 81 players (8 + 15 + 1 name class)
  save <game name> <hex>       the seasonal file's name
"""
import importlib.util
import random
from pathlib import Path
import traps  # the shared trap helper (tools/diff/traps.py)

TASK = "T197"
RULE = "season_end::history"
# one comparison of the port flipped, for `diff_rules.py --mutate`: a record equal to the best is written again (`6447`: the compares are strict, 6479 `jbe`)
MUTATION = ("season/src/season_end/history.rs", "if v0 > w.u16(Region::Clubs46, rec46(club, 0x2A)) {", "if v0 >= w.u16(Region::Clubs46, rec46(club, 0x2A)) {")

DS, SS = 0x2864, 0x9000
SEG = {"hist": 0x4000, "state": 0x5000, "r12": 0x6000, "r46": 0x7000, "r62": 0x8000, "cal": 0xA000, "score": 0xB000, "p8": 0xC000, "p15": 0xD000, "init": 0xE000}
FAR_HOLE = 0xF000
NC, NP = 48, 81
BLOB = 30 * 59 + 2 + 0x100 + 176 + 2 + 176 * (12 + 46 + 62) + NC * (174 + 58) + NP * (8 + 15 + 1)


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset); `tools/test_diff_traps.py` checks them against the listing."""
    return [(FAR_HOLE, 0)]


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for i in range(n):
        if i % 10 == 9:
            game = rng.choice(["SAVE1.1-0", "SAVE12.1-0", "ABCDEFGHIJKLMNOPQRST.1-0", "NODOT", "A.B.C", "X"])
            blob = _blob(rng)
            out.append("save %s %s" % (game, blob.hex()))
        else:
            out.append("record %s" % _blob(rng).hex())
    return out


def _blob(rng):
    hist = bytes(rng.randrange(256) for _ in range(30 * 59))
    year = rng.choice([1995, 1996, 1999, 2001, 1900, 65535]).to_bytes(2, "little")
    state = bytearray(rng.randrange(256) for _ in range(0x100))
    state[1] = rng.choice([2, 3, 7, 40])
    state[3] = rng.choice([0, 1, 2, 2])
    state[4] = rng.choice([0, 1, 2])
    for k in range(9, 0x13):
        state[k] = rng.choice([rng.randrange(1, NC + 1), rng.randrange(1, 177), 0])
    for k in range(0x30, 0x30 + 0x28 * 3):                      # the managers' second lists: ids of the first 80 players, often empty
        state[k] = rng.choice([0, 0, rng.randrange(0, 81)]) if (k - 0x30) % 2 == 0 else 0
    perm = list(range(1, 177))
    rng.shuffle(perm)
    humans = bytes([rng.choice([0, rng.randrange(1, NC + 1)]), rng.choice([0, rng.randrange(1, NC + 1)])])
    rows, r46, r62 = bytearray(), bytearray(), bytearray()
    for c in range(176):
        row = bytearray(rng.randrange(256) for _ in range(12))
        row[1] = rng.choice([rng.randrange(256), rng.randrange(60)])
        row[8:10] = rng.choice([rng.randrange(65536), rng.randrange(120)]).to_bytes(2, "little")
        rows += row
        rec = bytearray(rng.randrange(256) for _ in range(46))
        rec[9] = rng.choice([rec[9], rng.randrange(60)])
        rec[10:12] = rng.choice([rng.randrange(65536), rng.randrange(120)]).to_bytes(2, "little")
        for off in (0x1E, 0x24, 0x2A):
            rec[off:off + 2] = rng.choice([0, rng.randrange(30), rng.randrange(65536), 255]).to_bytes(2, "little")
        r46 += rec
        r = bytearray(rng.randrange(256) for _ in range(62))
        for k in range(20):
            r[2 * k:2 * k + 2] = (rng.choice([0, 0, rng.randrange(1, NP)]) if rng.random() < 0.6 else 0).to_bytes(2, "little")
        r[0x37] = rng.choice([0, 1, 2, 3, 4, 5, 6, 7])
        r62 += r
    cal = bytearray()
    for c in range(NC):
        for w in range(58):
            cal += bytes([rng.choice([0, 0, 3, 4, 5, 6, 7, 8]), rng.randrange(0, NC + 1), rng.choice([0x40, 0x41, 0x80, 0x81, 0x10, rng.randrange(256)])])
    score = bytes(rng.randrange(256) if rng.random() < 0.6 else rng.choice([0x10, 0x01, 0x11, 0x21]) for _ in range(NC * 58))
    p8 = bytearray()
    p15 = bytearray()
    for _ in range(NP):
        p8 += bytes(rng.randrange(256) for _ in range(7)) + bytes([rng.choice([0, 0, 1, 5, 13])])
        row = bytearray(rng.randrange(256) for _ in range(15))
        row[0:2] = rng.choice([rng.randrange(65536), rng.randrange(40)]).to_bytes(2, "little")
        row[2:4] = rng.choice([rng.randrange(65536), rng.randrange(40)]).to_bytes(2, "little")
        p15 += row
    init = bytes(rng.randrange(65, 88) for _ in range(NP))
    return hist + year + bytes(state) + bytes(perm) + humans + bytes(rows) + bytes(r46) + bytes(r62) + bytes(cal) + score + bytes(p8) + bytes(p15) + init


def _name(blob, game):
    year = int.from_bytes(blob[30 * 59:30 * 59 + 2], "little")
    state1 = blob[30 * 59 + 2 + 1]
    y = (state1 + year - 1) & 0xFFFF
    return ("%s.%02d" % (game.split(".")[0][:15], y % 100))[:12]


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
        for seg, parts in ((0x6E8, ["seg_06E8_03.asm", "seg_06E8_04.asm"]), (0x1B55, ["seg_1B55_03.asm", "seg_1B55_10.asm"]),
                           (0x232A, ["seg_232A_01.asm"]), (0x24BC, ["seg_24BC_01.asm"])):
            image.update(t.listing_bytes(seg, parts))
        self.data = {lo: bytes(t.data_bytes(lo, hi)) for lo, hi in ((0x35A, 0x35F), (0xA23C, 0xA244))}
        uc = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_16)
        uc.mem_map(0, 0x100000)
        for a, b in image.items():
            uc.mem_write(a, bytes([b]))
        uc.mem_write(FAR_HOLE * 16, b"\xf4")
        self.uc = uc

    def record(self, b):
        uc, X = self.uc, self.X
        at = 0

        def take(n):
            nonlocal at
            s = b[at:at + n]
            at += n
            return s
        hist, year, state, lst, humans = take(30 * 59), take(2), take(0x100), take(176), take(2)
        rows, r46, r62 = take(176 * 12), take(176 * 46), take(176 * 62)
        cal, score = take(NC * 174), take(NC * 58)
        p8, p15, init = take(NP * 8), take(NP * 15), take(NP)
        ds = DS * 16
        uc.mem_write(ds, bytes(0x10000))
        for lo, data in self.data.items():
            uc.mem_write(ds + lo, data)
        uc.mem_write(ds + 0xD7D6, bytes(lst))
        uc.mem_write(ds + 0xDCBA, bytes(humans))
        uc.mem_write(ds + 0xDCDA, bytes(year))
        for ptr, seg in ((0xDCBC, "hist"), (0xD7D2, "state"), (0xD7C6, "r12"), (0xDCC0, "r46"), (0xD7C2, "r62"), (0xD7CA, "cal"), (0xD7CE, "score"),
                         (0xD7BA, "p8"), (0xD7BE, "p15"), (0xD7AA, "init")):
            uc.mem_write(ds + ptr, (0).to_bytes(2, "little") + SEG[seg].to_bytes(2, "little"))
        for seg, mem in (("hist", hist), ("state", state), ("r12", rows), ("r46", r46), ("r62", r62), ("cal", cal), ("score", score), ("p8", p8),
                         ("p15", p15), ("init", init)):
            uc.mem_write(SEG[seg] * 16, bytes(mem).ljust(0x10000, b"\0"))
        uc.mem_write(SS * 16, bytes(0x10000))
        sp = 0xFFF0
        for w in (FAR_HOLE, 0):
            sp -= 2
            uc.mem_write(SS * 16 + sp, w.to_bytes(2, "little"))
        for reg, v in ((X.UC_X86_REG_SS, SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_DS, DS), (X.UC_X86_REG_ES, DS),
                       (X.UC_X86_REG_CS, 0x6E8), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, v)
        uc.emu_start(0x6E8 * 16 + 0x26C3, FAR_HOLE * 16, count=20_000_000)
        out = bytes(uc.mem_read(SEG["hist"] * 16, 30 * 59)) + bytes(uc.mem_read(SEG["r46"] * 16, 176 * 46))
        return str(fnv(out))


_M = {}


def oracle(research_root, payloads):
    key = str(research_root)
    if key not in _M:
        _M[key] = Machine(research_root)
    res = []
    for p in payloads:
        parts = p.split()
        if parts[0] == "save":
            res.append(_name(bytes.fromhex(parts[2]), parts[1]))
        else:
            res.append(_M[key].record(bytes.fromhex(parts[1])))
    return res
