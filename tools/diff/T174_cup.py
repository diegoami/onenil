"""[designed: T174; the rule is archaeology's F317 (`0AB9:E87A`, `1B55:73D5`)] The cup weeks' tail against the listing run as machine code.

The oracle runs `0AB9:E87A` (with `1B55:73D5` real) from archaeology's committed listing bytes under Unicorn (docs/handover.md, "Running a routine from the listing's bytes"), the data segment from archaeology's committed hex listing; `72D6` (ported: `tools/diff/T174_final.py`) is stubbed,
and each call answers with the club and its words. The port answers the same payloads through `week::cup_tail::diff`.

  cup  week state n  n list bytes  n calendar kinds (of each listed club this week)
  -> `ok`, or `club kind slot raise` for each call of `72D6`
"""
import importlib.util
import random
from pathlib import Path
import traps  # the shared trap helper (tools/diff/traps.py)

TASK = "T174-E87A"
RULE = "week::cup_tail"
# one comparison of the port flipped, for `diff_rules.py --mutate`: one of the five weeks `73D5` acts on
MUTATION = ("season/src/week/cup_tail.rs", "(0x39, 6, 6, 6),", "(0x38, 6, 6, 6),")

DS, SS = 0x2864, 0x9000
SEG = {"cal": 0x6000, "state": 0xB000}


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset); `tools/test_diff_traps.py` checks them against the listing."""
    return [(0x0AB9, traps.near(root, 0x0AB9))]


def _t256(root):
    spec = importlib.util.spec_from_file_location("archaeology_t256_oracle", Path(root) / "runs/T256/oracle.py")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for _ in range(n):
        week = rng.randrange(1, 0x3B)
        state = rng.choice([0x25, 0x30, 0x33, 0x35, 0x39, week, rng.randrange(1, 0x3B)])
        count = rng.choice([0, 1, 1, 2, 3, 8])
        clubs = rng.sample(range(1, 176), count)
        kinds = [rng.randrange(8) for _ in range(count)]
        # the table `DS:0D0C` holds the week each kind is due: aim some states at it
        if count and rng.random() < 0.7:
            week = rng.choice(DUE)
            state = rng.choice([state, 0x25, 0x30, 0x33, 0x35, 0x39])
        out.append("cup %d %d %d %s %s" % (week, state, count, " ".join(map(str, clubs)), " ".join(map(str, kinds))))
    return out


DUE = []


class Machine:
    def __init__(self, root):
        import unicorn
        from unicorn import x86_const as X
        self.unicorn, self.X = unicorn, X
        t = _t256(root)
        image = {}
        for seg, parts in ((0x0AB9, ["seg_0AB9_22.asm"]), (0x1B55, ["seg_1B55_11.asm"])):
            image.update(t.listing_bytes(seg, parts))
        self.data = t.data_bytes(0, 0xA530)
        uc = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_16)
        uc.mem_map(0, 0x100000)
        for a, b in image.items():
            uc.mem_write(a, bytes([b]))
        self.hole = traps.near(root, 0x0AB9)
        uc.mem_write(0x0AB9 * 16 + self.hole, b"\xf4")
        self.calls = []
        uc.hook_add(unicorn.UC_HOOK_CODE, self._hook, begin=0x1B55 * 16 + 0x72D6, end=0x1B55 * 16 + 0x72D6)
        self.uc = uc

    def _hook(self, uc, address, size, user):
        X = self.X
        sp = uc.reg_read(X.UC_X86_REG_SP)
        ret, frame, raise_, slot, kind = (int.from_bytes(uc.mem_read(SS * 16 + sp + 2 * i, 2), "little") for i in range(5))
        club = uc.mem_read(SS * 16 + frame + 8, 1)[0]
        self.calls += [club, kind & 0xFF, slot & 0xFF, raise_ & 0xFF]
        uc.reg_write(X.UC_X86_REG_SP, sp + 2 + 8)
        uc.reg_write(X.UC_X86_REG_IP, ret)

    def run(self, v):
        uc, X = self.uc, self.X
        week, state, count = v[:3]
        clubs, kinds = v[3:3 + count], v[3 + count:]
        ds = DS * 16
        uc.mem_write(ds, bytes(0x10000))
        uc.mem_write(ds, bytes(self.data))
        for ptr, seg in ((0xD7CA, "cal"), (0xD7D2, "state")):
            uc.mem_write(ds + ptr, (0).to_bytes(2, "little") + SEG[seg].to_bytes(2, "little"))
        uc.mem_write(SEG["cal"] * 16, bytes(0x10000))
        uc.mem_write(SEG["state"] * 16, bytes([state]))
        for club, kind in zip(clubs, kinds):
            uc.mem_write(SEG["cal"] * 16 + 174 * club + 3 * week - 177, bytes([kind]))
        uc.mem_write(ds + 0xD686, count.to_bytes(2, "little"))
        uc.mem_write(ds + 0xD4FC, bytes(clubs))
        uc.mem_write(SS * 16, bytes(0x10000))
        # the nested routine takes its parent's frame pointer; the week is the parent's word `[frame + 6]`
        frame = 0x8000
        uc.mem_write(SS * 16 + frame + 6, week.to_bytes(2, "little"))
        sp = 0xFFF0
        for word in (frame, self.hole):
            sp -= 2
            uc.mem_write(SS * 16 + sp, word.to_bytes(2, "little"))
        for reg, val in ((X.UC_X86_REG_SS, SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_DS, DS), (X.UC_X86_REG_ES, DS), (X.UC_X86_REG_CS, 0x0AB9), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, val)
        self.calls = []
        uc.emu_start(0x0AB9 * 16 + 0xE87A, 0x0AB9 * 16 + self.hole, count=100000)
        return " ".join(map(str, self.calls)) or "ok"


_M = {}


def _due(root):
    """The weeks `DS:0D0C` names for the kinds 0 ..= 7, read from the listing's data."""
    data = _t256(root).data_bytes(0, 0xA530)
    return [data[0x0D0C + k] for k in range(8) if 0 < data[0x0D0C + k] < 0x3B]


def oracle(research_root, payloads):
    key = str(research_root)
    if key not in _M:
        _M[key] = Machine(research_root)
    return [_M[key].run([int(x) for x in p.split()[1:]]) for p in payloads]


DUE.extend(_due(Path(__file__).resolve().parents[2] / ".cache/research") if (Path(__file__).resolve().parents[2] / ".cache/research/runs/T256/oracle.py").is_file() else [1])
