"""[designed: T174; the rules are archaeology's F225 (`311E`, `321F`), F09 (`50EB`), F457 (`0AB9:D29E`)] The team panel's state writes and the line-up check of the team screen against the listing run as machine code.

The oracle runs `1B55:311E` and `321F` (with `50EB`, `4B4A`, `4F89`, `4E0C` real) and the nested `0AB9:D29E` from archaeology's committed listing bytes under Unicorn (docs/handover.md, "Running a routine from the listing's bytes"), the data segment from archaeology's committed hex listing;
the screen calls (`101E`, `0203`) are `retf n` stubs, the transfer value `485D` answers 0 (only the drawn team value reads it), and the message `232A:0098` answers the word it is shown (it shows a notice, and asks, only when that word is not 0). Both clubs are the humans'. The port answers the same payloads through `week::team_screen::diff`.

  screen d18  31 players x (8 + 15 bytes)  the 20 squad words of clubs 3 and 9  4 staff bytes  2 level bytes
  -> `311E(3)`'s four words `DS:D1D4 ..`, `321F(3)`'s four ratings `DS:D676 + 4 k`, `D29E`'s answer
"""
import importlib.util
import random
from pathlib import Path
import traps  # the shared trap helper (tools/diff/traps.py)

TASK = "T174-D5D6"
RULE = "week::team_screen"
# one comparison of the port flipped, for `diff_rules.py --mutate`: the confidence average is at least 1 (F225 item 6)
MUTATION = ("season/src/week/team_screen.rs", "v = v.max(1);", "v = v.max(2);")

DS, SS = 0x2864, 0x9000
SEG = {"recs": 0xA000, "p8": 0x4000, "p15": 0x5000, "staff": 0x8000}
A, B = 3, 9
# the screen calls (address, the bytes its own `retf n` pops); `485D` answers 0 in AX and DX
STUBS = {(0x1B55, 0x101E): b"\xca\x08\x00", (0x232A, 0x0203): b"\xca\x06\x00", (0x1B55, 0x485D): b"\x31\xc0\x31\xd2\xca\x02\x00",
         # `0098(message, word)`: AX := the word (the word, under the message's far pointer, at `[sp + 8]`)
         (0x232A, 0x0098): b"\x8b\xdc\x36\x8b\x47\x08\xca\x06\x00"}


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset); `tools/test_diff_traps.py` checks them against the listing."""
    return [(0x0AB9, traps.near(root, 0x0AB9)), traps.far(root)]


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for _ in range(n):
        squads = []
        classes = {}
        for c, club in enumerate((A, B)):
            base = list(range(1 + 15 * c, 1 + 15 * c + 15))
            rng.shuffle(base)
            words = base[:14] + [0] * 6
            if rng.random() < 0.15:
                words[rng.randrange(11)] = 0
            squads += words
            # an eleven that `D29E` accepts (one goalkeeper, at most three of a class) in about half the states
            plan = [0] + [1 + i % 4 for i in range(10)] if rng.random() < 0.7 else [rng.choice([0, 1, 2, 3, 4]) for _ in range(11)]
            for k, pid in enumerate(words[:11]):
                if pid:
                    classes[pid] = plan[k]
        players = []
        # in about half the states every player in a squad is fit, so a line-up is refused for its make-up alone (an empty place)
        fit = rng.random() < 0.5
        for pid in range(1, 32):
            club = A if pid <= 15 else B
            p8 = [club, rng.choice([16, 17, 18, 19, 20, 33]), rng.randrange(256), rng.randrange(256), rng.randrange(120), rng.randrange(120),
                  classes.get(pid, rng.randrange(14)), rng.randrange(14)]
            p15 = [rng.randrange(256) for _ in range(15)]
            p15[6] = rng.choice([0, 1, 5, 31, 32, 33, 0x7F, 0x80, 0xFF])
            p15[7] = rng.choice([0, 10, 50, 99, 0x7F, 0x80, 0xFF])
            p15[8] = rng.choice([100, 100, 100, 100, 100, 1, 0, 0x80])
            p15[0xB] = rng.choice([0, 0, 0, 0, 0, 0, 0x80, 0x20, 0x04, 0x02, 0x01])
            if fit:
                p15[8], p15[0xB] = 100, 0
            players += p8 + p15
        staff = [rng.randrange(256) for _ in range(4)]
        levels = [rng.choice([0, 0, 1, 64]), rng.choice([0, 0, 1, 64])]
        d18 = rng.choice([0, 0, 1])
        out.append("screen %d %s %s %s %s" % (d18, " ".join(map(str, players)), " ".join(map(str, squads)), " ".join(map(str, staff)), " ".join(map(str, levels))))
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
        for (seg, off), code in STUBS.items():
            uc.mem_write(seg * 16 + off, code)
        self.hole = traps.near(root, 0x0AB9)
        uc.mem_write(0x0AB9 * 16 + self.hole, b"\xf4")
        uc.mem_write(0xF000 * 16, b"\xf4")
        self.uc = uc

    def _call(self, cs, ip, args, near, bp=0xFF00):
        uc, X = self.uc, self.X
        sp = 0xFE00
        for word in args:
            sp -= 2
            uc.mem_write(SS * 16 + sp, word.to_bytes(2, "little"))
        sp -= 2 if near else 4
        uc.mem_write(SS * 16 + sp, self.hole.to_bytes(2, "little") if near else (0).to_bytes(2, "little") + (0xF000).to_bytes(2, "little"))
        for reg, val in ((X.UC_X86_REG_SS, SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_DS, DS), (X.UC_X86_REG_ES, DS), (X.UC_X86_REG_CS, cs), (X.UC_X86_REG_BP, bp)):
            uc.reg_write(reg, val)
        uc.emu_start(cs * 16 + ip, cs * 16 + self.hole if near else 0xF000 * 16, count=3_000_000)
        return uc.reg_read(X.UC_X86_REG_AX) & 0xFFFF

    def run(self, v):
        uc = self.uc
        d18, flat = v[0], v[1:1 + 31 * 23]
        squads = v[1 + 31 * 23:1 + 31 * 23 + 40]
        rest = v[1 + 31 * 23 + 40:]
        staff, levels = rest[:4], rest[4:6]
        ds = DS * 16
        uc.mem_write(ds, bytes(0x10000))
        uc.mem_write(ds, bytes(self.data))
        for ptr, seg in ((0xD7BA, "p8"), (0xD7BE, "p15"), (0xD7C2, "recs"), (0xDCC8, "staff")):
            uc.mem_write(ds + ptr, (0).to_bytes(2, "little") + SEG[seg].to_bytes(2, "little"))
        # the club names `D29E` reads (`DS:D7B2`): any bytes
        uc.mem_write(ds + 0xD7B2, (0).to_bytes(2, "little") + SEG["recs"].to_bytes(2, "little"))
        mem = {k: bytearray(0x10000) for k in SEG}
        for pid in range(1, 32):
            rec = flat[23 * (pid - 1):23 * pid]
            mem["p8"][8 * pid:8 * pid + 8] = bytes(rec[:8])
            mem["p15"][15 * pid:15 * pid + 15] = bytes(rec[8:])
        for c, club in enumerate((A, B)):
            at = 62 * (club - 1)
            for k in range(20):
                mem["recs"][at + 2 * k:at + 2 * k + 2] = squads[20 * c + k].to_bytes(2, "little")
            mem["recs"][at + 0x28:at + 0x2A] = (5 + 2 * c).to_bytes(2, "little")
            mem["recs"][at + 0x2A:at + 0x2C] = (6 + 2 * c).to_bytes(2, "little")
            mem["recs"][at + 0x37] = levels[c]
        for e, b2 in zip((5, 6, 7, 8), staff):
            mem["staff"][4 * e + 2] = b2
        for name, m in mem.items():
            uc.mem_write(SEG[name] * 16, bytes(m))
        uc.mem_write(ds + 0xD6E4, A.to_bytes(2, "little") + B.to_bytes(2, "little"))
        uc.mem_write(ds + 0xDCBA, bytes([A, B]))
        uc.mem_write(ds + 0x0D18, bytes([d18]))
        uc.mem_write(SS * 16, bytes(0x10000))
        uc.mem_write(SS * 16 + 0xFF00 - 4, bytes([A]))         # `D29E`'s parent frame: the club byte at `[fp - 4]`
        accepted = self._call(0x0AB9, 0xD29E, [0xFF00], True) & 0xFF
        self._call(0x1B55, 0x311E, [A], False)
        self._call(0x1B55, 0x321F, [A], False)
        out = [int.from_bytes(bytes(uc.mem_read(ds + 0xD1D4 + 2 * i, 2)), "little") for i in range(4)]
        out += [int.from_bytes(bytes(uc.mem_read(ds + 0xD676 + 4 * k, 2)), "little") for k in range(4)]
        out.append(1 if accepted else 0)
        return " ".join(map(str, out))


_M = {}


def oracle(research_root, payloads):
    key = str(research_root)
    if key not in _M:
        _M[key] = Machine(research_root)
    return [_M[key].run([int(x) for x in p.split()[1:]]) for p in payloads]
