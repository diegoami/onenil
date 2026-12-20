"""[designed: T172; the rules are archaeology's F200, F170 and F178] The computer clubs' eleven against archaeology's rule.

Three payload kinds, one per line; the answer is a line of integers.

  select n  then 20 slots of (id p8[0..8] p15[0..15])      -> the 20 slot ids after the selection, then p8[6] of each
  roles A                                                   -> the formation byte tab[A], then the roles of slots 1 ..= 11
  sort human(1)|computer(0)  then 11 keys (255 is empty)    -> the ids by slot (101 + the input slot; 0 empty), then record 0's key

`select` is `runs/T203/check.py`'s `Sel` (the model F200 states, pinned there against the saves of weeks 4 and 5);
`roles` is `runs/T179/check.py`'s `tab` and `role_row` (the data segment's dump); `sort` has no model in archaeology
(F170 is a static reading): the reference below is a separate reading of F170's items 2, 4, 5 and 6 and is [derived],
not [confirmed], until an oracle task runs `1B55:7777` under Unicorn.
"""
import importlib.util
import random
import sys
from pathlib import Path

TASK = "T172"
RULE = "week::computer_team"
# one comparison of the port flipped, for `diff_rules.py --mutate`: a reserve of equal value now replaces the registered one (`99C4`)
MUTATION = ("season/src/week/computer_team.rs", "self.value(id, 1) <= self.value(s[d[g]], 1)",
            "self.value(id, 1) < self.value(s[d[g]], 1)")


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for i in range(n):
        kind = i % 6
        if kind in (0, 1, 2, 3):
            out.append(select_state(rng, kind))
        elif kind == 4:
            out.append(f"roles {rng.randrange(0, 27)}")
        else:
            keys = [rng.choice([255, rng.randrange(0, 14), rng.randrange(0, 4)]) for _ in range(11)]
            out.append("sort %d %s" % (rng.randrange(2), " ".join(map(str, keys))))
    return out


def select_state(rng, kind):
    n = rng.choice([11, 12, 14, 15, 16, 18, 20, rng.randrange(11, 21)])
    ids = rng.sample(range(1, 3921), n)
    slots = []
    ties = kind >= 2                     # few distinct ratings and fitnesses: the ties the comparisons turn on
    for k in range(20):
        if k >= n:
            slots.append([0] * 24)
            continue
        tight = kind == 3                # a handful of groups and one value: reserves of the same group tie
        group = 0 if k == 0 or rng.random() < 0.08 else (rng.randrange(1, 3) if tight else rng.randrange(1, 14))
        position = group if rng.random() < 0.75 else rng.randrange(0, 14)
        rating = 60 if tight else (rng.choice([60, 61, 70]) if ties else rng.randrange(40, 120))
        fitness = 100 if tight else (rng.choice([100, 100, 100, 0, 1, 0xFF, 0x80]) if ties else rng.choice([100, rng.randrange(0, 128), rng.randrange(0, 256)]))
        form = rng.choice([0, 5]) if tight else rng.choice([0, 5, 0x1F, 0x20, 0xF0, rng.randrange(0, 256)])
        card = 0 if tight else rng.choice([0, 0, 0, 0, 0x80, 0x20, 0x04, 0x02, 0x01, 0x10, rng.randrange(0, 256)])
        p8 = [0, 0, 0, 0, rating, 0, position, group]
        p15 = [0] * 15
        p15[6], p15[8], p15[0xB] = form, fitness, card
        slots.append([ids[k], *p8, *p15])
    return "select %d %s" % (n, " ".join(str(x) for s in slots for x in s))


def load(research_root, task):
    sys.dont_write_bytecode = True
    path = Path(research_root) / f"runs/T{task}/check.py"
    spec = importlib.util.spec_from_file_location(f"t{task}_check", path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def sort_reference(human, keys):
    """F170: items 2 (empty slots key 14 in record 0), 4 (stable bubble sort), 5 (Wirth's quicksort) and 6 (keys saved, swapped in step, restored)."""
    ids = [0 if k == 255 else 101 + i for i, k in enumerate(keys)]
    rec0 = 0
    saved = [None]
    for i, k in enumerate(keys):
        saved.append(rec0 if k == 255 else k)
        if k == 255:
            rec0 = 14
    key = lambda x: 14 if x == 0 else keys[x - 101]  # noqa: E731
    lst = [None] + ids
    sv = saved
    if human:
        for i in range(2, 12):
            for j in range(11, i - 1, -1):
                if key(lst[j]) < key(lst[j - 1]):
                    lst[j], lst[j - 1] = lst[j - 1], lst[j]
                    sv[j], sv[j - 1] = sv[j - 1], sv[j]
    else:
        def qs(lo, hi):
            i, j = lo, hi
            pivot = key(lst[(lo + hi) >> 1])
            while True:
                while key(lst[i]) < pivot:
                    i += 1
                while key(lst[j]) > pivot:
                    j -= 1
                if i <= j:
                    lst[i], lst[j] = lst[j], lst[i]
                    sv[i], sv[j] = sv[j], sv[i]
                    i += 1
                    j -= 1
                if i > j:
                    break
            if lo < j:
                qs(lo, j)
            if i < hi:
                qs(i, hi)
        qs(1, 11)
    for j in range(1, 12):
        if lst[j] == 0:
            rec0 = sv[j]
    # the empties' last write wins; with none the byte is untouched (0 here)
    if 255 not in keys:
        rec0 = 0
    return lst[1:] + [rec0]


def oracle(research_root, payloads):
    t203, t179 = load(research_root, 203), load(research_root, 179)
    out = []
    for p in payloads:
        w = p.split()
        v = [int(x) for x in w[1:]]
        if w[0] == "select":
            n = v[0]
            slots, p8, p15 = [], {0: [0] * 8}, {0: [0] * 15}
            for k in range(20):
                row = v[1 + 24 * k:1 + 24 * (k + 1)]
                slots.append(row[0])
                if row[0]:
                    p8[row[0]], p15[row[0]] = row[1:9], row[9:24]
            sel = t203.Sel(slots, n, p8, p15)
            sel.run()
            order = sel.s[1:21]
            out.append(" ".join(map(str, order + [sel.p8[i][6] for i in order])))
        elif w[0] == "roles":
            a = v[0]
            out.append(" ".join(map(str, [t179.tab(a)] + t179.role_row(a))))
        else:
            out.append(" ".join(map(str, sort_reference(v[0] == 1, v[1:]))))
    return out
