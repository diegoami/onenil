"""[designed: T202] The week's notice that the stadium work is finished, whole, as the original draws it: the statement
(`1B55:38EF`) with its row 25 replaced once the last week is counted off (F643).

`38EF` runs whole as machine code from archaeology's committed listings (its T629 harness, nothing stubbed) on the
regions of the shipped save (`ONENIL_T202_DUMP=<dir>`, `desktop/faithful/tests/t202_panel.rs`), with one week of work left
in the manager's record and made-up sums, left by Escape. The record holds the digest of the whole screen at the second
key read: no original byte.

    python3 tools/t202_stadium_ready_record.py --arch <archaeology checkout> --dump <dir> --work <dir> records/T202/stadium-r0001.json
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

ESC = 1
SEATS = 20


def money(record):
    """One week of work left, the seats, and made-up sums in the manager's finance record. The Rust test writes the same."""
    r = bytearray(record)
    r[0], r[1], r[2], r[3] = SEATS, 0, 1, 0
    for k, at in enumerate((0x06, 0x0A, 0x0E, 0x12, 0x1E, 0x26, 0x2E, 0x36, 0x3E, 0x42, 0x46, 0x4A, 0x4E, 0x52, 0x56, 0x5A)):
        r[at:at + 4] = struct.pack('<i', (k + 1) * 12345 - (100000 if k % 4 == 3 else 0))
    return bytes(r)


def main():
    args = argparse.ArgumentParser()
    args.add_argument('--arch', type=Path, required=True)
    args.add_argument('--dump', type=Path, required=True)
    args.add_argument('--work', type=Path, required=True)
    args.add_argument('record', type=Path)
    args.add_argument('--pages', type=Path)
    args = args.parse_args()
    assert not args.record.exists(), 'a record is never overwritten'
    args.work.mkdir(parents=True, exist_ok=True)
    for path in args.dump.iterdir():
        (args.work / path.name).write_bytes(path.read_bytes())
    (args.work / 'money').write_bytes(money((args.dump / 'money').read_bytes()))
    teams.MORE['clubs58'] = (0xD7CE, 0xEA00)
    machine, base, blank, patches = teams.setup(args.arch, args.work)
    done = machine.run('1B55:38EF', [], base, blank, [ESC], patches=patches, max_steps=400_000_000)
    shots = done['shots']
    if len(shots) != 2:
        sys.exit(f'{len(shots)} key reads')
    if args.pages:
        (args.pages / 'stadium.bin').write_bytes(shots[1]['screen'])
    commit = subprocess.check_output(['git', '-C', str(args.arch), 'rev-parse', 'HEAD'], text=True).strip()
    args.record.write_text(json.dumps({'schema': 'onenil/t202-stadium/1', 'archaeology': commit,
                                       'screen': teams.digest(shots[1]['screen'])}) + '\n')


if __name__ == '__main__':
    main()
