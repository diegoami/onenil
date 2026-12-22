"""[designed: T174; the rule is archaeology's F373 (`0AB9:AEB8`, T378), with F365 (`8663`)] The substitute who comes on against the listing run as machine code.

The oracle is `T174_a94b`'s (the same stubs; `ADD0`'s two names are a screen), running `0AB9:AEB8(side, cell, x)` with `00D5`, `0E7A`, `0F94`, `8663`, `67D0`, `53FB`, `186C`, `4F89` and `164F` real. The port answers the same payloads through `week::short_step::diff`'s `on`.

  on  (as `step`; the record is `D09F`, the other place is 12 + record % 5)  -> as `T174_a94b`'s
"""
import random
import T174_a94b as pass_spec
import T174_dd02 as step_spec
import traps  # the shared trap helper (tools/diff/traps.py)

TASK = "T174-AEB8"
RULE = "week::short_step"
# one comparison of the port flipped, for `diff_rules.py --mutate`: a substitution is used up unless the goalkeeper's free one is taken
MUTATION = ("season/src/week/substitute.rs", "&& ds[0xD6DE + side] == 0\n", "&& ds[0xD6DE + side] != 0\n")


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset); `tools/test_diff_traps.py` checks them against the listing."""
    return [(0x0AB9, traps.near(root, 0x0AB9))]


def states(n, seed):
    rng = random.Random(seed)
    at = {lo: 4 + sum(length for _, length in step_spec.CELLS[:i]) for i, (lo, _) in enumerate(step_spec.CELLS)}
    out = []
    for payload in pass_spec.states(n, seed):
        v = [int(x) for x in payload.split()[1:]]
        v[at[0xD09F]] = rng.randrange(1, 23)
        v[2], v[3] = rng.choice([(0, 0), (3, 0), (0, 9), (3, 9)])          # human sides too
        v[at[0xD6DD]] = rng.choice([0, 1])
        out.append("on " + " ".join(map(str, v)))
    return out


_M = {}


def oracle(research_root, payloads):
    key = str(research_root)
    if key not in _M:
        _M[key] = pass_spec.Machine(research_root)
    return [_M[key].run([int(x) for x in p.split()[1:]], "on") for p in payloads]
