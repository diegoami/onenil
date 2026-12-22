"""[designed: T174; the rule is archaeology's F359 item 3 (`1998:16B1`, T364)] The human managers' weekly pass against the listing run as machine code.

The oracle runs `1998:16B1(m)` from archaeology's committed listing bytes under Unicorn (docs/handover.md, "Running a routine from the listing's bytes") with its callees real (`0DAE`, `076D`, `14A5`, `154E` with `5284`, `12BE`), the data segment from archaeology's
committed hex listing. The port answers the same payloads through `week::squad_pass::diff`.

  manager  m seed week club opponent staff  20 squad words  20 players x (8 + 15 bytes, the club byte 3)
  -> the 20 players' rows and the seed
"""
import glob
import importlib.util
import os
import random
from pathlib import Path
import traps  # the shared trap helper (tools/diff/traps.py)

TASK = "T174-16B1"
RULE = "week::squad_pass"
# one comparison of the port flipped, for `diff_rules.py --mutate`: the young are those under 18
MUTATION = ("season/src/week/squad_pass.rs", "let young = self.p8(id, 1) < 0x12;", "let young = self.p8(id, 1) < 0x13;")

DS, SS = 0x2864, 0x9000
SEG = {"recs": 0xA000, "p8": 0x4000, "p15": 0x5000, "cal": 0x6000, "staff": 0x8000, "state": 0xB000}


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset); `tools/test_diff_traps.py` checks them against the listing."""
    return [(0x1998, traps.near(root, 0x1998))]


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for _ in range(n):
        m = rng.choice([1, 2])
        club = rng.choice([0, 3, 9, 3, 9])
        squad = [rng.choice([0, k + 1, k + 1, k + 1]) for k in range(20)]
        players = []
        for _k in range(20):
            p8 = [3] + [rng.randrange(256) for _ in range(7)]
            p8[1] = rng.choice([16, 17, 18, 19, 25, 33, rng.randrange(256)])
            p15 = [rng.randrange(256) for _ in range(15)]
            p15[6] = rng.choice([0, 1, 2, 31, 32, 33, 0x80, 0xFF, rng.randrange(256)])
            p15[8] = rng.choice([0, 0, 100, 1, 0x80, rng.randrange(256)])
            players += p8 + p15
        out.append("manager %d %d %d %d %d %d %s %s" % (m, rng.randrange(65536), rng.randrange(1, 59), club, rng.choice([0, 0, 5]), rng.randrange(256),
                                                        " ".join(map(str, squad)), " ".join(map(str, players))))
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
        for path in sorted(glob.glob(str(Path(root) / "static/1-0-exe/code/seg_*.asm"))):
            name = os.path.basename(path)
            image.update(t.listing_bytes(int(name[4:8], 16), [name]))
        self.data = t.data_bytes(0, 0xA530)
        uc = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_16)
        uc.mem_map(0, 0x100000)
        for a, b in image.items():
            uc.mem_write(a, bytes([b]))
        self.hole = traps.near(root, 0x1998)
        uc.mem_write(0x1998 * 16 + self.hole, b"\xf4")
        self.uc = uc

    def run(self, v):
        uc, X = self.uc, self.X
        m, seed, week, club, opponent, staff = v[:6]
        squad, flat = v[6:26], v[26:]
        ds = DS * 16
        uc.mem_write(ds, bytes(0x10000))
        uc.mem_write(ds, bytes(self.data))
        for ptr, seg in ((0xD7BA, "p8"), (0xD7BE, "p15"), (0xD7C2, "recs"), (0xD7CA, "cal"), (0xDCC8, "staff"), (0xD7D2, "state")):
            uc.mem_write(ds + ptr, (0).to_bytes(2, "little") + SEG[seg].to_bytes(2, "little"))
        uc.mem_write(ds + 0xDE84, (0xA51C).to_bytes(2, "little") + DS.to_bytes(2, "little"))
        uc.mem_write(ds + 0xA51C, seed.to_bytes(2, "little"))
        uc.mem_write(ds + 0xDCB9 + m, bytes([club]))
        mem = {k: bytearray(0x10000) for k in SEG}
        mem["state"][0] = week
        if club:
            mem["cal"][174 * (club - 1) + 3 * (week - 1) + 1] = opponent
        mem["recs"][62 * 2 + 0x2C:62 * 2 + 0x2E] = (5).to_bytes(2, "little")
        mem["staff"][4 * 5 + 2] = staff
        for k in range(20):
            at = 0x28 * m + 0x30 + 2 * k
            mem["state"][at:at + 2] = squad[k].to_bytes(2, "little")
            rec = flat[23 * k:23 * k + 23]
            mem["p8"][8 * (k + 1):8 * (k + 1) + 8] = bytes(rec[:8])
            mem["p15"][15 * (k + 1):15 * (k + 1) + 15] = bytes(rec[8:])
        for name, buf in mem.items():
            uc.mem_write(SEG[name] * 16, bytes(buf))
        uc.mem_write(SS * 16, bytes(0x10000))
        # a far routine with one word: the argument, then the return address
        sp = 0xFFF0
        for word in (m, 0x1998, self.hole):
            sp -= 2
            uc.mem_write(SS * 16 + sp, word.to_bytes(2, "little"))
        for reg, val in ((X.UC_X86_REG_SS, SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_DS, DS), (X.UC_X86_REG_ES, DS), (X.UC_X86_REG_CS, 0x1998), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, val)
        uc.emu_start(0x1998 * 16 + 0x16B1, 0x1998 * 16 + self.hole, count=2_000_000)
        out = bytearray()
        for k in range(1, 21):
            out += uc.mem_read(SEG["p8"] * 16 + 8 * k, 8)
            out += uc.mem_read(SEG["p15"] * 16 + 15 * k, 15)
        out += uc.mem_read(ds + 0xA51C, 2)
        return out.hex()


_M = {}


def oracle(research_root, payloads):
    key = str(research_root)
    if key not in _M:
        _M[key] = Machine(research_root)
    return [_M[key].run([int(x) for x in p.split()[1:]]) for p in payloads]
