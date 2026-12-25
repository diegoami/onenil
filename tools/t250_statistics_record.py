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
    args.add_argument('record', type=Path)
    args = args.parse_args()
    assert not args.record.exists(), 'a record is never overwritten'
    spec = importlib.util.spec_from_file_location('t640_check', args.arch / 'runs/T640/check.py')
    check = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(check)
    rows = {}
    machine = check.machine()
    for name in check.STATES.SCREENS['table'][2]:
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
