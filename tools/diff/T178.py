"""[designed: T178] The computer clubs' contract pass `01EF:01B2` against archaeology's `runs/T196` rule functions.

One computer club of one player per payload: `week rank size contract mark fitness byte5 rating age r seed human`.
The oracle composes `runs/T196/check.py` (`week_step`, `ends_listed`, `listed_this_week`) with `runs/T189/check.py`
(`Lcg`, `contract_term`: the renewal `6557`, tables patched to the synthetic ones of `new_players::diff_tables`, so no
original byte is read). The answer: `contract mark listed seed_after p15[9] p15[0xB]&1`.
"""
import importlib.util
import random
import sys
from pathlib import Path

TASK = "T178"
RULE = "week::contracts"
# one comparison of the port flipped, for `diff_rules.py --mutate`: the countdown's "ended" test 1 becomes 2
MUTATION = ("season/src/week/contracts.rs", "if contract != 1 {", "if contract != 2 {")


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for i in range(n):
        contract = rng.choice([0, 1, 1, 1, 2, 3, 40, 255])
        mark = rng.choice([0, 0, 2, 2])
        rating = rng.randrange(256)
        rank = rng.randrange(256) if i % 3 else rng.randrange(120, 200)
        out.append(" ".join(map(str, [rng.randrange(1, 58), rank, rng.randrange(14, 21), contract, mark,
                                     rng.choice([rng.randrange(256), rng.randrange(1, 40)]), rng.randrange(256), rating,
                                     rng.randrange(17, 40), rng.randrange(18, 40), rng.randrange(65536),
                                     1 if i % 10 == 0 else 0])))
    return out


def _load(research_root, task):
    spec = importlib.util.spec_from_file_location(f"arch_t{task}", Path(research_root) / f"runs/T{task}/check.py")
    mod = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(mod)
    return mod


def oracle(research_root, payloads):
    t189, t196 = _load(research_root, 189), _load(research_root, 196)
    ds = t189.DS
    for i, v in enumerate([13, 23, 33, 43, 53]):
        ds[0x1313 + i] = v
    out = []
    for p in payloads:
        week, rank, size, contract, mark, fit, b5, rating, age, r, seed, human = [int(x) for x in p.split()]
        listed = mark == 2 and (fit if fit < 128 else fit - 256) > 0 and t196.listed_this_week(week, b5)
        p9, bit = 0, 0
        if human:
            out.append(f"{contract} {mark} 0 {seed} 0 0")
            continue
        new_c, ended = t196.week_step(contract)
        if ended:
            g = t189.Lcg(seed)
            hit = g.r(size) == 1
            if t196.ends_listed(rating, rank, hit):
                mark = 2
            else:
                new_c = t189.contract_term(g, age, r)
                mark, p9, bit = 0, rating, 1 if rating > 0xB4 else 0
            seed = g.s
        out.append(f"{new_c} {mark} {1 if listed else 0} {seed} {p9} {bit}")
    return out
