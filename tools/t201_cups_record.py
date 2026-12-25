"""[designed: T201] The cup screens, whole, as the original draws them.

The routines of `runs/T649/states.py` run as machine code by archaeology's T649 harness over its committed listings
(nothing stubbed); the 4,000 bytes are taken at every key read. The record holds digests only: no original byte.

    python3 tools/t201_cups_record.py --arch <archaeology checkout> records/T201/cups-r0001.json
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
    args.add_argument('--pages', type=Path, help='also keep the screens, outside git')
    args = args.parse_args()
    assert not args.record.exists(), 'a record is never overwritten'
    spec = importlib.util.spec_from_file_location('t649_check', args.arch / 'runs/T649/check.py')
    check = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(check)
    machine = check.machine()
    screens = {}
    for screen, (_, _, _, table) in check.STATES.SCREENS.items():
        rows = []
        for name in table:
            result = check.run(machine, screen, name)
            for at, shot in enumerate(result['shots']):
                if args.pages:
                    (args.pages / f'{screen}-{len(rows)}.bin').write_bytes(shot['screen'])
                rows.append(hashlib.sha256(shot['screen']).hexdigest()[:16])
        screens[screen] = rows
    commit = subprocess.check_output(['git', '-C', str(args.arch), 'rev-parse', 'HEAD'], text=True).strip()
    head = {'schema': 'onenil/t201-cups/1', 'archaeology': commit}
    body = ',\n'.join(f'{json.dumps(n)}:{json.dumps(v, separators=(",", ":"))}' for n, v in screens.items())
    args.record.write_text(json.dumps(head, separators=(',', ':'))[:-1] + ',"screens":{\n' + body + '\n}}\n')
    print({n: len(v) for n, v in screens.items()})


if __name__ == '__main__':
    main()
