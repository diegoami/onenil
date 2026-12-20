"""[designed: T190] The manager of the month and the staff exchange against archaeology's `runs/T224` and `runs/T225` rule functions.

`T224` (`winner`, `raised`: `7164`, `4A8F`) and `T225` (`Base`, `World`, `attempt_ok`, `event`, `slot_a`, `slot_b`: `37A6`, `36E5`, `2E68`,
`23B9`). Payloads (season/src/week/awards.rs `diff`):
  month shown score1..score16 rating1 rating2     -> the winner's club and its first two staff ratings after the reward
  exchange seed human1 human2 ex1 ex2 salt        -> the six attempts over synthetic leagues: slot i holds club 96 + i, club c's manager is
      entry 1 + c, its assistant 201 + c, every other entry of the windows is free; rating(id) = (37 id + salt) mod 100 + 1.
      The answer lists the entries and words that changed and the seed after (the draws are the port's own: the oracle runs the same LCG).
"""
import importlib.util
import random
import sys
from pathlib import Path

TASK = "T190"
RULE = "week::awards"
# one comparison of the port flipped, for `diff_rules.py --mutate`: the attempt's rating guard `<` becomes `<=`
MUTATION = ("season/src/week/awards.rs", "if rating(world, wa) < rating(world, wb)", "if rating(world, wa) <= rating(world, wb)")


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for i in range(n):
        if i % 4 == 0:
            scores = [rng.choice([0, 0, 0, rng.randrange(1, 20), rng.randrange(1, 6)]) for _ in range(16)]
            shown = rng.choice([0, 101 + rng.randrange(16)])
            out.append("month " + " ".join(map(str, [shown, *scores, rng.randrange(1, 177), rng.randrange(1, 177)])))
        else:
            humans = [rng.choice([0, 97 + rng.randrange(80)]) for _ in range(2)]
            ex = [rng.choice([0, 2 + rng.randrange(95), 378 + rng.randrange(23), 1 + rng.randrange(400)]) for _ in range(2)]
            out.append(f"exchange {rng.randrange(65536)} {humans[0]} {humans[1]} {ex[0]} {ex[1]} {rng.randrange(100)}")
    return out


def _no_pil():
    """The oracle chain reaches check.py files that import PIL for image
    checks the rule never uses; CI has no PIL, so stand in a stub."""
    try:
        import PIL.Image  # noqa: F401
    except ImportError:
        import types

        pil = types.ModuleType("PIL")
        pil.Image = types.ModuleType("PIL.Image")
        sys.modules.setdefault("PIL", pil)
        sys.modules.setdefault("PIL.Image", pil.Image)


def _load(research_root, task):
    _no_pil()
    spec = importlib.util.spec_from_file_location(f"arch_t{task}", Path(research_root) / f"runs/T{task}/check.py")
    mod = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(mod)
    return mod


def oracle(research_root, payloads):
    t224, t225 = _load(research_root, 224), _load(research_root, 225)
    out = []
    for p in payloads:
        tag, *rest = p.split()
        v = [int(x) for x in rest]
        if tag == "month":
            shown, scores, r1, r2 = v[0], v[1:17], v[17], v[18]
            club = t224.winner([(101 + i, s) for i, s in enumerate(scores)], shown)
            if club:
                r1, r2 = t224.raised(r1), t224.raised(r2)
            out.append(f"{club} {r1} {r2}")
            continue
        seed, h1, h2, ex1, ex2, salt = v
        entries, words, slots = {}, {}, {}
        for i in range(1, 81):
            slots[i] = 96 + i
        for club in range(97, 177):
            for kind, i in ((0, 1 + club), (1, 201 + club)):
                words[club, kind] = i
        for i in range(1, 421):
            assigned = 98 <= i <= 177 or 298 <= i <= 377
            kind = (0 if i <= 177 else 1) if assigned else (0 if i <= 200 else 1)
            club = (i - 1 if i <= 177 else i - 201) if assigned else 0
            entries[i] = dict(team=club, prev=0, rating=(i * 37 + salt) % 100 + 1, kind=kind,
                              name=bytes([(i % 251 + 1 + k) & 255 for k in range(11)]), d0=i % 256, d4=(i * 3) % 256)
        base = t225.Base(entries=entries, words=words, humans=(h1, h2), slots=slots, excluded=(ex1, ex2))
        w = t225.World(base)
        s = {"v": seed}

        def draw(n):
            s["v"] = (s["v"] * 0x7ABD + 0x1B0F) & 0xFFFF
            return ((s["v"] * n) >> 16) + 1
        for league in (1, 2, 3):
            for kind in (0, 1):
                r1, r2 = draw(8), draw(8)
                a, b = slots[t225.slot_a(league, r1)], slots[t225.slot_b(league, r2)]
                if t225.attempt_ok(w, a, b, kind):
                    pool_draw = 0 if w.human(b) else draw(0xC7)
                    w = t225.event(w, a, b, kind, pool_draw)
        cells = []
        for i in range(1, 421):
            e, b0 = w.entry(i), base.entry(i)
            sig = lambda x: (x["team"], x["prev"], x["rating"], x["kind"], x["name"][0] if x["name"] else 0, x["d0"], x["d4"])  # noqa: E731
            if sig(e) != sig(b0):
                cells.append(f"{i}:" + ".".join(map(str, sig(e))))
        for club in range(97, 177):
            for kind in (0, 1):
                if w.word(club, kind) != base.word(club, kind):
                    cells.append(f"w{club}.{kind}={w.word(club, kind)}")
        cells.append(f"s{s['v']}")
        out.append(" ".join(cells))
    return out
