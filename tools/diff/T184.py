"""[designed: T184] The league week's random events `0AB9:9840` against the listing run as machine code (F199, F317).

The oracle runs `0AB9:9840` (with `973E`, `9804`, `97E6`), `1B55:0E7A`, `1998:1B99`, `1998:12BE`, `1998:1394`, `1B55:4E0C` and `232A:00D5` from
archaeology's committed listing bytes under Unicorn; only the generator `232A:076D` is a stub (the game's LCG, seeded by the payload).

  events <hex of the blob>   blob: seed(2) week(1) human1 human2  list(176)  per club byte +0x3A and eleven squad words (23 bytes) (176)
                             opponent byte of the week's calendar entry per club (176)  per id age, p8[3], p8[5], p15[0xB] (3520 x 4)
  answer: the seed and a 32-bit FNV-1a of the 15-byte player records afterwards
  ratings <hex of the blob>  `1998:1126` with `10CA`, `0F06`, `0F7E`, `0E25`, `0DD5`, `0DAE`, `1B55:265B`, `4A8F`, `1998:1B99`, `24BC:0259`;
                             blob: gate(1) goals D086 D087, home, away, per club rank, place, words +0x28 and +0x2A, the 5th byte of its first
                             player (7 bytes x 176), the staff table (1001 x 4), the seed (2), the two clubs' byte +0x3A (2), the two clubs' 20 slots (word, p8[0], p8[7],
                             p15[6], p15[0xB]), the cells D0C4/D0C5, D6E4, D6E6, D075 and the 41 words of D146;
                             answer: the seed and a 32-bit FNV-1a of the staff table and the 15-byte records afterwards
"""
import importlib.util
import random
from pathlib import Path
import traps  # the shared trap helper (tools/diff/traps.py)

TASK = "T184"
RULE = "week::league_tail"
# one comparison of the port flipped, for `diff_rules.py --mutate`: a sending-off sets bit 5 instead of bit 6 (n = 6 -> 5)
MUTATION = ("season/src/week/league_tail.rs", "card(world, rng, level, 6)?;", "card(world, rng, level, 5)?;")
RATINGS_MUTATION = ("season/src/week/staff_ratings.rs", "for_home = for_home.wrapping_add(m);", "for_home = for_home.wrapping_sub(m);")
PLAYER_MUTATION = ("season/src/week/staff_ratings.rs", "..=-51 => -4,", "..=-51 => -3,")

DS, SS = 0x2864, 0x9000
SEG = {"recs": 0x4000, "p8": 0x5000, "p15": 0x6000, "cal": 0x7000, "state": 0xA000, "dcc8": 0xB000}
SEED_AT = 0xE000
IDS = 3520
TABLES = ((0x0BE0, 0x0C00),)


def ratings_state(rng):
    clubs = rng.sample(range(1, 177), 2)
    goals = rng.choice([(0, 0), (1, 0), (0, 1), (3, 3), (5, 0), (0, 4), (rng.randrange(8), rng.randrange(8)), (255, 0)])
    blob = bytearray([rng.choice([0, 1, 1, 1]), goals[0], goals[1], clubs[0], clubs[1]])
    for _c in range(176):
        blob += bytes([rng.randrange(256) if rng.random() < 0.3 else rng.randrange(1, 177), rng.choice([0, rng.randrange(1, 177), rng.randrange(256)])])
        blob += (rng.choice([0, rng.randrange(1, 1001)])).to_bytes(2, "little") + (rng.choice([0, rng.randrange(1, 1001)])).to_bytes(2, "little")
        blob.append(rng.randrange(256))
    staff = bytearray(rng.randrange(256) for _ in range(4 * 1001))
    for k in range(1001):
        staff[4 * k + 2] = rng.choice([1, 0xB0, rng.randrange(256), rng.randrange(1, 0xB1), rng.randrange(1, 0xB1)])
    ext = bytearray(rng.randrange(65536).to_bytes(2, "little"))
    ext += bytes([rng.choice([0, 1, 0x3A]), rng.choice([0, 0, 1])])        # byte +0x3A of the home and the away club
    teams = [clubs[0], clubs[1], rng.randrange(1, 177)]
    for club in clubs:
        for k in range(1, 21):
            word = 20 * (club - 1) + k if (k == 1 or rng.random() < 0.9) else 0
            ext += word.to_bytes(2, "little") + bytes([rng.choice(teams), rng.choice([0, 0, 1, 5, 9]),
                                                        rng.choice([1, 7, 8, 0x10, 0x18, 0x1F, rng.randrange(256)]),
                                                        rng.choice([0, 0x04, 0x04, rng.randrange(256)])])
    ext += bytes([rng.choice([0, 0, 1]), rng.choice([0, 0, 1])])                   # D0C4, D0C5
    ext += rng.choice([clubs[0], rng.randrange(1, 177)]).to_bytes(2, "little")     # D6E4
    ext += rng.choice([clubs[1], rng.randrange(1, 177)]).to_bytes(2, "little")     # D6E6
    ext += bytes([rng.choice([0, 0, 1])])                                          # D075
    for _ in range(41):
        ext += (rng.choice([rng.randrange(-200, 700), rng.randrange(0x1380, 0x3000), 0x37, 0x37 + 20, 0x37 + 80, 0x37 + 150, 0x37 + 300]) & 0xFFFF).to_bytes(2, "little")
    return "ratings %s" % bytes(blob + staff + ext).hex()


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset); `tools/test_diff_traps.py` checks them against the listing."""
    return [(0x0AB9, traps.near(root, 0x0AB9)), traps.far(root)]


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for i in range(n):
        if i % 3 == 2:
            out.append(ratings_state(rng))
            continue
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
                           (0x1B55, ["seg_1B55_02.asm", "seg_1B55_04.asm", "seg_1B55_07.asm", "seg_1B55_08.asm"]), (0x232A, ["seg_232A_01.asm"]),
                           (0x24BC, ["seg_24BC_01.asm", "seg_24BC_02.asm", "seg_24BC_03.asm", "seg_24BC_04.asm"])):
            image.update(t.listing_bytes(seg, parts))
        self.data = {lo: bytes(t.data_bytes(lo, hi)) for lo, hi in TABLES}
        uc = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_16)
        uc.mem_map(0, 0x100000)
        for a, b in image.items():
            uc.mem_write(a, bytes([b]))
        self.hole = traps.near(root, 0x0AB9)
        uc.mem_write(0xAB9 * 16 + self.hole, b"\xf4")
        uc.mem_write(0xF000 * 16, b"\xf4")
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

    def run_ratings(self, b):
        uc, X = self.uc, self.X
        self.in_memory = True
        ds = DS * 16
        gate, g1, g2, home, away = b[0:5]
        base = 5 + 176 * 7 + 4 * 1001
        uc.mem_write(ds, bytes(0x10000))
        recs, p8 = bytearray(176 * 62), bytearray(8 * (IDS + 1))
        for c in range(176):
            r = 5 + 7 * c
            recs[62 * c + 0x33], recs[62 * c + 0x36] = b[r], b[r + 1]
            recs[62 * c + 0x28:62 * c + 0x2C] = b[r + 2:r + 6]
            first = 20 * c + 1
            recs[62 * c:62 * c + 2] = first.to_bytes(2, "little")
            p8[8 * first + 5] = b[r + 6]
        p15 = bytearray(15 * (IDS + 1))
        recs[62 * (home - 1) + 0x3A], recs[62 * (away - 1) + 0x3A] = b[base + 2], b[base + 3]
        at = base + 4
        for club in (home, away):
            for k in range(20):
                word = int.from_bytes(b[at:at + 2], "little")
                recs[62 * (club - 1) + 2 * k:62 * (club - 1) + 2 * k + 2] = word.to_bytes(2, "little")
                p8[8 * word], p8[8 * word + 7] = b[at + 2], b[at + 3]
                p15[15 * word + 6], p15[15 * word + 0xB] = b[at + 4], b[at + 5]
                at += 6
        uc.mem_write(ds + 0xD0C4, b[at:at + 2])
        uc.mem_write(ds + 0xD6E4, b[at + 2:at + 4])
        uc.mem_write(ds + 0xD6E6, b[at + 4:at + 6])
        uc.mem_write(ds + 0xD075, b[at + 6:at + 7])
        uc.mem_write(ds + 0xD146, b[at + 7:at + 7 + 82])
        uc.mem_write(ds + SEED_AT, b[base:base + 2])
        uc.mem_write(ds + 0xD086, bytes([g1, g2]))
        uc.mem_write(ds + 0xD6DD, bytes([gate]))
        for ptr, seg in ((0xD7C2, "recs"), (0xD7BA, "p8"), (0xD7BE, "p15"), (0xDCC8, "dcc8")):
            uc.mem_write(ds + ptr, (0).to_bytes(2, "little") + SEG[seg].to_bytes(2, "little"))
        for seg, mem in (("recs", recs), ("p8", p8), ("p15", p15), ("dcc8", b[5 + 176 * 7:base])):
            uc.mem_write(SEG[seg] * 16, bytes(mem).ljust(0x10000, b"\0"))
        uc.mem_write(SS * 16, bytes(0x10000))
        sp = 0xFFF0
        for w in (home, away, 0xF000, 0):          # far call: home, away, the return segment and offset
            sp -= 2
            uc.mem_write(SS * 16 + sp, w.to_bytes(2, "little"))
        for reg, v in ((X.UC_X86_REG_SS, SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_DS, DS), (X.UC_X86_REG_ES, DS),
                       (X.UC_X86_REG_CS, 0x1998), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, v)
        uc.emu_start(0x1998 * 16 + 0x1126, 0xF000 * 16, count=60_000_000)
        out = bytes(uc.mem_read(SEG["dcc8"] * 16, 4 * 1001)) + bytes(uc.mem_read(SEG["p15"] * 16, 15 * (IDS + 1)))
        return "%d %d" % (int.from_bytes(uc.mem_read(ds + SEED_AT, 2), "little"), fnv(out))

    def run(self, b):
        uc, X = self.uc, self.X
        self.in_memory = True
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
        uc.mem_write(SS * 16 + sp, self.hole.to_bytes(2, "little"))
        for reg, v in ((X.UC_X86_REG_SS, SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_DS, DS), (X.UC_X86_REG_ES, DS),
                       (X.UC_X86_REG_CS, 0xAB9), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, v)
        uc.emu_start(0xAB9 * 16 + 0x9840, 0xAB9 * 16 + self.hole, count=60_000_000)
        out = bytes(uc.mem_read(SEG["p15"] * 16, 15 * (IDS + 1)))
        seed = int.from_bytes(uc.mem_read(ds + SEED_AT, 2), "little")
        return "%d %d" % (seed, fnv(out))


_M = {}


def oracle(research_root, payloads):
    key = str(research_root)
    if key not in _M:
        _M[key] = Machine(research_root)
    out = []
    for p in payloads:
        op, hexed = p.split()
        m = _M[key]
        out.append(m.run_ratings(bytes.fromhex(hexed)) if op == "ratings" else m.run(bytes.fromhex(hexed)))
    return out
