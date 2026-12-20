"""[designed: T175; the rules are archaeology's F194 and F195] The squad pass's arithmetic against `runs/T197` and `runs/T198`.

One payload per line, one answer per line (integers):

  clamp age rating physio v                      -> `runs/T197` clamp          (1998:11EC)
  rest age rating physio v r3 r2                 -> rest_step                   (14A5, flag 0)
  play age rating physio v r2 r8                 -> play_step                   (14A5, flag != 0)
  injury v injury age rating physio r2 r8 rd     -> injury_step: v, counter, recovered (13F9)
  cards b                                        -> `runs/T198` cards_step      (12BE)
  form v                                         -> form_clamp                  (0DAE)
  reserve position group slot human              -> reserve_position            (1897, 1A44-1A6B)
  scorer group weight_draw rating_draw           -> scorer_accepts              (1897, 1B20-1B4D)

The draws are inputs (the order they are drawn in is the port's, tested in `season/tests/t175_squads.rs`); the
draw glue of `1897` and `15FA` has no archaeology model beyond these pieces.
"""
import importlib.util
import random
import sys
from pathlib import Path

TASK = "T175"
RULE = "week::squad_pass"
# one comparison of the port flipped, for `diff_rules.py --mutate`: the extra point below 25 (14A5, 1520-1527) also at 25
MUTATION = ("season/src/week/squad_pass.rs", "if sbyte(v) < 0x19 {", "if sbyte(v) <= 0x19 {")


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for i in range(n):
        kind = i % 8
        age, rating = rng.randrange(0, 45), rng.randrange(0, 45)
        physio = rng.choice([0, 31, 32, 96, 255, rng.randrange(256)])
        v = rng.choice([rng.randrange(-100, 101), rng.randrange(15, 31), rng.randrange(15, 31)])
        if kind == 0:
            out.append(f"clamp {age} {rating} {physio} {v}")
        elif kind in (1, 2):                       # the extra point below 25 turns on a result of exactly 25
            age, rating = rng.randrange(0, 20), rng.randrange(0, 30)
            out.append(f"rest {age} {rating} {physio} {v} {rng.randrange(1, 4)} {rng.randrange(1, 3)}")
        elif kind == 3:
            out.append(f"play {age} {rating} {physio} {v} {rng.randrange(1, 3)} {rng.randrange(1, 9)}")
        elif kind == 4:
            out.append(f"injury {v} {rng.randrange(0, 128)} {age} {rating} {physio} {rng.randrange(1, 3)} {rng.randrange(1, 9)} {rng.randrange(1, (physio >> 5) + 2)}")
        elif kind == 5:
            out.append(f"cards {rng.randrange(256)}")
        elif kind == 6:
            out.append(rng.choice([f"form {rng.randrange(-100, 101)}", f"reserve {rng.randrange(14)} {rng.randrange(14)} {rng.randrange(1, 21)} {rng.randrange(2)}"]))
        else:
            out.append(f"scorer {rng.randrange(14)} {rng.randrange(1, 800)} {rng.randrange(1, 100)}")
    return out


def load(research_root, task):
    sys.dont_write_bytecode = True
    spec = importlib.util.spec_from_file_location(f"t{task}_check", Path(research_root) / f"runs/T{task}/check.py")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def oracle(research_root, payloads):
    t197, t198 = load(research_root, 197), load(research_root, 198)
    out = []
    for p in payloads:
        w = p.split()
        v = [int(x) for x in w[1:]]
        op = w[0]
        if op == "clamp":
            r = [t197.clamp(v[3], v[0], v[1], v[2])]
        elif op == "rest":
            r = [t197.rest_step(v[3], v[0], v[1], v[2], v[4], v[5])]
        elif op == "play":
            r = [t197.play_step(v[3], v[0], v[1], v[2], v[4], v[5])]
        elif op == "injury":
            fit, counter, rec = t197.injury_step(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])
            r = [fit, counter, int(rec)]
        elif op == "cards":
            r = [t198.cards_step(v[0])]
        elif op == "form":
            r = [t198.form_clamp(v[0])]
        elif op == "reserve":
            r = [t198.reserve_position(v[0], v[1], v[2], bool(v[3]))]
        else:
            r = [int(t198.scorer_accepts(v[0], v[1], v[2]))]
        out.append(" ".join(map(str, r)))
    return out
