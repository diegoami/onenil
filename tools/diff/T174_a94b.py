"""[designed: T174; the rules are archaeology's F344 (`0AB9:6B2F`), F346 (`A94B`), F365 (`A8A0`), F200 (`9882`, `500B`), F279 item 7 and F268 (`A837`)] The substitution pass with the substitution against the listing run as machine code.

The oracle is `T174_dd02`'s (the same stubs and stops), running `0AB9:6B2F` with its callees real; a substitute who comes on reaches `AEB8` (no finding on archaeology's main reads it) and answers `unported 0AB9:AEB8`, as the port does.

  pass|close  (as `step`)  -> as `step`, then D076(14) D146(80) D0BA and the 22 players' 8-byte rows

`close` runs `0AB9:A837` alone on the record `D09F` names: the role fix-ups `6B2F` cannot reach.
"""
import random
import T174_dd02 as step_spec
import traps  # the shared trap helper (tools/diff/traps.py)

TASK = "T174-A94B"
RULE = "week::short_step"
# one comparison of the port flipped, for `diff_rules.py --mutate`: a substitution is asked for only below the clock 0x23
MUTATION = ("season/src/week/substitutions.rs", "clock >= 0x23", "clock > 0x23")


def trap_addresses(root):
    """The return addresses this spec halts on, as (segment, offset); `tools/test_diff_traps.py` checks them against the listing."""
    return [(0x0AB9, traps.near(root, 0x0AB9))]


def states(n, seed):
    rng = random.Random(seed)
    cells = [lo for lo, _ in step_spec.CELLS]
    at = {lo: 4 + sum(length for _, length in step_spec.CELLS[:i]) for i, lo in enumerate(cells)}
    width = 4 + sum(length for _, length in step_spec.CELLS) + 4
    out = []
    for payload in step_spec.states(n, seed):
        v = [int(x) for x in payload.split()[1:]]
        v[2], v[3] = 0, 0                                        # computer sides
        v[at[0xD0AE]:at[0xD0AE] + 2] = [rng.choice([2, 3, 20, 0x22, 0x23, 0x23, 30]), 0]
        v[at[0xD6E0]:at[0xD6E0] + 2] = [rng.choice([0, 1, 2]), rng.choice([0, 1, 2])]
        v[at[0xD6DE]:at[0xD6DE] + 2] = [rng.choice([0, 0, 1]), rng.choice([0, 0, 1])]
        for place in range(40):                                  # score words around 0x5A - clock
            v[at[0xD146] + 2 * place:at[0xD146] + 2 * place + 2] = [rng.choice([0, 0x30, 0x37, 0x50, 0x57, 0x58, 0xFF]), rng.choice([0, 0, 0, 0xFF])]
        for index in range(23):                                  # a record's byte 7 is its own number
            v[at[0xCCEF] + 25 * index + 7] = index
        d056 = v[at[0x0D56]:at[0x0D56] + 2]
        v[at[0x0D56]:at[0x0D56] + 2] = [11, 0] if rng.random() < 0.5 else d056
        for k in range(22):                                      # kinds 0 ..= 13, some unfit, some with the status bit 5
            row = width + 23 * k
            v[row] = 3 if k < 11 else 9                       # the player's club (`4A37` reads it in `164F`)
            v[row + 6] = rng.randrange(14)
            v[row + 8 + 8] = rng.choice([100, 100, 100, 1, 0, 0x80])
            v[row + 8 + 6] = rng.randrange(0x20)              # form below 0x20: `1AE2` reads no frame word (F370)
            v[row + 8 + 0xB] = rng.choice([0, 0, 0, 0x20, 0x80])
        for k in (0, 1, 11, 12):                                 # each side keeps available players (`13B8` needs one)
            row = width + 23 * k
            v[row + 8 + 8], v[row + 8 + 0xB] = 100, 0
        base = v[at[0x0D56]:at[0x0D56] + 2]                     # the side's places hold its own eleven (side 0 is club A)
        for side, first in ((0, 1), (1, 21)):
            for place in range(1, 12):
                record = at[0xCCEF] + 25 * (base[side] + place)
                v[record + 0xE], v[record + 0xF] = first + place - 1, 0
        if len(out) % 3 == 2:            # `A837` alone: the role fix-ups `6B2F` cannot reach
            v[at[0xD09F]] = rng.randrange(1, 23)
            out.append("close " + " ".join(map(str, v)))
            continue
        out.append("pass " + " ".join(map(str, v)))
    return out


class Machine(step_spec.Machine):
    def __init__(self, root):
        super().__init__(root)
        at = {lo: 4 + sum(length for _, length in step_spec.CELLS[:i]) for i, (lo, _) in enumerate(step_spec.CELLS)}
        self.at_d09f, self.at_d056, self.at_d6e4 = at[0xD09F], at[0x0D56], at[0xD6E4]
        # `03BB` (inside `164F`) reads its mode byte through `[DS:D0C0]`: a zeroed byte, as the port's club block
        def mode(uc, address, size, user):
            uc.mem_write(step_spec.DS * 16 + 0xD0C0, (0).to_bytes(2, "little") + (0xE000).to_bytes(2, "little"))
        for at_entry in (0x6B2F, 0xA837):
            self.uc.hook_add(self.unicorn.UC_HOOK_CODE, mode, begin=0x0AB9 * 16 + at_entry, end=0x0AB9 * 16 + at_entry)
        # `164F` (inside `A837`) builds its marking strings: the string routines run for real here
        t = step_spec._t256(root)
        for seg in (0x232A, 0x26C9):
            for k in range(1, 4):
                try:
                    image = t.listing_bytes(seg, ["seg_%04X_%02d.asm" % (seg, k)])
                except FileNotFoundError:
                    continue
                for address, byte in image.items():
                    if any(seg * 16 + off <= address < seg * 16 + off + 3 for off in (0x07C9, 0x0BD2)):
                        self.uc.mem_write(address, bytes([byte]))

    def run(self, v, op="pass"):
        entry = 0x6B2F
        if op == "close":
            # `A837(a, b, index)` takes its index and the side's club row as arguments: a trampoline below the trap pushes them
            index = v[self.at_d09f]
            side = 0 if v[self.at_d056] < index <= v[self.at_d056] + 11 else 1
            row = 62 * (v[self.at_d6e4 + 2 * side] - 1)
            entry = self.hole - 0x20
            code = b"\x68" + step_spec.SEG["recs"].to_bytes(2, "little") + b"\x68" + row.to_bytes(2, "little") + b"\x68" + index.to_bytes(2, "little")
            after = entry + len(code) + 3
            code += b"\xe8" + ((0xA837 - after) & 0xFFFF).to_bytes(2, "little") + b"\xc3"
            self.uc.mem_write(0x0AB9 * 16 + entry, code)
            self.uc.ctl_remove_cache(0x0AB9 * 16 + entry, 0x0AB9 * 16 + entry + len(code))
        head = super().run(v, entry=entry)
        if head.startswith(("unported", "cut off")):
            return head
        uc, ds = self.uc, step_spec.DS * 16
        out = bytearray()
        out += uc.mem_read(ds + 0xD076, 14)
        out += uc.mem_read(ds + 0xD146, 80)
        out += uc.mem_read(ds + 0xD0BA, 1)
        for pid in step_spec.IDS:
            out += uc.mem_read(step_spec.SEG["p8"] * 16 + 8 * pid, 8)
        return head + out.hex()


_M = {}


def oracle(research_root, payloads):
    key = str(research_root)
    if key not in _M:
        _M[key] = Machine(research_root)
    return [_M[key].run([int(x) for x in p.split()[1:]], p.split()[0]) for p in payloads]
