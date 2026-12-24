"""[designed: T260] The squad behind Space in the new game's club browser, as the original draws it.

`0006:07A1(0)` runs whole as machine code from archaeology's committed listings (its T629 harness, nothing stubbed) on the
regions of the shipped save (`ONENIL_T202_DUMP=<dir>`, `desktop/faithful/tests/t202_panel.rs`). The record holds the keys
inside the squad and the digest of the whole screen at each of their reads: no original byte.

    python3 tools/t260_newsquad_record.py --arch <archaeology checkout> --dump <dir> records/T260/newsquad-r0001.json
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
# the bar over all twenty, the panel turned, every other key, out by Escape
INSIDE = ([DOWN, DOWN, UP, UP, UP, END, DOWN, HOME, PGDN, PGUP, LEFT, RIGHT, INS, DOWN, DOWN] + [DOWN] * 20
          + [INS, 14, 15, 121, ESC])
# the club under the bar: the first page's second row; then the panel and row kept at the next opening, out by Return
AGAIN = [INS, END, RETURN]


def main():
    args = argparse.ArgumentParser()
    args.add_argument('--arch', type=Path, required=True)
    args.add_argument('--dump', type=Path, required=True)
    args.add_argument('record', type=Path)
    args = args.parse_args()
    machine, base, blank, patches = teams.setup(args.arch, args.dump)
    before = [HOME, DOWN, SPACE]
    keys = before + INSIDE + [SPACE] + AGAIN + [ESC]
    done = machine.run('0006:07A1', [0], base, blank, keys, patches=patches, max_steps=800_000_000)
    shots = done['shots']
    first, second = len(before), len(before) + len(INSIDE) + 1
    visits = {name: {'keys': part, 'screens': [teams.digest(s['screen']) for s in shots[at:at + len(part)]]}
              for name, part, at in (('first', INSIDE, first), ('again', AGAIN, second))}
    print(len(keys), 'keys', len(shots), 'reads, returned', done['returned'])
    commit = subprocess.check_output(['git', '-C', str(args.arch), 'rev-parse', 'HEAD'], text=True).strip()
    lines = ',\n'.join(f'{json.dumps(n)}:{json.dumps(v, separators=(",", ":"))}' for n, v in visits.items())
    args.record.write_text('{"schema":"onenil/t260-newsquad/1","archaeology":"%s","visits":{\n%s\n}}\n' % (commit, lines))


if __name__ == '__main__':
    main()
