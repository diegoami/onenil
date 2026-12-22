"""[designed: T247] The friendly pairing `1B55:3D6D` (F387, `3C82` F314, `3B99`, `0E7A`) against the routine run as machine
code from archaeology's committed listings.

`3CE5` (F435: screen calls only, answering 1 when the game record's `+0xF5` is not 0, else 0) is stubbed with that answer.
The tables, ranks, levels, calendars and the table order follow the formulas the port's `friendly_diff` shares; no original
byte is read. Payload (season/src/week/european.rs `friendly_diff`): `friendly seed week h1 h2 f5 salt`; the answer is an
FNV of the calendars and the table order, and the seed.
"""
import glob
import importlib.util
import os
import random
import struct
import sys
from pathlib import Path

import traps

TASK = "T247"
RULE = "week::friendlies"
# one comparison of the port flipped, for `diff_rules.py --mutate`: a pair of two level-5 clubs is skipped from level 4
MUTATION = ("season/src/week/european.rs", "(self.record(club, 0x37) as i8) >= 5", "(self.record(club, 0x37) as i8) >= 4")

GAME, CLUBS, CAL, SEED, SS = 0x5000, 0x6000, 0x7000, 0x8000, 0x9000


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset); `tools/test_diff_traps.py` checks them against the listing."""
    return [traps.far(root)]


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for _ in range(n):
        h1 = rng.choice([0, rng.randrange(1, 177)])
        h2 = rng.choice([0, 0, rng.randrange(1, 177)])
        out.append(f"friendly {rng.randrange(65536)} {rng.randrange(1, 59)} {h1} {h2} {rng.choice([0, 1, 1])} {rng.randrange(1, 1000)}")
    return out


class _Machine:
    def __init__(self, root):
        import unicorn
        from unicorn import x86_const as X
        self.X = X
        spec = importlib.util.spec_from_file_location("arch_t256", Path(root) / "runs/T256/oracle.py")
        t = importlib.util.module_from_spec(spec)
        sys.dont_write_bytecode = True
        spec.loader.exec_module(t)
        self.ds = traps.DS_START // 16
        code = {}
        for seg in (0x1B55, 0x232A, 0x24BC):
            parts = sorted(os.path.basename(p) for p in glob.glob(str(Path(root) / f"static/1-0-exe/code/seg_{seg:04X}_*.asm")))
            code.update(t.listing_bytes(seg, parts))
        uc = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_16)
        uc.mem_map(0, 0x110000)
        for at, b in code.items():
            uc.mem_write(at, bytes([b]))
        self.uc = uc
        at = 0x1B55 * 16 + 0x3CE5

        def human(uc, address, size, data):
            sp, ss = uc.reg_read(X.UC_X86_REG_SP), uc.reg_read(X.UC_X86_REG_SS)
            ret = struct.unpack("<H", uc.mem_read(ss * 16 + sp, 2))[0]
            uc.reg_write(X.UC_X86_REG_SP, sp + 8)
            uc.reg_write(X.UC_X86_REG_IP, ret)
            uc.reg_write(X.UC_X86_REG_AX, int(uc.mem_read(GAME * 16 + 0xF5, 1)[0] != 0))

        uc.hook_add(unicorn.UC_HOOK_CODE, human, begin=at, end=at)

    def poke(self, seg, off, data):
        self.uc.mem_write(seg * 16 + off, data)

    def friendlies(self, week):
        X, uc = self.X, self.uc
        seg, off = traps.FAR
        sp = 0xF000 - 6
        uc.mem_write(SS * 16 + sp, struct.pack("<HHH", off, seg, week))
        for reg, val in ((X.UC_X86_REG_CS, 0x1B55), (X.UC_X86_REG_DS, self.ds), (X.UC_X86_REG_ES, self.ds),
                         (X.UC_X86_REG_SS, SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, val)
        uc.emu_start(0x1B55 * 16 + 0x3D6D, seg * 16 + off, count=3_000_000)
        if uc.reg_read(X.UC_X86_REG_CS) != seg or uc.reg_read(X.UC_X86_REG_IP) != off:
            raise RuntimeError("3D6D did not return")


def _fnv(data):
    h = 0x811C9DC5
    for b in data:
        h = ((h ^ b) * 0x01000193) & 0xFFFFFFFF
    return h


def oracle(research_root, payloads):
    mach = _Machine(research_root)
    ds = mach.ds
    out = []
    for p in payloads:
        seed, week, h1, h2, f5, salt = [int(x) for x in p.split()[1:]]

        def block(k, shift):
            return 1 + 8 * ((k * 3 + salt + shift) % 22)

        mach.poke(ds, 0x113C, bytes([1, 2, 0, 2]))
        mach.poke(ds, 0x1139 + 7, bytes(block(k, 0) for k in range(7, 25)))
        mach.poke(ds, 0x114B + 7, bytes(block(k, 9) for k in range(7, 25)))
        mach.poke(ds, 0x1153 + 17, bytes((k * 13 + salt) % 41 for k in range(256)))
        mach.poke(ds, 0x1264, bytes(16 * t for t in range(11)))
        mach.poke(GAME, 0, bytes(256))
        mach.poke(GAME, 0xF5, bytes([f5]))
        mach.poke(CLUBS, 0, bytes(62 * 177))
        mach.poke(CAL, 0, bytes(174 * 176))
        order = bytes(1 + (k * 7 + salt) % 176 for k in range(176))
        mach.poke(ds, 0xD7D6, order)
        for c in range(1, 177):
            at = 62 * (c - 1)
            mach.poke(CLUBS, at + 0x33, bytes([1 + (c * 5 + salt) % 176]))
            mach.poke(CLUBS, at + 0x37, bytes([(c * salt) % 9]))
            if (c * 3 + salt) % 11 == 0:
                mach.poke(CAL, 174 * (c - 1) + 3 * (week - 1) + 1, b"\x01")
        mach.poke(SEED, 0, struct.pack("<H", seed))
        mach.poke(ds, 0xDCBA, bytes([h1, h2]))
        for at, seg in ((0xD7D2, GAME), (0xD7C2, CLUBS), (0xD7CA, CAL), (0xDE84, SEED)):
            mach.poke(ds, at, struct.pack("<HH", 0, seg))
        mach.friendlies(week)
        data = bytes(mach.uc.mem_read(CAL * 16, 174 * 176)) + bytes(mach.uc.mem_read(ds * 16 + 0xD7D6, 176))
        out.append(f"{_fnv(data)} {struct.unpack('<H', mach.uc.mem_read(SEED * 16, 2))[0]}")
    return out
