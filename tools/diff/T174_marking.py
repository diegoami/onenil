"""[designed: T174; the rules are archaeology's F382 (`0AB9:10B9`) corrected by F400, with F366 (`1000`)] The marking assignment `0AB9:10B9` against the listing run as machine code.

The oracle runs `0AB9:10B9` from archaeology's committed listing bytes under Unicorn (docs/handover.md, "Running a routine from the listing's bytes"); nothing is stubbed (`1000`, `1CA1`, `1B55:4F89`, `24BC:0259`, `0222`,
`26C9:0C6F` and `0BFE` run for real), the data segment from archaeology's committed hex listing. The port answers the same payloads through `week::marking::diff`.

  marking  31 players x (8 + 15 bytes)  22 squad ids (clubs 3 and 9)  byte 57 of the two clubs  scene entries (25 x 23)  D6E4(4)  0D56(2)
  -> the scene entries after the call, as hex
"""
import importlib.util
import random
from pathlib import Path
import traps  # the shared trap helper (tools/diff/traps.py)

TASK = "T174-10B9"
RULE = "week::marking"
# one comparison of the port flipped, for `diff_rules.py --mutate`: the first band of the placements (F400: (0xC, 0xD) comes first)
MUTATION = ("season/src/week/marking.rs", "const BANDS: [(u8, u8); 5] = [(0xC, 0xD), (9, 0xB), (5, 8), (1, 1), (2, 4)];",
            "const BANDS: [(u8, u8); 5] = [(9, 0xB), (0xC, 0xD), (5, 8), (1, 1), (2, 4)];")

DS, SS = 0x2864, 0x9000
SEG = {"recs": 0xA000, "p8": 0x4000, "p15": 0x5000}
A, B = 3, 9


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset); `tools/test_diff_traps.py` checks them against the listing."""
    return [(0x0AB9, traps.near(root, 0x0AB9))]


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for _ in range(n):
        players = []
        for pid in range(1, 32):
            p8 = [A if pid <= 11 else B, 20, 0, 0, 0, 0, rng.choice([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 0, 5, 9, 12]), 0]
            p15 = [0] * 15
            p15[8] = rng.choice([100, 100, 100, 1, 0, 0x80])
            p15[0xB] = rng.choice([0, 0, 0, 0x40, 0x40, 0x80, 0x20, 0x04, 0x02])
            players += p8 + p15
        squads = rng.sample(range(1, 12), 11) + rng.sample(range(21, 32), 11)
        bytes57 = [rng.choice([0, 0x80, 0x7F, 0xFF]), rng.choice([0, 0x80, 0x7F, 0xFF])]
        entries = []
        for i in range(23):
            rec = [rng.randrange(256) for _ in range(25)]
            rec[0xE], rec[0xF] = rng.choice([rng.randrange(0, 32), rng.randrange(1, 12), rng.randrange(21, 32)]), 0
            rec[0x14], rec[0x15] = rng.choice([0, rng.randrange(1, 12), rng.randrange(21, 32)]), 0
            entries += rec
        d6e4 = [A, 0, B, 0]
        d56 = rng.choice([[0, 11], [11, 0]])
        out.append("marking %s %s %s %s %s %s" % (" ".join(map(str, players)), " ".join(map(str, squads)), " ".join(map(str, bytes57)), " ".join(map(str, entries)),
                                                  " ".join(map(str, d6e4)), " ".join(map(str, d56))))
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
        for seg, n in ((0x0AB9, 22), (0x1B55, 12), (0x24BC, 4), (0x26C9, 3), (0x232A, 2)):
            image.update(t.listing_bytes(seg, ["seg_%04X_%02d.asm" % (seg, i) for i in range(1, n + 1)]))
        self.data = t.data_bytes(0, 0xA530)
        uc = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_16)
        uc.mem_map(0, 0x100000)
        for a, b in image.items():
            uc.mem_write(a, bytes([b]))
        self.hole = traps.near(root, 0x0AB9)
        uc.mem_write(0x0AB9 * 16 + self.hole, b"\xf4")
        self.uc = uc

    def run(self, v):
        uc, X = self.uc, self.X
        flat, squads, bytes57, rest = v[:31 * 23], v[31 * 23:31 * 23 + 22], v[31 * 23 + 22:31 * 23 + 24], v[31 * 23 + 24:]
        ds = DS * 16
        uc.mem_write(ds, bytes(0x10000))
        uc.mem_write(ds, bytes(self.data))
        for ptr, seg in ((0xD7BA, "p8"), (0xD7BE, "p15"), (0xD7C2, "recs")):
            uc.mem_write(ds + ptr, (0).to_bytes(2, "little") + SEG[seg].to_bytes(2, "little"))
        mem = {k: bytearray(0x10000) for k in SEG}
        for pid in range(1, 32):
            rec = flat[23 * (pid - 1):23 * pid]
            mem["p8"][8 * pid:8 * pid + 8] = bytes(rec[:8])
            mem["p15"][15 * pid:15 * pid + 15] = bytes(rec[8:])
        for c, (club, first) in enumerate(((A, 0), (B, 11))):
            at = 62 * (club - 1)
            for k in range(11):
                mem["recs"][at + 2 * k:at + 2 * k + 2] = squads[first + k].to_bytes(2, "little")
            mem["recs"][at + 57] = bytes57[c]
        for name, m in mem.items():
            uc.mem_write(SEG[name] * 16, bytes(m))
        uc.mem_write(ds + 0xCCEF, bytes(rest[:25 * 23]))
        uc.mem_write(ds + 0xD6E4, bytes(rest[25 * 23:25 * 23 + 4]))
        uc.mem_write(ds + 0x0D56, bytes(rest[25 * 23 + 4:25 * 23 + 6]))
        uc.mem_write(SS * 16, bytes(0x10000))
        sp = 0xFFF0 - 2
        uc.mem_write(SS * 16 + sp, self.hole.to_bytes(2, "little"))
        for reg, val in ((X.UC_X86_REG_SS, SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_DS, DS), (X.UC_X86_REG_ES, DS),
                         (X.UC_X86_REG_CS, 0x0AB9), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, val)
        uc.emu_start(0x0AB9 * 16 + 0x10B9, 0x0AB9 * 16 + self.hole, count=5_000_000)
        return bytes(uc.mem_read(ds + 0xCCEF, 25 * 23)).hex()


_M = {}


def oracle(research_root, payloads):
    key = str(research_root)
    if key not in _M:
        _M[key] = Machine(research_root)
    return [_M[key].run([int(x) for x in p.split()[1:]]) for p in payloads]
