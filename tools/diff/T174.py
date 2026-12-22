"""[designed: T174; the rules are archaeology's F386 (`0AB9:164F`), F334 (`8599`), F284 (`1E9F`), F260 (`1CBB`), F09 (`4A37`), F200 (`4F05`, `4F89`)] The lineup sort and the scene-record fill
against the listing run as machine code.

The oracle runs `0AB9:164F` (the lineup sort, the scene fill, the marking `10B9`, the scene codes `03BB` with the mode byte of block `DCC0`, the set-up loop `1539`) from archaeology's committed listing bytes under Unicorn (docs/handover.md, "Running a routine from the listing's bytes"): `8599`, `1E9F`, `1CBB`,
`1B55:4A37`, `4F05`, `4F89`, `24BC:0203`, `04FA`, `0259` and `26C9:0A67` run for real, the data segment from archaeology's committed hex listing. The five routines `164F` calls after the
second side (`3155`, `21D7`, not ported yet) run for real too: `164F` runs to its end. The port
answers the same payloads through `week::lineup_sort::diff`.

  sort  22 ids (club 3's squad slots 1 ..= 11, then club 9's)  22 x (8 + 15 bytes: p8, p15)  4 staff bytes (entries 5 ..= 8)  d09f d0a0 mode cf46 cf47 0A3A(28) A338(2)  scene(25 x 23 bytes)  D146(80)  D197(40)
  -> the squad words of the two clubs, then the bytes `D09F..2`, `D12A..4`, `D146..80`, `D197..40`, the 23 scene entries `CCEF + 25 i` as hex
"""
import importlib.util
import random
from pathlib import Path
import traps  # the shared trap helper (tools/diff/traps.py)

TASK = "T174"
RULE = "week::lineup_sort"
# one comparison of the port flipped, for `diff_rules.py --mutate`: the selection sort swaps on equal keys
MUTATION = ("season/src/week/lineup_sort.rs", "if key[j] >= key[i] {", "if key[j] > key[i] {")

DS, SS = 0x2864, 0x9000
SEG = {"recs": 0xA000, "p8": 0x4000, "p15": 0x5000, "staff": 0x8000}
MODE_SEG = 0xB000
A, B = 3, 9
RANGES = [(0xD09F, 2), (0xD0A2, 4), (0xD12A, 4), (0xD146, 80), (0xD197, 40), (0xCCEF, 25 * 23)]
STUBBED = []


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset); `tools/test_diff_traps.py` checks them against the listing."""
    return [(0x0AB9, traps.near(root, 0x0AB9))]


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for _ in range(n):
        ids = rng.sample(range(1, 400), 22)
        players = []
        for k in range(22):
            club = A if k < 11 else B
            p8 = [club, rng.choice([16, 17, 18, 18, 19, 20, 33]), rng.randrange(256), rng.randrange(256),
                  rng.randrange(256), rng.randrange(14), rng.choice([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 3, 7, 7]), rng.randrange(14)]
            p15 = [0] * 15
            p15[0], p15[1] = rng.choice([0, 1, 5, 17, 255]), rng.choice([0, 0, 0, 1, 200])
            p15[8] = rng.choice([100, 100, 100, 1, 0, 0x80, 0xFF])
            p15[0xB] = rng.choice([0, 0, 0, 0, 0x80, 0x20, 0x04, 0x02, 0x01])
            players += p8 + p15
        for k in (0, 11):      # `13B8` keeps a player: the first of each squad is available with a leadership remainder 0 (an unkept `13B8` answers a stack word)
            players[23 * k + 3], players[23 * k + 5] = 16, 0
            players[23 * k + 8 + 8], players[23 * k + 8 + 0xB] = 100, 0
        staff = [rng.randrange(256) for _ in range(4)]
        d09f = rng.choice([0, 1, 2, 5, 12, 13, 22, rng.randrange(256)])
        d0a0 = rng.choice([0, 1, 2, 9, 12, 20, rng.randrange(256)])
        mode = rng.choice([0, 1, 2, 3, 4])
        cf46, cf47 = rng.choice([0, 1, 255, rng.randrange(256)]), rng.choice([0, 1, 255, rng.randrange(256)])
        fill = [rng.randrange(256) for _ in range(25 * 23 + 80 + 40)]
        for e in range(23):
            if rng.random() < 0.3:
                fill[25 * e + 0x13] = 0xD
            if rng.random() < 0.3:
                fill[25 * e + 7] = d09f
            if rng.random() < 0.3:
                fill[25 * e + 1] = cf47      # `other == first` (the signed products agree)
        t0a3a = []
        for _ in range(14):      # the words `DS:0A3A + 2 role`: a few values, so cells repeat and the byte `+0xA` is near the threshold 4
            t0a3a += [rng.choice([0, 1, 3, 4, 5, 0xFC, 0xFB, 0x80, rng.randrange(256)]), rng.choice([0, 0, 1, 0xFF])]
        a338 = rng.choice([[255, 1], [1, 255], [255, 255], [1, 1]])
        out.append("sort %s %s %s %d %d %d %d %d %s %s %s" % (" ".join(map(str, ids)), " ".join(map(str, players)), " ".join(map(str, staff)), d09f, d0a0, mode, cf46, cf47,
                                                           " ".join(map(str, t0a3a)), " ".join(map(str, a338)), " ".join(map(str, fill))))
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
        for seg, parts in ((0x0AB9, ["seg_0AB9_%02d.asm" % i for i in range(1, 23)]),
                           (0x1B55, ["seg_1B55_%02d.asm" % i for i in range(1, 13)]),
                           (0x24BC, ["seg_24BC_%02d.asm" % i for i in range(1, 5)]), (0x26C9, ["seg_26C9_%02d.asm" % i for i in range(1, 4)]),
                           (0x232A, ["seg_232A_01.asm"])):
            image.update(t.listing_bytes(seg, parts))
        self.data = t.data_bytes(0, 0xA530)
        uc = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_16)
        uc.mem_map(0, 0x100000)
        for a, b in image.items():
            uc.mem_write(a, bytes([b]))
        for off in STUBBED:
            uc.mem_write(0x0AB9 * 16 + off, b"\xc3")
        self.hole = traps.near(root, 0x0AB9)
        uc.mem_write(0x0AB9 * 16 + self.hole, b"\xf4")
        self.uc = uc

    def run(self, v):
        uc, X = self.uc, self.X
        ids, flat = v[:22], v[22:22 + 22 * 23]
        rest = v[22 + 22 * 23:]
        staff, d09f, d0a0, mode, cf46, cf47, t0a3a, a338, fill = rest[:4], rest[4], rest[5], rest[6], rest[7], rest[8], rest[9:37], rest[37:39], rest[39:]
        ds = DS * 16
        uc.mem_write(ds, bytes(0x10000))
        uc.mem_write(ds, bytes(self.data))
        for ptr, seg in ((0xD7BA, "p8"), (0xD7BE, "p15"), (0xD7C2, "recs"), (0xDCC8, "staff")):
            uc.mem_write(ds + ptr, (0).to_bytes(2, "little") + SEG[seg].to_bytes(2, "little"))
        mem = {k: bytearray(0x10000) for k in SEG}
        for k, pid in enumerate(ids):
            rec = flat[23 * k:23 * k + 23]
            mem["p8"][8 * pid:8 * pid + 8] = bytes(rec[:8])
            mem["p15"][15 * pid:15 * pid + 15] = bytes(rec[8:])
        for club, first, entries in ((A, 0, (5, 6)), (B, 11, (7, 8))):
            at = 62 * (club - 1)
            for k in range(11):
                mem["recs"][at + 2 * k:at + 2 * k + 2] = ids[first + k].to_bytes(2, "little")
            mem["recs"][at + 0x28:at + 0x2A] = entries[0].to_bytes(2, "little")
            mem["recs"][at + 0x2A:at + 0x2C] = entries[1].to_bytes(2, "little")
        for e, b2 in zip((5, 6, 7, 8), staff):
            mem["staff"][4 * e + 2] = b2
        for name, m in mem.items():
            uc.mem_write(SEG[name] * 16, bytes(m))
        uc.mem_write(ds + 0xD6E4, A.to_bytes(2, "little") + B.to_bytes(2, "little"))
        uc.mem_write(ds + 0xD1CE, bytes([1, 1]))
        uc.mem_write(ds + 0xD0C0, (0).to_bytes(2, "little") + MODE_SEG.to_bytes(2, "little"))      # the byte `DS:D0C0` names: the match block's byte 0x17 (F423)
        uc.mem_write(MODE_SEG * 16, bytes([mode]))
        uc.mem_write(ds + 0xD09F, bytes([d09f, d0a0]))
        uc.mem_write(ds + 0xCF46, bytes([cf46, cf47]))
        uc.mem_write(ds + 0x0A3A, bytes(t0a3a))
        uc.mem_write(ds + 0xA338, bytes(a338))
        uc.mem_write(ds + 0xCCEF, bytes(fill[:25 * 23]))
        uc.mem_write(ds + 0xD146, bytes(fill[25 * 23:25 * 23 + 80]))
        uc.mem_write(ds + 0xD197, bytes(fill[25 * 23 + 80:]))
        uc.mem_write(SS * 16, bytes(0x10000))
        sp = 0xFFF0 - 2
        uc.mem_write(SS * 16 + sp, self.hole.to_bytes(2, "little"))
        for reg, val in ((X.UC_X86_REG_SS, SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_DS, DS), (X.UC_X86_REG_ES, DS),
                         (X.UC_X86_REG_CS, 0x0AB9), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, val)
        uc.emu_start(0x0AB9 * 16 + 0x164F, 0x0AB9 * 16 + self.hole, count=5_000_000)
        out = []
        for club in (A, B):
            at = SEG["recs"] * 16 + 62 * (club - 1)
            out += [int.from_bytes(bytes(uc.mem_read(at + 2 * k, 2)), "little") for k in range(11)]
        res = " ".join(map(str, out))
        for lo, n in RANGES:
            res += " " + bytes(uc.mem_read(ds + lo, n)).hex()
        return res


_M = {}


def oracle(research_root, payloads):
    key = str(research_root)
    if key not in _M:
        _M[key] = Machine(research_root)
    return [_M[key].run([int(x) for x in p.split()[1:]]) for p in payloads]
