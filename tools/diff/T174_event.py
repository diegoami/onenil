"""[designed: T174; the rules are archaeology's F287 items 1-5] The match event `0AB9:0F94` (`0F42`, `0E45`, `0D7E`) against the listing run as machine code.

The oracle runs `0AB9:0F94` from archaeology's committed listing bytes under Unicorn (docs/handover.md, "Running a routine from the listing's bytes"), the data segment from archaeology's committed hex listing; the drawing of the last records (`09BD`, F457: a display) is a `ret 6` stub.
The port answers the same payloads through `week::match_play::diff`.

  event side w8 w6 code n  D146(80)  D1C0(4)  A530(48)  D08A(4)  097A(64)  squads of clubs 3 and 9 (2 x 20 words)
  -> `D146`(80), `D1C0`(4), `0380`(2), `A530`(56), `D09A`(4) as hex
"""
import importlib.util
import random
from pathlib import Path
import traps  # the shared trap helper (tools/diff/traps.py)

TASK = "T174-0F94"
RULE = "week::match_play"
# one comparison of the port flipped, for `diff_rules.py --mutate`: the duplicate test compares the second team word too (F287 item 2)
MUTATION = ("season/src/week/match_play.rs", "&& word(ds, rec + 3) == b", "&& word(ds, rec + 3) != b")

DS, SS = 0x2864, 0x9000
SEG = {"recs": 0xA000}
A, B = 3, 9


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset); `tools/test_diff_traps.py` checks them against the listing."""
    return [(0x0AB9, traps.near(root, 0x0AB9))]


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for _ in range(n):
        side = rng.choice([0, 1])
        w8, w6 = rng.choice([0, 1, 2, 3, rng.randrange(12)]), rng.choice([0, 0, 1, rng.randrange(12)])
        code = rng.choice([0x3B, 1, 2, rng.randrange(64)])
        count = rng.choice([0, 1, 1, 2, 3, 0x6A4, rng.randrange(8)])
        d146 = [rng.randrange(256) for _ in range(80)]
        d1c0 = [rng.randrange(256) for _ in range(4)]
        records = [rng.randrange(256) for _ in range(48)]
        d08a = [rng.randrange(256) for _ in range(4)]
        weights = [rng.randrange(256) for _ in range(64)]
        squads = [rng.choice([0, 1, 2, rng.randrange(1, 400)]) for _ in range(40)]
        if count in (1, 2, 3) and rng.random() < 0.6:      # the last record is this event: the duplicate test decides
            at = 6 * (count - 1)
            team = squads[20 * side:20 * side + 20]
            a = team[w8 - 1] if w8 else 0
            b = team[w6 - 1] if w6 else 0
            records[at:at + 6] = [code, a & 0xFF, a >> 8, b & 0xFF, b >> 8, side]
            if rng.random() < 0.4:
                records[at + rng.randrange(6)] ^= 1
        out.append("event %d %d %d %d %d %s" % (side, w8, w6, code, count, " ".join(map(str, d146 + d1c0 + records + d08a + weights + squads))))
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
        for seg, n in ((0x0AB9, 22), (0x24BC, 4)):
            image.update(t.listing_bytes(seg, ["seg_%04X_%02d.asm" % (seg, i) for i in range(1, n + 1)]))
        self.data = t.data_bytes(0, 0xA530)
        uc = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_16)
        uc.mem_map(0, 0x100000)
        for a, b in image.items():
            uc.mem_write(a, bytes([b]))
        uc.mem_write(0x0AB9 * 16 + 0x09BD, b"\xc2\x06\x00")
        self.hole = traps.near(root, 0x0AB9)
        uc.mem_write(0x0AB9 * 16 + self.hole, b"\xf4")
        self.uc = uc

    def run(self, v):
        uc, X = self.uc, self.X
        side, w8, w6, code, count, rest = v[0], v[1], v[2], v[3], v[4], v[5:]
        d146, d1c0, records, d08a, weights, squads = rest[:80], rest[80:84], rest[84:132], rest[132:136], rest[136:200], rest[200:]
        ds = DS * 16
        uc.mem_write(ds, bytes(0x10000))
        uc.mem_write(ds, bytes(self.data))
        uc.mem_write(ds + 0xD7C2, (0).to_bytes(2, "little") + SEG["recs"].to_bytes(2, "little"))
        mem = bytearray(0x10000)
        for c, club in enumerate((A, B)):
            for k in range(20):
                mem[62 * (club - 1) + 2 * k:62 * (club - 1) + 2 * k + 2] = squads[20 * c + k].to_bytes(2, "little")
        uc.mem_write(SEG["recs"] * 16, bytes(mem))
        uc.mem_write(ds + 0xD6E4, A.to_bytes(2, "little") + B.to_bytes(2, "little"))
        uc.mem_write(ds + 0x0380, count.to_bytes(2, "little"))
        for at, values in ((0xD146, d146), (0xD1C0, d1c0), (0xA530, records), (0xD08A, d08a), (0x097A, weights)):
            uc.mem_write(ds + at, bytes(values))
        uc.mem_write(SS * 16, bytes(0x10000))
        sp = 0xFFF0
        for word in (side, w8, w6, code):
            sp -= 2
            uc.mem_write(SS * 16 + sp, word.to_bytes(2, "little"))
        sp -= 2
        uc.mem_write(SS * 16 + sp, self.hole.to_bytes(2, "little"))
        for reg, val in ((X.UC_X86_REG_SS, SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_DS, DS), (X.UC_X86_REG_ES, DS), (X.UC_X86_REG_CS, 0x0AB9), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, val)
        uc.emu_start(0x0AB9 * 16 + 0x0F94, 0x0AB9 * 16 + self.hole, count=200000)
        return " ".join(bytes(uc.mem_read(ds + at, n)).hex() for at, n in ((0xD146, 80), (0xD1C0, 4), (0x0380, 2), (0xA530, 56), (0xD09A, 4)))


_M = {}


def oracle(research_root, payloads):
    key = str(research_root)
    if key not in _M:
        _M[key] = Machine(research_root)
    return [_M[key].run([int(x) for x in p.split()[1:]]) for p in payloads]
