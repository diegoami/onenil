"""[designed: T174] The winner of a final (`1B55:72D6`; F206 item 2, F317 item 2) with `1ADA`, `1735`, the staff raise
`4B1C` and the prize `34B1`, against the routines run as machine code from archaeology's committed listings.

The congratulations line `6F7F` (a screen, `retf 4`) is stubbed. The records, calendars, scores and staff follow the
formulas the port's `final_diff` shares; the clubs are 1 ... 16 and the prize words `DS:108A` are `7 k`. No original byte is read.
Payload (season/src/week/european.rs `final_diff`): `final week kind slot raise club h1 h2 salt`; the answer is an FNV of
the club records, the staff table and the managers' records.
"""
import glob
import importlib.util
import os
import random
import struct
import sys
from pathlib import Path

import traps

TASK = "T174-72D6"
RULE = "week::final_winner"
# one comparison of the port flipped, for `diff_rules.py --mutate`: a level score wins the final
MUTATION = ("season/src/week/cups.rs", "s & 0xF > s >> 4", "s & 0xF >= s >> 4")

CAL, SCORES, CLUBS, STAFF, FIN, GAME, SS = 0x6000, 0x7000, 0x5000, 0x8000, 0xA000, 0xB000, 0x9000
FINALS = [(0x25, 3, 8, 2), (0x33, 4, 7, 2), (0x30, 7, 7, 4), (0x35, 8, 8, 4), (0x39, 6, 6, 6)]


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset); `tools/test_diff_traps.py` checks them against the listing."""
    return [(0x1B55, traps.near(root, 0x1B55))]


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for _ in range(n):
        week, kind, slot, raise_ = rng.choice(FINALS)
        club = rng.randrange(1, 17)
        h1 = rng.choice([0, club, club, rng.randrange(1, 17)])
        h2 = rng.choice([0, 0, rng.randrange(1, 17)])
        out.append(f"final {week} {kind} {slot} {raise_} {club} {h1} {h2} {rng.randrange(1, 5000)}")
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
        for seg in (0x1B55, 0x232A, 0x24BC, 0x26C9):
            parts = sorted(os.path.basename(p) for p in glob.glob(str(Path(root) / f"static/1-0-exe/code/seg_{seg:04X}_*.asm")))
            code.update(t.listing_bytes(seg, parts))
        uc = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_16)
        uc.mem_map(0, 0x110000)
        for at, b in code.items():
            uc.mem_write(at, bytes([b]))
        self.uc = uc
        self.trap = traps.near(root, 0x1B55)

        def line(uc, address, size, data):
            sp, ss = uc.reg_read(X.UC_X86_REG_SP), uc.reg_read(X.UC_X86_REG_SS)
            ip, cs = struct.unpack("<HH", uc.mem_read(ss * 16 + sp, 4))
            uc.reg_write(X.UC_X86_REG_SP, sp + 4 + 4)
            uc.reg_write(X.UC_X86_REG_CS, cs)
            uc.reg_write(X.UC_X86_REG_IP, ip)

        at = 0x1B55 * 16 + 0x6F7F
        uc.hook_add(unicorn.UC_HOOK_CODE, line, begin=at, end=at)

    def poke(self, seg, off, data):
        self.uc.mem_write(seg * 16 + off, data)

    def peek(self, seg, off, n):
        return bytes(self.uc.mem_read(seg * 16 + off, n))

    def winner(self, week, kind, slot, raise_, club):
        X, uc = self.X, self.uc
        frame = 0x8000
        self.poke(SS, frame + 6, struct.pack("<HH", week, club))
        sp = 0xF000 - 10
        self.poke(SS, sp, struct.pack("<HHHHH", self.trap, frame, raise_, slot, kind))
        for reg, val in ((X.UC_X86_REG_CS, 0x1B55), (X.UC_X86_REG_DS, self.ds), (X.UC_X86_REG_ES, self.ds),
                         (X.UC_X86_REG_SS, SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, val)
        uc.emu_start(0x1B55 * 16 + 0x72D6, 0x1B55 * 16 + self.trap, count=200_000)
        if uc.reg_read(X.UC_X86_REG_IP) != self.trap:
            raise RuntimeError("72D6 did not return")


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
        week, kind, slot, raise_, club, h1, h2, salt = [int(x) for x in p.split()[1:]]
        for seg in (CAL, SCORES, CLUBS, STAFF, FIN, GAME):
            mach.poke(seg, 0, bytes(0x9000))
        mach.poke(ds, 0x108A, b"".join(struct.pack("<H", 7 * k) for k in range(10)))
        for c in range(1, 17):
            at = 62 * (c - 1)
            mach.poke(CLUBS, at + 0x34, bytes([(c * salt) % 251, (c + salt) % 253]))
            mach.poke(CLUBS, at + 0x28, struct.pack("<HH", c * 2 - 1, (c * 2) % 30))
            for w in (week, 0x30, 0x35):
                h = c * 31 + w * 17 + salt
                cal = 174 * (c - 1) + 3 * (w - 1)
                mach.poke(CAL, cal, bytes([kind, 1 + (c + h // 7) % 16, ((h // 3) % 10) * 16 + h % 2]))
                mach.poke(SCORES, 58 * (c - 1) + w - 1, bytes([((h % 4) << 4) | ((h // 5) % 4)]))
        for s in range(1, 33):
            mach.poke(STAFF, 4 * s + 2, bytes([(s * salt) % 200]))
        mach.poke(ds, 0xDCBA, bytes([h1, h2]))
        for at, seg in ((0xD7CA, CAL), (0xD7CE, SCORES), (0xD7C2, CLUBS), (0xDCC8, STAFF), (0xDCC4, FIN), (0xD7D2, GAME)):
            mach.poke(ds, at, struct.pack("<HH", 0, seg))
        mach.winner(week, kind, slot, raise_, club)
        data = mach.peek(CLUBS, 0, 62 * 176) + mach.peek(STAFF, 0, 4004) + mach.peek(FIN, 0, 188)
        out.append(str(_fnv(data)))
    return out
