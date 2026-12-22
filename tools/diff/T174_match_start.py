"""[designed: T174; the rules are archaeology's F321 item 3 (`0AB9:86E9`), F365 (`8663`), F261 (`09E9`, `0987`), F386 (`164F`), F334 (`8599`)] The match's start `0AB9:86E9` against the listing run as machine code.

The oracle runs `0AB9:86E9` from archaeology's committed listing bytes under Unicorn (docs/handover.md, "Running a routine from the listing's bytes") with every routine it calls real (`8663`, `8599`, `1E9F`, `1CBB`, `09E9`, `0987`, `0E7A`,
`164F`, `24BC:0222`, the coin `0D3F` on the runtime's random) and the data segment from archaeology's committed hex listing. The run ends when `164F` calls `3155` (the port's stop, `Unported("0AB9:3155")`: F397 is not on archaeology main); `10B9`, `03BB` and `1539` run for real. The port answers the same payloads through `week::shown::diff`.

  start seed humanA humanB  22 ids  22 x (8 + 15 bytes)  4 staff bytes  levelA levelB  D6DD  mode  0D32(2) 0D2E(2) 0D2C(2)  scene(25 x 23)  CF2E(72)  D090(320)
  -> the scene entries, `CF2E ..`, `D090 .. D1D0`, `D6DE ..` (8), `0D18`, `DD56`, `0380` (2), the seed word, the sum of `A530 ..` (0x27D8) and the two clubs' squad words
"""
import importlib.util
import random
from pathlib import Path
import traps  # the shared trap helper (tools/diff/traps.py)

TASK = "T174-86E9"
RULE = "week::shown"
# one comparison of the port flipped, for `diff_rules.py --mutate`: the second human club's test of `D1CE` (F321 item 3)
MUTATION = ("season/src/week/shown.rs", "u8::from(human(world, club) || level != 0 || !human(world, other))",
            "u8::from(human(world, club) || level != 0 || human(world, other))")

DS, SS = 0x2864, 0x9000
SEG = {"recs": 0xA000, "p8": 0x4000, "p15": 0x5000, "staff": 0x8000}
A, B = 3, 9
CELLS = [(0xCCEF, 25 * 23), (0xCF2E, 72), (0xD090, 320)]
STOP = 0x3155
MODE_SEG = 0xB000


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset); `tools/test_diff_traps.py` checks them against the listing."""
    return [(0x0AB9, traps.near(root, 0x0AB9))]


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for _ in range(n):
        ids = rng.sample(range(1, 12), 11) + rng.sample(range(21, 32), 11)
        players = []
        for k in range(22):
            club = A if k < 11 else B
            p8 = [club, rng.choice([16, 17, 18, 18, 19, 20, 33]), rng.randrange(256), rng.randrange(256), rng.randrange(256), rng.randrange(14),
                  rng.choice([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 3, 7, 7]), rng.randrange(14)]
            p15 = [0] * 15
            p15[0], p15[1] = rng.choice([0, 1, 5, 17, 255]), rng.choice([0, 0, 0, 1, 200])
            p15[6] = rng.choice([0, 5, 0x1F, rng.randrange(0x20)])      # below 0x20: `1AE2`'s frame word is a stack garbage (T174_team_setup covers the rest)
            p15[8] = rng.choice([100, 100, 100, 1, 0, 0x80, 0xFF])
            p15[0xB] = rng.choice([0, 0, 0, 0, 0x80, 0x20, 0x04, 0x02, 0x01])
            players += p8 + p15
        for k in (0, 11):      # `13B8` keeps a player: the first of each squad is available with a leadership remainder 0
            players[23 * k + 3], players[23 * k + 5] = 16, 0
            players[23 * k + 8 + 8], players[23 * k + 8 + 0xB] = 100, 0
        staff = [rng.randrange(256) for _ in range(4)]
        levels = [rng.choice([0, 0, 1, 64]), rng.choice([0, 0, 1, 64])]
        d6dd = rng.choice([0, 1, 1, 0xFF])
        mode = rng.choice([0, 1, 2, 3, 4])
        words = [rng.randrange(256) for _ in range(6)]
        scene = [rng.randrange(256) for _ in range(25 * 23)]
        line = [rng.randrange(256) for _ in range(72)]
        for w in range(10):      # `CF5C ..`: the picks and the role caches are player ids
            line[46 + 2 * w], line[47 + 2 * w] = rng.randrange(32), 0
        block = [rng.randrange(256) for _ in range(320)]
        humans = rng.choice([(0, 0), (A, 0), (0, B), (A, B), (B, A)])
        out.append("start %d %d %d %s %s %s %s %d %s %s %s %s %s" % (
            rng.randrange(65536), humans[0], humans[1], " ".join(map(str, ids)), " ".join(map(str, players)), " ".join(map(str, staff)), " ".join(map(str, levels)),
            d6dd, mode, " ".join(map(str, words)), " ".join(map(str, scene)), " ".join(map(str, line)), " ".join(map(str, block))))
    return out


def _t256(root):
    spec = importlib.util.spec_from_file_location("archaeology_t256_oracle", Path(root) / "runs/T256/oracle.py")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


class Machine:
    def __init__(self, root):
        import unicorn
        from unicorn import x86_const as X
        self.unicorn, self.X = unicorn, X
        t = _t256(root)
        image = {}
        for seg, n in ((0x0AB9, 22), (0x1B55, 12), (0x1998, 3), (0x24BC, 4), (0x26C9, 3), (0x232A, 2)):
            image.update(t.listing_bytes(seg, ["seg_%04X_%02d.asm" % (seg, i) for i in range(1, n + 1)]))
        self.data = t.data_bytes(0, 0xA530)
        uc = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_16)
        uc.mem_map(0, 0x100000)
        for a, b in image.items():
            uc.mem_write(a, bytes([b]))
        self.hole = traps.near(root, 0x0AB9)
        uc.mem_write(0x0AB9 * 16 + self.hole, b"\xf4")
        uc.hook_add(unicorn.UC_HOOK_CODE, lambda uc, address, size, user: uc.emu_stop(), begin=0x0AB9 * 16 + STOP, end=0x0AB9 * 16 + STOP)
        self.uc = uc

    def run(self, v):
        uc, X = self.uc, self.X
        seed, humans = v[0], v[1:3]
        ids, flat = v[3:25], v[25:25 + 22 * 23]
        rest = v[25 + 22 * 23:]
        staff, levels, d6dd, mode, words = rest[:4], rest[4:6], rest[6], rest[7], rest[8:14]
        cells = rest[14:]
        ds = DS * 16
        uc.mem_write(ds, bytes(0x10000))
        uc.mem_write(ds, bytes(self.data))
        for ptr, seg in ((0xD7BA, "p8"), (0xD7BE, "p15"), (0xD7C2, "recs"), (0xDCC8, "staff")):
            uc.mem_write(ds + ptr, (0).to_bytes(2, "little") + SEG[seg].to_bytes(2, "little"))
        uc.mem_write(ds + 0xDE84, (0xA51C).to_bytes(2, "little") + DS.to_bytes(2, "little"))
        uc.mem_write(ds + 0xA51C, seed.to_bytes(2, "little"))
        uc.mem_write(ds + 0xDCBA, bytes(humans))
        mem = {k: bytearray(0x10000) for k in SEG}
        for k, pid in enumerate(ids):
            rec = flat[23 * k:23 * k + 23]
            mem["p8"][8 * pid:8 * pid + 8] = bytes(rec[:8])
            mem["p15"][15 * pid:15 * pid + 15] = bytes(rec[8:])
        for club, first, entries, level in ((A, 0, (5, 6), levels[0]), (B, 11, (7, 8), levels[1])):
            at = 62 * (club - 1)
            for k in range(11):
                mem["recs"][at + 2 * k:at + 2 * k + 2] = ids[first + k].to_bytes(2, "little")
            mem["recs"][at + 0x28:at + 0x2A] = entries[0].to_bytes(2, "little")
            mem["recs"][at + 0x2A:at + 0x2C] = entries[1].to_bytes(2, "little")
            mem["recs"][at + 0x37] = level
        for e, b2 in zip((5, 6, 7, 8), staff):
            mem["staff"][4 * e + 2] = b2
        for name, m in mem.items():
            uc.mem_write(SEG[name] * 16, bytes(m))
        uc.mem_write(ds + 0xD6E4, A.to_bytes(2, "little") + B.to_bytes(2, "little"))
        uc.mem_write(ds + 0xD6DD, bytes([d6dd]))
        uc.mem_write(ds + 0xDCC0, (0).to_bytes(2, "little") + MODE_SEG.to_bytes(2, "little"))      # `D0C0` := the block `DCC0` + 0x17 (F321): the mode byte of `03BB` is in it (F423)
        uc.mem_write(MODE_SEG * 16 + 0x17, bytes([mode]))
        uc.mem_write(ds + 0x0D32, bytes(words[0:2]))
        uc.mem_write(ds + 0x0D2E, bytes(words[2:4]))
        uc.mem_write(ds + 0x0D2C, bytes(words[4:6]))
        at = 0
        for lo, n in CELLS:
            uc.mem_write(ds + lo, bytes(cells[at:at + n]))
            at += n
        uc.mem_write(SS * 16, bytes(0x10000))
        sp = 0xFFF0 - 2
        uc.mem_write(SS * 16 + sp, self.hole.to_bytes(2, "little"))
        for reg, val in ((X.UC_X86_REG_SS, SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_DS, DS), (X.UC_X86_REG_ES, DS),
                         (X.UC_X86_REG_CS, 0x0AB9), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, val)
        uc.emu_start(0x0AB9 * 16 + 0x86E9, 0x0AB9 * 16 + self.hole, count=20_000_000)
        out = []
        for lo, n in ((0xCCEF, 25 * 23), (0xCF2E, 72), (0xD090, 320), (0xD6DE, 8), (0x0D18, 1), (0xDD56, 1), (0x0380, 2), (0xA51C, 2)):
            out.append(bytes(uc.mem_read(ds + lo, n)).hex())
        out.append(str(sum(bytes(uc.mem_read(ds + 0xA530, 0x27D8)))))
        for club in (A, B):
            at = SEG["recs"] * 16 + 62 * (club - 1)
            out.append(" ".join(str(int.from_bytes(bytes(uc.mem_read(at + 2 * k, 2)), "little")) for k in range(11)))
        return " ".join(out)


_M = {}


def oracle(research_root, payloads):
    key = str(research_root)
    if key not in _M:
        _M[key] = Machine(research_root)
    return [_M[key].run([int(x) for x in p.split()[1:]]) for p in payloads]
