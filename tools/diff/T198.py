"""[designed: season end] The rebuild of a club its manager leaves (`1B55:68EB`, F331, with `6835`, `67E6`, `67BD`, `5CA9`,
`680B`, `6170`, `6557` and `7777`) against the routines run as machine code from archaeology's committed listings. Nothing is
stubbed: the generator runs too. The tables and the world follow the formulas the port's `diff` shares; no original byte.
Payload (season/src/week/leave.rs `diff`): `rebuild salt seed`; the answer is an FNV of the club's record, the second list,
the first 400 players' records and initials, and the seed.
"""
import glob
import importlib.util
import os
import random
import struct
import sys
from pathlib import Path

import traps

TASK = "T198"
RULE = "week::leave"
# one comparison of the port flipped, for `diff_rules.py --mutate`: the trim releases at 19 as under 19
MUTATION = ("season/src/week/leave.rs", "self.p8(id, 1) < 19", "self.p8(id, 1) < 20")

P8, P15, RECS, INIT, STATE, SEED, SS = 0x4000, 0x5000, 0x6000, 0x7000, 0x8000, 0xA000, 0x9000


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset); `tools/test_diff_traps.py` checks them against the listing."""
    return [traps.far(root)]


def states(n, seed):
    rng = random.Random(seed)
    return [f"rebuild {rng.randrange(1, 100000)} {rng.randrange(65536)}" for _ in range(n)]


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
        for seg in (0x1B55, 0x232A, 0x24BC, 0x26C9):
            parts = sorted(os.path.basename(p) for p in glob.glob(str(Path(root) / f"static/1-0-exe/code/seg_{seg:04X}_*.asm")))
            code.update(t.listing_bytes(seg, parts))
        uc = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_16)
        uc.mem_map(0, 0x110000)
        for at, b in code.items():
            uc.mem_write(at, bytes([b]))
        self.uc = uc

    def poke(self, seg, off, data):
        self.uc.mem_write(seg * 16 + off, bytes(data))

    def peek(self, seg, off, n):
        return bytes(self.uc.mem_read(seg * 16 + off, n))

    def rebuild(self):
        X, uc = self.X, self.uc
        seg, off = traps.FAR
        sp = 0xF000 - 6
        self.poke(SS, sp, struct.pack("<HHH", off, seg, 1))
        for reg, val in ((X.UC_X86_REG_CS, 0x1B55), (X.UC_X86_REG_DS, self.ds), (X.UC_X86_REG_ES, self.ds),
                         (X.UC_X86_REG_SS, SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, val)
        uc.emu_start(0x1B55 * 16 + 0x68EB, seg * 16 + off, count=5_000_000)
        if uc.reg_read(X.UC_X86_REG_CS) != seg or uc.reg_read(X.UC_X86_REG_IP) != off:
            raise RuntimeError("68EB did not return")


def _fnv(data):
    h = 0x811C9DC5
    for b in data:
        h = ((h ^ b) * 0x01000193) & 0xFFFFFFFF
    return h


def _word(salt, slot):
    if (slot * 7 + salt) % 10 < salt % 9:
        return 0
    return slot + 20 * (salt % 2) * (1 if slot <= 20 else 0)


def oracle(research_root, payloads):
    mach = _Machine(research_root)
    ds = mach.ds
    out = []
    for p in payloads:
        salt, seed = [int(x) for x in p.split()[1:]]
        for seg in (P8, P15, RECS, INIT, STATE, SEED):
            mach.poke(seg, 0, bytes(0x8000))
        mach.poke(ds, 0, bytes(0xF000))
        mach.poke(ds, 0x93F7, [salt % 5])
        mach.poke(ds, 0x9404, [0 if i <= 1 else 1 + (i + salt) % 13 for i in range(14)])
        mach.poke(ds, 0xA262, [19, 18, 17, 16, 15, 14, 20])
        mach.poke(ds, 0x0D84 + 14, [2 + (k + salt) % 11 for k in range(7)])
        mach.poke(ds, 0x12CE, [22, 27])
        mach.poke(ds, 0x1312, [18, 18])
        mach.poke(ds, 0x1313, [13, 23, 33, 43, 53])
        mach.poke(ds, 0x12E2, [21] + list(range(1, 22)))
        mach.poke(ds, 0xDCB9 + 1, [1])
        mach.poke(RECS, 0x37, [salt % 7])
        mach.poke(RECS, 0x33, [salt % 177])
        mach.poke(RECS, 0x3B, [11, 12, 13])
        count = 0
        for i in range(1, 21):
            squad, second = _word(salt, i), _word(salt // 3 + 7, i + 20)
            mach.poke(RECS, 2 * (i - 1), struct.pack("<H", squad))
            mach.poke(STATE, 0x28 + 0x2E + 2 * i, struct.pack("<H", second))
            count += (squad != 0) + (second != 0)
        mach.poke(RECS, 0x32, [count & 0xFF])
        for pid in range(1, 61):
            h = pid * 13 + salt
            mach.poke(P8, 8 * pid, [1, 15 + h % 20, 25 + h % 9, 0, h % 200, 0, h % 14, (h // 3) % 4])
            mach.poke(P15, 15 * pid + 0xA, [h % 256])
            mach.poke(P15, 15 * pid + 0xC, [(h % 5) * 11, h // 5 % 4])
        mach.poke(SEED, 0, struct.pack("<H", seed))
        for at, seg in ((0xD7BA, P8), (0xD7BE, P15), (0xD7C2, RECS), (0xD7AA, INIT), (0xD7D2, STATE), (0xDE84, SEED)):
            mach.poke(ds, at, struct.pack("<HH", 0, seg))
        mach.rebuild()
        data = (mach.peek(RECS, 0, 62) + mach.peek(STATE, 0x56, 0x2A) + mach.peek(P8, 0, 8 * 400)
                + mach.peek(P15, 0, 15 * 400) + mach.peek(INIT, 0, 400))
        out.append(f"{_fnv(data)} {struct.unpack('<H', mach.peek(SEED, 0, 2))[0]}")
    return out
