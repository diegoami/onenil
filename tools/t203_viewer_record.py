"""[designed: T203] The past season's viewer menu as the original draws it (`0006:14E2`'s loop, F241 item 5.6).

The loop from `0006:1553` runs as machine code from archaeology's committed listings (its T629 harness, nothing stubbed)
to its key reads, on the regions of the shipped save (`ONENIL_T202_DUMP=<dir>`, `desktop/faithful/tests/t202_panel.rs`),
the game named SAVE1.1-0, with and without a club. The record holds the digest of the whole screen at each key: no
original byte.

    python3 tools/t203_viewer_record.py --arch <archaeology checkout> --dump <dir> --work <dir> records/T203/viewer-r0001.json
"""
import argparse
import json
import subprocess
import sys
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import t260_teams_record as teams  # noqa: E402

UP, DOWN, HOME, END = 5, 6, 9, 10
KEYS = [DOWN] * 7 + [UP, END, HOME, UP]
# [designed] the states: the humans' clubs and the offering club of the game record, as the Rust test makes them
STATES = {'club': None, 'no club': (0, 0), 'no club, an offer': (0, 40)}


def main():
    args = argparse.ArgumentParser()
    args.add_argument('--arch', type=Path, required=True)
    args.add_argument('--dump', type=Path, required=True)
    args.add_argument('--work', type=Path, required=True, help='a directory for the changed dump')
    args.add_argument('record', type=Path)
    args.add_argument('--pages', type=Path, help='also keep the screens, outside git')
    args = args.parse_args()
    assert not args.record.exists(), 'a record is never overwritten'
    teams.MORE['clubs58'] = (0xD7CE, 0xEA00)
    states = {}
    for name, change in STATES.items():
        work = args.work / name.replace(' ', '-').replace(',', '')
        work.mkdir(parents=True, exist_ok=True)
        for path in args.dump.iterdir():
            (work / path.name).write_bytes(path.read_bytes())
        if change:
            humans = bytearray((work / 'humans').read_bytes())
            state = bytearray((work / 'state').read_bytes())
            humans[0], state[0x19] = change[0], change[1]
            (work / 'humans').write_bytes(humans)
            (work / 'state').write_bytes(state)
        machine, base, blank, patches = teams.setup(args.arch, work)
        base = bytearray(base)
        base[0x0D90], base[0x28] = 1, 1
        base[0xD731:0xD731 + 10] = bytes([9]) + b'SAVE1.1-0'
        done = machine.run('0006:1553', [], bytes(base), blank, KEYS, patches=patches, near=True,
                           max_steps=400_000_000)
        shots = done['shots']
        if len(shots) != len(KEYS) + 1:
            sys.exit(f'{name}: {len(shots)} key reads')
        if args.pages:
            (args.pages / f'{name.replace(" ", "-").replace(",", "")}.bin').write_bytes(shots[0]['screen'])
        states[name] = [teams.digest(s['screen']) for s in shots]
    commit = subprocess.check_output(['git', '-C', str(args.arch), 'rev-parse', 'HEAD'], text=True).strip()
    record = {'schema': 'onenil/t203-viewer/1', 'archaeology': commit, 'keys': KEYS, 'states': states}
    args.record.write_text(json.dumps(record, separators=(',', ':')) + '\n')
    print({name: len(v) for name, v in states.items()})


if __name__ == '__main__':
    main()
