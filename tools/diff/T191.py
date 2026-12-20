"""[designed: T191] The human's contracts (F207) against archaeology's `runs/T210` rule functions.

The oracle imports `runs/T210/check.py` (`base_code`, `demand_code`, `default_length`, `signing_fee`, `offer_value`, `demand_value`,
`refuses_money`, `refuses_internationals`, `renewal_cost`, `unaffordable`, `posting`, `step_fee`, `payoff`, `staff_cost`, `staff_bonus`)
and `runs/T207/check.py` (`club_value`, `overdraft`: the chairman's overdraft facility). The wage word table is the synthetic formula of
`finance::diff_tables` (`min(19000, i + i*i//7)`), the role table `(7 r + 3) mod 256`: no original byte is read. Payloads
(season/src/week/human_contracts.rs `diff`):
  contract age rating p8_4 p8_5 p15_9 counter clause seed funds bought contracts sold chair_rating rec33 place extra a_length a_offered a_demanded_delta a_fee
      (a player of another club; the default answer with the overrides, -1 keeping a field)
  step fee step      payoff code counter      hire role rating
"""
import importlib.util
import random
import sys
from pathlib import Path

TASK = "T191"
RULE = "week::human_contracts"
# one comparison of the port flipped, for `diff_rules.py --mutate`: the money test `<` becomes `<=`
MUTATION = ("season/src/week/human_contracts.rs", "if offer_value < demand_value {", "if offer_value <= demand_value {")

STEPS = {5: 10, 6: -10, 7: 10, 8: -10, 9: 1000, 10: -1000, 11: 100, 12: -100}


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for i in range(n):
        k = i % 6
        if k == 0:
            key = rng.choice(list(STEPS))
            out.append(f"step {rng.choice([0, 5, 999_995, 1_000_000, rng.randrange(0, 1_000_001)])} {STEPS[key]}")
        elif k == 1:
            out.append(f"payoff {rng.randrange(256)} {rng.choice([0, 1, 10, 58, rng.randrange(256)])}")
        elif k == 2:
            out.append(f"hire {rng.randrange(256)} {rng.randrange(256)}")
        else:
            age = rng.randrange(17, 40)
            rating = rng.randrange(18, 40)
            p84 = rng.randrange(256)
            out.append("contract " + " ".join(map(str, [
                age, rating, p84, rng.choice([8, rng.randrange(1, 20)]), rng.randrange(256),
                rng.choice([0, 1, 5, 10, 11, 30, 58, 120]), rng.randrange(2), rng.randrange(65536),
                rng.choice([452_000, 5_000_000, 0, -1_000_000, -2_000_000, -3_000_000]),
                rng.choice([0, 370_000]), rng.choice([0, 37_000]), rng.choice([0, 200_000]),
                rng.randrange(1, 177), rng.randrange(90, 130), rng.randrange(1, 17), rng.choice([0, 0, 50_000]),
                rng.choice([-1, -1, 1, 2, 3, 4]), rng.choice([-1, -1, rng.randrange(256)]), rng.choice([0, 0, -3, 3, 20]),
                rng.choice([-1, -1, 0, 100_000, 1_000_000])])))
    return out


def _load(research_root, task):
    spec = importlib.util.spec_from_file_location(f"arch_t{task}", Path(research_root) / f"runs/T{task}/check.py")
    mod = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(mod)
    return mod


def oracle(research_root, payloads):
    t207, t210 = _load(research_root, 207), _load(research_root, 210)
    t210.WAGE_WORDS[:] = [min(19000, i + i * i // 7) for i in range(256)]
    out = []
    for p in payloads:
        tag, *rest = p.split()
        v = [int(x) for x in rest]
        if tag == "step":
            key = next(k for k, s in STEPS.items() if s == v[1])
            out.append(str(t210.step_fee(v[0], key)))
        elif tag == "payoff":
            out.append(str(t210.payoff(v[0], v[1])))
        elif tag == "hire":
            out.append(str(t210.staff_bonus(t210.staff_cost((7 * v[0] + 3) & 255, v[1]))))
        else:
            (age, rating, p84, p85, p159, counter, clause, seed, funds, bought, contracts, sold,
             chair, rec33, place, extra, a_len, a_off, a_dem, a_fee) = v
            state = {"s": seed}

            def draw(n):
                state["s"] = (state["s"] * 0x7ABD + 0x1B0F) & 0xFFFF
                return ((state["s"] * n) >> 16) + 1
            length = t210.default_length(age, rating, draw(4) if age <= rating else 0)
            offered = t210.base_code(p159, p84, counter)
            r1, r2 = draw(6), draw(6)
            demanded = t210.demand_code(p84, r1, r2, offered, counter)
            fee_o = t210.signing_fee(p84, counter, False)
            fee_d = t210.signing_fee(demanded, counter, False)
            rounds = draw(3) + 2
            clause_b = bool(clause & 1)
            length_a = a_len if a_len >= 0 else length
            offered_a = a_off if a_off >= 0 else offered
            demanded_a = max(0, min(255, demanded + a_dem))
            fee_a = a_fee if a_fee >= 0 else fee_o
            overdraft = t207.overdraft(t207.club_value(chair, rec33, place))
            if t210.refuses_money(t210.offer_value(offered_a, fee_a, length_a), t210.demand_value(demanded_a, fee_d)):
                word = "money"
            elif t210.refuses_internationals(p84, clause_b, p85):
                word = "intl"
            elif t210.unaffordable(t210.renewal_cost(offered_a, fee_a, length_a, extra), funds, bought, contracts, sold, overdraft):
                word = "chair"
            else:
                word = "ok"
            new_counter = length_a * 58 if word == "ok" else counter
            pending = t210.posting(contracts, fee_a, word == "ok")
            out.append(f"{length} {offered} {demanded} {int(clause_b)} {fee_o} {rounds} {word} {new_counter} {pending} {state['s']}")
    return out
