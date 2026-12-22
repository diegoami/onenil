"""[designed: T179] The computer clubs' market against archaeology's `runs/T193`, `runs/T194` and `runs/T195` rule functions.

The oracle imports `T193` (`has_room`, `in_window`, `wanted_position`, `quota_free`, `attempts`), `T194` (`improves`,
`tracked`: `6447`'s three records) and `T195` (`arrives`, `displaced`, `runs_displace`: the arrival). The tables they
read (`DS:A262`, `DS:0362`, `DS:9404`) are the synthetic ones of the port's `diff_tables()` (no original byte). Payloads
(season/src/week/market.rs `diff`):
  attempts week human
  buyer seed level size rank rating nationality country_own country_c formation position count
      (176 identical clubs but the player's own, club 1, and the human club, club 2; one candidate `random(0xB0)`)
  best v28 v1c v22 w0 b5 w2 pos        -> the three records' (id, value)
  arrive size pid coin pos p7_1..p7_size -> the new size, the displaced id, the 20 words
`T194.tracked` predates F232's correction (the `+0x22` entry skips a goalkeeper too): the oracle applies it.
"""
import importlib.util
import random
import sys
from pathlib import Path

TASK = "T179"
RULE = "week::market"
# one comparison of the port flipped, for `diff_rules.py --mutate`: the buyer's room test `>=` becomes `>`
MUTATION = ("season/src/week/market.rs", "if capacity < world.u8(Region::Clubs62, rec(c, 0x32)) {", "if capacity <= world.u8(Region::Clubs62, rec(c, 0x32)) {")

CAPACITY = [19, 17, 15, 14, 13, 12, 16, 0]
QUOTA = [3, 2, 4, 3, 2, 4, 3, 3, 2, 4, 3, 2, 4, 3]


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for i in range(n):
        k = i % 5
        if k == 0:
            out.append(f"attempts {rng.randrange(0, 58)} {rng.randrange(2)}")
        elif k in (1, 2):
            level = rng.randrange(8)
            size = rng.choice([CAPACITY[level], CAPACITY[level] - 1, CAPACITY[level] + 1, rng.randrange(12, 21)])
            rank = rng.randrange(120, 200)
            rating = max(0, min(255, 0x50 + 0xB1 - rank + rng.randrange(-14, 15)))
            out.append(f"buyer {rng.randrange(65536)} {level} {max(0, size)} {rank} {rating} {rng.randrange(1, 6)} "
                       f"{rng.randrange(1, 4)} {rng.randrange(1, 4)} {rng.randrange(1, 27)} {rng.randrange(14)} {rng.randrange(0, 8)}")
        elif k == 3:
            out.append(f"best {rng.randrange(65536)} {rng.randrange(256)} {rng.randrange(65536)} {rng.randrange(65536)} "
                       f"{rng.randrange(256)} {rng.randrange(65536)} {rng.choice([0, 0, rng.randrange(1, 14)])}")
        else:
            size = rng.randrange(1, 20)
            out.append(f"arrive {size} {rng.randrange(1, 100)} {rng.randrange(2)} {rng.choice([0, 3, 5])} "
                       + " ".join(str(rng.choice([0, 3, 5, 7])) for _ in range(size)))
    return out


def _load(research_root, task):
    spec = importlib.util.spec_from_file_location(f"arch_t{task}", Path(research_root) / f"runs/T{task}/check.py")
    mod = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(mod)
    return mod


def oracle(research_root, payloads):
    t189, t193, t194, t195 = (_load(research_root, n) for n in (189, 193, 194, 195))
    for t in (t189, t193):
        ds = t.DS
        for i in range(14 * 41):
            ds[0x9404 + i] = ((i // 14) * 3 + (i % 14) * 7) % 13
    out = []
    for p in payloads:
        tag, *rest = p.split()
        v = [int(x) for x in rest]
        if tag == "attempts":
            out.append(str(t193.attempts(bool(v[1]), v[0])))
        elif tag == "buyer":
            seed, level, size, rank, rating, nat, c_own, c_c, formation, position, count = v
            g = t189.Lcg(seed)
            c = g.r(0xB0)
            result = 0
            if c not in (1, 2):
                ok = t193.has_room(level, size, capacity=CAPACITY) and t193.in_window(rank, rating)
                if ok:
                    same = c_own == c_c or nat == c_c
                    ok = same or g.r(10) == 1
                if ok:
                    ok = t193.wanted_position(formation, position)
                if ok:
                    eff = sum(1 for k in range(min(size, 20)) if k < count or position == 0)
                    ok = t193.quota_free(position, eff, quota=QUOTA)
                result = c if ok else 0
            out.append(f"{result} {g.s}")
        elif tag == "best":
            v28, v1c, v22, w0, b5, w2, pos = v
            tr = t194.tracked([0, 0, 0, 0, 0, b5, 0, pos], [w0 & 255, w0 >> 8, w2 & 255, w2 >> 8])
            cells = []
            for entry, old in ((0x28, v28), (0x1C, v1c), (0x22, v22)):
                cand = tr[entry]
                if entry == 0x22 and pos == 0:
                    cand = None
                if cand is not None and t194.improves(cand, old):
                    cells.append(f"3 {cand}")
                else:
                    cells.append(f"0 {old}")
            out.append(" ".join(cells))
        else:
            size, pid, coin, pos, *p7s = v
            words = [200 + k for k in range(1, size + 1)] + [0] * (20 - size)
            words, new_size = t195.arrives(words, size, pid)
            position_of = lambda x: pos if x == pid else p7s[x - 201]  # noqa: E731
            marked = 0
            if t195.runs_displace(pos, coin):
                marked = t195.displaced(words, new_size, pid, position_of) or 0
            out.append(f"{new_size} {marked} " + " ".join(map(str, words)))
    return out
