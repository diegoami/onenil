"""[designed: T260] The Game configuration box as the original draws it, on the shipped save.

`0006:10BF` runs whole as machine code from archaeology's committed listings (its T629 harness, nothing stubbed), on the
regions of the player's own files (`ONENIL_T202_DUMP=<dir>`, `desktop/faithful/tests/t202_panel.rs`). The routine draws
over a blank screen here. The record holds the keys and the digest of the whole screen at each key read: no original
byte.

    python3 tools/t260_config_record.py --arch <archaeology checkout> --dump <dir> records/T260/config-r0001.json
"""
import argparse
import json
import subprocess
import sys
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from t260_staff_record import digest, setup  # noqa: E402

ESC, RETURN, UP, DOWN, LEFT, RIGHT, HOME, END, PGUP, PGDN, INS, DEL, TAB = 1, 2, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15
SETTINGS = 0xF2
# each row turned over and back, both ways round the ends, every other key
WALK = ([RETURN, DOWN] * 5 + [DOWN, DOWN, UP] + [RETURN, RIGHT] * 3 + [LEFT, END, PGDN, PGDN, HOME, PGUP, INS, DEL, TAB,
        32, 121] + [RIGHT] * 8 + [UP] * 8 + [ESC])
# Return on the sixth row ends
LAST = [DOWN] * 5 + [RETURN]
# bytes that are neither 0 nor 1
OTHER = (2, 255, 1, 0, 7)
ODD = [DOWN, RETURN, RETURN, DOWN, DOWN, DOWN, RETURN, ESC]


def main():
    args = argparse.ArgumentParser()
    args.add_argument('--arch', type=Path, required=True)
    args.add_argument('--dump', type=Path, required=True)
    args.add_argument('record', type=Path)
    args = args.parse_args()
    machine, base, blank, patches = setup(args.arch, args.dump)
    state = (args.dump / 'state').read_bytes()
    at = 0xD300 * 16
    visits = {}
    for name, keys, settings in (('walk', WALK, None), ('last', LAST, None), ('odd', ODD, OTHER)):
        ours = list(patches)
        if settings:
            changed = bytearray(state)
            changed[SETTINGS:SETTINGS + 5] = bytes(settings)
            ours.append((at, bytes(changed)))
        done = machine.run('0006:10BF', [], base, blank, keys, patches=ours, max_steps=400_000_000, near=True)
        shots = done['shots']
        visits[name] = {'keys': keys[:len(shots)], 'settings': list(settings or state[SETTINGS:SETTINGS + 5]),
                        'returned': done['returned'], 'screens': [digest(s['screen']) for s in shots]}
        print(name, len(keys), 'keys', len(shots), 'reads, returned', done['returned'])
    commit = subprocess.check_output(['git', '-C', str(args.arch), 'rev-parse', 'HEAD'], text=True).strip()
    lines = ',\n'.join(f'{json.dumps(n)}:{json.dumps(v, separators=(",", ":"))}' for n, v in visits.items())
    args.record.write_text('{"schema":"onenil/t260-config/1","archaeology":"%s","visits":{\n%s\n}}\n' % (commit, lines))


if __name__ == '__main__':
    main()
