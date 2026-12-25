"""[designed: T202] The debt notice and the assistant's line, whole, over the screen the week had last shown.

Both routines write row 25 alone (F648 section 4, F649), so the screen under them is put up first by its own routine on the
same regions and handed to the notice as the screen's bytes: the manager's statement (`1B55:38EF`) under `1B55:378A`, the
managers of the month (`1B55:7090`) under `01EF:36E5`. All run whole as machine code from archaeology's committed listings
(its T653 harness, nothing stubbed) on the regions of the shipped save (`ONENIL_T202_DUMP=<dir>`,
`desktop/faithful/tests/t202_panel.rs`), with made-up sums and made-up managers of the month. The record holds digests
only: no original byte.

    python3 tools/t202_notices_record.py --arch <archaeology checkout> --dump <dir> --work <dir> records/T202/notices-r0001.json
"""
import argparse
import importlib.util
import json
import struct
import subprocess
import sys
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import t202_stadium_ready_record as stadium  # noqa: E402
import t260_teams_record as teams  # noqa: E402

# [designed] the managers of the month: five clubs and their staff entries (the fourth club is the human's own), and the
# computer club the human's assistant goes to; the Rust test makes the same
MONTH_CLUBS, MONTH_STAFF, TO = (1, 20, None, 100, 150), (1, 2, 3, 40, 200), 40


def main():
    args = argparse.ArgumentParser()
    args.add_argument('--arch', type=Path, required=True)
    args.add_argument('--dump', type=Path, required=True)
    args.add_argument('--work', type=Path, required=True)
    args.add_argument('record', type=Path)
    args.add_argument('--pages', type=Path)
    args = args.parse_args()
    assert not args.record.exists(), 'a record is never overwritten'
    spec = importlib.util.spec_from_file_location('t653', args.arch / 'runs/T653/oracle.py')
    oracle = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(oracle)
    teams.MORE['clubs58'] = (0xD7CE, 0xEA00)
    args.work.mkdir(parents=True, exist_ok=True)
    for path in args.dump.iterdir():
        (args.work / path.name).write_bytes(path.read_bytes())
    humans = (args.dump / 'humans').read_bytes()[0]
    money = stadium.money((args.dump / 'money').read_bytes())
    # no stadium work: the statement as the week shows it
    (args.work / 'money').write_bytes(money[:2] + b'\0\0' + money[4:])
    state = bytearray((args.dump / 'state').read_bytes())
    for k, (club, person) in enumerate(zip(MONTH_CLUBS, MONTH_STAFF)):
        state[0x21 + k] = club or humans
        state[0x26 + 2 * k:0x28 + 2 * k] = struct.pack('<H', person)
    (args.work / 'state').write_bytes(state)
    _, base, _, patches = teams.setup(args.arch, args.work)
    machine = oracle.Machine(False)
    blank = {name: bytes(oracle.SIZE) for name in oracle.REGIONS}
    screen_at = oracle.REGIONS['screen'][1] * 16

    def shot(routine, words, under=None, near=False, frame=()):
        # the screen's two buffers are regions of the harness: the screen under goes in with them
        regions = dict(blank)
        if under is not None:
            for name in ('screen', 'back'):
                regions[name] = under.ljust(oracle.SIZE, b'\0')
        done = machine.call(routine, words, base, regions, [], near=near, frame=frame, patches=patches)
        if not done['shots']:
            sys.exit(f'{routine}: no key read')
        return bytes(machine.uc.mem_read(screen_at, 4000))

    statement = shot('1B55:38EF', [])
    if not statement[:160].strip(b'\0 '):
        sys.exit('the statement under the notice is blank')
    debt = shot('1B55:378A', [1], under=statement)
    month = shot('1B55:7090', [], near=True)
    clubs = (args.dump / 'clubs62').read_bytes()
    staff = lambda club: int.from_bytes(clubs[62 * (club - 1) + 0x28:62 * (club - 1) + 0x2A], 'little')
    assistant = shot('01EF:36E5', [0, staff(humans), staff(TO), oracle.CALLER_FRAME], under=month, near=True,
                     frame=[(2, TO), (4, humans)])
    if args.pages:
        for name, page in (('debt', debt), ('assistant', assistant)):
            (args.pages / f'{name}.bin').write_bytes(page)
    commit = subprocess.check_output(['git', '-C', str(args.arch), 'rev-parse', 'HEAD'], text=True).strip()
    args.record.write_text(json.dumps({'schema': 'onenil/t202-notices/1', 'archaeology': commit,
                                       'debt': teams.digest(debt), 'assistant': teams.digest(assistant)}) + '\n')


if __name__ == '__main__':
    main()
