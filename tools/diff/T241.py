"""[designed: T241] The native week's team repair against archaeology's declared policy (owner O8).

The oracle imports `runtime/emul/team_selection.py` and calls its `plan(roster, players, fill_empty=True)` (`first-eligible-remaining-v2`) with its own `reasons`
of each player's fitness and status bytes. Payload (season/src/week/team_repair.rs `diff`): `plan id1 .. id20 fitness1 status1 .. fitness20 status20`; the answer
is `refuse`, or the exchanges `outgoing:incoming` followed by the twenty words. No original byte is read.
"""
import importlib.util
import random
import sys
from pathlib import Path

TASK = "T241"
RULE = "week::team_repair"
# one comparison of the port changed, for `diff_rules.py --mutate`: the first starting place is never taken for an ineligible starter (a change that still ends:
# a flip that lets an ineligible player back onto the field would exchange for ever)
MUTATION = ("season/src/week/team_repair.rs", ".find(|&o| slots[o] != 0 && !eligible(slots[o]))",
            ".find(|&o| o > 0 && slots[o] != 0 && !eligible(slots[o]))")

def states(n, seed):
    rng = random.Random(seed)
    out = []
    for i in range(n):
        ids = rng.sample(range(1, 3900), 20)
        empties = rng.choice([0, 0, 1, 2, 5, 9, 12])
        for k in rng.sample(range(20), empties):
            ids[k] = 0
        bad = rng.choice([0.0, 0.05, 0.15, 0.35, 0.7, 0.95])      # the share of players who cannot play
        pairs = []
        for _ in range(20):
            if rng.random() < bad:
                fitness = rng.choice([0, 255, 128, rng.randrange(1, 100)])
                status = rng.choice([2, 4, 32, 128, rng.randrange(256)]) if fitness not in (0, 255, 128) else rng.randrange(256)
            else:
                fitness, status = rng.randrange(1, 128), rng.choice([0, 1, 8, 16, 64, 0x59])
            pairs += [fitness, status]
        out.append("plan " + " ".join(map(str, ids + pairs)))
    return out


def oracle(research_root, payloads):
    spec = importlib.util.spec_from_file_location("arch_team_selection", Path(research_root) / "runtime/emul/team_selection.py")
    mod = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(mod)
    out = []
    for p in payloads:
        v = [int(x) for x in p.split()[1:]]
        roster, pairs = v[:20], v[20:]
        players = {pid: {"reasons": mod.reasons(pairs[2 * k], pairs[2 * k + 1])} for k, pid in enumerate(roster) if pid}
        try:
            planned = mod.plan(roster, players, fill_empty=True)
        except mod.ChoiceError:
            out.append("refuse")
            continue
        final = list(roster)
        for a, b, _, _ in planned:
            final[a], final[b] = final[b], final[a]
        out.append(" ".join([f"{a}:{b}" for a, b, _, _ in planned] + [str(x) for x in final]))
    return out
