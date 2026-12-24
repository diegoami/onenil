"""[designed: T260] The other teams' browser as the original draws it, on the shipped save.

`0006:07A1(5)` runs whole as machine code from archaeology's committed listings (its T629 harness, nothing stubbed), with
the job application, the squad behind Space and the bid, on the regions of the player's own files
(`ONENIL_T202_DUMP=<dir>`, `desktop/faithful/tests/t202_panel.rs`). The record holds the keys and the digest of the whole
screen at each key read: no original byte.

    python3 tools/t260_teams_record.py --arch <archaeology checkout> --dump <dir> records/T260/teams-r0001.json
"""
import argparse
import hashlib
import importlib.util
import json
import subprocess
import sys
from pathlib import Path

sys.dont_write_bytecode = True
ESC, RETURN, UP, DOWN, LEFT, RIGHT, HOME, END, PGUP, PGDN, INS, SPACE = 1, 2, 5, 6, 7, 8, 9, 10, 11, 12, 13, 32
Y, N = 121, 110
MORE = {'clubs58': (0xD7CE, 0xDC00), 'clubs174': (0xD7CA, 0xE000), 'clubs12': (0xD7C6, 0xD200),
        'clubs46': (0xDCC0, 0xDD80), 'blockA': (0xD7B6, 0xDF80)}
# every page, the ends, the middle views, the rows; the job asked for on each row of the pages at the top
WALK = ([DOWN, DOWN, UP, UP, UP, PGDN, PGUP] + [RIGHT] * 11 + [LEFT] * 12 + [HOME, END, HOME, INS, DOWN, INS, RIGHT,
        INS, LEFT, RIGHT, LEFT, ESC])
# the squad behind Space: another club's and one's own, the bar over all twenty, the panel turned, the bid and back
SQUAD = ([SPACE, DOWN, DOWN, END, DOWN, UP, HOME, UP, INS, DOWN, INS, RETURN, ESC, DOWN, RETURN, UP, PGUP, ESC, ESC,
          DOWN, SPACE, RETURN, ESC, ESC] + [SPACE, ESC, ESC])
JOBS = [RETURN, N, DOWN, RETURN, N, DOWN, RETURN, N, LEFT, RETURN, N, DOWN, RETURN, N, RIGHT, RIGHT, RIGHT, RIGHT,
        RIGHT, RETURN, N, ESC]


def digest(screen):
    return hashlib.sha256(screen[:4000]).hexdigest()[:16]


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def setup(arch, dump):
    staff = load('t260_staff', Path(__file__).with_name('t260_staff_record.py'))
    staff.POINTERS.update(MORE)
    machine, base, blank, patches = staff.setup(arch, dump)
    base = bytearray(base)
    names = (dump / 'divisions').read_bytes()
    base[0xDCE6:0xDCE6 + len(names)] = names
    base[0x0D90], base[0x037E] = 3, 1
    # the blocks the original keeps in its data segment itself
    for at, name in ((0xD936, 'd936'), (0xD9E6, 'd9e6'), (0xDA96, 'block528'), (0xD886, 'blockC')):
        block = (dump / name).read_bytes()
        base[at:at + len(block)] = block
    return machine, bytes(base), blank, patches


def main():
    args = argparse.ArgumentParser()
    args.add_argument('--arch', type=Path, required=True)
    args.add_argument('--dump', type=Path, required=True)
    args.add_argument('record', type=Path)
    args = args.parse_args()
    machine, base, blank, patches = setup(args.arch, args.dump)
    visits = {}
    for name, keys in (('walk', WALK), ('squad', SQUAD), ('jobs', JOBS)):
        done = machine.run('0006:07A1', [5], base, blank, keys, patches=patches, max_steps=800_000_000)
        shots = done['shots']
        visits[name] = {'keys': keys[:len(shots)], 'returned': done['returned'],
                        'screens': [digest(s['screen']) for s in shots]}
        print(name, len(keys), 'keys', len(shots), 'reads, returned', done['returned'])
    commit = subprocess.check_output(['git', '-C', str(args.arch), 'rev-parse', 'HEAD'], text=True).strip()
    lines = ',\n'.join(f'{json.dumps(n)}:{json.dumps(v, separators=(",", ":"))}' for n, v in visits.items())
    args.record.write_text('{"schema":"onenil/t260-teams/1","archaeology":"%s","visits":{\n%s\n}}\n' % (commit, lines))


if __name__ == '__main__':
    main()
