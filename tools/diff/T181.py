"""[designed: T181] The forced sale (`1B55:378A`, `3714`; F322), the board (`01EF:29CE`, `1B55:26BD`; F320) and the job offers (`01EF:3A66`, `3622`, `1B55:6C6B`; F316,
F271, F255) against the routines run as machine code from archaeology's committed listings.

The question (`01EF:3A21`) is answered N (the key the week oracles press), the announcement (`39F7`) and the leaving screen
(`291E`) are stubs: a visit of `291E` answers `leave`. The clubs, staff and table order follow the formulas the port's `diff`
shares; the table `DS:0F9C` is the synthetic `7 i mod 23`. No original byte is read.

Payloads (season/src/week/managers.rs `diff`):
  board m week switch e0 e1 e2 club skill x
  jobs seed salt n week h1 h2 offer1 offer2 w1 w2
  sale m salt
The sale's notice (from `37CC`: screen calls only) is skipped.
"""
import importlib.util
import random
import struct
import sys
from pathlib import Path

import traps

TASK = "T181"
RULE = "week::managers"
# one comparison of the port flipped, for `diff_rules.py --mutate`: the counter's limit 20 becomes 21
MUTATION = ("season/src/week/managers.rs", "if counter < 0x14 {", "if counter < 0x15 {")

GAME, CLUBS, STAFF, SEED = 0x5000, 0x6000, 0x7000, 0x8000
PLAYERS8, PLAYERS15 = 0xA000, 0xB000


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset); `tools/test_diff_traps.py` checks them against the listing."""
    return [(0x01EF, traps.near(root, 0x01EF)), traps.far(root)]


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for i in range(n):
        if i % 4 == 3:
            out.append(f"sale {rng.randrange(1, 3)} {rng.randrange(1, 2000)}")
        elif i % 2 == 0:
            m = rng.randrange(1, 3)
            week = rng.choice([0x3A, rng.randrange(1, 59), rng.randrange(1, 59)])
            e2 = rng.choice([week, rng.randrange(1, 59)])
            out.append(f"board {m} {week} {rng.choice([0, 1, 1, 1])} {rng.choice([0, 3, 20, 127, rng.randrange(256)])} "
                       f"{rng.choice([0, 19, 20, 21, rng.randrange(256)])} {e2} {rng.choice([0, rng.randrange(1, 177)])} "
                       f"{rng.choice([0, 3, 4, 8, rng.randrange(256)])} {rng.randrange(256)}")
        else:
            held = [rng.choice([0, 0, rng.randrange(1, 177)]) for _ in range(2)]
            offers = [rng.choice([0, 0, 0, rng.randrange(1, 177)]) for _ in range(2)]
            out.append(f"jobs {rng.randrange(65536)} {rng.randrange(1, 900)} {rng.choice([0, 1, 1, 2, 2])} "
                       f"{rng.choice([1, 6, 7, 30, 54, 55, 58])} {held[0]} {held[1]} {offers[0]} {offers[1]} "
                       f"{rng.randrange(1, 1001)} {rng.randrange(1, 1001)}")
    return out


class _Machine:
    def __init__(self, root):
        import unicorn
        from unicorn import x86_const as X
        self.X, self.uc_mod = X, unicorn
        spec = importlib.util.spec_from_file_location("arch_t256", Path(root) / "runs/T256/oracle.py")
        t = importlib.util.module_from_spec(spec)
        sys.dont_write_bytecode = True
        spec.loader.exec_module(t)
        self.trap = traps.near(root, 0x01EF)
        self.ds = traps.DS_START // 16
        code = {}
        for seg, parts in ((0x01EF, ["seg_01EF_04.asm", "seg_01EF_05.asm"]), (0x1B55, ["seg_1B55_02.asm", "seg_1B55_04.asm", "seg_1B55_06.asm",
                           "seg_1B55_10.asm"]), (0x232A, ["seg_232A_01.asm"]), (0x24BC, ["seg_24BC_01.asm", "seg_24BC_02.asm"])):
            code.update(t.listing_bytes(seg, parts))
        uc = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_16)
        uc.mem_map(0, 0x110000)
        for at, b in code.items():
            uc.mem_write(at, bytes([b]))
        self.uc, self.visits = uc, []

        def stub(pop, ax=0):
            def hook(uc, address, size, data):
                sp = uc.reg_read(X.UC_X86_REG_SP)
                ss = uc.reg_read(X.UC_X86_REG_SS)
                ret = struct.unpack("<H", uc.mem_read(ss * 16 + sp, 2))[0]
                uc.reg_write(X.UC_X86_REG_SP, sp + 2 + pop)
                uc.reg_write(X.UC_X86_REG_IP, ret)
                uc.reg_write(X.UC_X86_REG_AX, ax)
                self.visits.append(address)
            return hook

        for off, pop in ((0x3A21, 4), (0x39F7, 4), (0x291E, 2)):
            at = 0x01EF * 16 + off
            uc.hook_add(unicorn.UC_HOOK_CODE, stub(pop), begin=at, end=at)

        def skip_notice(uc, address, size, data):
            uc.reg_write(X.UC_X86_REG_IP, 0x384B)

        at = 0x1B55 * 16 + 0x37CC
        uc.hook_add(unicorn.UC_HOOK_CODE, skip_notice, begin=at, end=at)

    def poke(self, seg, off, data):
        self.uc.mem_write(seg * 16 + off, data)

    def byte(self, seg, off):
        return self.uc.mem_read(seg * 16 + off, 1)[0]

    def run(self, off, args):
        X, uc = self.X, self.uc
        self.visits = []
        ss, sp = 0x9000, 0xF000
        stack = b"".join(struct.pack("<H", a) for a in [self.trap] + args)
        sp -= len(stack)
        uc.mem_write(ss * 16 + sp, stack)
        for reg, val in ((X.UC_X86_REG_CS, 0x01EF), (X.UC_X86_REG_DS, self.ds), (X.UC_X86_REG_ES, self.ds),
                         (X.UC_X86_REG_SS, ss), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, val)
        uc.emu_start(0x01EF * 16 + off, 0x01EF * 16 + self.trap, count=200000)
        if uc.reg_read(X.UC_X86_REG_IP) != self.trap:
            raise RuntimeError(f"the routine at 01EF:{off:04X} did not return")

    def forced_sale(self, m):
        X, uc = self.X, self.uc
        seg, off = traps.FAR
        sp = 0xF000 - 6
        uc.mem_write(0x9000 * 16 + sp, struct.pack("<HHH", off, seg, m))
        for reg, val in ((X.UC_X86_REG_CS, 0x1B55), (X.UC_X86_REG_DS, self.ds), (X.UC_X86_REG_ES, self.ds),
                         (X.UC_X86_REG_SS, 0x9000), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, val)
        uc.emu_start(0x1B55 * 16 + 0x378A, seg * 16 + off, count=200000)
        if uc.reg_read(X.UC_X86_REG_CS) != seg or uc.reg_read(X.UC_X86_REG_IP) != off:
            raise RuntimeError("378A did not return")

    def pointers(self):
        for at, seg in ((0xD7D2, GAME), (0xD7C2, CLUBS), (0xDCC8, STAFF), (0xDE84, SEED)):
            self.poke(self.ds, at, struct.pack("<HH", 0, seg))


def oracle(research_root, payloads):
    mach = _Machine(research_root)
    ds = mach.ds
    mach.poke(ds, 0x0F9C, bytes(7 * i % 23 for i in range(256)))
    out = []
    for p in payloads:
        tag, *rest = p.split()
        v = [int(x) for x in rest]
        mach.poke(GAME, 0, bytes(256))
        mach.poke(CLUBS, 0, bytes(62 * 177))
        mach.poke(STAFF, 0, bytes(4004))
        mach.poke(ds, 0xD7D6, bytes(176))
        mach.poke(ds, 0xDCB9, bytes(3))
        mach.pointers()
        if tag == "sale":
            m, salt = v
            club = 7

            def word(k):
                return 0 if (k + salt) % 7 == 0 else (k * salt + 3) % 300

            mach.poke(ds, 0xDCB9 + m, bytes([club]))
            mach.poke(CLUBS, 62 * (club - 1), struct.pack("<20H", *[word(k) for k in range(20)]))
            mach.poke(GAME, 0x28 * m + 0x30, struct.pack("<20H", *[word(k + 20) for k in range(20)]))
            for i in range(300):
                mach.poke(PLAYERS8, 8 * i + 1, bytes([(i * salt) % 40]))
                mach.poke(PLAYERS15, 15 * i + 0xC, bytes([(i * 7 + salt) % 3, (i + salt) % 4]))
            for at, seg in ((0xD7BA, PLAYERS8), (0xD7BE, PLAYERS15)):
                mach.poke(ds, at, struct.pack("<HH", 0, seg))
            mach.forced_sale(m)
            h = 0x811C9DC5
            for i in range(300):
                h = ((h ^ mach.byte(PLAYERS15, 15 * i + 0xD)) * 0x01000193) & 0xFFFFFFFF
            out.append(str(h))
        elif tag == "board":
            m, week, switch, e0, e1, e2, club, skill, x = v
            mach.poke(GAME, 0, bytes([week]))
            mach.poke(GAME, 0xF3, bytes([switch]))
            mach.poke(GAME, 0x18 + 3 * m, bytes([e0, e1, e2]))
            mach.poke(ds, 0xDCB9 + m, bytes([club]))
            if club:
                mach.poke(CLUBS, 62 * (club - 1) + 0x36, bytes([skill, x]))
            mach.run(0x29CE, [m])
            if 0x01EF * 16 + 0x291E in mach.visits:
                out.append("leave")
            else:
                out.append(" ".join(str(mach.byte(GAME, 0x18 + 3 * m + k)) for k in range(3)))
        else:
            seed, salt, n, week, h1, h2, o1, o2, w1, w2 = v
            mach.poke(ds, 0xD7D6, bytes(1 + (k * salt + 7) % 176 for k in range(176)))
            for c in range(1, 177):
                at = 62 * (c - 1)
                mach.poke(CLUBS, at + 0x36, bytes([(c * salt) % 8]))
                mach.poke(CLUBS, at + 0x28, struct.pack("<H", (c * 5 + salt) % 1000 + 1))
            for s in range(1001):
                mach.poke(STAFF, 4 * s + 1, bytes([(s * salt) % 177, (s * 37 + salt) % 256]))
            mach.poke(SEED, 0, struct.pack("<H", seed))
            mach.poke(GAME, 0, bytes([week]))
            mach.poke(GAME, 3, bytes([n]))
            mach.poke(GAME, 5, struct.pack("<HH", w1, w2))
            mach.poke(GAME, 0x19, bytes([o1, o2]))
            mach.poke(ds, 0xDCBA, bytes([h1, h2]))
            mach.run(0x3A66, [])
            out.append(f"{mach.byte(GAME, 0x19)} {mach.byte(GAME, 0x1A)} {struct.unpack('<H', mach.uc.mem_read(SEED * 16, 2))[0]}")
    return out
