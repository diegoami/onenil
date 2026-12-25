"""[designed: T250] The whole screens of the match view, as the original draws them.

The routines run as machine code by archaeology's T643 harness over its committed listings (nothing stubbed), on the
made-up matches of `runs/T643/states.py`; the screen's 4,000 bytes are taken after each step, stored cells and blanks
included, and after the result row is put up (`0AB9:E1AB`, to its first key). The record holds digests only: no
original byte.

    python3 tools/t250_view_record.py --arch <archaeology checkout> records/T250/view-r0001.json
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
    spec = importlib.util.spec_from_file_location('t643_check', args.arch / 'runs/T643/check.py')
    check = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(check)
    oracle, states = check.ORACLE, check.STATES
    rows = []

    def keep(screen, name, step, data):
        if args.pages:
            (args.pages / f'{len(rows)}.bin').write_bytes(data)
        rows.append({'screen': screen, 'name': name, 'step': step, 'digest': hashlib.sha256(data).hexdigest()[:16]})

    m = check.machine()
    for screen in ('board', 'clock', 'talk', 'line'):
        for name in states.SCREENS[screen]:
            world, actions = states.SCREENS[screen][name]
            ds, regions = states.world(oracle, **world)
            m.start(ds, regions)
            check.build(m)
            check.show(m)
            check.clear_ring(m)
            # [confirmed: F638] a running match prints row 25's speed at every player's turn (`78B7`); once is enough
            m.call('0AB9:78B7', near=True)
            steps = [None] + list(actions) if screen == 'board' else list(actions)
            for step, action in enumerate(steps):
                if action is not None:
                    if action[0] == 'hang':
                        m.poke(check.DS + 0xD0B8, b'\0')
                    check.do(m, action)
                keep(screen, name, step, m.read(oracle.SCREEN, 4000))
    # the result row over the view as built
    for name in states.SCREENS['board']:
        world, _ = states.SCREENS['board'][name]
        ds, regions = states.world(oracle, **world)
        m.start(ds, regions)
        check.build(m)
        check.show(m)
        m.call('0AB9:78B7', near=True)
        try:
            m.call('0AB9:E1AB', near=True)
        except RuntimeError:
            pass
        keep('result', name, 0, m.read(oracle.SCREEN, 4000))
    commit = subprocess.check_output(['git', '-C', str(args.arch), 'rev-parse', 'HEAD'], text=True).strip()
    head = {'schema': 'onenil/t250-view/1', 'archaeology': commit}
    body = ',\n'.join(json.dumps(row, separators=(',', ':')) for row in rows)
    args.record.write_text(json.dumps(head, separators=(',', ':'))[:-1] + ',"cases":[\n' + body + '\n]}\n')
    print(f'{len(rows)} screens')


if __name__ == '__main__':
    main()
