"""[designed: T174; the rules are archaeology's F324 (`0AB9:DB68`, `1998:0B76`)] The pause prompt `0AB9:DB68` and the substitutions' count `1998:0B76` against the listing run as machine code.

The oracle runs `0AB9:DB68` and `1998:0B76` from archaeology's committed listing bytes under Unicorn (docs/handover.md, "Running a routine from the listing's bytes"); the two display calls the prompt makes (`232A:041B`)
and the match screen (`1998:045C`, F383, not ported here) are `retf n` stubs, and a run that reaches `045C` answers `unported`, as the port does. The port answers the same payloads through `week::pause::diff`.

  pause  D074 D075 D0AE(2) D0B9 D0B8 D1CC D6DD  table(256 bytes from 0D58 - 128)
  -> `D074 D075 D1CC` after `DB68` and `0B76`'s word
"""
import importlib.util
import random
from pathlib import Path
import traps  # the shared trap helper (tools/diff/traps.py)

TASK = "T174-DB68"
RULE = "week::pause"
# one comparison of the port flipped, for `diff_rules.py --mutate`: the prompt marks `D1CC` only when the hold byte is clear (F324 item 2)
MUTATION = ("season/src/week/pause.rs", "ds[0xD1CC] = 1;\n    Ok(())", "ds[0xD1CC] = 0;\n    Ok(())")

DS, SS = 0x2864, 0x9000


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset); `tools/test_diff_traps.py` checks them against the listing."""
    return [(0x0AB9, traps.near(root, 0x0AB9)), traps.far(root)]


def states(n, seed):
    rng = random.Random(seed)
    out = []
    for _ in range(n):
        cells = [rng.choice([0, 0, 1]), rng.choice([0, 1]), rng.choice([0, 0, 1, 0x5B, 0xFF]), rng.choice([0, 0, 1, 0x5B, 0xFF]), rng.choice([0, 0, 0, 1]), rng.choice([0, 1]),
                 rng.choice([0, 1, 7]), rng.choice([0, 1, 2, 0x7F, 0x80, 0xFF, rng.randrange(256)])]
        table = [rng.randrange(256) for _ in range(256)]
        out.append("pause %s %s" % (" ".join(map(str, cells)), " ".join(map(str, table))))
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
        for seg, parts in ((0x0AB9, ["seg_0AB9_20.asm"]), (0x1998, ["seg_1998_01.asm", "seg_1998_02.asm"]), (0x232A, ["seg_232A_01.asm"])):
            image.update(t.listing_bytes(seg, parts))
        uc = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_16)
        uc.mem_map(0, 0x100000)
        for a, b in image.items():
            uc.mem_write(a, bytes([b]))
        uc.mem_write(0x232A * 16 + 0x041B, b"\xca\x0e\x00")       # 041B(7 words): retf 14
        uc.mem_write(0x1998 * 16 + 0x045C, b"\xca\x04\x00")       # 045C(2 words): retf 4
        uc.mem_write(0xF000 * 16, b"\xf4")
        self.hole = traps.near(root, 0x0AB9)
        uc.mem_write(0x0AB9 * 16 + self.hole, b"\xf4")
        self.unported = False
        uc.hook_add(unicorn.UC_HOOK_CODE, self._hook, begin=0x1998 * 16 + 0x045C, end=0x1998 * 16 + 0x045C)
        self.uc = uc

    def _hook(self, uc, address, size, user):
        self.unported = True

    def _start(self, v, entry, near):
        uc, X = self.uc, self.X
        cells, table = v[:8], v[8:]
        ds = DS * 16
        uc.mem_write(ds, bytes(0x10000))
        uc.mem_write(ds + 0xD074, bytes([cells[0], cells[1]]))
        uc.mem_write(ds + 0xD0AE, bytes([cells[2], cells[3]]))
        uc.mem_write(ds + 0xD0B9, bytes([cells[4]]))
        uc.mem_write(ds + 0xD0B8, bytes([cells[5]]))
        uc.mem_write(ds + 0xD1CC, bytes([cells[6]]))
        uc.mem_write(ds + 0xD6DD, bytes([cells[7]]))
        uc.mem_write(ds + 0x0D58 - 128, bytes(table))
        uc.mem_write(SS * 16, bytes(0x10000))
        sp = 0xFFF0 - 2
        if near:
            uc.mem_write(SS * 16 + sp, self.hole.to_bytes(2, "little"))
        else:
            sp -= 2
            uc.mem_write(SS * 16 + sp, (0).to_bytes(2, "little") + (0xF000).to_bytes(2, "little"))
        for reg, val in ((X.UC_X86_REG_SS, SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_DS, DS), (X.UC_X86_REG_ES, DS), (X.UC_X86_REG_CS, entry[0]), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, val)
        end = entry[0] * 16 + self.hole if near else 0xF000 * 16
        uc.emu_start(entry[0] * 16 + entry[1], end, count=100000)
        return ds

    def run(self, v):
        uc = self.uc
        self.unported = False
        ds = self._start(v, (0x1998, 0x0B76), False)
        count = uc.reg_read(self.X.UC_X86_REG_AX) & 0xFFFF
        self.unported = False
        ds = self._start(v, (0x0AB9, 0xDB68), True)
        if self.unported:
            return "unported"
        d = bytes(uc.mem_read(ds, 0x10000))
        return "%d %d %d %d" % (d[0xD074], d[0xD075], d[0xD1CC], count)


_M = {}


def oracle(research_root, payloads):
    key = str(research_root)
    if key not in _M:
        _M[key] = Machine(research_root)
    return [_M[key].run([int(x) for x in p.split()[1:]]) for p in payloads]
