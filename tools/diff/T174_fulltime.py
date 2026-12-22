"""[designed: T174; the rules are archaeology's F279 items 1-2 (`7D53`, `7DD3`), F369 (`B570`), F380 item 6] The half-time and the shown match's tail against the listing run as machine code.

The oracle is `T174_dd02`'s (the same stubs). `half` runs `0AB9:7D53` and `7DD3` with its match driver `7C3F` stubbed and `D1CB` clear; `tail` runs `0AB9:B570` and `1998:0C7A`. The port answers the same payloads through `week::short_step::diff`.

  half|tail  (as `step`)  -> as `step`, then the 22 players' 8-byte rows, CF53 D0BE(2) D0BA D18 D91
"""
import T174_dd02 as step_spec
import traps  # the shared trap helper (tools/diff/traps.py)

TASK = "T174-7DD3"
RULE = "week::short_step"
# one comparison of the port flipped, for `diff_rules.py --mutate`: the half-time rest reaches the byte 30
MUTATION = ("season/src/week/fulltime.rs", "(1..=30).contains", "(1..=29).contains")


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset); `tools/test_diff_traps.py` checks them against the listing."""
    return [(0x0AB9, traps.near(root, 0x0AB9))]


def states(n, seed):
    import random
    rng = random.Random(seed)
    out = []
    width = 4 + sum(length for _, length in step_spec.CELLS) + 4
    for i, payload in enumerate(step_spec.states(n, seed)):
        v = [int(x) for x in payload.split()[1:]]
        for k in range(22):                     # fitness around the rest's bounds, kinds with 0xD, forms around 1 ..= 0x20
            row = width + 23 * k
            v[row + 6] = rng.choice([0xD, 0xD, v[row + 6]])
            v[row + 8 + 8] = rng.choice([1, 29, 30, 31, 0, 0x80, v[row + 8 + 8]])
            v[row + 8 + 6] = rng.choice([0, 1, 3, 4, 0x20, v[row + 8 + 6]])
        d074 = 4 + sum(length for _, length in step_spec.CELLS[:[lo for lo, _ in step_spec.CELLS].index(0xD074)])
        v[d074] = 1                            # the watched match (`D074` = 0) is not ported
        out.append(("half " if i % 2 else "tail ") + " ".join(map(str, v)))
    return out


class Machine(step_spec.Machine):
    def __init__(self, root):
        super().__init__(root)
        self.uc.mem_write(0x0AB9 * 16 + 0x7C3F, b"\xc3")

    def run(self, op, v):
        head = super().run(v, entry=[0x7D53, 0x7DD3] if op == "half" else [0xB570, (0x1998, 0x0C7A)])
        if head.startswith(("unported", "cut off")):
            return head
        uc, ds = self.uc, step_spec.DS * 16
        out = bytearray()
        for pid in step_spec.IDS:
            out += uc.mem_read(step_spec.SEG["p8"] * 16 + 8 * pid, 8)
        for at, n in ((0xCF53, 1), (0xD0BE, 2), (0xD0BA, 1), (0x0D18, 1), (0x0D91, 1)):
            out += uc.mem_read(ds + at, n)
        return head + out.hex()


_M = {}


def oracle(research_root, payloads):
    key = str(research_root)
    if key not in _M:
        _M[key] = Machine(research_root)
    return [_M[key].run(p.split()[0], [int(x) for x in p.split()[1:]]) for p in payloads]
