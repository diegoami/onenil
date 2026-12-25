"""[designed: T260] The Players screen as the original draws it, on the shipped save with declared marks.

`0AB9:CBF0` runs whole as machine code from archaeology's committed listings (its T629 harness, nothing stubbed), on the
regions of the player's own files (`ONENIL_T202_DUMP=<dir>`, `desktop/faithful/tests/t202_panel.rs`). The record holds the
keys and the digest of the whole screen at each key read: no original byte.

The marks (`MARKS`, and the same in `t260_squad.rs`): one player of the manager's squad each injured, suspended, sent
off, booked, with a yellow card before, substituted, on international duty, without contract status, listed, on trial and
under 18.

    python3 tools/t260_squad_record.py --arch <archaeology checkout> --dump <dir> --work <dir> records/T260/squad-r0001.json
"""
import argparse
import json
import struct
import subprocess
import sys
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import t260_teams_record as teams  # noqa: E402

ESC, RETURN, UP, DOWN, LEFT, RIGHT, HOME, END, PGUP, PGDN, INS, SPACE = 1, 2, 5, 6, 7, 8, 9, 10, 11, 12, 13, 32
# (the table, the squad's word, the byte, the value): the words 2 to 12 of the club's record, one each
MARKS = [('players15', 1, 8, 0), ('players15', 2, 0x0B, 0x80), ('players15', 3, 0x0B, 0x20), ('players15', 4, 0x0B, 0x10),
         ('players15', 5, 0x0B, 0x08), ('players15', 6, 0x0B, 0x04), ('players15', 7, 0x0B, 0x02), ('players15', 8, 0x0D, 1),
         ('players15', 9, 0x0D, 2), ('players15', 10, 0x0D, 3), ('players8', 11, 1, 17)]
# the bar over the twenty rows with the panel's two pages; the player screen; the questions and messages
WALK = ([DOWN] * 19 + [DOWN, UP, HOME, END, PGUP, PGDN, HOME] + [INS] + [DOWN] * 11 + [INS, HOME, ESC])
BOXES = ([SPACE, INS, INS, DOWN, DOWN, UP, ESC, DOWN, SPACE, ESC]
         + [ord('t'), DOWN, DOWN, RETURN, RETURN, UP, ESC]
         + [ord('s'), ord('n'), DOWN, DOWN, ord('s'), ord('n'), ord('f'), ord('n')]
         + [END, UP, UP, ord('s'), ord('f'), HOME, ord('r'), ord('u'), SPACE]
         + [DOWN] * 8 + [ord('s'), SPACE, ord('u'), SPACE, ord('n'), SPACE, ESC]
         + [RIGHT, DOWN, LEFT, ord('h'), DOWN, DOWN, UP, END, HOME, ESC, ESC])
PICK = [DOWN, RETURN, DOWN, DOWN, INS, DOWN, ESC, RETURN, END, RETURN, HOME, RETURN, DOWN, RETURN, ESC]
# Space with a player picked up: the player screen, out of it, and the pick as it was left
PICKED = [DOWN, RETURN, DOWN, SPACE, INS, ESC, DOWN, RETURN, ESC]


def marked(dump, into):
    into.mkdir(exist_ok=True)
    for path in dump.iterdir():
        (into / path.name).write_bytes(path.read_bytes())
    club = (dump / 'humans').read_bytes()[0]
    clubs = (dump / 'clubs62').read_bytes()
    tables = {name: bytearray((dump / name).read_bytes()) for name in ('players8', 'players15')}
    for table, word, offset, value in MARKS:
        player = struct.unpack_from('<H', clubs, 62 * (club - 1) + 2 * word)[0]
        tables[table][(8 if table == 'players8' else 15) * player + offset] = value
    for name, data in tables.items():
        (into / name).write_bytes(data)
    return into


def main():
    args = argparse.ArgumentParser()
    args.add_argument('--arch', type=Path, required=True)
    args.add_argument('--dump', type=Path, required=True)
    args.add_argument('--work', type=Path, required=True, help='a directory for the changed dump')
    args.add_argument('record', type=Path)
    args = args.parse_args()
    # the other recorders' place for the scores runs into the next block for clubs past the 105th
    teams.MORE['clubs58'] = (0xD7CE, 0xEA00)
    machine, base, blank, patches = teams.setup(args.arch, marked(args.dump, args.work))
    visits = {}
    for name, keys in (('walk', WALK), ('boxes', BOXES), ('pick', PICK), ('picked', PICKED)):
        done = machine.run('0AB9:CBF0', [1], base, blank, keys, patches=patches, max_steps=800_000_000)
        shots = done['shots']
        visits[name] = {'keys': keys[:len(shots)], 'returned': done['returned'],
                        'screens': [teams.digest(s['screen']) for s in shots]}
        print(name, len(keys), 'keys', len(shots), 'reads, returned', done['returned'])
    commit = subprocess.check_output(['git', '-C', str(args.arch), 'rev-parse', 'HEAD'], text=True).strip()
    lines = ',\n'.join(f'{json.dumps(n)}:{json.dumps(v, separators=(",", ":"))}' for n, v in visits.items())
    args.record.write_text('{"schema":"onenil/t260-squad/1","archaeology":"%s","visits":{\n%s\n}}\n' % (commit, lines))


if __name__ == '__main__':
    main()
