"""[designed: T200] The statement and its stadium work, whole screens, as the original draws them.

`1B55:38EF` runs as machine code by archaeology's T648 harness over its committed listings (nothing stubbed) on the
made-up states of `runs/T648/states.py`; the 4,000 bytes are taken at every key read. The record holds digests only: no
original byte.

    python3 tools/t200_statement_record.py --arch <archaeology checkout> records/T200/statement-r0001.json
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
    spec = importlib.util.spec_from_file_location('t648_check', args.arch / 'runs/T648/check.py')
    check = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(check)
    machine = check.machine()
    states = {}
    for name in check.STATES.STATES:
        world, keys = check.STATES.STATES[name]
        result = check.run(machine, world, keys)
        states[name] = [hashlib.sha256(shot['screen']).hexdigest()[:16] for shot in result['shots']]
    commit = subprocess.check_output(['git', '-C', str(args.arch), 'rev-parse', 'HEAD'], text=True).strip()
    head = {'schema': 'onenil/t200-statement/1', 'archaeology': commit}
    body = ',\n'.join(f'{json.dumps(n)}:{json.dumps(v, separators=(",", ":"))}' for n, v in states.items())
    args.record.write_text(json.dumps(head, separators=(',', ':'))[:-1] + ',"states":{\n' + body + '\n}}\n')
    print(f'{len(states)} states, {sum(map(len, states.values()))} screens')


if __name__ == '__main__':
    main()
