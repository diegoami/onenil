"""[designed: T174; the rules are archaeology's F353 (`0AB9:52B6`), F284 (`5267`), F287 item 6 (`4F95`), F338 (`A4F2`), F279 item 6] What follows a goal against the listing run as machine code.

The oracle is `T174_dd02`'s (the same stubs and stops), running `0AB9:52B6` alone with any actor, the goalkeepers among them. The port answers the same payloads through `week::short_step::diff`'s `after`.

  after  (as `step`)  -> as `step`
"""
import T174_dd02 as step_spec
import traps  # the shared trap helper (tools/diff/traps.py)

TASK = "T174-52B6"
RULE = "week::short_step"
# one comparison of the port flipped, for `diff_rules.py --mutate`: the score margin that changes three flags
MUTATION = ("season/src/week/goal.rs", "} else if margin == 2 {", "} else if margin == 3 {")


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset); `tools/test_diff_traps.py` checks them against the listing."""
    return [(0x0AB9, traps.near(root, 0x0AB9))]


def states(n, seed):
    return ["after " + p.split(" ", 1)[1] for p in step_spec.states(n, seed)]


_M = {}


def oracle(research_root, payloads):
    key = str(research_root)
    if key not in _M:
        _M[key] = step_spec.Machine(research_root)
    return [_M[key].run([int(x) for x in p.split()[1:]], entry=0x52B6) for p in payloads]
