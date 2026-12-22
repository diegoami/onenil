"""[designed: T174; the rule is archaeology's F284 item 4 (`0AB9:1D3A`)] The move to an available actor against the listing run as machine code (the pass `6B2F` is `T174_a94b`'s).

The oracle runs `0AB9:6B2F` and `0AB9:1D3A` from archaeology's committed listing bytes under Unicorn (docs/handover.md, "Running a routine from the listing's bytes"), with `0E7A`, `4F89`, `4759`, `1CA1`, `048C` and `24BC:0259` run for real.
`232A:022E` (the speaker) is a `retf` stub; `6A7A` runs for real with its screen calls stubbed and no key waiting (O10), and `D5D6` is a stub that counts its calls (the team screen is `T174_team_screen`'s); a run that reaches `A94B` answers `unported` with that address, as the port does. The port answers the same payloads through `week::substitutions::diff`.

  subs|actor  humanA humanB  D6E4(4) 0D56(2) D6E0(2) D6DE(2) D6DD D6E2 D0AE(2) D0B4(2) D09F D146(80) scene(25 x 23)  31 players x (8 + 15 bytes)
  -> `D0BA D09F`, or `unported <address> D0BA`
"""
import importlib.util
import random
from pathlib import Path
import traps  # the shared trap helper (tools/diff/traps.py)

TASK = "T174-1D3A"
RULE = "week::substitutions"
# one comparison of the port flipped, for `diff_rules.py --mutate`: the circle ends at the side's place 11
# the team screen opened only when both hold: an injured side would go on without it
MUTATION = ("season/src/week/substitutions.rs", "if ds[0xDE8A] != 1 || out {", "if ds[0xDE8A] != 1 && out {")

DS, SS = 0x2864, 0x9000
SEG = {"p8": 0x4000, "p15": 0x5000}
CELLS = [(0xD6E4, 4), (0x0D56, 2), (0xD6E0, 2), (0xD6DE, 2), (0xD6DD, 1), (0xD6E2, 1), (0xD0AE, 2), (0xD0B4, 2), (0xD09F, 1), (0xD146, 80), (0xCCEF, 25 * 23)]
STOPS = {0xA94B: "0AB9:A94B"}
# the notice's screen calls and the team screen: (segment, offset) -> the stub's bytes; `D5D6` counts its calls at `MARKER`
MARKER = 0xE900
STUBS = {(0x232A, 0x052F): b"\xca\x08\x00", (0x1B55, 0x0EE3): b"\xca\x06\x00", (0x24BC, 0x19A6): b"\xca\x02\x00", (0x24BC, 0x0C58): b"\x31\xc0\xcb",
         (0x0AB9, 0xD5D6): b"\xfe\x06\x00\xe9\xc2\x02\x00"}


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset); `tools/test_diff_traps.py` checks them against the listing."""
    return [(0x0AB9, traps.near(root, 0x0AB9))]


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for i in range(n):
        op = "subs" if i % 2 else "actor"
        a, b = 3, 9
        humans = rng.choice([(0, 0), (0, 0), (a, 0), (0, b), (a, b)])
        if op == "subs":            # both sides human: the notice's path (a computer side's `A94B` is `T174_a94b`'s)
            humans = (a, b)
        players = []
        for pid in range(1, 32):
            p8 = [rng.randrange(256) for _ in range(8)]
            p15 = [rng.randrange(256) for _ in range(15)]
            p15[8] = rng.choice([100, 100, 100, 1, 0, 0x80, 0xFF])
            p15[0xB] = rng.choice([0, 0, 0, 0x40, 0x80, 0x20, 0x04, 0x02, 0x11])
            if pid in (1, 2, 21, 22):      # `1D3A` ends: each side keeps an available player
                p15[8], p15[0xB] = 100, 0
            players += p8 + p15
        base = rng.choice([[0, 11], [11, 0]])
        scene = []
        for index in range(23):
            rec = [rng.randrange(256) for _ in range(25)]
            rec[0xE], rec[0xF] = rng.randrange(1, 32), 0
            if index in (3, 13):      # every circle `1D3A` can walk holds one of them
                rec[0xE] = rng.choice([1, 2, 21, 22])
            scene += rec
        left = [rng.choice([0, 1, 2, 3]), rng.choice([0, 1, 2, 3])]
        off = [rng.choice([0, 0, 1, left[0]]), rng.choice([0, 0, 1, left[1]])]
        scores = []
        for _ in range(40):
            scores += list(rng.choice([0, 1, 0x30, 0x37, 0x38, 0x39, 0x57, 0x58, 0xFFFF, 0x8000, rng.randrange(65536)]).to_bytes(2, "little"))
        clock = rng.choice([0, 1, 2, 3, 0x22, 0x23, 0x24, rng.randrange(2, 0x23), rng.randrange(2, 0x23)])
        other = rng.choice([0, 0, 1, (-clock) & 0xFFFF])
        actor = rng.randrange(0, 23)
        cells = ([a, 0, b, 0] + base + left + off + [rng.choice([0, 0, 1]), rng.choice([0, 1, 1])] +
                 list(clock.to_bytes(2, "little")) + list(other.to_bytes(2, "little")) + [actor] + scores + scene)
        out.append("%s %d %d %s %s" % (op, humans[0], humans[1], " ".join(map(str, cells)), " ".join(map(str, players))))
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
        for seg, n in ((0x0AB9, 22), (0x1B55, 12), (0x24BC, 4)):
            image.update(t.listing_bytes(seg, ["seg_%04X_%02d.asm" % (seg, i) for i in range(1, n + 1)]))
        self.data = t.data_bytes(0, 0xA530)
        uc = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_16)
        uc.mem_map(0, 0x100000)
        for a, b in image.items():
            uc.mem_write(a, bytes([b]))
        uc.mem_write(0x232A * 16 + 0x022E, b"\xcb")
        for (seg, off), code in STUBS.items():
            uc.mem_write(seg * 16 + off, code)
        self.hole = traps.near(root, 0x0AB9)
        uc.mem_write(0x0AB9 * 16 + self.hole, b"\xf4")
        self.stop = None
        for off in STOPS:
            uc.hook_add(unicorn.UC_HOOK_CODE, self._hook, begin=0x0AB9 * 16 + off, end=0x0AB9 * 16 + off)
        self.uc = uc

    def _hook(self, uc, address, size, user):
        self.stop = STOPS[address - 0x0AB9 * 16]
        uc.emu_stop()

    def run(self, op, v):
        uc, X = self.uc, self.X
        humans, rest = v[:2], v[2:]
        ds = DS * 16
        uc.mem_write(ds, bytes(0x10000))
        uc.mem_write(ds, bytes(self.data))
        for ptr, seg in ((0xD7BA, "p8"), (0xD7BE, "p15")):
            uc.mem_write(ds + ptr, (0).to_bytes(2, "little") + SEG[seg].to_bytes(2, "little"))
        uc.mem_write(ds + 0xDCBA, bytes(humans))
        uc.mem_write(ds + 0xD0BA, b"\0")
        uc.mem_write(ds + 0xDE8A, b"\0")
        uc.mem_write(ds + MARKER, b"\0")
        for ptr in (0xDD58, 0xDD5C):          # the notice's two screens: a page of their own
            uc.mem_write(ds + ptr, (0).to_bytes(2, "little") + (0xC000).to_bytes(2, "little"))
        at = 0
        for lo, n in CELLS:
            uc.mem_write(ds + lo, bytes(rest[at:at + n]))
            at += n
        p8, p15 = bytearray(0x10000), bytearray(0x10000)
        for pid in range(1, 32):
            rec = rest[at + 23 * (pid - 1):at + 23 * pid]
            p8[8 * pid:8 * pid + 8] = bytes(rec[:8])
            p15[15 * pid:15 * pid + 15] = bytes(rec[8:])
        uc.mem_write(SEG["p8"] * 16, bytes(p8))
        uc.mem_write(SEG["p15"] * 16, bytes(p15))
        uc.mem_write(SS * 16, bytes(0x10000))
        sp = 0xFFF0 - 2
        uc.mem_write(SS * 16 + sp, self.hole.to_bytes(2, "little"))
        for reg, val in ((X.UC_X86_REG_SS, SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_DS, DS), (X.UC_X86_REG_ES, DS), (X.UC_X86_REG_CS, 0x0AB9), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, val)
        self.stop = None
        uc.emu_start(0x0AB9 * 16 + (0x6B2F if op == "subs" else 0x1D3A), 0x0AB9 * 16 + self.hole, count=200000)
        if not self.stop and uc.reg_read(X.UC_X86_REG_IP) != self.hole:
            return "cut off at the instruction limit"
        d0ba = uc.mem_read(ds + 0xD0BA, 1)[0]
        if self.stop:
            return "unported %s %d" % (self.stop, d0ba)
        return "%d %d %d %d" % (d0ba, uc.mem_read(ds + 0xD09F, 1)[0], uc.mem_read(ds + 0xDE8A, 1)[0], uc.mem_read(ds + MARKER, 1)[0])


_M = {}


def oracle(research_root, payloads):
    key = str(research_root)
    if key not in _M:
        _M[key] = Machine(research_root)
    return [_M[key].run(p.split()[0], [int(x) for x in p.split()[1:]]) for p in payloads]
