#!/usr/bin/env python3
"""Pin Manchester City's witnessed skills screen from the T150 record.

The fixture's every value comes verbatim from the pinned archaeology record
`runs/T150/city-skills-r0001.json` at COMMIT: the player (M Bosnich), the
club (Manchester City), and the 22 measured bar values of the witnessed
skills screen (F150's unique solve).
"""
import argparse
import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent
COMMIT = '84e5e1250c6188652acf62ab66a837a660022cd4'
RECORD = 'runs/T150/city-skills-r0001.json'
OUT = ROOT / 'fixtures' / 'city-skills.json'
CATEGORIES = (
    'Shot stopping', 'Tackling (1 on 1)', 'Handling crosses', 'Goal kicking',
    'Penalty stopping', 'Tackling', 'Blocking', 'Marking', 'Clearing',
    'Jumping', 'Short passing', 'Long passing', 'Crossing', 'Dribbling',
    'First touch', 'Finding space', 'Shooting power', 'Shooting accuracy',
    'Heading power', 'Heading accuracy', 'Penalty taking', 'Free kick taking')


def record(research):
    doc = json.loads(subprocess.check_output(
        ['git', 'show', f'{COMMIT}:{RECORD}'], cwd=research))
    assert doc['schema'] == 'city-skills/1', doc['schema']
    return doc


def build(research):
    doc = record(research)
    values = [doc['bar_bytes'][str(r)] for r in range(1, 23)]
    assert len(values) == len(CATEGORIES) == 22
    solution = doc['solution']
    assert len(solution) == 1, f'the solve is not unique: {solution}'
    return dict(
        schema='city-skills/1',
        research_commit=COMMIT,
        sources={
            'record': f'{RECORD} at {COMMIT}',
            'session': 'runs/T53/session-r0001 step-0031 '
                       '(S288-other-team-squad: M Bosnich selected)',
            'solve': f'the unique consistency triple {solution[0]} '
                     '(A-group, B-group, scale - archaeology F150)',
        },
        player='M Bosnich',
        club='Manchester City',
        categories=[{'category': name, 'value': value}
                    for name, value in zip(CATEGORIES, values)],
        evidence=('archaeology T53 runs/T53/session-r0001 step-0031: the '
                  'Other-teams club view\'s Space route - the witnessed '
                  'skills screen\'s bars, measured and solved (F150); the '
                  'save entry at the recorded offset (F149\'s block)'),
    )


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--research-root', type=Path, required=True)
    parser.add_argument('--check', action='store_true',
                        help='re-derive and compare against the committed '
                             'fixture byte-for-byte')
    args = parser.parse_args()
    derived = json.dumps(build(args.research_root), indent=2,
                         ensure_ascii=False) + '\n'
    if args.check:
        assert OUT.read_bytes() == derived.encode(), (
            f'{OUT.name} differs from the pinned record')
        print(f'PASS pinned the city skills at {COMMIT[:8]}')
        return
    OUT.write_bytes(derived.encode())
    print(f'wrote {OUT}')


if __name__ == '__main__':
    main()
