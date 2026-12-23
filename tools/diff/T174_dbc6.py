"""[designed: T174; the rule is archaeology's F361 (`0AB9:DBC6`), its effects F19] The extra event of a match step against the listing run as machine code.

The oracle runs `0AB9:DBC6` from the committed listing bytes under Unicorn with every callee real (`1CA1`, `1AE2`, `1A4C`, `4E0C`, `69B8` and what is under it) but the screen calls of the `DD02` spec. The port runs the engine's generated
routine over a season machine (`week::generated`). The payload is the `DD02` spec's state, then `D072` (the event stream's head), `CF71` (the stream, 256), `A530` (the queue, 56), `D1C0` (4), `0380` (2), `D0A0` (2).
The answer is `DS:CC00-D1FF`, `0380`, `A530` (56), the seed, the 22 players' 8 and 15 bytes and the two club rows.
"""
import importlib.util
import random
from pathlib import Path

_spec = importlib.util.spec_from_file_location("t174_dd02_for_dbc6", Path(__file__).with_name("T174_dd02.py"))
dd02 = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(dd02)

TASK = "T174-DBC6"
RULE = "week::generated"
# the human clubs taken from another block of the save, for `diff_rules.py --mutate`
MUTATION = ("season/src/week/generated.rs", "(0xDCBA, R::HumanClubs),", "(0xDCBA, R::Dcae),")
EXTRA = [(0xD072, 2), (0xCF71, 256), (0xA530, 56), (0xD1C0, 4), (0x0380, 2), (0xD0A0, 2)]
OUT = [(0xCC00, 0x600), (0x0380, 2), (0xA530, 56)]


def trap_addresses(root):
    return dd02.trap_addresses(root)


def states(n, seed):
    rng = random.Random(seed ^ 0xDBC6)
    out = []
    for payload in dd02.states(n, seed):
        extra = [rng.choice([0, 1, 7, 100, 254]), 0]
        calm = rng.random() < 0.5          # a low stream value takes `69B8`'s first branch
        extra += [rng.randrange(4) if calm else rng.randrange(256) for _ in range(256)]
        extra += [rng.randrange(256) for _ in range(56)]
        extra += [rng.randrange(4) for _ in range(4)] + [rng.randrange(7), 0] + [rng.randrange(1, 23), 0]
        words = payload.split()
        if rng.random() < 0.8:          # the players can play and their tests mostly pass: the event runs on into `69B8`
            players = len(words) - len(dd02.IDS) * 23
            for k in range(len(dd02.IDS)):
                p8 = players + 23 * k
                words[p8 + 1] = "17"                # young: `4E0C` answers a wide bound, so the two draws of step 6 differ
                words[p8 + 5] = str(rng.randrange(5, 14))
                p15 = p8 + 8
                words[p15 + 8] = "100"
                words[p15 + 0xA] = "255"
                words[p15 + 0xB] = str(rng.choice([0, 0, 0x10, 0x08]))
                if rng.random() < 0.5:           # over-confident: `1AE2` adds to a local nothing has set (F544)
                    words[p15 + 6] = str(rng.choice([0x20, 0x30, 0x60]))
        out.append("dbc6 " + " ".join(words[1:]) + " " + " ".join(map(str, extra)))
    return out


class Machine(dd02.Machine):
    def run(self, v):
        uc, X = self.uc, self.X
        extra_len = sum(n for _, n in EXTRA)
        base, extra = v[:-extra_len], v[-extra_len:]
        seed, week = base[0], base[1]
        ds = dd02.DS * 16
        # the `DD02` spec's memory, laid out by running nothing
        dd02.Machine.run(self, base, entry=[])
        at = 0
        for lo, n in EXTRA:
            uc.mem_write(ds + lo, bytes(extra[at:at + n]))
            at += n
        uc.mem_write(ds + 0xD0C0, (0).to_bytes(2, "little") + (0xE000).to_bytes(2, "little"))
        uc.mem_write(0xE0000, b"\0")
        self.stop = None
        frame = self.hole.to_bytes(2, "little") + b"\0\0"          # `ret 2`
        sp = 0xFFF0 - len(frame)
        uc.mem_write(dd02.SS * 16 + sp, frame)
        for reg, val in ((X.UC_X86_REG_SS, dd02.SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_DS, dd02.DS), (X.UC_X86_REG_ES, dd02.DS), (X.UC_X86_REG_CS, 0x0AB9), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, val)
        uc.emu_start(0x0AB9 * 16 + 0xDBC6, 0x0AB9 * 16 + self.hole, count=2_000_000)
        if uc.reg_read(X.UC_X86_REG_IP) != self.hole:
            return "cut off at %04X:%04X" % (uc.reg_read(X.UC_X86_REG_CS), uc.reg_read(X.UC_X86_REG_IP))
        uc.mem_write(ds + 0xD0C0, bytes(4))          # the pointer set above: the port keeps the machine's own cell
        rd = lambda a, n: bytes(uc.mem_read(a, n))
        out = bytearray()
        for lo, n in OUT:
            out += rd(ds + lo, n)
        out += rd(ds + 0xA51C, 2)
        for pid in dd02.IDS:
            out += rd(dd02.SEG["p8"] * 16 + 8 * pid, 8) + rd(dd02.SEG["p15"] * 16 + 15 * pid, 15)
        for club in (dd02.A, dd02.B):
            out += rd(dd02.SEG["recs"] * 16 + 62 * (club - 1), 62)
        return out.hex()


_M = {}


def oracle(research_root, payloads):
    key = str(research_root)
    if key not in _M:
        _M[key] = Machine(research_root)
    return [_M[key].run([int(x) for x in p.split()[1:]]) for p in payloads]
