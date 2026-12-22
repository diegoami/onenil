"""[designed: T174; the rules are archaeology's F276 item 1] The extra time's starts `0AB9:7E73` and `7EBE` against the listing run as machine code.

The oracle is the `0F94` spec's memory; `1E14` and `0F94` run for real, the match driver `7C3F` returns at once and the team screen `D5D6` counts its calls (each is its own rule). The port answers through `week::match_play::diff`.

  extra1|extra2  (the `event` payload, then `D0AD`, `D1CB`)
  -> the `event` answer, then `D0AC`, `D0AE .. D0B3`, `D0B9`, `D09F`, `D0BA`, `D0AD`, the screen count
"""
import importlib.util
import random
from pathlib import Path

_spec = importlib.util.spec_from_file_location("t174_event_for_extra", Path(__file__).with_name("T174_event.py"))
event = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(event)

TASK = "T174-7E73"
RULE = "week::match_play"
# the second start's side flipped to the first's, for `diff_rules.py --mutate`
MUTATION = ("season/src/week/fulltime.rs", "isize::from(ds[0xD0AD] == 0)", "isize::from(ds[0xD0AD] != 0)")
MARKER = 0xE900


def trap_addresses(root):
    return event.trap_addresses(root)


def states(n, seed):
    rng = random.Random(seed ^ 0x7E73)
    return ["extra%d%s %d %d" % (1 + i % 2, payload[5:], rng.choice([0, 1]), rng.choice([0, 1])) for i, payload in enumerate(event.states(n, seed))]


class Machine(event.Machine):
    def __init__(self, root):
        super().__init__(root)
        self.uc.mem_write(0x0AB9 * 16 + 0x7C3F, b"\xc3")
        self.uc.mem_write(0x0AB9 * 16 + 0xD5D6, b"\xfe\x06" + MARKER.to_bytes(2, "little") + b"\xc2\x02\x00")

    def run(self, v, entry):
        uc, X = self.uc, self.X
        *base, d0ad, d1cb = v
        ds = event.DS * 16
        event.Machine.run(self, base)          # lays the memory out (and runs one event on it)
        side, w8, w6, code, count, rest = base[0], base[1], base[2], base[3], base[4], base[5:]
        d146, d1c0, records, d08a, weights, squads = rest[:80], rest[80:84], rest[84:132], rest[132:136], rest[136:200], rest[200:]
        uc.mem_write(ds + 0x0380, count.to_bytes(2, "little"))
        for at, values in ((0xD146, d146), (0xD1C0, d1c0), (0xA530, records), (0xD08A, d08a), (0x097A, weights)):
            uc.mem_write(ds + at, bytes(values))
        uc.mem_write(ds + 0xA560, bytes(8))
        uc.mem_write(ds + 0xD09A, bytes(4))
        uc.mem_write(ds + 0xD0AD, bytes([d0ad]))
        uc.mem_write(ds + 0xD1CB, bytes([d1cb]))
        uc.mem_write(ds + MARKER, b"\0")
        sp = 0xFFF0 - 2
        uc.mem_write(event.SS * 16 + sp, self.hole.to_bytes(2, "little"))
        for reg, val in ((X.UC_X86_REG_SP, sp), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, val)
        uc.emu_start(0x0AB9 * 16 + entry, 0x0AB9 * 16 + self.hole, count=200000)
        answer = " ".join(bytes(uc.mem_read(ds + at, n)).hex() for at, n in ((0xD146, 80), (0xD1C0, 4), (0x0380, 2), (0xA530, 56), (0xD09A, 4)))
        return answer + " " + "".join(bytes(uc.mem_read(ds + at, n)).hex() for at, n in ((0xD0AC, 1), (0xD0AE, 6), (0xD0B9, 1), (0xD09F, 1), (0xD0BA, 1), (0xD0AD, 1), (MARKER, 1)))


_M = {}


def oracle(research_root, payloads):
    key = str(research_root)
    if key not in _M:
        _M[key] = Machine(research_root)
    return [_M[key].run([int(x) for x in p.split()[1:]], 0x7E73 if p.startswith("extra1 ") else 0x7EBE) for p in payloads]
