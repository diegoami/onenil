"""[designed: T176] The weekly statement `06E8:067E` of one human manager, against archaeology's own rule functions.

The oracle composes `runs/T204/check.py` (`settle`: totals, interest, funds, the moves), `runs/T206/check.py`
(`bill`, `win_bonus`: the player salaries and the win bonus), `runs/T207/check.py` (`club_value`, `statement`:
the sundries and the directors' hand-out) and F129's staff row on a seeded state. The wage and role tables
are synthetic (a formula both sides compute: `wage_words[i] = min(19000, i + i*i//7)`, `role_cost[r] =
(7 r + 3) mod 256`), so no original byte is read.

A payload is 84 integers (season/src/week/finance.rs, `DIFF_LEN`):
  week kind opponent own opp status funds seed rec33 place            (10)
  pending gate, prize, sold, bought, contracts                        (5)
  tv radio sponsor ground                                             (4)
  staff ids of slots 1..4                                             (4)
  ten staff entries (rating, role)                                    (20)
  forty wage codes, 256 = an empty word (slot 0 is never empty)       (40)
  the first-team player's byte 5                                      (1)
The answer: staff directors sundries interest salaries bonus total_in total_out funds gate prize sold bought
contracts, the pending gate/prize/sold/bought/contracts (zero after the moves) and the seed after.
"""
import importlib.util
from pathlib import Path
import random
import sys

TASK = "T176"
RULE = "week::finance"
# one comparison of the port flipped, for `diff_rules.py --mutate`: the interest floor at -660 becomes -661
MUTATION = ("season/src/week/finance.rs", "const INTEREST_FLOOR: i32 = -660;", "const INTEREST_FLOOR: i32 = -661;")


def tables():
    return [min(19000, i + i * i // 7) for i in range(256)], [(7 * r + 3) & 255 for r in range(256)]


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for i in range(n):
        week = rng.choice([1, 2, 5, 8, 14, 23, 30, 37, 51, 56])
        kind = rng.choice([0, 0, 0, 1, 2, 3, 4, 5, 9, 0])
        opponent = rng.choice([0, 1, 2, 17, 176]) if i % 11 else 0
        own, opp = rng.randrange(8), rng.randrange(8)
        if i % 9 == 0:
            own = opp
        status = rng.choice([0, 0, 1, 8, 2])
        funds = rng.choice([rng.randrange(-3_000_000, 3_000_000), rng.randrange(-700, 700), -660, -661, -659, 0, -1,
                            99_000_000, 99_000_001, rng.randrange(98_000_000, 120_000_000), 452_000, -2_000_000_000, 2_000_000_000])
        seed_word = rng.randrange(65536)
        rec33, place = rng.randrange(256), rng.choice([0, rng.randrange(1, 25)])
        pend = [rng.choice([0, rng.randrange(0, 400_000)]) for _ in range(5)]
        income = [rng.choice([0, rng.randrange(0, 90_000)]) for _ in range(3)] + [rng.choice([0, 7750, rng.randrange(0, 20_000)])]
        ids = [rng.choice([0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9]) for _ in range(3)]
        chairman = rng.choice([0, 1, 2, 3, 4, 5, 6, 7, 8, 9]) if i % 7 else 0
        staff = ids + [chairman]
        entries = []
        for _ in range(10):
            entries += [rng.randrange(256) if rng.random() < .8 else rng.choice([0, 255]), rng.randrange(256)]
        codes = [rng.randrange(256) if rng.random() < .7 else 256 for _ in range(40)]
        codes[0] = rng.randrange(256)
        byte5 = rng.randrange(256)
        v = [week, kind, opponent, own, opp, status, funds, seed_word, rec33, place, *pend, *income, *staff, *entries, *codes, byte5]
        assert len(v) == 84
        out.append(" ".join(map(str, v)))
    return out


def _load(research_root, task):
    path = Path(research_root) / f"runs/T{task}/check.py"
    spec = importlib.util.spec_from_file_location(f"arch_t{task}", path)
    mod = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(mod)
    return mod


def oracle(research_root, payloads):
    t204, t206, t207 = (_load(research_root, n) for n in (204, 206, 207))
    wage_words, role_cost = tables()
    t206.WAGE_WORDS[:] = wage_words
    out = []
    for p in payloads:
        v = [int(x) for x in p.split()]
        week, kind, opponent, own, opp, status, funds, seed, rec33, place = v[:10]
        gate, prize, sold, bought, contracts = v[10:15]
        tv, radio, sponsor, ground = v[15:19]
        staff_ids, entries, codes, byte5 = v[19:23], v[23:43], v[43:83], v[83]
        # the 06E8:0030 rows: the bill of the forty words (ids 1..40, empty words 256) and the win bonus
        ids = [i + 1 for i in range(40) if codes[i] < 256]
        bill = t206.bill(ids, {i + 1: codes[i] for i in range(40)})
        bonus = t206.win_bonus(bill, kind, opponent, t206.won(own, opp, status))
        # 06E8:021A: the role table byte times the entry's rating byte, summed as words
        staff = 0
        for sid in staff_ids:
            rating, role = entries[2 * sid], entries[2 * sid + 1]
            staff = (staff + ((role_cost[role] * rating) & 0xFFFF)) & 0xFFFF
        # 06E8:0380
        chairman = staff_ids[3]
        rating = entries[2 * chairman]
        value = t207.club_value(rating, rec33, place if place else byte5)
        n = t207.chance(rating)
        s2 = (seed * 0x7ABD + 0x1B0F) & 0xFFFF
        draws = chairman != 0 and funds < 0
        hit = False
        if draws:
            hit = ((s2 * n) >> 16) + 1 == 1
            seed = s2
        directors, sundries = t207.statement(kind, opponent, chairman, funds, rating, value, hit)
        rec = {0x04: staff, 0x06: tv, 0x0A: radio, 0x0E: sponsor, 0x12: directors, 0x16: sundries, 0x1A: gate, 0x22: prize,
               0x2A: sold, 0x32: bought, 0x3A: contracts, 0x46: ground, 0x4A: bill, 0x4E: bonus, 0x52: funds}
        r = t204.settle(rec)
        fields = [0x04, 0x12, 0x16, 0x42, 0x4A, 0x4E, 0x56, 0x5A, 0x52, 0x1E, 0x26, 0x2E, 0x36, 0x3E, 0x1A, 0x22, 0x2A, 0x32, 0x3A]
        out.append(" ".join(str(r[f]) for f in fields) + f" {seed}")
    return out
