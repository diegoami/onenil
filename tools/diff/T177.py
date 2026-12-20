"""[designed: T177] Match income against archaeology's `runs/T205`, `runs/T208` and `runs/T209` rule functions.

The oracle imports `tv_radio`, `sponsorship`, `ground_maintenance`, `prize` (F202), `support_term`, `capped`,
`neutral_capped`, `gate`, `history_entry` (F205) and `appearance_money`, `posts` (F206). The tables they read are
patched to the synthetic ones of `income::diff_tables` (no original byte is read). Payloads
(season/src/week/income.rs `diff`):
  tvr kind opponent level seed          -> tv radio seed_after
  spon week level place                 -> the sponsorship
  ground stadium                        -> the ground maintenance
  prize level place                     -> the season-end prize
  att week kind venue_away fans_away place_away fans_home place_home stadium level seed neutral
                                        -> attendance gate history(4 bytes) seed_after
  cup kind opponent entry_kind          -> the appearance money
"""
import importlib.util
import random
import sys
from pathlib import Path

TASK = "T177"
RULE = "week::income"
# one comparison of the port flipped, for `diff_rules.py --mutate`: the prize places 0 to 3 become 0 to 2
MUTATION = ("season/src/week/income.rs", "if place <= 3 {", "if place <= 2 {")


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for i in range(n):
        k = i % 6
        if k == 0:
            out.append(f"tvr {rng.choice([0, 0, 0, 1, 2, 3, 4, 5, 6, 9])} {rng.choice([0, 1, 17])} {rng.randrange(5)} {rng.randrange(65536)}")
        elif k == 1:
            out.append(f"spon {rng.choice([6, 12, 18, 7, 30, 54, 58, 0])} {rng.randrange(5)} {rng.randrange(0, 20)}")
        elif k == 2:
            out.append(f"ground {rng.randrange(256)}" if i % 12 else f"prize {rng.randrange(5)} {rng.randrange(0, 8)}")
        elif k == 3:
            kind = rng.choice([0, 0, 1, 2, 3, 4, 5, 9])
            out.append(f"att {rng.randrange(1, 58)} {kind} {rng.choice([0, 0, 2])} {rng.randrange(256)} {rng.randrange(1, 17)} "
                       f"{rng.randrange(256)} {rng.randrange(1, 17)} {rng.randrange(5, 100)} {rng.randrange(8)} {rng.randrange(65536)} "
                       f"{rng.choice([0, 0, 1])}")
        elif k == 4:
            out.append(f"cup {rng.randrange(3, 9)} {rng.choice([0, 3])} {rng.choice([3, 3, 4, 6, 7, 8, 0])}")
        else:
            out.append(f"prize {rng.randrange(5)} {rng.randrange(0, 8)}")
    return out


def _load(research_root, task):
    spec = importlib.util.spec_from_file_location(f"arch_t{task}", Path(research_root) / f"runs/T{task}/check.py")
    mod = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(mod)
    return mod


def _patch(ds, at, values):
    for i, v in enumerate(values):
        ds[at + i] = v & 255


def oracle(research_root, payloads):
    t205, t208, t209 = (_load(research_root, n) for n in (205, 208, 209))
    t205.TV_OF[:] = [3, 7, 11, 19, 29]
    t205.RADIO_OF[:] = [1, 3, 5, 9, 13]
    for t in (t205, t208, t209):
        ds = t.DS
        _patch(ds, 0x2FE, [60, 44, 28, 12, 4])
        _patch(ds, 0x2ED, [97 - 6 * i for i in range(16)])
        _patch(ds, 0x1022, [1 + i // 2 if i < 12 else 9 + i for i in range(24)])
        _patch(ds, 0x1086, [70, 100])
        _patch(ds, 0x1074, [6, 5, 5, 4, 4, 4, 5, 0])
        _patch(ds, 0x107C, [-1, -2, -2, 0, 0, 0, 2, 1, 1, 0])
        for i, w in enumerate([8, 31, 53, 21, 38, 0, 90, 70, 70]):
            ds[0x108A + 2 * i], ds[0x108B + 2 * i] = w & 255, w >> 8
    out = []
    for p in payloads:
        tag, *rest = p.split()
        v = [int(x) for x in rest]
        if tag == "tvr":
            kind, opponent, level, seed = v
            state = {"s": seed}

            def draw(n):
                state["s"] = (state["s"] * 0x7ABD + 0x1B0F) & 0xFFFF
                return ((state["s"] * n) >> 16) + 1
            tv, radio = t205.tv_radio(kind, opponent, level, draw)
            out.append(f"{tv} {radio} {state['s']}")
        elif tag == "spon":
            week, level, place = v
            out.append(str(t205.sponsorship(week, level, place)))
        elif tag == "ground":
            out.append(str(t205.ground_maintenance(v[0])))
        elif tag == "prize":
            out.append(str(t205.prize(v[0], v[1])))
        elif tag == "att":
            week, kind, venue_a, fans_a, place_a, fans_h, place_h, stadium, level, seed, neutral = v
            state = {"s": seed}

            def draw(n):
                state["s"] = (state["s"] * 0x7ABD + 0x1B0F) & 0xFFFF
                return ((state["s"] * n) >> 16) + 1
            sa = t208.support_term(place_a, fans_a, venue_a, kind) + draw(999)
            sh = t208.support_term(place_h, fans_h, 2 if neutral else 1, kind) + draw(999)
            att = sa + sh
            if neutral:
                limit = t208.DS[0x1086 + (1 if kind in (3, 4) else 0)]
                att = t208.neutral_capped(att, kind, draw(500)) if limit < att // 1000 else att
            else:
                cap = stadium * 1000
                att = t208.capped(att, cap, draw(50)) if cap < att else att
            hist = t208.history_entry(att, 1)
            out.append(f"{att} {t208.gate(att, level, kind)} " + " ".join(map(str, hist)) + f" {state['s']}")
        else:
            kind, opponent, entry_kind = v
            out.append(str(t209.appearance_money(kind) if t209.posts(entry_kind, opponent, kind) else 0))
    return out
