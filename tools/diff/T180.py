"""[designed: T180] The rules of new and replacement players against archaeology's own rule functions.

The oracle imports `runs/T189/check.py` (`generate`, `words_5516`, `rating_after_age`: F187's draws and
`5284`), `runs/T191/check.py` (`first_free_id`, `fallback_id`: `5B7E`) and `runs/T192/check.py` (`refill`,
`close`: `2DC6`). The tables the rules read (`DS:1313`, `12CE`, `12DE`, `12CF`) are patched to a synthetic
formula that the port's `diff_tables()` shares, so no original byte is read.

Payloads (season/src/week/new_players.rs `diff`):
  rating age r base
  gen id keeper age base n pos
  free seed b1 b2 b3 k occupied..
  leave level size p6 slot picked w1..w20 p7_1..p7_20
"""
import importlib.util
import random
import sys
from pathlib import Path

TASK = "T180"
RULE = "week::new_players"
# one comparison of the port flipped, for `diff_rules.py --mutate`: the prime window's upper edge r + 3 becomes r + 4
MUTATION = ("season/src/week/new_players.rs", "if r <= a && a <= r + 3 {", "if r <= a && a <= r + 4 {")

QUOTA = [2, 1, 1, 0, 1, 1, 2, 0]


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for i in range(n):
        kind = i % 4
        if kind == 0:
            out.append(f"rating {rng.randrange(14, 46)} {rng.randrange(18, 40)} {rng.randrange(256)}")
        elif kind == 1:
            pid = rng.randrange(1, 3921)
            keeper = rng.randrange(2)
            age = rng.choice([0, 0, rng.randrange(17, 40)])
            out.append(f"gen {pid} {keeper} {age} {rng.randrange(256)} {rng.randrange(14, 21)} {0 if keeper else rng.randrange(1, 14)}")
        elif kind == 2:
            blocks = [rng.randrange(1, 197) for _ in range(3)]
            occupied = set()
            if rng.random() < .5:
                for b in blocks:
                    occupied.update(range(20 * (b - 1) + 1, 20 * b + 1))
                occupied.update(rng.sample(range(1, 3921), 40))
            else:
                for b in blocks:
                    occupied.update(rng.sample(range(20 * (b - 1) + 1, 20 * b + 1), rng.randrange(0, 21)))
            occ = sorted(occupied)
            out.append(f"free {rng.randrange(65536)} {blocks[0]} {blocks[1]} {blocks[2]} {len(occ)} " + " ".join(map(str, occ)))
        else:
            size = rng.randrange(8, 21)
            ids = rng.sample(range(1, 300), 20)
            w = [ids[k] if k < size else 0 for k in range(20)]
            p7 = [rng.choice([0, 0, rng.randrange(1, 14)]) for _ in range(20)]
            slot = rng.randrange(1, size + 1)
            picked = rng.choice([0, 0, rng.randrange(12, size + 1)]) if size >= 12 else 0
            if slot > 11:
                picked = 0
            out.append(f"leave {rng.randrange(8)} {size} {rng.choice([0, 0, rng.randrange(1, 14)])} {slot} {picked} " + " ".join(map(str, w + p7)))
    return out


def _load(research_root, task):
    spec = importlib.util.spec_from_file_location(f"arch_t{task}", Path(research_root) / f"runs/T{task}/check.py")
    mod = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(mod)
    return mod


def oracle(research_root, payloads):
    t189, t191, t192 = (_load(research_root, n) for n in (189, 191, 192))
    ds = t189.DS
    for i, v in enumerate([13, 23, 33, 43, 53]):
        ds[0x1313 + i] = v
    for i, v in enumerate([25, 30]):
        ds[0x12CE + i] = v
    for i, v in enumerate([22, 27]):
        ds[0x12DE + i] = v
    for i in range(1, 14):  # DS:12CF[0] is DS:12CE[1], set above
        ds[0x12CF + i] = 3 + i % 5
    out = []
    for p in payloads:
        tag, *rest = p.split()
        v = [int(x) for x in rest]
        if tag == "rating":
            out.append(str(t189.rating_after_age(*v)))
        elif tag == "gen":
            pid, keeper, age, base, n, pos = v
            g = t189.generate(pid, keeper, age, base, n)
            w, v5516 = t189.words_5516(pid, g["age"], pos)
            out.append(" ".join(str(x) for x in (g["d5"], g["age"], g["r2"], g["v"], g["d6"], 1 if g["d"] == 2 else 0,
                                                 g["term"], g["c0"], g["fit"], w, v5516)))
        elif tag == "free":
            seed, b1, b2, b3, _k, *occ = v
            occupied = set(occ)
            first = lambda pid: 1 if pid in occupied else 0  # noqa: E731
            pid = t191.first_free_id(first, [b1, b2, b3])
            if pid is None:
                start = t189.Lcg(seed).r(0xDC0) - 1
                pid = t191.fallback_id(first, start)
            out.append(str(pid))
        else:
            level, size, p6, slot, picked, *rest2 = v
            words, p7 = rest2[:20], rest2[20:]
            after = list(words)
            after[slot - 1] = 0
            keepers = sum(1 for k in range(20) if after[k] and p7[k] == 0)
            if t192.refill(size, p6, keepers, level, quota=QUOTA):
                out.append("refill")
                continue
            try:
                w, new_size, _ = t192.close(words, size, slot, picked)
            except ValueError:
                out.append("none")
                continue
            out.append(f"close {new_size} " + " ".join(map(str, w)))
    return out
