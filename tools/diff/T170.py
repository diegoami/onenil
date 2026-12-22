"""[designed: T170; the rule is archaeology's F158 and week.md step 2] The matchday `0AB9:EAB6` against the listing run as machine code.

The oracle runs `EAB6` with `E479`, `1998:1B99` and `1B55:421A` as the listing has them (Unicorn, archaeology `docs/handover.md`
"Running a routine from the listing's bytes"), and every other callee stubbed: a stub records its arguments (and `E679` marks the
two clubs' entries played as `E6D7-E73C` does, `232A:076D` is the game's generator, `24BC:0222` fills). The answer is the list, `D084`,
the calls in order and the seed at the end. The port answers the same payload through `matchday::diff`.

Payload: `walk week seed kind` (`kind`: the week's byte of the schedule at DS:A26A, read from archaeology's hex) then the table order (176 clubs), the week's calendar entry of each club (176 x kind, opponent, third byte)
and byte 0x3A of each club's record (176).
"""
import importlib.util
import random
from pathlib import Path
import traps  # the shared trap helper (tools/diff/traps.py)

TASK = "T170"
RULE = "week::matchday"
NEEDS_ROOT = True  # `states` reads the week's schedule byte from archaeology's data segment hex
# one comparison of the port flipped, for `diff_rules.py --mutate`: a status of 1 is no longer "to play" (E479)
MUTATION = ("season/src/week/matchday.rs", "(e[2] >> 4) <= 1", "(e[2] >> 4) < 1")

CLUBS = 176
DS, SS = 0x2864, 0x9000
CAL_SEG, CLUB_SEG = 0x4100, 0x5000
EAB6 = (0x0AB9, 0xEAB6)
SENT = 0xF000
# the weeks' competition kinds, for choosing weeks (the oracle reads the real table from the data segment)
LEAGUE = [5, 6, 7, 9, 11, 13, 15, 16, 17, 19, 21, 24, 26, 28, 30, 32]
OTHER = [1, 2, 3, 4, 8, 10, 12, 14, 18, 23, 25, 29, 37, 51, 57]


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset); `tools/test_diff_traps.py` checks them against the listing."""
    return [(SENT, 0)]


def states(n, seed, research_root):
    schedule = _t256(research_root).data_bytes(0xA26A, 0xA26A + 59)
    rng = random.Random(seed)
    out = []
    for _ in range(n):
        week = rng.choice(LEAGUE + OTHER + [rng.randrange(1, 59)])
        table = list(range(1, CLUBS + 1))
        rng.shuffle(table)
        ent = [[0, 0, 0] for _ in range(CLUBS + 1)]
        order = list(range(1, CLUBS + 1))
        rng.shuffle(order)
        pairs = rng.randrange(0, 70)
        kind = rng.choice([0, 0, 0, 3, 4, 5, 1])
        for i in range(pairs):
            h, a = order[2 * i], order[2 * i + 1]
            hv, av = rng.choice([(1, 0), (1, 0), (2, 2), (1, 1), (0, 0), (15, 7)])
            hs = rng.choice([0, 0, 0, 1, 1, 2, 4, 8])
            as_ = rng.choice([hs, hs, 0, 1, 4])
            ent[h] = [kind, a, hs << 4 | hv]
            ent[a] = [kind, h, as_ << 4 | av]
        if rng.random() < 0.15:                     # a one-sided entry (an opponent without the reverse)
            c = rng.randrange(1, CLUBS + 1)
            ent[c] = [kind, rng.randrange(1, CLUBS + 1), 1]
        flags = [0] * CLUBS
        for _ in range(rng.choice([0, 1, 2, 5, 12])):
            flags[rng.randrange(CLUBS)] = rng.choice([1, 1, 255])
        flat = [x for c in range(1, CLUBS + 1) for x in ent[c]]
        out.append("walk %d %d %d %s" % (week, rng.randrange(65536), schedule[week], " ".join(map(str, table + flat + flags))))
    return out


def _t256(root):
    spec = importlib.util.spec_from_file_location("archaeology_t256_oracle", Path(root) / "runs/T256/oracle.py")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


class Walk:
    def __init__(self, root):
        import unicorn
        from unicorn import x86_const as X
        self.u, self.X = unicorn, X
        t = _t256(root)
        image = {}
        for seg, parts in ((0x0AB9, ["seg_0AB9_21.asm", "seg_0AB9_22.asm"]), (0x1998, ["seg_1998_03.asm"]), (0x1B55, ["seg_1B55_07.asm"])):
            image.update(t.listing_bytes(seg, parts))
        self.schedule = t.data_bytes(0xA26A, 0xA26A + 59)
        uc = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_16)
        uc.mem_map(0, 0x100000)
        for a, b in image.items():
            uc.mem_write(a, bytes([b]))
        uc.mem_write(SENT * 16, b"\xf4")
        # (segment, offset, far?, words popped, name)
        stubs = [(0x0AB9, 0xE5EF, 0, 2, "p"), (0x0AB9, 0xE1F2, 0, 2, "s"), (0x0AB9, 0xE679, 0, 1, "r"), (0x0AB9, 0xE8F3, 0, 1, "h"),
                 (0x0AB9, 0x9CAC, 0, 1, "c"), (0x0AB9, 0x9840, 0, 0, "l"), (0x0AB9, 0xE87A, 0, 1, "t"), (0x1998, 0x1897, 1, 3, "q"),
                 (0x232A, 0x052F, 1, 4, "n"), (0x24BC, 0x034B, 1, 4, "n"), (0x26C9, 0x0A12, 1, 5, "n"), (0x24BC, 0x0C58, 1, 0, "k"),
                 (0x232A, 0x099B, 1, 0, "n"), (0x232A, 0x076D, 1, 1, "d"), (0x24BC, 0x0222, 1, 4, "f")]
        self.at = {}
        for seg, off, far, words, name in stubs:
            lin = seg * 16 + off
            if far:
                code = b"\xcb" if words == 0 else b"\xca" + (2 * words).to_bytes(2, "little")
            else:
                code = b"\xc3" if words == 0 else b"\xc2" + (2 * words).to_bytes(2, "little")
            uc.mem_write(lin, code)
            self.at[lin] = (name, far)
            uc.hook_add(unicorn.UC_HOOK_CODE, self._hook, begin=lin, end=lin)
        self.uc = uc

    def _w(self, k, far):
        uc, X = self.uc, self.X
        base = (4 if far else 2) + 2 * k
        return int.from_bytes(uc.mem_read(SS * 16 + uc.reg_read(X.UC_X86_REG_SP) + base, 2), "little")

    def _club(self, frame):
        i = int.from_bytes(self.uc.mem_read(SS * 16 + frame - 2, 2), "little")
        return self.uc.mem_read(DS * 16 + 0xD4FB + i, 1)[0], i

    def _hook(self, uc, address, size, user):
        name, far = self.at[address]
        X, ev = self.X, self.events
        if name == "p":
            frame, flag = self._w(0, far), self._w(1, far)
            uc.mem_write(SS * 16 + frame - 7, bytes([flag & 255]))
            ev.append("P%d:%d" % (flag, self._club(frame)[0]))
        elif name == "s":
            week, club = self._w(0, far), self._w(1, far)
            ev.append("S%d:%d" % (club, week))
        elif name == "r":
            frame = self._w(0, far)
            club, _ = self._club(frame)
            week = int.from_bytes(uc.mem_read(SS * 16 + frame + 6, 2), "little")
            ev.append("R%d" % club)
            self._mark(club, week)
        elif name == "h":
            ev.append("H%d" % self._club(self._w(0, far))[0])
        elif name == "c":
            ev.append("C%d" % self._w(0, far))
        elif name == "l":
            ev.append("L")
        elif name == "t":
            ev.append("T")
        elif name == "q":
            ev.append("Q%d:%d:%d" % (self._w(2, far), self._w(1, far), self._w(0, far)))
        elif name == "k":
            uc.reg_write(X.UC_X86_REG_AX, 0)
        elif name == "d":
            n = self._w(0, far)
            self.seed = (self.seed * 0x7ABD + 0x1B0F) & 0xFFFF
            uc.reg_write(X.UC_X86_REG_AX, ((self.seed * n) >> 16) + 1)
        elif name == "f":
            value, count, off, seg = (self._w(k, far) for k in range(4))
            uc.mem_write(seg * 16 + off, bytes([value & 255]) * count)

    def _mark(self, club, week):
        """E679 at E6D7-E73C: the status nibble of the listed club's entry and its opponent's becomes 4 (unless 8)."""
        uc = self.uc
        at = lambda c: CAL_SEG * 16 + 174 * (c - 1) + 3 * (week - 1)  # noqa: E731
        opp = uc.mem_read(at(club) + 1, 1)[0]
        for c in (club, opp):
            if 1 <= c <= CLUBS:
                third = uc.mem_read(at(c) + 2, 1)[0]
                if third >> 4 != 8:
                    uc.mem_write(at(c) + 2, bytes([(third & 15) + 0x40]))

    def run(self, week, seed, table, entries, flags):
        uc, X = self.uc, self.X
        far = lambda off, seg: off.to_bytes(2, "little") + seg.to_bytes(2, "little")  # noqa: E731
        ds = DS * 16
        uc.mem_write(ds, bytes(0x10000))
        uc.mem_write(ds + 0xA26A, self.schedule)
        uc.mem_write(ds + 0xD7CA, far(0, CAL_SEG))
        uc.mem_write(ds + 0xD7C2, far(0, CLUB_SEG))
        uc.mem_write(ds + 0xD7D6, bytes(table))
        cal = bytearray(0x10000)
        for c in range(CLUBS):
            at = 174 * c + 3 * (week - 1)
            if week >= 1:
                cal[at:at + 3] = bytes(entries[3 * c:3 * c + 3])
        uc.mem_write(CAL_SEG * 16, bytes(cal))
        clubs = bytearray(0x10000)
        for c in range(CLUBS):
            clubs[62 * c + 0x3A] = flags[c]
        uc.mem_write(CLUB_SEG * 16, bytes(clubs))
        self.events, self.seed = [], seed
        uc.mem_write(SS * 16, bytes(0x10000))
        sp = 0xFFF0
        for w in (week, SENT, 0):
            sp -= 2
            uc.mem_write(SS * 16 + sp, (w & 0xFFFF).to_bytes(2, "little"))
        for reg, v in ((X.UC_X86_REG_SS, SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_DS, DS), (X.UC_X86_REG_ES, DS),
                       (X.UC_X86_REG_CS, EAB6[0]), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, v)
        uc.emu_start(EAB6[0] * 16 + EAB6[1], SENT * 16, count=3_000_000)
        count = int.from_bytes(uc.mem_read(ds + 0xD686, 2), "little")
        listing = list(uc.mem_read(ds + 0xD4FB + 1, count))
        d084 = uc.mem_read(ds + 0xD084, 1)[0]
        out = ["N%d" % count] + ["c%d" % c for c in listing] + ["D%d" % d084] + self.events + ["W%d" % self.seed]
        return " ".join(out)


_WALK = {}


def oracle(research_root, payloads):
    key = str(research_root)
    if key not in _WALK:
        _WALK[key] = Walk(research_root)
    machine = _WALK[key]
    out = []
    for p in payloads:
        v = [int(x) for x in p.split()[1:]]
        week, seed, rest = v[0], v[1], v[3:]
        table, entries, flags = rest[:CLUBS], rest[CLUBS:4 * CLUBS], rest[4 * CLUBS:]
        out.append(machine.run(week, seed, table, entries, flags))
    return out
