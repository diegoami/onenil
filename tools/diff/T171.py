"""[designed: T171; the rules are archaeology's F196, F07, F09] The headless match `0AB9:E8F3` against the listing run as machine code.

The oracle runs `0AB9:E8F3` with `1B55:50EB` (`4B4A`, `4A37`, `4F89`, `4F05`, `4E81`), `0AB9:D983`, `D904`, `1B55:17C2`, `232A:01C5`, `01E3` and the
runtime's random (`232A:076D` -> `24BC:0D01`, `0D1C` -> `0CDC`, the seed in the data segment) from archaeology's committed listing bytes under Unicorn
(docs/handover.md, "Running a routine from the listing's bytes"), the data segment from archaeology's committed hex listing; nothing is stubbed. A match
that reaches `1998:022B` with a week it does not map (the word it returns is an uninitialised stack local no finding knows, F454) answers `unported`, as the port does. The two-legged test
`1A1C` with `17F9` and `19CD` runs for real (F454 item 5). The port answers the same payloads through
`week::headless::diff`.

  match seed week kind byteA byteB levelA levelB staff(4) + 22 players x (8 + 15 bytes)
      club 3 (slots 1 ..= 11 = the players 1 ..= 11, staff entries 5 and 6) plays club 9 (players 21 ..= 31, staff 7 and 8) in the week: both calendar
      entries have the kind, the opponent and the byte (the venue nibble 1 makes A the home side; the high nibble is the status)
  -> the goals D086 D087, the eight values D674 ..= D682, the score byte of A, the calendar bytes of A and B, the seed at the end
"""
import importlib.util
import random
from pathlib import Path
import traps  # noqa: E402  the shared trap helper (tools/diff/traps.py)

TASK = "T171"
RULE = "week::headless"
# one comparison of the port flipped, for `diff_rules.py --mutate`: a contest is won on a tie (F07 item 2: a tie is lost)
MUTATION = ("season/src/week/headless.rs", "if b <= a {", "if b < a {")

DS, SS = 0x2864, 0x9000
SEG = {"recs": 0xA000, "p8": 0x4000, "p15": 0x5000, "cal": 0x6000, "scores": 0x7000, "staff": 0x8000}
FRAME = 0x8000
A, B = 3, 9


def trap_addresses(root):
    """The return addresses this spec halts on (`seg`, `off`); `tools/test_diff_traps.py` checks them against the listing."""
    return [(0x0AB9, traps.near(root, 0x0AB9))]


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for i in range(n):
        kind = rng.choice([0, 1, 3, 3, 4, 4, 5, 6, 7])
        # the status nibble 1 reaches the decider test: kinds 3 and 4 know it (17C2); the others reach the two-legged test 1A1C (F454)
        status = rng.choice([0, 0, 1, 1, 1])
        venue = rng.choice([0, 1, 1])
        week = rng.choice([7, 0x30, 0x39, 12, 22, 33, 33, 43, 53, 12, 22, 33, 33, 43, 53, rng.randrange(1, 59)])
        if week in (12, 22, 33, 43, 53) and rng.random() < 0.7:
            kind, status = rng.choice([0, 1, 5]), 1      # a two-legged tie: kinds other than 3 and 4, the status nibble 1
        if week == 0x30 and rng.random() < 0.5:
            kind = 7
        if week == 0x39 and rng.random() < 0.5:
            kind = 6
        tight = rng.random() < 0.4          # small values: low scores, level matches, so the decider's chances and coin are visited
        players = []
        for k in range(22):
            group = 0 if k % 11 == 0 else rng.randrange(1, 14)
            position = group if rng.random() < 0.7 else rng.randrange(0, 14)
            rating = rng.choice([60, 61, 62]) if tight else rng.randrange(40, 120)
            fitness = rng.choice([100, 100, 100, 1, 0, 0x80, 0xFF]) if not tight else rng.choice([1, 2, 3])
            form = rng.choice([0, 5, 0x1F, 0x20, 0xF0]) if not tight else 0
            card = rng.choice([0, 0, 0, 0, 0x80, 0x04, 0x02]) if not tight else 0
            p8 = [0, 0, 0, 0, rating, 0, position, group]
            p15 = [0] * 15
            p15[6], p15[8], p15[0xB] = form, fitness, card
            players += p8 + p15
        staff = [rng.randrange(256) for _ in range(4)]
        prev_score = rng.choice([0x00, 0x11, 0x22, 0x01, 0x10, 0x21, 0x12, 0x32, 0x23, rng.randrange(256)])      # the first leg's score byte of club A
        prev_row = rng.choice([0, 1, 0x10, 0x11, rng.randrange(256)])                                         # and the byte 2 of its calendar row (the venue nibble in the low nibble)
        out.append("match %d %d %d %d %d %d %d %s %s %d %d" % (
            rng.randrange(65536), week, kind, (status << 4) | venue, (status << 4) | (1 - venue if rng.random() < 0.2 else 0),
            rng.choice([0, 1, 4]), rng.choice([0, 1, 4]), " ".join(map(str, staff)), " ".join(map(str, players)), prev_score, prev_row))
    return out


def _t256(root):
    spec = importlib.util.spec_from_file_location("archaeology_t256_oracle", Path(root) / "runs/T256/oracle.py")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


class Machine:
    def __init__(self, root):
        import unicorn
        from unicorn import x86_const as X
        self.unicorn, self.X = unicorn, X
        t = _t256(root)
        image = {}
        for seg, parts in ((0x0AB9, ["seg_0AB9_20.asm", "seg_0AB9_22.asm"]),
                           (0x1B55, ["seg_1B55_03.asm", "seg_1B55_07.asm", "seg_1B55_08.asm"]),
                           (0x1998, ["seg_1998_01.asm"]), (0x232A, ["seg_232A_01.asm"]), (0x24BC, ["seg_24BC_01.asm", "seg_24BC_02.asm"])):
            image.update(t.listing_bytes(seg, parts))
        self.data = t.data_bytes(0, 0xA530)
        uc = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_16)
        uc.mem_map(0, 0x100000)
        for a, b in image.items():
            uc.mem_write(a, bytes([b]))
        self.hole = traps.near(root, 0x0AB9)
        uc.mem_write(0x0AB9 * 16 + self.hole, b"\xf4")
        self.stale_at = 0x1998 * 16 + 0x026C         # `1998:022B` returns its uninitialised local for a week it does not map (F454): the port answers `unported`
        uc.hook_add(unicorn.UC_HOOK_CODE, self._hook, begin=self.stale_at, end=self.stale_at)
        self.uc, self.unported = uc, False

    def _hook(self, uc, address, size, user):
        # at `022B`'s common return: the week argument is `[bp + 6]`; the weeks it maps wrote `[bp - 2]`, the others leave the stale local
        bp = uc.reg_read(self.X.UC_X86_REG_BP)
        arg = int.from_bytes(bytes(uc.mem_read(uc.reg_read(self.X.UC_X86_REG_SS) * 16 + bp + 6, 2)), "little")
        if arg not in (12, 22, 33, 43, 53):
            self.unported = True
            uc.emu_stop()

    def run(self, v):
        uc, X = self.uc, self.X
        seed, week, kind, byte_a, byte_b, level_a, level_b = v[:7]
        staff, flat = v[7:11], v[11:-2]
        prev_score, prev_row = v[-2], v[-1]
        self.unported = False
        ds = DS * 16
        uc.mem_write(ds, bytes(0x10000))
        uc.mem_write(ds, bytes(self.data))
        for ptr, seg in ((0xD7BA, "p8"), (0xD7BE, "p15"), (0xD7C2, "recs"), (0xD7CA, "cal"), (0xD7CE, "scores"), (0xDCC8, "staff")):
            uc.mem_write(ds + ptr, (0).to_bytes(2, "little") + SEG[seg].to_bytes(2, "little"))
        uc.mem_write(ds + 0xDE84, (0xA51C).to_bytes(2, "little") + DS.to_bytes(2, "little"))   # [DS:DE84] points at the seed word
        uc.mem_write(ds + 0xA51C, seed.to_bytes(2, "little"))
        mem = {k: bytearray(0x10000) for k in SEG}
        ids = list(range(1, 12)) + list(range(21, 32))
        for k, pid in enumerate(ids):
            rec = flat[23 * k:23 * k + 23]
            mem["p8"][8 * pid:8 * pid + 8] = bytes(rec[:8])
            mem["p15"][15 * pid:15 * pid + 15] = bytes(rec[8:])
        for club, first, entries, level in ((A, 1, (5, 6), level_a), (B, 21, (7, 8), level_b)):
            at = 62 * (club - 1)
            for k in range(11):
                mem["recs"][at + 2 * k:at + 2 * k + 2] = (first + k).to_bytes(2, "little")
            mem["recs"][at + 0x28:at + 0x2A] = entries[0].to_bytes(2, "little")
            mem["recs"][at + 0x2A:at + 0x2C] = entries[1].to_bytes(2, "little")
            mem["recs"][at + 0x37] = level
        for e, b2 in zip((5, 6, 7, 8), staff):
            mem["staff"][4 * e + 2] = b2
        for club, opp, byte in ((A, B, byte_a), (B, A, byte_b)):
            at = 174 * (club - 1) + 3 * (week - 1)
            mem["cal"][at:at + 3] = bytes([kind, opp, byte])
        first = {12: 10, 22: 20, 33: 27, 43: 39, 53: 48}.get(week)
        if first:       # the first leg of club A (`022B`'s week): its score byte and the byte 2 of its calendar row
            mem["scores"][58 * (A - 1) + first - 1] = prev_score
            mem["cal"][174 * (A - 1) + 3 * (first - 1) + 2] = prev_row
        for name, m in mem.items():
            uc.mem_write(SEG[name] * 16, bytes(m))
        uc.mem_write(ds + 0xD4FB + 1, bytes([A]))                  # the listed club of the caller's index 1
        uc.mem_write(SS * 16, bytes(0x10000))
        uc.mem_write(SS * 16 + FRAME + 6, week.to_bytes(2, "little"))
        uc.mem_write(SS * 16 + FRAME - 2, (1).to_bytes(2, "little"))
        # E8F3 is a near routine (`ret 2`): the frame pointer is its argument, its return address a halting hole in its own segment
        sp = 0xFFF0
        for w in (FRAME, self.hole):
            sp -= 2
            uc.mem_write(SS * 16 + sp, w.to_bytes(2, "little"))
        for reg, val in ((X.UC_X86_REG_SS, SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_DS, DS), (X.UC_X86_REG_ES, DS),
                         (X.UC_X86_REG_CS, 0x0AB9), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, val)
        uc.emu_start(0x0AB9 * 16 + 0xE8F3, 0x0AB9 * 16 + self.hole, count=2_000_000)
        if self.unported:
            return "unported"
        rd = lambda base, off, n: bytes(uc.mem_read(base + off, n))
        out = list(rd(ds, 0xD086, 2))
        out += [int.from_bytes(rd(ds, 0xD674 + 2 * k, 2), "little") for k in range(8)]
        out.append(rd(SEG["scores"] * 16, 58 * (A - 1) + week - 1, 1)[0])
        out += [rd(SEG["cal"] * 16, 174 * (c - 1) + 3 * (week - 1) + 2, 1)[0] for c in (A, B)]
        out.append(int.from_bytes(rd(ds, 0xA51C, 2), "little"))
        return " ".join(map(str, out))


_M = {}


def oracle(research_root, payloads):
    key = str(research_root)
    if key not in _M:
        _M[key] = Machine(research_root)
    return [_M[key].run([int(x) for x in p.split()[1:]]) for p in payloads]
