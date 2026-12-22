"""[designed: T173; the rule is archaeology's F161 item 1, F156 item 4] `0AB9:E5EF(frame, shown)` against the listing run as machine code.

The oracle runs `0AB9:E5EF` from archaeology's committed listing bytes under Unicorn (docs/handover.md, "Running a routine from the
listing's bytes"); nothing is stubbed. The port answers the same payloads through `week::prepare::diff`.

  prep shown index club week kind opponent venue  ->  gate `DS:D6DD`, `DS:D086` (word), `DS:D6E6` (word), `DS:D6E4` (word),
                                                      `DS:0D29`, the caller's frame byte [frame - 7]
"""
import importlib.util
import random
from pathlib import Path
import traps  # the shared trap helper (tools/diff/traps.py)

TASK = "T173"
RULE = "week::prepare"
# one comparison of the port flipped, for `diff_rules.py --mutate`: the testimonial (kind 9) no longer closes the gate (F161 item 1)
MUTATION = ("season/src/week/prepare.rs", "matches!(kind, 1 | 2 | 9)", "matches!(kind, 1 | 2)")

DS, SS = 0x2864, 0x9000
CAL = 0x5000
FRAME = 0x8000


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset); `tools/test_diff_traps.py` checks them against the listing."""
    return [(0x0AB9, traps.near(root, 0x0AB9))]


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for _ in range(n):
        shown = rng.randrange(2)
        club = rng.choice([1, 2, 80, 175, 176, rng.randrange(1, 177)])
        week = rng.choice([1, 2, 58, rng.randrange(1, 59)])
        kind = rng.choice([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 9, 10, 255, rng.randrange(256)])
        opp = rng.choice([0, 1, rng.randrange(256)])
        venue = rng.choice([0, 1, 2, 0x10, 0x11, 0x21, 0xF1, rng.randrange(256)])
        out.append(f"prep {shown} {rng.randrange(1, 177)} {club} {week} {kind} {opp} {venue}")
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
        self.u, self.X = unicorn, X
        image = _t256(root).listing_bytes(0x0AB9, ["seg_0AB9_21.asm"])
        uc = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_16)
        uc.mem_map(0, 0x100000)
        for a, b in image.items():
            uc.mem_write(a, bytes([b]))
        self.hole = traps.near(root, 0x0AB9)
        uc.mem_write(0x0AB9 * 16 + self.hole, b"\xf4")
        self.uc = uc

    def prep(self, shown, index, club, week, kind, opp, venue):
        uc, X = self.uc, self.X
        ds = DS * 16
        uc.mem_write(ds, bytes(0x10000))
        uc.mem_write(ds + 0xD7CA, (0).to_bytes(2, "little") + CAL.to_bytes(2, "little"))
        uc.mem_write(CAL * 16, bytes(0x10000))
        at = 174 * (club - 1) + 3 * (week - 1)
        uc.mem_write(CAL * 16 + at, bytes([kind, opp, venue]))
        uc.mem_write(ds + 0xD4FB + index, bytes([club]))   # the listed club of the caller's index (DS:D4FC is the first)
        uc.mem_write(SS * 16, bytes(0x10000))
        uc.mem_write(SS * 16 + FRAME + 6, week.to_bytes(2, "little"))
        uc.mem_write(SS * 16 + FRAME - 2, index.to_bytes(2, "little"))
        sp = 0xFFF0
        for w in (shown, FRAME, self.hole):                      # shown first, the frame pointer last (bp + 4), then the return address
            sp -= 2
            uc.mem_write(SS * 16 + sp, (w & 0xFFFF).to_bytes(2, "little"))
        for reg, v in ((X.UC_X86_REG_SS, SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_DS, DS), (X.UC_X86_REG_ES, DS),
                       (X.UC_X86_REG_CS, 0x0AB9), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, v)
        uc.emu_start(0x0AB9 * 16 + 0xE5EF, 0x0AB9 * 16 + self.hole, count=10_000)
        rd = lambda off, n: int.from_bytes(bytes(uc.mem_read(ds + off, n)), "little")
        frame7 = bytes(uc.mem_read(SS * 16 + FRAME - 7, 1))[0]
        return f"{rd(0xD6DD, 1)} {rd(0xD086, 2)} {rd(0xD6E6, 2)} {rd(0xD6E4, 2)} {rd(0x0D29, 1)} {frame7}"


_M = {}


def oracle(research_root, payloads):
    key = str(research_root)
    if key not in _M:
        _M[key] = Machine(research_root)
    m = _M[key]
    return [m.prep(*[int(x) for x in p.split()[1:]]) for p in payloads]
