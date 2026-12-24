"""[designed: T260] The club view of every club as the original draws it in the other teams' browser.

`0006:07A1(5)` runs whole as machine code from archaeology's committed listings (its T629 harness, nothing stubbed) with
the middle panel on the club view (`DS:0D90` 1), the bar walked over every club, on the regions of the shipped save
(`ONENIL_T202_DUMP=<dir>`, `desktop/faithful/tests/t202_panel.rs`). Two clubs are named in the game record (`+19h`,
`+1Ah`), whose money rows are then shown (and the same in `t260_clubview.rs`). No original byte is recorded.

    python3 tools/t260_clubview_record.py --arch <archaeology checkout> --dump <dir> --work <dir> records/T260/clubview-r0001.json
"""
import argparse
import json
import subprocess
import sys
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import t260_teams_record as teams  # noqa: E402

ESC, DOWN, RIGHT, HOME = 1, 6, 8, 9
NAMED = (5, 100)
# from the first page's first row: the sixteen rows of each of the eleven pages
WALK = [HOME] + ([DOWN] * 16 + [RIGHT]) * 11 + [ESC]


def main():
    args = argparse.ArgumentParser()
    args.add_argument('--arch', type=Path, required=True)
    args.add_argument('--dump', type=Path, required=True)
    args.add_argument('--work', type=Path, required=True, help='a directory for the changed dump')
    args.add_argument('record', type=Path)
    args = args.parse_args()
    args.work.mkdir(parents=True, exist_ok=True)
    for path in args.dump.iterdir():
        (args.work / path.name).write_bytes(path.read_bytes())
    state = bytearray((args.dump / 'state').read_bytes())
    state[0x19], state[0x1A] = NAMED
    (args.work / 'state').write_bytes(state)
    teams.MORE['clubs58'] = (0xD7CE, 0xEA00)
    machine, base, blank, patches = teams.setup(args.arch, args.work)
    base = bytearray(base)
    base[0x0D90] = 1
    done = machine.run('0006:07A1', [5], bytes(base), blank, WALK, patches=patches, max_steps=2_000_000_000)
    shots = done['shots']
    print(len(WALK), 'keys', len(shots), 'reads, returned', done['returned'])
    commit = subprocess.check_output(['git', '-C', str(args.arch), 'rev-parse', 'HEAD'], text=True).strip()
    record = {'schema': 'onenil/t260-clubview/1', 'archaeology': commit, 'keys': WALK[:len(shots)],
              'screens': [teams.digest(s['screen']) for s in shots]}
    args.record.write_text(json.dumps(record, separators=(',', ':')) + '\n')


if __name__ == '__main__':
    main()
