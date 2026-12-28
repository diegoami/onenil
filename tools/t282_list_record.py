"""[designed: T282] The saved-game list as archaeology's T241 models it from the listing (`1B55:03A5`, F238): the title,
the box, the help and the names, and where the bar stands after each key. The model agrees with the committed sessions
(its `--check`). The record holds digests of the screens' text only: no original byte.

    python3 tools/t282_list_record.py --arch <archaeology checkout> records/T282/list-r0001.json
"""
import argparse
import hashlib
import importlib.util
import json
import subprocess
import sys
from pathlib import Path

sys.dont_write_bytecode = True

CASES = (
    ('two games', ['MANUAL', 'SAVE1'], [6, 6, 5, 1, 9]),
    ('twelve games', [f'GAME{n:02}' for n in range(1, 13)], [6] * 10 + [5, 12, 11, 9, 10, 5, 1]),
)


# The glyphs of the codes below 32, which the codec reads as controls.
LOW = '\0☺☻♥♦♣♠•◘○◙♂♀♪♫☼►◄↕‼¶§▬↨↑↓→←∟↔▲▼'


def codes(text):
    return bytes(LOW.index(ch) if ch in LOW else ch.encode('cp437')[0] for ch in text)


def main():
    args = argparse.ArgumentParser()
    args.add_argument('--arch', type=Path, required=True)
    args.add_argument('record', type=Path)
    args = args.parse_args()
    assert not args.record.exists(), 'a record is never overwritten'
    spec = importlib.util.spec_from_file_location('t241_check', args.arch / 'runs/T241/check.py')
    check = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(check)

    def seen(lst):
        text = b'\n'.join(codes(line) for line in check.screen(lst))
        (row, _), = check.highlighted(lst)
        return [hashlib.sha256(text).hexdigest()[:16], row + 1]

    cases = []
    for name, names, keys in CASES:
        lst = check.SavedList(names)
        steps = [seen(lst)]
        for key in keys:
            lst.press(key)
            steps.append(seen(lst))
        cases.append({'name': name, 'games': names, 'keys': keys, 'screens': steps})
    commit = subprocess.check_output(['git', '-C', str(args.arch), 'rev-parse', 'HEAD'], text=True).strip()
    head = {'schema': 'onenil/t282-list/1', 'archaeology': commit}
    body = ',\n'.join(json.dumps(case, separators=(',', ':')) for case in cases)
    args.record.write_text(json.dumps(head, separators=(',', ':'))[:-1] + ',"cases":[\n' + body + '\n]}\n')
    print(f'{len(cases)} cases')


if __name__ == '__main__':
    main()
