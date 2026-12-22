"""[designed: T213; the rule is archaeology's F276 item 2, `runs/T281`] The kit colours `0AB9:88DA` against the listing run as machine code.

The oracle runs `0AB9:88DA` from archaeology's committed listing bytes under Unicorn (docs/handover.md, "Running a routine from the listing's bytes");
nothing is stubbed. The port answers the same payloads through `week::kit_colours::diff`.

  kit home away  h0 h1 h2  a0 a1 a2   ->  `DS:D0C8 D0C9 D0CA D0CB`
      the clubs' words `D6E4` (home) and `D6E6` (away) and the three-byte kit entries at `DS:DA93 + 3 club` (a club playing itself reads the away bytes)
"""
import importlib.util
import random
from pathlib import Path
import traps  # the shared trap helper (tools/diff/traps.py)

TASK = "T213"
RULE = "week::kit_colours"
# one comparison of the port flipped, for `diff_rules.py --mutate`: the home colour is replaced on the away clash only when the second colour differs (F276: the first test)
MUTATION = ("season/src/week/kit_colours.rs", "if machine.u8(COLOURS + 1) == machine.u8(COLOURS) {",
            "if machine.u8(COLOURS + 1) == machine.u8(COLOURS + 2) {")

DS = 0x2864


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset); `tools/test_diff_traps.py` checks them against the listing."""
    return [(0x0AB9, traps.near(root, 0x0AB9))]


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for _ in range(n):
        home, away = rng.sample(range(1, 177), 2) if rng.random() < 0.9 else (5, 5)
        pal = rng.choice([2, 3, 4, 16])             # a small palette: the clashes the three tests turn on
        v = [rng.randrange(pal) for _ in range(6)]
        out.append("kit %d %d %s" % (home, away, " ".join(map(str, v))))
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
        image = _t256(root).listing_bytes(0x0AB9, ["seg_0AB9_14.asm"])
        uc = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_16)
        uc.mem_map(0, 0x100000)
        for a, b in image.items():
            uc.mem_write(a, bytes([b]))
        self.hole = traps.near(root, 0x0AB9)
        uc.mem_write(0x0AB9 * 16 + self.hole, b"\xf4")
        self.uc = uc

    def run(self, v):
        uc, X = self.uc, self.X
        home, away = v[:2]
        ds = DS * 16
        uc.mem_write(ds, bytes(0x10000))
        uc.mem_write(ds + 0xD6E4, home.to_bytes(2, "little"))
        uc.mem_write(ds + 0xD6E6, away.to_bytes(2, "little"))
        uc.mem_write(ds + 0xDA93 + 3 * home, bytes(v[2:5]))
        uc.mem_write(ds + 0xDA93 + 3 * away, bytes(v[5:8]))
        uc.mem_write(0x9000 * 16, bytes(0x10000))
        sp = 0xFFF0 - 2
        uc.mem_write(0x9000 * 16 + sp, self.hole.to_bytes(2, "little"))
        for reg, val in ((X.UC_X86_REG_SS, 0x9000), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_DS, DS), (X.UC_X86_REG_ES, DS),
                         (X.UC_X86_REG_CS, 0x0AB9), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, val)
        uc.emu_start(0x0AB9 * 16 + 0x88DA, 0x0AB9 * 16 + self.hole, count=1000)
        return " ".join(str(b) for b in bytes(uc.mem_read(ds + 0xD0C8, 4)))


_M = {}


def oracle(research_root, payloads):
    key = str(research_root)
    if key not in _M:
        _M[key] = Machine(research_root)
    return [_M[key].run([int(x) for x in p.split()[1:]]) for p in payloads]
