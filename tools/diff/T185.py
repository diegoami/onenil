"""[designed: T185; the rules are archaeology's F160 section 3 and F162] Eligibility and the international call-up against the listing run as machine code.

The oracle runs `1B55:4F89` and `1B55:6E74` (with `6E40`, `6DE4`, `6D04`, `232A:00D5`, `24BC:0259`, `01C2`, `0203`) from archaeology's
committed listing bytes under Unicorn; only the generator `232A:076D` is a stub (the game's LCG, seeded by the payload). The port
answers the same payloads through `duty::diff`.

  play id fitness bits                                  -> 4F89's answer (1 cannot play)
  duty seed h1 h2 country1 country2                     -> the bits `p15[0xB]` of the ids 1..60 after 6E74, and the seed
       + 80 list ids (manager 1's squad, state list; manager 2's squad, state list)
       + for the ids 1..60: nationality rating fitness bits
"""
import importlib.util
import random
from pathlib import Path
import traps  # the shared trap helper (tools/diff/traps.py)

TASK = "T185"
RULE = "week::duty"
# one comparison of the port flipped, for `diff_rules.py --mutate`: a rating of 181 may now be called (6D8B-6DA2: strictly above)
MUTATION = ("season/src/week/duty.rs", "if rating <= threshold {", "if rating < threshold {")

DS, SS = 0x2864, 0x9000
SEG = {"ctry": 0x4000, "nat": 0x5000, "p8": 0x6000, "p15": 0x7000, "recs": 0x8000, "state": 0xA000}
HOLE_SEG = 0xF000


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset); `tools/test_diff_traps.py` checks them against the listing."""
    return [(HOLE_SEG, 0)]


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for i in range(n):
        if i % 6 == 0:
            out.append("play %d %d %d" % (rng.choice([0, 1, 5, 60]), rng.choice([0, 1, 2, 127, 128, 255, rng.randrange(256)]),
                                          rng.choice([0, 0x80, 0x20, 0x02, 0x04, 0x01, 0x08, 0x10, 0x40, rng.randrange(256)])))
            continue
        h = rng.choice([(7, 9), (120, 3), (7, 0), (0, 9), (0, 0), (50, 51)])
        c = rng.randrange(1, 30), rng.randrange(1, 30)
        lists = []
        for _ in range(4):
            ids = [rng.choice([0, 0] + list(range(1, 61))) for _ in range(20)]
            lists += ids
        per = []
        for _ in range(60):
            rating = rng.choice([181, 182, 182, 200, 255, 250, rng.randrange(256)])
            per += [rng.choice([c[0], c[1], rng.randrange(1, 30)]), rating, rng.choice([1, 20, 0, 255, 128]),
                    rng.choice([1, 1, 1, 0, 3, 0x81, rng.randrange(256)])]
        out.append("duty %d %d %d %d %d %s" % (rng.randrange(65536), h[0], h[1], c[0], c[1], " ".join(map(str, lists + per))))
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
        self.u, self.X = unicorn, X
        t = _t256(root)
        image = {}
        for seg, parts in ((0x1B55, ["seg_1B55_08.asm", "seg_1B55_10.asm", "seg_1B55_11.asm"]), (0x232A, ["seg_232A_01.asm"]),
                           (0x24BC, ["seg_24BC_01.asm"])):
            image.update(t.listing_bytes(seg, parts))
        uc = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_16)
        uc.mem_map(0, 0x100000)
        for a, b in image.items():
            uc.mem_write(a, bytes([b]))
        uc.mem_write(HOLE_SEG * 16, b"\xf4")
        rng_at = 0x232A * 16 + 0x076D
        uc.mem_write(rng_at, b"\xca\x02\x00")            # a stub: retf 2, the generator in the hook
        uc.hook_add(unicorn.UC_HOOK_CODE, self._rng, begin=rng_at, end=rng_at)
        self.uc = uc

    def _rng(self, uc, address, size, user):
        X = self.X
        n = int.from_bytes(uc.mem_read(SS * 16 + uc.reg_read(X.UC_X86_REG_SP) + 4, 2), "little")
        self.seed = (self.seed * 0x7ABD + 0x1B0F) & 0xFFFF
        uc.reg_write(X.UC_X86_REG_AX, ((self.seed * n) >> 16) + 1)

    def far(self, off, seg):
        return off.to_bytes(2, "little") + seg.to_bytes(2, "little")

    def setup(self, mem, ds_bytes):
        uc = self.uc
        ds = DS * 16
        uc.mem_write(ds, bytes(0x10000))
        for name, ptr in (("ctry", 0xD7B6), ("nat", 0xD7AE), ("p8", 0xD7BA), ("p15", 0xD7BE), ("recs", 0xD7C2), ("state", 0xD7D2)):
            uc.mem_write(ds + ptr, self.far(0, SEG[name]))
            uc.mem_write(SEG[name] * 16, bytes(mem.get(name, bytes(0x10000))).ljust(0x10000, b"\0"))
        for off, data in ds_bytes:
            uc.mem_write(ds + off, bytes(data))

    def go(self, entry, args, far):
        uc, X = self.uc, self.X
        uc.mem_write(SS * 16, bytes(0x10000))
        sp = 0xFFF0
        for w in list(args) + [0, HOLE_SEG]:
            sp -= 2
            uc.mem_write(SS * 16 + sp, (w & 0xFFFF).to_bytes(2, "little"))
        # far return: offset 0 on top of the segment F000
        for reg, v in ((X.UC_X86_REG_SS, SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_DS, DS), (X.UC_X86_REG_ES, DS),
                       (X.UC_X86_REG_CS, entry[0]), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, v)
        uc.emu_start(entry[0] * 16 + entry[1], HOLE_SEG * 16, count=4_000_000)

    def play(self, id_, fit, bits):
        p15 = bytearray(0x10000)
        p15[15 * id_ + 8] = fit
        p15[15 * id_ + 0xB] = bits
        self.setup({"p15": bytes(p15)}, [])
        self.go((0x1B55, 0x4F89), [id_], True)
        return str(self.X and self.uc.reg_read(self.X.UC_X86_REG_AX) & 0xFF)

    def duty(self, v):
        seed, h1, h2, c1, c2 = v[:5]
        lists, per = v[5:85], v[85:]
        self.seed = seed
        ctry, nat, p8, p15 = bytearray(0x10000), bytearray(0x10000), bytearray(0x10000), bytearray(0x10000)
        recs, state = bytearray(0x10000), bytearray(0x10000)
        if h1:
            ctry[h1 - 1] = c1
        if h2:
            ctry[h2 - 1] = c2
        for m, club in ((1, h1), (2, h2)):
            for k in range(20):
                if club:
                    recs[62 * (club - 1) + 2 * k:62 * (club - 1) + 2 * k + 2] = lists[40 * (m - 1) + k].to_bytes(2, "little")
                state[0x30 + 40 * m + 2 * k:0x30 + 40 * m + 2 * k + 2] = lists[40 * (m - 1) + 20 + k].to_bytes(2, "little")
        for i in range(60):
            n_, r_, f_, b_ = per[4 * i:4 * i + 4]
            nat[i + 1] = n_
            p8[8 * (i + 1) + 4] = r_
            p15[15 * (i + 1) + 8] = f_
            p15[15 * (i + 1) + 0xB] = b_
        self.setup({"ctry": ctry, "nat": nat, "p8": p8, "p15": p15, "recs": recs, "state": state}, [(0xDCBA, [h1, h2])])
        self.go((0x1B55, 0x6E74), [], True)
        out = [self.read(SEG["p15"], 15 * (i + 1) + 0xB) for i in range(60)] + [self.seed]
        return " ".join(map(str, out))

    def read(self, seg, off):
        return self.uc.mem_read(seg * 16 + off, 1)[0]


_M = {}


def oracle(research_root, payloads):
    key = str(research_root)
    if key not in _M:
        _M[key] = Machine(research_root)
    m = _M[key]
    out = []
    for p in payloads:
        w = p.split()
        v = [int(x) for x in w[1:]]
        out.append(m.play(*v) if w[0] == "play" else m.duty(v))
    return out
