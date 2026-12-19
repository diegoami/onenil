"""[designed: T168; the rule is T169's] Step 13 of the week, `01EF:4F00-4F7D`, against the listing run as machine code.

A payload is `week human1 human2 k1..k176 s1..s176` (tools/step13_oracle.py); the answer is the 176 flag bytes.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import step13_oracle as s13  # noqa: E402

TASK = "T169"
RULE = "week"
# one comparison of the port flipped, for `diff_rules.py --mutate`: the final week 57 becomes 58
MUTATION = ("season/src/week/mod.rs", "matches!(next, 37 | 51 | 57)", "matches!(next, 37 | 51 | 58)")


def states(n, seed):
    return [" ".join(map(str, [w, *h, *k, *s])) for w, h, k, s in s13.states(n, seed)]


def oracle(research_root, payloads):
    machine = s13.Step13(research_root)
    out = []
    for p in payloads:
        v = [int(x) for x in p.split()]
        out.append(" ".join(map(str, machine.run(v[0], v[1:3], v[3:179], v[179:355]))))
    return out
