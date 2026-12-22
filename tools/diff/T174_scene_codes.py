"""[designed: T174; the rules are archaeology's F287 (`0207`, `02D7`, `03BB`), F281 (`0143`, `033E`), F260 (`1CBB`, `1CD6`, `1ECC`, `0000`)] The scene codes `0AB9:03BB` against the listing run as machine code.

The oracle runs `0AB9:03BB` from archaeology's committed listing bytes under Unicorn (docs/handover.md, "Running a routine from the listing's bytes"); nothing is stubbed (the byte the far pointer `DS:D0C0` names is
a mapped segment holding the state's mode). The data segment is archaeology's committed hex listing, over which the state writes its cells. The port answers the same payloads through `week::scene_codes::diff`.

  codes mode  role(1 ..= 23)  scene entries (25 x 23 bytes at CCEF)  line records (21 bytes at CF2E)  D09F  D0AC  D0AE(2)  D0C8(4)  0D56(2)  096A(6)  A338(2)  8716(24)
  -> the scene entries and the line records after the call, as hex
"""
import importlib.util
import random
from pathlib import Path
import traps  # the shared trap helper (tools/diff/traps.py)

TASK = "T174-03BB"
RULE = "week::scene_codes"
# one comparison of the port flipped, for `diff_rules.py --mutate`: the direction's `turned` test (F260 item 2)
MUTATION = ("season/src/week/scene_codes.rs", "i32::from(word(ds, TURN_WORD)) > i32::from(ds[TURN_BYTE] as i8);\n    let side = side_of(ds[rec + 7]);",
            "i32::from(word(ds, TURN_WORD)) >= i32::from(ds[TURN_BYTE] as i8);\n    let side = side_of(ds[rec + 7]);")

DS, SS = 0x2864, 0x9000
MODE_SEG = 0xB000
P8_SEG = 0x4000
CELLS = [(0xCCEF, 25 * 23), (0xCF2E, 21), (0xD09F, 1), (0xD0AC, 1), (0xD0AE, 2), (0xD0C8, 4), (0x0D56, 2), (0x096A, 6), (0xA338, 2), (0x8716, 24)]


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset); `tools/test_diff_traps.py` checks them against the listing."""
    return [(0x0AB9, traps.near(root, 0x0AB9))]


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for _ in range(n):
        mode = rng.choice([0, 1, 2, 3, 4])
        roles = [rng.randrange(0, 24) for _ in range(23)]
        entries = []
        for i in range(23):
            rec = [rng.randrange(256) for _ in range(25)]
            rec[7] = i if rng.random() < 0.9 else rng.randrange(23)
            rec[0xE], rec[0xF] = rng.randrange(1, 24), 0
            for k in (0, 2):                # positions: small ranges, so the equal bytes and the signed tests are visited
                rec[k] = rng.choice([0, 1, 2, 0xFE, 0xFF, rng.randrange(256)])
                rec[k + 1] = rng.choice([0, 1, 2, 0xFE, 0xFF, rng.randrange(256)])
            entries += rec
        line = []
        for _ in range(3):
            w = [rng.choice([0, 1, 0xFF, rng.randrange(256)]) for _ in range(4)]
            line += w + [rng.randrange(256) for _ in range(3)]
        d09f = rng.choice([0, 1, 5, 11, 12, 13, 22, rng.randrange(256)])
        d0ac = rng.choice([0, 1, 0x7F, 0x80, 0xFF, rng.randrange(256)])
        d0ae = rng.choice([0, 1, 0x7F, 0x80, 0xFFFF, rng.randrange(65536)])
        colours = [rng.randrange(256) for _ in range(4)]
        d56 = [rng.choice([0, 11, rng.randrange(256)]), rng.choice([0, 11, rng.randrange(256)])]
        t96 = [rng.choice([1, 140, 150, rng.randrange(256)]) for _ in range(6)]
        a338 = rng.choice([[255, 1], [1, 255], [255, 255], [1, 1]])
        t87 = [rng.randrange(256) for _ in range(24)]
        out.append("codes %d %s %s %s %d %d %d %d %s %s %s %s %s" % (
            mode, " ".join(map(str, roles)), " ".join(map(str, entries)), " ".join(map(str, line)), d09f, d0ac, d0ae & 0xFF, d0ae >> 8,
            " ".join(map(str, colours)), " ".join(map(str, d56)), " ".join(map(str, t96)), " ".join(map(str, a338)), " ".join(map(str, t87))))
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
        image = t.listing_bytes(0x0AB9, ["seg_0AB9_01.asm", "seg_0AB9_03.asm"])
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
        mode, roles, rest = v[0], v[1:24], v[24:]
        ds = DS * 16
        uc.mem_write(ds, bytes(0x10000))
        uc.mem_write(ds, bytes(self.data))
        uc.mem_write(ds + 0xD7BA, (0).to_bytes(2, "little") + P8_SEG.to_bytes(2, "little"))
        p8 = bytearray(0x400)
        for pid, role in enumerate(roles, 1):
            p8[8 * pid + 6] = role
        uc.mem_write(P8_SEG * 16, bytes(p8))
        uc.mem_write(ds + 0xD0C0, (0).to_bytes(2, "little") + MODE_SEG.to_bytes(2, "little"))
        uc.mem_write(MODE_SEG * 16, bytes([mode]))
        at = 0
        for lo, n in CELLS:
            uc.mem_write(ds + lo, bytes(rest[at:at + n]))
            at += n
        uc.mem_write(SS * 16, bytes(0x10000))
        sp = 0xFFF0 - 2
        uc.mem_write(SS * 16 + sp, self.hole.to_bytes(2, "little"))
        for reg, val in ((X.UC_X86_REG_SS, SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_DS, DS), (X.UC_X86_REG_ES, DS),
                         (X.UC_X86_REG_CS, 0x0AB9), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, val)
        uc.emu_start(0x0AB9 * 16 + 0x03BB, 0x0AB9 * 16 + self.hole, count=2_000_000)
        return " ".join(bytes(uc.mem_read(ds + lo, n)).hex() for lo, n in ((0xCCEF, 25 * 23), (0xCF2E, 21)))


_M = {}


def oracle(research_root, payloads):
    key = str(research_root)
    if key not in _M:
        _M[key] = Machine(research_root)
    return [_M[key].run([int(x) for x in p.split()[1:]]) for p in payloads]
