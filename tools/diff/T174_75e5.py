"""[designed: T174; the rule is archaeology's F278 item 3 (`0AB9:759A`, `75E5`)] The reset of the line records against the listing run as machine code.

The oracle runs `0AB9:75E5` (with `759A`, `1ECC` and `1CBB` real) from archaeology's committed listing bytes under Unicorn (docs/handover.md, "Running a routine from the listing's bytes"); nothing is stubbed. The port answers the same payloads through `week::lines::diff`.

  lines  D056(2) D0AC D0AE(2) A338(2) CF2E(24) 23 x the records' byte +7
  -> CF2E .. +24
"""
import importlib.util
import random
from pathlib import Path
import traps  # the shared trap helper (tools/diff/traps.py)

TASK = "T174-75E5"
RULE = "week::lines"
# one comparison of the port flipped, for `diff_rules.py --mutate`: the line stands at eight times the direction
MUTATION = ("season/src/week/lines.rs", "(d * 8) as u8", "(d * 7) as u8")

DS, SS = 0x2864, 0x9000


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset); `tools/test_diff_traps.py` checks them against the listing."""
    return [(0x0AB9, traps.near(root, 0x0AB9))]


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for _ in range(n):
        d056 = rng.choice([[0, 11], [11, 0]])
        half = rng.choice([0x2D, 0, 0x80, 0xFF, rng.randrange(256)])
        clock = list(rng.choice([0, 0x2D, 0x2E, 0x5B, rng.randrange(65536)]).to_bytes(2, "little"))
        a338 = rng.choice([[255, 1], [1, 255], [rng.randrange(256), rng.randrange(256)]])
        lines = [rng.randrange(256) for _ in range(24)]
        numbers = [rng.choice([i, rng.randrange(256)]) for i in range(23)]
        out.append("lines " + " ".join(map(str, d056 + [half] + clock + a338 + lines + numbers)))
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
        for k in range(1, 23):
            image.update(t.listing_bytes(0x0AB9, ["seg_0AB9_%02d.asm" % k]))
        uc = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_16)
        uc.mem_map(0, 0x100000)
        for a, b in image.items():
            uc.mem_write(a, bytes([b]))
        self.hole = traps.near(root, 0x0AB9)
        uc.mem_write(0x0AB9 * 16 + self.hole, b"\xf4")
        self.uc = uc

    def run(self, v):
        uc, X = self.uc, self.X
        ds = DS * 16
        uc.mem_write(ds, bytes(0x10000))
        for k, at in enumerate((0x0D56, 0x0D57, 0xD0AC, 0xD0AE, 0xD0AF, 0xA338, 0xA339)):
            uc.mem_write(ds + at, bytes([v[k]]))
        uc.mem_write(ds + 0xCF2E, bytes(v[7:31]))
        for i in range(23):
            uc.mem_write(ds + 0xCCEF + 25 * i + 7, bytes([v[31 + i]]))
        uc.mem_write(SS * 16, bytes(0x10000))
        sp = 0xFFF0 - 2
        uc.mem_write(SS * 16 + sp, self.hole.to_bytes(2, "little"))
        for reg, val in ((X.UC_X86_REG_SS, SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_DS, DS), (X.UC_X86_REG_ES, DS), (X.UC_X86_REG_CS, 0x0AB9), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, val)
        uc.emu_start(0x0AB9 * 16 + 0x75E5, 0x0AB9 * 16 + self.hole, count=10000)
        return bytes(uc.mem_read(ds + 0xCF2E, 24)).hex()


_M = {}


def oracle(research_root, payloads):
    key = str(research_root)
    if key not in _M:
        _M[key] = Machine(research_root)
    return [_M[key].run([int(x) for x in p.split()[1:]]) for p in payloads]
