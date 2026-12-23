"""[designed: T174; the rules are archaeology's F328 (`0AB9:1539`), F374 (`1455`), F370 (`1AE2`), F334 (`9F6E`), F284 item 6 (`577F`), F366 (`13B8`), F212/F214 (`4EBF`), F200 (`4F89`)] The per-team set-up
loop `0AB9:1539` against the listing run as machine code.

The oracle runs `0AB9:1539` from archaeology's committed listing bytes under Unicorn (docs/handover.md, "Running a routine from the listing's bytes"); the club picker `B6BD` (F357) runs for real; its screen calls are `retf n` stubs and the key test `24BC:0C58` answers that no key is pending (O10: the one Return is `D5D6`'s). The states keep to what the listing defines: `13B8`'s unread stack word (no kept player) is avoided. `1AE2`'s frame word (F544) is
covered: over-confident players with `DS:D1CE` = 0. The data segment is archaeology's committed hex listing. The port answers the same payloads through `week::team_setup::diff`.

  setup humanA humanB F6  31 players x (8 + 15 bytes)  22 squad ids (clubs 3 and 9)  scene(25 x 23)  D6E4(4) 0D56(2) 09F6(6) 09FB(48) D1CE(2) 0D18 0D29 CF5E(2) CF68(2) CF5C(20)
  -> the scene entries, the two picks and the cache words as hex (or `unported`)
"""
import importlib.util
import random
from pathlib import Path
import traps  # the shared trap helper (tools/diff/traps.py)

TASK = "T174-1539"
RULE = "week::team_setup"
# one comparison of the port flipped, for `diff_rules.py --mutate`: the best-of-role search takes a tie (F374: a tie keeps the earlier player)
MUTATION = ("season/src/week/team_setup.rs", "second > first", "second >= first")

DS, SS = 0x2864, 0x9000
SEG = {"recs": 0xA000, "p8": 0x4000, "p15": 0x5000, "state": 0xC000}
A, B = 3, 9
CELLS = [(0xCCEF, 25 * 23), (0xD6E4, 4), (0x0D56, 2), (0x09F6, 6), (0x09FB, 48), (0xD1CE, 2), (0x0D18, 1), (0x0D29, 1), (0xCF5E, 2), (0xCF68, 2), (0xCF5C, 20)]
# the screen calls of `B6BD`'s menu (address, the bytes its own `retf n` pops); `24BC:0C58` answers no key (`xor ax, ax; retf`)
STUBS = [((0x26C9, 0x0A12), 10), ((0x232A, 0x052F), 8), ((0x1B55, 0x0EE3), 6), ((0x1B55, 0x1FF1), 6), ((0x0AB9, 0x95B3), 2), ((0x232A, 0x0203), 6), ((0x232A, 0x041B), 14), ((0x232A, 0x039D), 12),
         ((0x24BC, 0x19A6), 2), ((0x232A, 0x0EC4), 6)]


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset); `tools/test_diff_traps.py` checks them against the listing."""
    return [(0x0AB9, traps.near(root, 0x0AB9))]


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for _ in range(n):
        players = []
        for pid in range(1, 32):
            club = A if pid <= 11 else B
            hi = rng.randrange(256)
            p8 = [club if rng.random() < 0.9 else rng.choice([A, B]), rng.choice([17, 20, 21, 25, 33]), 0, rng.randrange(256) if rng.random() < 0.5 else rng.randrange(8, 16), rng.randrange(256),
                  rng.randrange(14), rng.randrange(14), rng.randrange(14)]
            p8[3] = max(p8[3], 8) if rng.random() < 0.6 else p8[3]
            p15 = [0] * 15
            p15[6] = rng.choice([0, 5, 0x1F, 0x20, 0xF0, rng.randrange(256)])
            p15[8] = rng.choice([100, 100, 100, 1, 0, 0x80, 0xFF, rng.randrange(256)])
            p15[0xB] = rng.choice([0, 0, 0, 0, 0x80, 0x20, 0x04, 0x02])
            players += p8 + p15
        # the first player of each squad is available with a lead rem 8 >= 0 (13B8 keeps one)
        for pid in (1, 21):
            base = 23 * (pid - 1)
            players[base + 3], players[base + 5] = 16, 0
            players[base + 8 + 8], players[base + 8 + 0xB] = 100, 0
            players[base + 6 - 0] = players[base + 6]
        squads = rng.sample(range(1, 12), 11) + rng.sample(range(21, 32), 11) if rng.random() < 0.8 else [rng.randrange(0, 32) for _ in range(22)]
        squads[0] = 1 if rng.random() < 0.9 else squads[0]
        squads[11] = 21 if rng.random() < 0.9 else squads[11]
        entries = []
        for i in range(23):
            rec = [rng.randrange(256) for _ in range(25)]
            rec[0xE], rec[0xF] = rng.randrange(0, 32), 0
            rec[7] = rng.choice([i, rng.randrange(256)])
            rec[0x16] = rng.choice([0, 0, 1, rng.randrange(256)])
            entries += rec
        d6e4 = [A, 0, B, 0]
        d56 = [rng.choice([0, 11]), rng.choice([0, 11])]
        d56 = [d56[0], 11 - d56[0]] if rng.random() < 0.8 else d56
        t09f6 = [rng.randrange(0, 10), rng.randrange(0, 10), rng.randrange(0, 22), rng.randrange(0, 22), rng.randrange(0, 22), rng.randrange(0, 22)]
        t09fb = [rng.choice([0, 0, 1, rng.randrange(256)]) for _ in range(48)]
        d1ce = [rng.choice([0, 1, 2, 255]), rng.choice([0, 1, 2, 255])]
        d0d18 = rng.choice([0, 1, 1])
        d0d29 = rng.choice([0, 1])
        picks = [rng.randrange(0, 32), 0, rng.randrange(0, 32), 0]
        cache = []
        for _ in range(10):
            cache += [rng.randrange(0, 32), 0]      # ten words (the picks are the roles-1 words of the two sides): player ids
        humans = rng.choice([(0, 0), (A, 0), (0, B), (A, B), (B, A)])
        f6 = rng.choice([0, 0, 1])
        out.append("setup %d %d %d %s %s %s %s %s %s %s %s %d %d %s %s" % (
            humans[0], humans[1], f6, " ".join(map(str, players)), " ".join(map(str, squads)), " ".join(map(str, entries)), " ".join(map(str, d6e4)),
            " ".join(map(str, d56)), " ".join(map(str, t09f6)), " ".join(map(str, t09fb)), " ".join(map(str, d1ce)), d0d18, d0d29,
            " ".join(map(str, picks)), " ".join(map(str, cache))))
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
        for seg, n in ((0x0AB9, 22), (0x1B55, 12), (0x24BC, 4), (0x26C9, 3), (0x232A, 2)):
            image.update(t.listing_bytes(seg, ["seg_%04X_%02d.asm" % (seg, i) for i in range(1, n + 1)]))
        self.data = t.data_bytes(0, 0xA530)
        uc = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_16)
        uc.mem_map(0, 0x100000)
        for a, b in image.items():
            uc.mem_write(a, bytes([b]))
        self.hole = traps.near(root, 0x0AB9)
        uc.mem_write(0x0AB9 * 16 + self.hole, b"\xf4")
        for (seg, off), n in STUBS:
            uc.mem_write(seg * 16 + off, b"\xca" + n.to_bytes(2, "little"))
        uc.mem_write(0x24BC * 16 + 0x0C58, b"\x31\xc0\xcb")
        self.uc = uc

    def run(self, v):
        uc, X = self.uc, self.X
        humans, f6, flat, squads, rest = v[:2], v[2], v[3:3 + 31 * 23], v[3 + 31 * 23:3 + 31 * 23 + 22], v[3 + 31 * 23 + 22:]
        ds = DS * 16
        uc.mem_write(ds, bytes(0x10000))
        uc.mem_write(ds, bytes(self.data))
        for ptr, seg in ((0xD7BA, "p8"), (0xD7BE, "p15"), (0xD7C2, "recs")):
            uc.mem_write(ds + ptr, (0).to_bytes(2, "little") + SEG[seg].to_bytes(2, "little"))
        uc.mem_write(ds + 0xDCBA, bytes(humans))
        uc.mem_write(ds + 0xD7D2, (0).to_bytes(2, "little") + SEG["state"].to_bytes(2, "little"))
        uc.mem_write(SEG["state"] * 16 + 0xF6, bytes([f6]))
        mem = {k: bytearray(0x10000) for k in SEG}
        for pid in range(1, 32):
            rec = flat[23 * (pid - 1):23 * pid]
            mem["p8"][8 * pid:8 * pid + 8] = bytes(rec[:8])
            mem["p15"][15 * pid:15 * pid + 15] = bytes(rec[8:])
        for club, first in ((A, 0), (B, 11)):
            at = 62 * (club - 1)
            for k in range(11):
                mem["recs"][at + 2 * k:at + 2 * k + 2] = squads[first + k].to_bytes(2, "little")
        for name, m in mem.items():
            uc.mem_write(SEG[name] * 16, bytes(m))
        at = 0
        for lo, n in CELLS:
            uc.mem_write(ds + lo, bytes(rest[at:at + n]))
            at += n
        uc.mem_write(SS * 16, bytes(0x10000))
        sp = 0xFFF0 - 2
        uc.mem_write(SS * 16 + sp, self.hole.to_bytes(2, "little"))
        for reg, val in ((X.UC_X86_REG_SS, SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_DS, DS), (X.UC_X86_REG_ES, DS),
                         (X.UC_X86_REG_CS, 0x0AB9), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, val)
        uc.emu_start(0x0AB9 * 16 + 0x1539, 0x0AB9 * 16 + self.hole, count=5_000_000)
        return " ".join(bytes(uc.mem_read(ds + lo, n)).hex() for lo, n in ((0xCCEF, 25 * 23), (0xCF5E, 2), (0xCF68, 2), (0xCF5C, 20)))


_M = {}


def oracle(research_root, payloads):
    key = str(research_root)
    if key not in _M:
        _M[key] = Machine(research_root)
    return [_M[key].run([int(x) for x in p.split()[1:]]) for p in payloads]
