"""[designed: T174; the rules are archaeology's F364 (`0AB9:7C3F`), F279 item 3 (`7B7B`), F329 (`DD02`)] The match driver to the half's end, with the clock, against the listing run as machine code.

The oracle is `T174_dd02`'s (the same stubs and stops; also the whistle `1998:01E0`, `00D6` and the event's display `09BD`), running `0AB9:7C3F` with `D074` set: `6B2F`, `1D3A`, then `DD02` and `7B7B` until the clock says the half has ended.
The port answers the same payloads through `week::short_step::diff`'s `drive`.

  drive  (as `step`, with `D074` set, a short half so a run ends)
  -> as `step`, then D0AE(2) D0B2(2) D0B4(2) D0B9 D0BA CF51(2) CF53 D09F D146(80) D1C0(4) 0380(2) A530(56)
"""
import random
import T174_dd02 as step_spec
import traps  # the shared trap helper (tools/diff/traps.py)

TASK = "T174-7C3F"
RULE = "week::short_step"
# one comparison of the port flipped, for `diff_rules.py --mutate`: the elapsed minutes stop at 0x80
MUTATION = ("season/src/week/short_step.rs", "if elapsed < 0x80 {", "if elapsed < 2 {")

EXTRA = {(0x1998, 0x00D6): b"\xca\x02\x00"}
TAIL = ((0xD0AE, 2), (0xD0B2, 2), (0xD0B4, 2), (0xD0B9, 2), (0xCF51, 2), (0xCF53, 1), (0xD09F, 1), (0xD146, 80), (0xD1C0, 4), (0x0380, 2), (0xA530, 56))


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset); `tools/test_diff_traps.py` checks them against the listing."""
    return [(0x0AB9, traps.near(root, 0x0AB9))]


def states(n, seed):
    rng = random.Random(seed)
    out = []
    at = {}
    offset = 4
    for lo, length in step_spec.CELLS:
        at[lo] = offset
        offset += length
    for payload in step_spec.states(n, seed):
        v = [int(x) for x in payload.split()[1:]]

        def put(lo, *values):
            v[at[lo]:at[lo] + len(values)] = values

        half = rng.choice([0, 0x2D, 1, 30, 0x80, 0xFF])
        left = (half if half < 0x80 else 0) + rng.choice([0, 1, 2, 3, 6])
        added = rng.choice([0, 0, 1, 2])
        put(0xD6E2, 0)          # no substitution notice here: over a long half it can open the team screen (`T174_subs`, `T174_dd02`)
        put(0xD0AC, half)
        put(0xD0AE, left, 0)
        put(0xD0B4, added, 0)
        # mostly no drawn minute equals the clock, so the loop reaches the half's end
        goal = rng.choice([0x60, 0x60, 0x60, rng.randrange(0, 90)])
        put(0xD0B2, goal, 0)
        put(0xD074, 1, rng.choice([0, 1]))
        put(0xD0B9, 0)
        put(0xD1CA, 0)
        if half >= 0x80:          # such a byte never equals the clock: only the full time ends the loop
            put(0xD0AE, rng.choice([0, 1, 3]), 0)
        out.append("drive " + " ".join(map(str, v)))
    return out


class Machine(step_spec.Machine):
    def __init__(self, root):
        super().__init__(root)
        for (seg, off), code in EXTRA.items():
            self.uc.mem_write(seg * 16 + off, code)

    def run(self, v):
        head = super().run(v, entry=0x7C3F)
        if head.startswith(("unported", "cut off")):
            return head
        ds = step_spec.DS * 16
        return head + b"".join(bytes(self.uc.mem_read(ds + lo, n)) for lo, n in TAIL).hex()


_M = {}


def oracle(research_root, payloads):
    key = str(research_root)
    if key not in _M:
        _M[key] = Machine(research_root)
    return [_M[key].run([int(x) for x in p.split()[1:]]) for p in payloads]
