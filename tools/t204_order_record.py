"""[designed: T204] The kick order's screen before a shoot-out, as the original draws it, on a shoot-out of the engine's
own play.

The engine carries no switch for it (a player's program shouldn't dump the game's memory). The dump was made once with a
local patch, not committed, in `engine/src/watched_compiled/projections.rs`'s `poll`, at the first `At::Order`: walk the
saved `BP` chain from `c.r[5]` in `c.r[10]` until the word at `bp + 2` is `0x84CE`, then write the words `c.r[11]` (the
data segment), `c.r[10]` (the stack segment) and the word at `bp + 4` (the caller's frame) and after them the 1 MB of
`c.e.image`. The match is the one `season/tests/t204_order_screen.rs` plays.

`0AB9:7EF0` then runs as machine code from archaeology's committed listings (its T643 harness, nothing stubbed) on that
memory, with the engine's caller's frame, and the screen is taken at every key the routine asks of the human. The record
holds digests only: no original byte. The dump stays out of git.

    python3 tools/t204_order_record.py --arch <archaeology checkout> --dump <file> records/T204/order-r0001.json
"""
import argparse
import hashlib
import importlib.util
import json
import struct
import subprocess
import sys
from pathlib import Path

sys.dont_write_bytecode = True
# [designed] the second of the list is taken, then the first, then the rest as the list stands
KEYS = [6, 2, 5, 2] + [2] * 7


def main():
    args = argparse.ArgumentParser()
    args.add_argument('--arch', type=Path, required=True)
    args.add_argument('--dump', type=Path, required=True)
    args.add_argument('record', type=Path)
    args.add_argument('--pages', type=Path, help='also keep the screens, outside git')
    args = args.parse_args()
    assert not args.record.exists(), 'a record is never overwritten'
    spec = importlib.util.spec_from_file_location('t643', args.arch / 'runs/T643/oracle.py')
    oracle = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(oracle)
    raw = args.dump.read_bytes()
    segment, stacked, caller = struct.unpack_from('<HHH', raw)
    image = raw[6:]
    if segment:
        sys.exit(f'the data segment of the dump is {segment:04X}, not 0')
    from unicorn import x86_const as X
    shots = []

    class Run(oracle.Machine):
        def key_read(self, uc, address, size, _):
            # [confirmed: listing `81BD`] a key the routine queued itself (`Down` after a kicker is taken) is read first:
            # no wait for the human there
            if int.from_bytes(uc.mem_read(base + 0xDE8E, 2), 'little'):
                return
            far = uc.mem_read(base + 0xDD58, 4)
            at = int.from_bytes(far[2:], 'little') * 16 + int.from_bytes(far[:2], 'little')
            shots.append(bytes(uc.mem_read(at, 4000)))
            if len(shots) > len(KEYS):
                uc.emu_stop()
                return
            uc.mem_write(base + 0xDE8E, (1).to_bytes(2, 'little'))
            uc.mem_write(base + 0xDE90, KEYS[len(shots) - 1].to_bytes(2, 'little'))

    machine = Run()
    uc = machine.uc
    # [designed] the engine keeps its data segment at 0 and its blocks from segment 1000h, where the harness's code stands:
    # the data segment goes where the listings have it, the blocks higher, and the data segment's far pointers with them
    ds = bytearray(image[:0x10000])
    moved = []
    for p in range(0xD000, 0xE200, 2):
        offset, block = struct.unpack_from('<HH', ds, p)
        if offset == 0 and 0x1000 <= block < 0x5000:
            struct.pack_into('<H', ds, p + 2, block + 0x4000)
            moved.append(p)
    uc.mem_write(0, bytes(0x100000))
    uc.mem_write(0x90000, image[0x90000:0x100000])
    uc.mem_write(0x50000, image[0x10000:0x50000])
    for address, data in machine.runs:
        uc.mem_write(address, bytes(data))
    uc.mem_write(oracle.DS_SEG * 16, bytes(ds))
    base = oracle.DS_SEG * 16
    print(f'{len(moved)} far pointers moved')
    humans = uc.mem_read(base + 0xDCBA, 1)[0]
    sides = [s for s in (0, 1) if int.from_bytes(uc.mem_read(base + 0xD6E4 + 2 * s, 2), 'little') == humans]
    if len(sides) != 1:
        sys.exit(f'the human club {humans} is on sides {sides}')
    stack = oracle.SS_SEG * 16
    # the caller's frame as the engine's stack holds it, at the same offsets
    frame = caller
    uc.mem_write(stack + frame - 0x200, image[stacked * 16 + frame - 0x200:stacked * 16 + frame + 0x20])
    if uc.mem_read(stack + frame - 0x1F, 1)[0] != sides[0]:
        sys.exit('the caller\'s frame does not name the human\'s side')
    sp = frame - 0x400
    stop = 0x0AB9 * 16 + 0xFFF0
    for word in (frame, 0xFFF0):
        sp -= 2
        uc.mem_write(stack + sp, struct.pack('<H', word))
    for reg, value in ((X.UC_X86_REG_CS, 0x0AB9), (X.UC_X86_REG_DS, oracle.DS_SEG), (X.UC_X86_REG_ES, oracle.DS_SEG),
                       (X.UC_X86_REG_SS, oracle.SS_SEG), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_BP, 0x1234),
                       (X.UC_X86_REG_AX, 0), (X.UC_X86_REG_DX, 0), (X.UC_X86_REG_EFLAGS, 2)):
        uc.reg_write(reg, value)
    uc.emu_start(0x0AB9 * 16 + 0x7EF0, stop, count=200_000_000)
    at = uc.reg_read(X.UC_X86_REG_CS) * 16 + uc.reg_read(X.UC_X86_REG_IP)
    print(f'side {sides[0]}, {len(shots)} key reads, returned {at == stop}')
    if args.pages:
        for n, shot in enumerate(shots):
            (args.pages / f'order-{n}.bin').write_bytes(shot)
    commit = subprocess.check_output(['git', '-C', str(args.arch), 'rev-parse', 'HEAD'], text=True).strip()
    args.record.write_text(json.dumps({'schema': 'onenil/t204-order/1', 'archaeology': commit, 'keys': KEYS[:len(shots)],
                                       'screens': [hashlib.sha256(s).hexdigest()[:16] for s in shots]},
                                      separators=(',', ':')) + '\n')


if __name__ == '__main__':
    main()
