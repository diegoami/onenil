"""[designed: T174; the rules are archaeology's F329 (`0AB9:DD02`)] One step of a match against the listing run as machine code.

The oracle runs `0AB9:DD02` from archaeology's committed listing bytes under Unicorn (docs/handover.md, "Running a routine from the listing's bytes") with `50EB`, `D983`, `076D` (the seed word), `4F89`, `01C5`, `093F`, `6B2F`, `78B7` and `DB68` run for real.
Stubs: the screen calls (`26C9:0A12`, `00D6`, `1998:02DF`, `232A:022E`, `041B`, `07C9`, `26C9:0BD2`), `24BC:0C58` answers no key (O10); `DBC6` runs for real; `6A7A` runs for real; a run that reaches `087B` or `AEB8` (not ported) answers `unported <address>`, as the port does.
The port answers the same payloads through `week::short_step::diff`.

  step  seed week humanA humanB  D6E4(4) 0D56(2) 0D29 D0AC D0AE(2) D0B2(2) D0B4(2) D0C4(2) D6DD D6DE(2) D6E0(2) D6E2 D1CC D074(2) 0D32(2) D146(80) scene(25 x 23)  staff(4)  22 players x (8 + 15 bytes)
  -> D086(2) D0C4(2) D674(16) D0B0(2) D0B8, the score byte, the 22 records' first words, the 22 fitness bytes, the seed; D09F D128(2) D0E3(69) D0D6(20) D197(40) D0CC(4) scene(575), 22 x 15 bytes, the two club rows
"""
import importlib.util
import random
from pathlib import Path
import traps  # the shared trap helper (tools/diff/traps.py)

TASK = "T174-DD02"
RULE = "week::short_step"
# one comparison of the port flipped, for `diff_rules.py --mutate`: the fitness floor (a byte of 1 is left alone)
MUTATION = ("season/src/week/short_step.rs", "if fitness as i8 > 1 {", "if fitness as i8 > 2 {")

DS, SS = 0x2864, 0x9000
SEG = {"recs": 0xA000, "p8": 0x4000, "p15": 0x5000, "scores": 0x7000, "staff": 0x8000, "state": 0xB000, "screen": 0xC000}
CELLS = [(0xD6E4, 4), (0x0D56, 2), (0x0D29, 1), (0xD0AC, 1), (0xD0AE, 2), (0xD0B2, 2), (0xD0B4, 2), (0xD0C4, 2), (0xD6DD, 1), (0xD6DE, 2), (0xD6E0, 2), (0xD6E2, 1), (0xD1CC, 1),
         (0xD074, 2), (0x0D32, 2), (0xD146, 80), (0xCCEF, 25 * 23), (0xD09F, 2), (0xD0B7, 1), (0xD0B9, 1), (0xD1CA, 1), (0xD0CC, 4), (0xD1CB, 1), (0xD0AD, 1), (0xD197, 40), (0xD0E3, 0x45)]
A, B = 3, 9
IDS = list(range(1, 12)) + list(range(21, 32))
STOPS = {(0x1998, 0x087B): "1998:087B"}
# screen calls: (segment, offset) -> the stub's bytes (`ret n` / `retf n`)
STUBS = {(0x26C9, 0x0A12): b"\xca\x0a\x00", (0x0AB9, 0x00D6): b"\xc2\x04\x00", (0x1998, 0x02DF): b"\xca\x04\x00", (0x232A, 0x022E): b"\xcb", (0x232A, 0x041B): b"\xca\x0e\x00",
         (0x232A, 0x07C9): b"\xca\x04\x00", (0x26C9, 0x0BD2): b"\xca\x08\x00", (0x24BC, 0x0C58): b"\x31\xc0\xcb", (0x1998, 0x045C): b"\xca\x04\x00", (0x0AB9, 0xADD0): b"\xc2\x04\x00",
         (0x1998, 0x01E0): b"\xca\x02\x00", (0x232A, 0x052F): b"\xca\x08\x00", (0x1B55, 0x0EE3): b"\xca\x06\x00", (0x24BC, 0x19A6): b"\xca\x02\x00", (0x0AB9, 0x09BD): b"\xc2\x06\x00"}
SCORED = ((0xD09F, 1), (0xD128, 2), (0xD0E3, 0x45), (0xD0D6, 20), (0xD197, 40), (0xD0CC, 4), (0xCCEF, 25 * 23))


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset); `tools/test_diff_traps.py` checks them against the listing."""
    return [(0x0AB9, traps.near(root, 0x0AB9))]


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for _ in range(n):
        week = rng.randrange(1, 59)
        humans = rng.choice([(0, 0), (A, 0), (0, B), (A, B)])
        players = []
        for _pid in IDS:
            p8 = [rng.randrange(256) for _ in range(8)]
            p8[0] = A if _pid <= 11 else B          # the player's club: `164F` (inside a substitution) reads it
            p8[6] = rng.randrange(1, 13)
            p8[7] = rng.randrange(14)                  # a position: the rows of `4E81`'s table hold 14
            p8[5] = rng.randrange(14)                  # the row of `9F6E`'s table (22 bytes each)
            p15 = [rng.randrange(256) for _ in range(15)]
            p15[8] = rng.choice([100, 100, 2, 1, 0, 3, 0x80, 0xFF])
            p15[6] = rng.randrange(0x10)             # form stays below 0x20 after `67D0` adds to it: `1AE2` reads no frame word (F370)
            p15[0xB] = rng.choice([0, 0, 0, 0x40, 0x80, 0x20, 0x04, 0x02])
            if _pid in (2, 3, 4, 22, 23, 24):          # the scorer's pick redraws until a player can play: never an endless loop
                p15[8], p15[0xB] = 100, 0
            players += p8 + p15
        scene = []
        for index in range(23):
            rec = [rng.randrange(256) for _ in range(25)]
            rec[0xE], rec[0xF] = rng.choice(IDS), 0
            rec[7] = index                 # a record's byte 7 is its own number
            if index in (1, 12):           # the records the substitution point asks about hold players who can play, so a
                rec[0xE] = 2 if index == 1 else 22          # human side's notice opens no team screen (that is `T174_team_screen`'s)
            if index in (3, 13):          # every circle `1D3A` can walk holds one of them
                rec[0xE] = 2 if index == 3 else 22
            scene += rec
        clock = rng.choice([0, 1, 5, 10, 25, 30, 0x22, rng.randrange(1, 100)])
        # mostly a clock no drawn minute can equal (a goal stops the step)
        goal_clock = rng.choice([0xFFFF, 0xFFFF, rng.randrange(0, 90), rng.randrange(1, 46), rng.randrange(1, 46), rng.randrange(1, 46)])
        scores = []
        for _i in range(40):
            scores += list(rng.choice([0, 1, 0x30, 0x58, 0xFFFF, rng.randrange(65536)]).to_bytes(2, "little"))
        cells = ([A, 0, B, 0] + [0, 11] + [rng.choice([0, 1])] + [rng.choice([0, 0xF])] + list(clock.to_bytes(2, "little")) + list(goal_clock.to_bytes(2, "little")) + [0, 0]
                 + [rng.choice([0, 1, 2, 9]), rng.choice([0, 1, 2, 9])] + [rng.choice([0] * 9 + [1])] + [0, 0] + [rng.choice([0, 0, rng.randrange(4)]), rng.choice([0, 0, rng.randrange(4)])] + [rng.choice([0, 0, 1])]
                 + [rng.choice([0, 0, 1])] + [rng.choice([0] + [1] * 9), rng.choice([0, 1])] + [rng.randrange(256), rng.randrange(256)] + scores + scene
                 + [rng.choice([1, 12, rng.randrange(1, 23)]), rng.choice([0, 0, rng.randrange(1, 23)])] + [rng.choice([0, 1])] + [rng.choice([0, 0, 0, 1])] + [rng.choice([0, 0, 1])]
                 + [rng.choice([0, 0, 1]) for _j in range(4)]
                 + [0, rng.choice([0, 1])]                  # D1CB (the half-time team screen is not run here), D0AD
                 + [rng.randrange(256) for _j in range(40)] + [rng.randrange(256) if _j % 3 else rng.choice(IDS) for _j in range(0x45)])
        staff = [rng.randrange(256) for _ in range(4)]
        out.append("step %d %d %d %d %s %s %s" % (rng.randrange(65536), week, humans[0], humans[1], " ".join(map(str, cells)), " ".join(map(str, staff)), " ".join(map(str, players))))
    return out


def _t256(root):
    spec = importlib.util.spec_from_file_location("archaeology_t256_oracle", Path(root) / "runs/T256/oracle.py")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


class Machine:
    def __init__(self, root):
        import glob
        import os
        import unicorn
        from unicorn import x86_const as X
        self.unicorn, self.X = unicorn, X
        t = _t256(root)
        image = {}
        for path in sorted(glob.glob(str(Path(root) / "static/1-0-exe/code/seg_*.asm"))):
            name = os.path.basename(path)
            image.update(t.listing_bytes(int(name[4:8], 16), [name]))
        self.data = t.data_bytes(0, 0xA530)
        uc = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_16)
        uc.mem_map(0, 0x100000)
        for a, b in image.items():
            uc.mem_write(a, bytes([b]))
        for (seg, off), code in STUBS.items():
            uc.mem_write(seg * 16 + off, code)
        self.hole = traps.near(root, 0x0AB9)
        uc.mem_write(0x0AB9 * 16 + self.hole, b"\xf4")
        self.stop = None
        for seg, off in STOPS:
            uc.hook_add(unicorn.UC_HOOK_CODE, self._hook, begin=seg * 16 + off, end=seg * 16 + off)
        self.stops = {seg * 16 + off: name for (seg, off), name in STOPS.items()}
        self.uc = uc
        # `03BB` (inside `164F`) reads its mode byte through `[DS:D0C0]`: a zeroed byte, as the port's club block
        def mode(uc, address, size, user):
            uc.mem_write(DS * 16 + 0xD0C0, (0).to_bytes(2, "little") + (0xE000).to_bytes(2, "little"))
        for at_entry in (0x6B2F, 0xA837, 0xAEB8, 0xDD02, 0x7C3F):
            self.uc.hook_add(self.unicorn.UC_HOOK_CODE, mode, begin=0x0AB9 * 16 + at_entry, end=0x0AB9 * 16 + at_entry)
        # `164F` (inside `A837` and `AEB8`) builds its marking strings: the string routines run for real here
        t = _t256(root)
        for seg in (0x232A, 0x26C9):
            for k in range(1, 4):
                try:
                    image = t.listing_bytes(seg, ["seg_%04X_%02d.asm" % (seg, k)])
                except FileNotFoundError:
                    continue
                for address, byte in image.items():
                    if any(seg * 16 + off <= address < seg * 16 + off + 3 for off in (0x07C9, 0x0BD2)):
                        self.uc.mem_write(address, bytes([byte]))

    def _hook(self, uc, address, size, user):
        self.stop = self.stops[address]
        uc.emu_stop()

    def run(self, v, entry=0xDD02):
        uc, X = self.uc, self.X
        seed, week, humans, rest = v[0], v[1], v[2:4], v[4:]
        ds = DS * 16
        uc.mem_write(ds, bytes(0x10000))
        uc.mem_write(ds, bytes(self.data))
        for ptr, seg in ((0xD7BA, "p8"), (0xD7BE, "p15"), (0xD7C2, "recs"), (0xD7CE, "scores"), (0xDCC8, "staff"), (0xD7D2, "state"), (0xDD58, "screen"), (0xDD5C, "screen"), (0xDD60, "screen")):
            uc.mem_write(ds + ptr, (0).to_bytes(2, "little") + SEG[seg].to_bytes(2, "little"))
        uc.mem_write(ds + 0xDCBA, bytes(humans))
        uc.mem_write(ds + 0xDE84, (0xA51C).to_bytes(2, "little") + DS.to_bytes(2, "little"))
        uc.mem_write(ds + 0xA51C, seed.to_bytes(2, "little"))
        at = 0
        for lo, n in CELLS:
            uc.mem_write(ds + lo, bytes(rest[at:at + n]))
            at += n
        staff, flat = rest[at:at + 4], rest[at + 4:]
        mem = {k: bytearray(0x10000) for k in SEG}
        mem["state"][0] = week
        for k, pid in enumerate(IDS):
            rec = flat[23 * k:23 * k + 23]
            mem["p8"][8 * pid:8 * pid + 8] = bytes(rec[:8])
            mem["p15"][15 * pid:15 * pid + 15] = bytes(rec[8:])
        for club, first, entries in ((A, 1, (5, 6)), (B, 21, (7, 8))):
            off = 62 * (club - 1)
            for k in range(11):
                mem["recs"][off + 2 * k:off + 2 * k + 2] = (first + k).to_bytes(2, "little")
            bench, like = (12, 27) if club == A else (32, 7)
            for k in range(5):          # the bench, words 12 ..= 16: the club's own reserves, with the rows of five of the other side's players
                mem["recs"][off + 22 + 2 * k:off + 24 + 2 * k] = (bench + k).to_bytes(2, "little")
                p8 = bytearray(mem["p8"][8 * (like + k):8 * (like + k) + 8])
                p8[0] = club
                mem["p8"][8 * (bench + k):8 * (bench + k) + 8] = p8
                mem["p15"][15 * (bench + k):15 * (bench + k) + 15] = mem["p15"][15 * (like + k):15 * (like + k) + 15]
            mem["recs"][off + 0x28:off + 0x2A] = entries[0].to_bytes(2, "little")
            mem["recs"][off + 0x2A:off + 0x2C] = entries[1].to_bytes(2, "little")
        for e, b2 in zip((5, 6, 7, 8), staff):
            mem["staff"][4 * e + 2] = b2
        for name, m in mem.items():
            uc.mem_write(SEG[name] * 16, bytes(m))
        uc.mem_write(SS * 16, bytes(0x10000))
        self.stop = None
        # one routine after another on the same memory: an offset of `0AB9`, or `(segment, offset)` of a far routine
        for one in entry if isinstance(entry, list) else [entry]:
            far = isinstance(one, tuple)
            seg, off = one if far else (0x0AB9, one)
            frame = (self.hole.to_bytes(2, "little") + (0x0AB9).to_bytes(2, "little")) if far else self.hole.to_bytes(2, "little")
            sp = 0xFFF0 - len(frame)
            uc.mem_write(SS * 16 + sp, frame)
            for reg, val in ((X.UC_X86_REG_SS, SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_DS, DS), (X.UC_X86_REG_ES, DS), (X.UC_X86_REG_CS, seg), (X.UC_X86_REG_BP, 0)):
                uc.reg_write(reg, val)
            uc.emu_start(seg * 16 + off, 0x0AB9 * 16 + self.hole, count=2_000_000)
        if self.stop:
            return "unported %s" % self.stop
        if uc.reg_read(X.UC_X86_REG_IP) != self.hole:
            return "cut off at %04X:%04X" % (uc.reg_read(X.UC_X86_REG_CS), uc.reg_read(X.UC_X86_REG_IP))
        rd = lambda a, n: bytes(uc.mem_read(a, n))
        out = bytearray()
        for lo, n in ((0xD086, 2), (0xD0C4, 2), (0xD674, 16), (0xD0B0, 2), (0xD0B8, 1)):
            out += rd(ds + lo, n)
        out += rd(SEG["scores"] * 16 + 58 * (rd(ds + 0xD6E6, 1)[0] - 1) + week - 1, 1)
        for i in range(1, 23):
            out += rd(ds + 0xCCEF + 25 * i, 2)
        for pid in IDS:
            out += rd(SEG["p15"] * 16 + 15 * pid + 8, 1)
        out += rd(ds + 0xA51C, 2)
        for lo, n in SCORED:
            out += rd(ds + lo, n)
        for pid in IDS:
            out += rd(SEG["p15"] * 16 + 15 * pid, 15)
        for club in (A, B):
            out += rd(SEG["recs"] * 16 + 62 * (club - 1), 62)
        return out.hex()


_M = {}


def oracle(research_root, payloads):
    key = str(research_root)
    if key not in _M:
        _M[key] = Machine(research_root)
    return [_M[key].run([int(x) for x in p.split()[1:]]) for p in payloads]
