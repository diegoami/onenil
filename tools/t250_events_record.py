"""[designed: T250] The list of the match's events at the result, as the original draws it.

The result screen (`0AB9:E1AB`) runs as machine code by archaeology's T643 harness over its committed listings (nothing
stubbed), on the kick-off board of `runs/T643/states.py` and a made-up book of events; Space opens `0B53`'s list and the
keys scroll it. The screen's 4,000 bytes are taken at every key read. The record holds digests only: no original byte.

    python3 tools/t250_events_record.py --arch <archaeology checkout> records/T250/events-r0001.json
"""
import argparse
import hashlib
import importlib.util
import json
import subprocess
import sys
from pathlib import Path

sys.dont_write_bytecode = True

SPACE, ESC, UP, DOWN, HOME, END, PGUP, PGDN = 0x20, 1, 5, 6, 9, 10, 11, 12
# the templates of the made-up events: one side's name, both, and none among them
CODES = (25, 17, 29, 8, 21, 11, 3, 10, 38, 48)
CASES = (
    ('a long list, scrolled', 36, 0, [SPACE, UP, UP, DOWN, PGUP, PGDN, HOME, END, ESC, ESC]),
    ('the ball on the left', 36, -20, [SPACE, UP, ESC, ESC]),
    ('five events', 5, 0, [SPACE, UP, PGUP, HOME, DOWN, ESC, ESC]),
    ('seventeen', 17, 0, [SPACE, UP, PGUP, HOME, ESC, ESC]),
    ('paged to the top', 40, 0, [SPACE, PGUP, PGUP, PGUP, UP, DOWN, PGDN, ESC, ESC]),
    ('paged past the first', 34, 0, [SPACE, PGUP, PGUP, UP, PGDN, ESC, ESC]),
    ('no events', 0, 0, [SPACE, ESC]),
)


def event(i, rivals):
    """Event `i`, from 1: the template, a player of the first eleven, a rival, the side."""
    first, second = 1 + i % 11, rivals + 1 + i % 9
    return bytes((CODES[i % len(CODES)], first & 0xFF, first >> 8, second & 0xFF, second >> 8, i % 2))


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
    m = check.machine()
    cases, rivals = [], states.RIVALS
    world, _ = states.SCREENS['board']['kick-off']
    for name, count, ball, keys in CASES:
        ds, regions = states.world(oracle, **world)
        m.start(ds, regions)
        check.build(m)
        check.show(m)
        m.call('0AB9:78B7', near=True)
        # [confirmed: listing `0AB9:8700`-`870E`] the ring's 0x6A4 records are all FFh at the match's start, and the first
        # event goes to record 1
        m.poke(check.DS + 0xA530, b'\xff' * 0x27D8)
        m.poke(check.DS + 0xA530, b''.join(event(i, rivals) for i in range(1, count + 1)))
        m.poke(check.DS + 0x0380, count.to_bytes(2, 'little'))
        m.poke(check.DS + 0xCF47, bytes((ball & 0xFF,)))
        m.keys, m.shots = list(keys), []
        try:
            m.call('0AB9:E1AB', near=True, max_steps=40_000_000)
        except RuntimeError:
            pass
        screens = [shot['screen'] for shot in m.shots[:len(keys)]]
        assert len(screens) == len(keys), (name, len(screens))
        if args.pages:
            for at, data in enumerate(screens):
                (args.pages / f'{len(cases)}-{at}.bin').write_bytes(data)
        cases.append({'name': name, 'events': count, 'ball': ball, 'keys': keys,
                      'digests': [hashlib.sha256(data).hexdigest()[:16] for data in screens]})
    commit = subprocess.check_output(['git', '-C', str(args.arch), 'rev-parse', 'HEAD'], text=True).strip()
    head = {'schema': 'onenil/t250-events/1', 'archaeology': commit, 'rivals': rivals}
    body = ',\n'.join(json.dumps(case, separators=(',', ':')) for case in cases)
    args.record.write_text(json.dumps(head, separators=(',', ':'))[:-1] + ',"cases":[\n' + body + '\n]}\n')
    print(f'{len(cases)} cases, rivals from {rivals}')


if __name__ == '__main__':
    main()
