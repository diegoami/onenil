"""[designed: T192] The human's transfers (F208, F209) against archaeology's `runs/T211` and `runs/T212` rule functions.

`T211` (`transfer_value`, `asking_price`, `default_bid`, `step_bid`, `accepts_bid`: `485D`, `0B1F`/`070C`/`49D7`/`342F`, `07CC`) and `T212`
(`entry_flag`, `make_entry`, `push_entry`, `is_used`: `6350`). The tables (`DS:9828` to the index 256, `DS:1274`, `DS:1284`, `DS:00EC`) are the synthetic ones
of the port's `diff_tables()` (`words[i] = 3 i + i^2/50`, the level adjustment `(5 l mod 11) - 5`, the age limits 27 and 30, the steps +/- 7, 700, 7000,
70000): no original byte is read. Payloads (season/src/transfers.rs `diff`):
  value code level age rating gk word2           bid code level age rating gk word2 key(unused) key
  price code place r1 r2 mark level age rating gk word2        accept bid price
  log n manager_club club other age pos w0 w2 season week amount   -> the used entries and the newest entry's bytes
"""
import importlib.util
import random
import sys
from pathlib import Path

TASK = "T192"
RULE = "transfers"
# one comparison of the port flipped, for `diff_rules.py --mutate`: a bid at the price is no longer accepted
MUTATION = ("season/src/transfers.rs", "    bid >= price\n", "    bid > price\n")

WORDS = [3 * i + i * i // 50 for i in range(257)]
ADJ = [((5 * l) % 11) - 5 for l in range(16)]
LIMITS = (27, 30)
STEPS = {5: 7, 6: -7, 7: 700, 8: -700, 9: 7000, 10: -7000, 11: 70_000, 12: -70_000}


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for i in range(n):
        k = i % 5
        player = [rng.randrange(256), rng.randrange(16), rng.randrange(17, 40), rng.randrange(18, 40), rng.randrange(2), rng.choice([0, rng.randrange(0, 600)])]
        if k == 0:
            out.append("value " + " ".join(map(str, player)))
        elif k == 1:
            out.append("bid " + " ".join(map(str, player)) + f" 0 {rng.randrange(5, 13)}")
        elif k == 2:
            price = rng.randrange(0, 5_000_000)
            out.append(f"accept {rng.choice([price, price - 1, price + 1, rng.randrange(0, 5_000_000)])} {price}")
        elif k == 3:
            code = rng.randrange(256)
            out.append(f"price {code} {rng.randrange(1, 17)} {rng.randrange(1, 7)} {rng.randrange(1, 7)} {rng.choice([0, 0, 1, 2])} "
                       f"{rng.randrange(16)} {player[2]} {player[3]} {player[4]} {player[5]}")
        else:
            out.append(f"log {rng.choice([0, 1, 3, 498, 499])} {rng.randrange(1, 177)} {rng.randrange(1, 177)} {rng.randrange(1, 177)} {rng.randrange(15, 40)} "
                       f"{rng.randrange(14)} {rng.randrange(65536)} {rng.randrange(65536)} {rng.randrange(1, 4)} {rng.randrange(1, 58)} {rng.randrange(0, 2_000_000)}")
    return out


def _load(research_root, task):
    spec = importlib.util.spec_from_file_location(f"arch_t{task}", Path(research_root) / f"runs/T{task}/check.py")
    mod = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(mod)
    return mod


def oracle(research_root, payloads):
    t211, t212 = _load(research_root, 211), _load(research_root, 212)
    kw = dict(words=WORDS, adj=ADJ, limits=LIMITS)
    out = []
    for p in payloads:
        tag, *rest = p.split()
        v = [int(x) for x in rest]
        if tag == "value":
            out.append(str(t211.transfer_value(v[0], v[1], v[2], v[3], bool(v[4]), v[5], **kw)))
        elif tag == "bid":
            b = t211.default_bid(v[0], v[1], v[2], v[3], bool(v[4]), v[5], **kw)
            out.append(f"{b} {t211.step_bid(b, v[7], steps=STEPS)}")
        elif tag == "accept":
            out.append(str(int(t211.accepts_bid(v[0], v[1]))))
        elif tag == "price":
            code, place, r1, r2, mark, level, age, rating, gk, word2 = v
            out.append(str(t211.asking_price(code, place, r1, r2, mark, level, age, rating, bool(gk), word2, **kw)))
        else:
            n, mclub, club, other, age, pos, w0, w2, season, week, amount = v
            block = bytearray(t212.BLOCK)
            for e in range(1, n + 1):
                block[18 * e + 3] = 7
                block[18 * e + 0xF:18 * e + 0x11] = (1).to_bytes(2, "little")
            entry = t212.make_entry(66, 9, t212.entry_flag(mclub, club), other, age, pos, w0, w2, season, week, amount)
            after = t212.push_entry(bytes(block), entry)
            used = sum(1 for e in range(0, 501) if int.from_bytes(after[18 * e + 0xF:18 * e + 0x11], "little") != 0)
            out.append(f"{used} " + ".".join(str(b) for b in after[18:36]))
    return out
