"""[designed: T260] The staff browser as the original draws it, on the shipped save.

`01EF:3524` runs whole as machine code from archaeology's committed listings (its T629 harness, nothing stubbed), on the
regions of the player's own files (`ONENIL_T202_DUMP=<dir>`, `desktop/faithful/tests/t202_panel.rs`). The record holds
the keys and the digest of the whole screen at each key read: no original byte.

    python3 tools/t260_staff_record.py --arch <archaeology checkout> --dump <dir> records/T260/staff-r0001.json
"""
import argparse
import hashlib
import importlib.util
import json
import subprocess
import sys
from pathlib import Path

sys.dont_write_bytecode = True
ESC, RETURN, UP, DOWN, LEFT, RIGHT, HOME, END, PGUP, PGDN, INS, BACKTAB, TAB = 1, 2, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15
Y, N = 121, 110
# the list walked in each role and back, the pages and ends; refusals and questions answered
WALK = ([DOWN] * 3 + [PGDN, PGDN, PGUP, END, DOWN, UP, HOME, UP] + [DOWN] * 22 + [UP] * 22
        + [RIGHT, DOWN, END, RIGHT, DOWN, PGDN, RIGHT, LEFT, LEFT, LEFT, INS, BACKTAB, TAB] + [RETURN, N] * 1
        + [DOWN, RETURN, N, ESC, ESC])
# hire the first who will come, then sack him; the list keeps its rows
HIRE = [END, RETURN, Y, RETURN, Y, RETURN, N, HOME, RETURN, Y, ESC, ESC, ESC]
# the first ranked club's members, who will not come: the message closes on any key
REFUSED = [RETURN, 32, DOWN, RETURN, ESC, ESC]
POINTERS = {'staff': (0xDCC8, 0xD400), 'staffnames': (0xDCCC, 0xD500), 'dcd0': (0xDCD0, 0xD800),
            'dcd4': (0xDCD4, 0xD900), 'state': (0xD7D2, 0xD300), 'money': (0xDCC4, 0xDA00), 'finance': (0xDCE2, 0xDB00)}


def digest(screen):
    return hashlib.sha256(screen[:4000]).hexdigest()[:16]


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def setup(arch, dump):
    """The harness's machine, the data segment and the patches of the dumped regions."""
    panel = load('t202_panel', Path(__file__).with_name('t202_panel_record.py'))
    oracle = load('t629', arch / 'runs/T629/oracle.py')
    machine = oracle.Machine()
    regions = dict(panel.REGIONS, **POINTERS)
    base = bytearray(oracle.LISTING.data_bytes(0, 0x10000))
    for _, (at, seg) in oracle.REGIONS.items():
        base[at:at + 4] = bytes((0, 0, seg & 255, seg >> 8))
    for at, seg in list(regions.values()) + [panel.BACK]:
        base[at:at + 4] = bytes((0, 0, seg & 255, seg >> 8))
    base[panel.HUMANS:panel.HUMANS + 2] = (dump / 'humans').read_bytes()
    base[0xD7D6:0xD7D6 + 176] = (dump / 'tableorder').read_bytes()[:176]
    base[0xDCD8] = (dump / 'header').read_bytes()[0]
    base[0xDCDA:0xDCDC] = (dump / 'year').read_bytes()
    base[0x9A2A] = 0
    base[0xDE1E:0xDE22] = bytes((0, 0, 0x00, 0x5D))
    base[0xDE82:0xDE84] = (24 * 80 + 1).to_bytes(2, 'little')
    base[0xE0DC:0xE0DE] = (80).to_bytes(2, 'little')
    base[0xF872:0xF874] = (25).to_bytes(2, 'little')
    patches = [(seg * 16, (dump / n).read_bytes() if (dump / n).exists() else bytes(0x1000))
               for n, (_, seg) in regions.items()]
    patches += [(panel.BACK[1] * 16, bytes(4000)), (0x5D00 * 16, bytes(4000))]
    blank = {name: bytes(oracle.SIZE) for name in oracle.REGIONS}
    return machine, bytes(base), blank, patches


def main():
    args = argparse.ArgumentParser()
    args.add_argument('--arch', type=Path, required=True)
    args.add_argument('--dump', type=Path, required=True)
    args.add_argument('record', type=Path)
    args = args.parse_args()
    machine, base, blank, patches = setup(args.arch, args.dump)
    visits = {}
    for name, keys in (('walk', WALK), ('hire', HIRE), ('refused', REFUSED)):
        done = machine.run('01EF:3524', [], base, blank, keys, patches=patches, max_steps=400_000_000)
        shots = done['shots']
        visits[name] = {'keys': keys[:len(shots)], 'returned': done['returned'],
                        'screens': [digest(s['screen']) for s in shots]}
        print(name, len(keys), 'keys', len(shots), 'reads, returned', done['returned'])
        if '--show' in sys.argv:
            break
    commit = subprocess.check_output(['git', '-C', str(args.arch), 'rev-parse', 'HEAD'], text=True).strip()
    lines = ',\n'.join(f'{json.dumps(n)}:{json.dumps(v, separators=(",", ":"))}' for n, v in visits.items())
    args.record.write_text('{"schema":"onenil/t260-staff/1","archaeology":"%s","visits":{\n%s\n}}\n' % (commit, lines))


if __name__ == '__main__':
    main()
