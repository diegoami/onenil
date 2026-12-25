"""[designed: T260] The main menu as the original draws it, with each of its three middle views, and Game configuration
over it.

`0006:1B52` (the main menu's loop) runs whole as machine code from archaeology's committed listings (its T629 harness,
nothing stubbed) on the regions of the player's own files (`ONENIL_T202_DUMP=<dir>`,
`desktop/faithful/tests/t202_panel.rs`), of two states: the shipped save, and the same game after 30 weeks with Watch
match off (the original's week-30 image, `records/T193`). Two more are the shipped save with declared changes, a manager
without a club: the first human club 0, and the job offered at the state's `+0x19` 0 (`sacked`) or club 30 (`offered`).
The record holds the keys and the digest of the whole screen
at each key read: no original byte.

With one manager the second row is passed over by the key being taken again (`0006:1C72`), so a move across it takes two
keys here; the record names those reads (`passing`), where the bar stands on the line between.

    python3 tools/t260_menu_record.py --arch <archaeology checkout> --shipped <dir> --later <dir> records/T260/menu-r0001.json
"""
import argparse
import json
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import t260_teams_record as teams  # noqa: E402

ESC, RETURN, UP, DOWN, INS, SPACE = 1, 2, 5, 6, 13, 32
# the three views, and the bar moved over the rows under each
VIEWS = [INS, DOWN, DOWN, INS, DOWN, UP, UP, INS, UP, DOWN, DOWN, DOWN]
# Game configuration, the seventeenth row: opened over the menu, a row moved, turned over and back, closed
CONFIG = [DOWN] * 16 + [RETURN, DOWN, RETURN, RETURN, UP, ESC]
# `T`: the team tactics over the menu, the rows and a few turned over and back
TACTICS = [ord('t'), DOWN, DOWN, RETURN, DOWN, RETURN, RETURN, UP, UP, UP, UP, DOWN, ESC]
# Weekly fixtures, the eleventh row: the bar walked, a match marked and unmarked, another marked, the ends
FIXTURES = [DOWN] * 10 + [RETURN, DOWN, RETURN, DOWN, DOWN, RETURN, RETURN, UP, UP, UP, UP, 12, 11, 10, 9, ESC]


def main():
    args = argparse.ArgumentParser()
    args.add_argument('--arch', type=Path, required=True)
    args.add_argument('--shipped', type=Path, required=True)
    args.add_argument('--later', type=Path, required=True)
    args.add_argument('--show', action='store_true')
    args.add_argument('record', type=Path)
    args = args.parse_args()
    teams.MORE['clubs58'] = (0xD7CE, 0xEA00)
    clubless = {}
    for state, offer in (('sacked', 0), ('offered', 30)):
        clubless[state] = Path(tempfile.mkdtemp()) / state
        shutil.copytree(args.shipped, clubless[state])
        for name, at, value in (('humans', 0, 0), ('state', 0x19, offer)):
            block = bytearray((clubless[state] / name).read_bytes())
            block[at] = value
            (clubless[state] / name).write_bytes(block)
    visits = {}
    whole = (('views', VIEWS), ('config', CONFIG), ('tactics', TACTICS), ('fixtures', FIXTURES))
    states = [('shipped', args.shipped, whole), ('later', args.later, whole)]
    states += [(state, dump, whole[:1]) for state, dump in clubless.items()]
    for state, dump, what in states:
        for name, keys in what:
            machine, base, blank, patches = teams.setup(args.arch, dump)
            base = bytearray(base)
            base[0x0D90], base[0x00E0] = 3, 1
            done = machine.run('0006:1B52', [], bytes(base), blank, keys, patches=patches, max_steps=800_000_000)
            shots = done['shots']
            visits[f'{state}-{name}'] = {'state': state, 'keys': keys[:len(shots)],
                                         'screens': [teams.digest(s['screen']) for s in shots],
                                         'passing': [i for i, s in enumerate(shots)
                                                     if s['screen'][160 * 5 + 2 * 58 + 1] == 0x70]}
            print(state, name, len(keys), 'keys', len(shots), 'reads')
            if args.show:
                screen = shots[-1]['screen']
                for row in range(25):
                    print(''.join(bytes([screen[160 * row + 2 * c] or 32]).decode('cp437') for c in range(80)))
    commit = subprocess.check_output(['git', '-C', str(args.arch), 'rev-parse', 'HEAD'], text=True).strip()
    lines = ',\n'.join(f'{json.dumps(n)}:{json.dumps(v, separators=(",", ":"))}' for n, v in visits.items())
    args.record.write_text('{"schema":"onenil/t260-menu/1","archaeology":"%s","visits":{\n%s\n}}\n' % (commit, lines))


if __name__ == '__main__':
    main()
