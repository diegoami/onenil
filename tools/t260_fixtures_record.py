"""[designed: T260] The Fixture list as the original draws it, on the shipped save and a played state made from it.

`0006:07A1(2)` runs whole as machine code from archaeology's committed listings (its T629 harness, nothing stubbed), with
the squad behind Space, on the regions of the player's own files (`ONENIL_T202_DUMP=<dir>`,
`desktop/faithful/tests/t202_panel.rs`). The record holds the keys and the digest of the whole screen at each key read: no
original byte.

The played state is declared changes of the shipped one (`played`, and the same in `t260_fixtures.rs`): game week 20,
every match of weeks 1 to 20 marked played with a made-up score, every third club marked to be watched, two attendance
records of the manager's club.

    python3 tools/t260_fixtures_record.py --arch <archaeology checkout> --dump <dir> records/T260/fixtures-r0001.json
"""
import argparse
import json
import subprocess
import sys
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import t260_teams_record as teams  # noqa: E402

ESC, RETURN, UP, DOWN, LEFT, RIGHT, HOME, END, PGUP, PGDN, INS, SPACE = 1, 2, 5, 6, 7, 8, 9, 10, 11, 12, 13, 32
# the weeks to both ends, every row, the divisions round both ways, the keys that do nothing
WALK = ([PGDN, PGDN, PGDN, PGDN, PGUP, PGUP, PGUP, PGUP] + [UP, UP, DOWN, DOWN, DOWN] + [RIGHT] * 11 + [LEFT] * 12
        + [HOME, END, HOME, INS, PGDN, DOWN, RIGHT, PGDN, END, PGUP, ESC])
# Return on the manager's own club and on others, twice on one; the squad behind Space and back
MARKS = ([RETURN, DOWN, RETURN, DOWN, RETURN, RETURN, RIGHT, RETURN, PGDN, RETURN, PGDN, RETURN, PGDN, RETURN, SPACE,
          DOWN, ESC, DOWN, RETURN, ESC])
WEEK, OWN_RECORDS = 20, 16


def played(dump, into):
    into.mkdir(exist_ok=True)
    for path in dump.iterdir():
        (into / path.name).write_bytes(path.read_bytes())
    own = (dump / 'humans').read_bytes()[0]
    state = bytearray((dump / 'state').read_bytes())
    calendar = bytearray((dump / 'clubs174').read_bytes())
    scores = bytearray((dump / 'clubs58').read_bytes())
    clubs = bytearray((dump / 'clubs62').read_bytes())
    attendance = bytearray((dump / 'dcdc').read_bytes())
    state[0] = WEEK
    for club in range(1, 177):
        if club % 3 == 0:
            clubs[62 * (club - 1) + 0x3A] = 1
        for week in range(1, WEEK + 1):
            at = 174 * (club - 1) + 3 * (week - 1)
            if calendar[at + 1]:
                calendar[at + 2] = 0x20 | (calendar[at + 2] & 0x0F)
                scores[58 * (club - 1) + week - 1] = (club + week) % 5 | ((club * week) % 4) << 4
    for week in range(1, OWN_RECORDS + 1):
        at = 4 * (week - 1)
        attendance[at:at + 4] = bytes((week + 9, week * 7, 1, own))
        if week in (3, 5):
            attendance[232 + at:232 + at + 4] = bytes((week, 250, 0, own))
    for name, data in (('state', state), ('clubs174', calendar), ('clubs58', scores), ('clubs62', clubs),
                       ('dcdc', attendance)):
        (into / name).write_bytes(data)
    return into


def main():
    args = argparse.ArgumentParser()
    args.add_argument('--arch', type=Path, required=True)
    args.add_argument('--dump', type=Path, required=True)
    args.add_argument('--work', type=Path, required=True, help='a directory for the changed dump')
    args.add_argument('record', type=Path)
    args = args.parse_args()
    teams.MORE['dcdc'] = (0xDCDC, 0xE900)
    # the other recorders' place for these scores runs into the next block for clubs past the 105th
    teams.MORE['clubs58'] = (0xD7CE, 0xEA00)
    visits = {}
    for state, dump in (('shipped', args.dump), ('played', played(args.dump, args.work))):
        machine, base, blank, patches = teams.setup(args.arch, dump)
        for name, keys in (('walk', WALK), ('marks', MARKS)):
            done = machine.run('0006:07A1', [2], base, blank, keys, patches=patches, max_steps=800_000_000)
            shots = done['shots']
            visits[f'{state}-{name}'] = {'state': state, 'keys': keys[:len(shots)], 'returned': done['returned'],
                                         'screens': [teams.digest(s['screen']) for s in shots]}
            print(state, name, len(keys), 'keys', len(shots), 'reads, returned', done['returned'])
    commit = subprocess.check_output(['git', '-C', str(args.arch), 'rev-parse', 'HEAD'], text=True).strip()
    lines = ',\n'.join(f'{json.dumps(n)}:{json.dumps(v, separators=(",", ":"))}' for n, v in visits.items())
    args.record.write_text('{"schema":"onenil/t260-fixtures/1","archaeology":"%s","visits":{\n%s\n}}\n'
                           % (commit, lines))


if __name__ == '__main__':
    main()
