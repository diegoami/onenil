"""[designed: T250] The statistics of half time and full time as the original draws them, rows 6 to 25.

`1998:045C` runs as machine code by archaeology's T640 harness over its committed listings (nothing stubbed) on the
made-up matches of `runs/T640/states.py`, `table` screen. Rows 6 to 25 are all stored screens and printed cells; rows 1 to
5 are the match view standing under them (compared whole in `records/T250/view-r0001.json`), which this harness does not
build. The record holds digests only: no original byte.

    python3 tools/t250_statistics_record.py --arch <archaeology checkout> records/T250/statistics-r0001.json
"""
import argparse
import hashlib
import importlib.util
import json
import subprocess
import sys
from pathlib import Path

sys.dont_write_bytecode = True


def main():
    args = argparse.ArgumentParser()
    args.add_argument('--arch', type=Path, required=True)
    args.add_argument('--second-leg', action='store_true',
                      help='only the interval of a second leg: a made-up first leg in week 10, the screen in week 12')
    args.add_argument('record', type=Path)
    args = args.parse_args()
    assert not args.record.exists(), 'a record is never overwritten'
    spec = importlib.util.spec_from_file_location('t640_check', args.arch / 'runs/T640/check.py')
    check = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(check)
    rows = {}
    machine = check.machine()
    names = list(check.STATES.SCREENS['table'][2])
    if args.second_leg:
        names = names[:1]
        # [confirmed: listing `1998:0273`, `039A`] side 1's club (3 in these states) has a cup tie of week 12 in its
        # calendar, and its score byte of week 10 (`022B`) is 31h
        oracle, plain = check.ORACLE, check.STATES.world
        oracle.REGIONS['scores'] = (0xD7CE, 0x7F00)

        def world(machine_oracle, **more):
            ds, regions = plain(machine_oracle, **more)
            ds, regions = bytearray(ds), dict(regions)
            club = int.from_bytes(ds[0xD6E6:0xD6E8], 'little')
            ds[0xD7CE:0xD7D2] = bytes((0, 0, 0x00, 0x7F))
            game, calendar, scores = bytearray(regions['game']), bytearray(regions['cal']), bytearray(oracle.SIZE)
            game[0] = 12
            calendar[174 * (club - 1) + 3 * 12 - 3] = 7
            scores[58 * (club - 1) + 10 - 1] = 0x31
            regions.update(game=bytes(game), cal=bytes(calendar), scores=bytes(scores))
            return bytes(ds), regions

        check.STATES.world = world
    for name in names:
        _, _, extra, result = check.run_state(machine, 'table', name)
        # [confirmed: listing `1998:0491`] variant 1, which does not wait, leaves the match's row 25 for the prompt's:
        # its rows 6 to 24 are kept
        end = 24 if extra.get('words', [0, 0])[1] else 25
        rows[name] = [hashlib.sha256(shot['screen'][5 * 160:end * 160]).hexdigest()[:16] for shot in result['shots'][:1]]
    commit = subprocess.check_output(['git', '-C', str(args.arch), 'rev-parse', 'HEAD'], text=True).strip()
    head = {'schema': 'onenil/t250-statistics/1', 'archaeology': commit}
    body = ',\n'.join(f'{json.dumps(n)}:{json.dumps(v, separators=(",", ":"))}' for n, v in rows.items())
    args.record.write_text(json.dumps(head, separators=(',', ':'))[:-1] + ',"states":{\n' + body + '\n}}\n')
    print(f'{len(rows)} states')


if __name__ == '__main__':
    main()
