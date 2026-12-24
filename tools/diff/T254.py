"""[designed: T254] The stadium work and the purchase against the original's own routines run as machine code.

`1B55:2DB9` (the countdown and the offer), `2B43` (the purchase), `3673` (the club's cash), `26C9:0A2A` (the product) and
`232A:0EC4` (the count's cursor) are rebuilt from archaeology's committed listings and run by Unicorn; the screen, message
and key routines are stubbed (their return instructions are the listing's: archaeology `runs/T495/finance_oracle.py` names
them, at a later commit than the one pinned here). The overdraft `364E` answers the state's value (T181 checks it); the two
questions `232A:0098` answer the flag they are given; `232A:099B` hands the state's keys.

A payload is 14 integers (season/src/week/stadium.rs, `diff`):
  m club capacity seats weeks funds bought contracts sold ground total_out overdraft insert choice
The answer is `outcome seats weeks capacity funds ground total_out`.
"""
import importlib.util
import random
import sys
from pathlib import Path

import traps  # the shared trap helper (tools/diff/traps.py)

TASK = "T254"
RULE = "week::stadium"
MUTATION = ("season/src/week/stadium.rs", "cash.wrapping_sub(PRICE) <= limit", "cash.wrapping_sub(PRICE) < limit")

INSERT, RETURN, ESCAPE, END, RIGHT = 0x0D, 2, 1, 10, 8
FIN_SEG = 0x5000
# (segment, offset): (the return instruction, the number of argument words, the bytes of return address)
STUBS = {
    "text": (0x232A, 0x052F, b"\xca\x08\x00"),
    "number": (0x1B55, 0x101E, b"\xca\x08\x00"),
    "overdraft": (0x1B55, 0x364E, b"\xca\x02\x00"),
    "getkey": (0x232A, 0x099B, b"\xcb"),
    "begin": (0x24BC, 0x0568, b"\xcb"),
    "end": (0x24BC, 0x0598, b"\xcb"),
    "notice": (0x1B55, 0x2ACF, b"\xc2\x06\x00"),
    "f0d94": (0x26C9, 0x0D94, b"\xca\x02\x00"),
    "f0795": (0x232A, 0x0795, b"\xca\x04\x00"),
    "f0b53": (0x26C9, 0x0B53, b"\xca\x04\x00"),
    "f07c9": (0x232A, 0x07C9, b"\xca\x04\x00"),
    "f0bd2": (0x26C9, 0x0BD2, b"\xca\x04\x00"),
    "f0702": (0x24BC, 0x0702, b"\xca\x04\x00"),
    "ask": (0x232A, 0x0098, b"\xca\x06\x00"),
    "format": (0x1B55, 0x0F95, b"\xca\x04\x00"),
    "message": (0x232A, 0x041B, b"\xca\x0e\x00"),
    "f039d": (0x232A, 0x039D, b"\xca\x0c\x00"),
    "blit": (0x26C9, 0x0A12, b"\xca\x0a\x00"),
}
PARTS = {0x1B55: (5, 6), 0x26C9: (2,), 0x232A: (2,), 0x24BC: (1,)}


def trap_addresses(root):
    """The return address this spec halts on, the far one the harness pushes (`F000:0`); `tools/test_diff_traps.py` checks it
    against the listing."""
    return [traps.far(root)]


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for _ in range(n):
        m = rng.choice([1, 2])
        club = rng.choice([0] + [rng.randrange(1, 177) for _ in range(9)])
        capacity = rng.choice([0, 30, 148, 149, 150, 151, 255, rng.randrange(256), rng.randrange(150)])
        seats = rng.choice([0, 1, 20, 150, rng.randrange(65536)])
        weeks = rng.choice([0, 0, 0, 0, 1, 2, 29, rng.randrange(65536)])
        overdraft = rng.choice([0, 1, 660_000, rng.randrange(0, 40_000_000), 2_000_000_000])
        pending = [rng.choice([0, 0, rng.randrange(0, 3_000_000)]) for _ in range(3)]
        cash = rng.choice([-overdraft + 500_000 * rng.randrange(0, 4) + rng.choice([-1, 0, 1]),
                           rng.randrange(-5_000_000, 90_000_000)])
        cash = max(-2_000_000_000, min(2_000_000_000, cash))
        funds = cash + pending[0] + pending[1] - pending[2]
        ground, total = rng.randrange(0, 5_000_000), rng.randrange(0, 5_000_000)
        insert, choice = rng.choice([1, 1, 1, 0]), rng.randrange(4)
        out.append(" ".join(map(str, [m, club, capacity, seats, weeks, funds, *pending, ground, total,
                                      overdraft, insert, choice])))
    return out


class Machine:
    def __init__(self, research_root):
        import unicorn
        from unicorn import x86_const as x86

        sys.dont_write_bytecode = True
        spec = importlib.util.spec_from_file_location("arch_t256", Path(research_root) / "runs/T256/oracle.py")
        t256 = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(t256)
        self.x86, self.ds, self.ss = x86, t256.DS_SEG, t256.SS_SEG
        uc = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_16)
        uc.mem_map(0, 0x100000)
        for seg, parts in PARTS.items():
            listing = t256.listing_bytes(seg, [f"seg_{seg:04X}_{i:02d}.asm" for i in parts])
            for address, byte in listing.items():
                uc.mem_write(address, bytes([byte]))
        self.stubs = {}
        for name, (seg, offset, code) in STUBS.items():
            uc.mem_write(seg * 16 + offset, code)
            self.stubs[seg * 16 + offset] = name
        uc.mem_write(0xF0000, b"\xf4")
        uc.hook_add(unicorn.UC_HOOK_CODE, self._hook)
        self.uc = uc

    def _word(self, segment, offset):
        return int.from_bytes(self.uc.mem_read(segment * 16 + offset, 2), "little")

    def _hook(self, uc, address, size, user):
        name = self.stubs.get(address)
        if name is None:
            return
        self.seen.append(name)
        if name == "overdraft":
            uc.reg_write(self.x86.UC_X86_REG_AX, self.overdraft & 0xFFFF)
            uc.reg_write(self.x86.UC_X86_REG_DX, (self.overdraft >> 16) & 0xFFFF)
        elif name == "ask":
            # the flag was pushed before the message's far pointer: the third word above the return address
            flag = self._word(self.ss, uc.reg_read(self.x86.UC_X86_REG_SP) + 8) & 0xFF
            self.asked.append(flag)
            uc.reg_write(self.x86.UC_X86_REG_AX, flag)
        elif name == "getkey":
            uc.mem_write(self.ds * 16 + 0xDE88, bytes([self.keys.pop(0) if self.keys else ESCAPE]))

    def run(self, v):
        m, club, capacity, seats, weeks, funds, bought, contracts, sold, ground, total, overdraft, insert, choice = v
        uc, x86, ds = self.uc, self.x86, self.ds * 16
        uc.mem_write(ds, bytes(0x10000))
        uc.mem_write(FIN_SEG * 16, bytes(0x100))
        uc.mem_write(self.ss * 16, bytes(0x10000))
        uc.mem_write(ds + 0xDCC4, (0x100).to_bytes(2, "little") + (FIN_SEG - 0x10).to_bytes(2, "little"))
        uc.mem_write(ds + 0xDCB9 + m, bytes([club]))
        uc.mem_write(ds + 0xD9E5 + club, bytes([capacity]))
        uc.mem_write(ds + 0xDE88, bytes([INSERT if insert else RETURN]))
        record = FIN_SEG * 16 + 0x5E * (m - 1)

        def put(offset, value, n):
            uc.mem_write(record + offset, (value & ((1 << (8 * n)) - 1)).to_bytes(n, "little"))

        def get(offset, n, signed=False):
            return int.from_bytes(uc.mem_read(record + offset, n), "little", signed=signed)

        put(0, seats, 2)
        put(2, weeks, 2)
        for offset, value in ((0x52, funds), (0x32, bought), (0x3A, contracts), (0x2A, sold), (0x46, ground),
                              (0x5A, total)):
            put(offset, value, 4)
        self.overdraft, self.seen, self.asked = overdraft, [], []
        self.keys = {0: [RETURN], 1: [END, RETURN], 2: [RIGHT, RETURN], 3: [ESCAPE]}[choice]
        sp = 0xFFF0
        for word in (m, 0xF000, 0):
            sp -= 2
            uc.mem_write(self.ss * 16 + sp, word.to_bytes(2, "little"))
        for register, value in ((x86.UC_X86_REG_SS, self.ss), (x86.UC_X86_REG_SP, sp), (x86.UC_X86_REG_DS, self.ds),
                                (x86.UC_X86_REG_ES, self.ds), (x86.UC_X86_REG_CS, 0x1B55),
                                (x86.UC_X86_REG_BP, 0x1000)):
            uc.reg_write(register, value)
        uc.emu_start(0x1B55 * 16 + 0x2DB9, 0xF0000, count=3_000_000)
        if club == 0:
            outcome = 0
        elif "notice" in self.seen:
            outcome = 1
        elif weeks > 0:
            outcome = 2
        elif not insert:
            outcome = 3
        elif self.asked[0]:
            outcome = 4
        elif self.asked[1]:
            outcome = 5
        else:
            outcome = 6
        now = uc.mem_read(ds + 0xD9E5 + club, 1)[0] if club else capacity
        return (f"{outcome} {get(0, 2)} {get(2, 2)} {now} {get(0x52, 4, True)} {get(0x46, 4, True)} "
                f"{get(0x5A, 4, True)}")


def oracle(research_root, payloads):
    machine = Machine(research_root)
    return [machine.run([int(x) for x in p.split()]) for p in payloads]
