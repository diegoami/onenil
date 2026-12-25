"""[designed: T260] The new game's prompts as the original draws them, on the player's own league files.

The new game runs whole as machine code from the program's entry, from archaeology's committed listings (its T651
harness: DOS stood in for, the date 1 August 1996 and the time 12:30 fixed), with the league files of the player's folder
in name order. The harness starts after `24BC:1EEE`, which points the generator's seed pointer `DS:DE84` at `DS:A51C`
and stores the clock there (archaeology F503 rule 7), so both are set here; without them every draw runs on the word
at address 0. The record holds the keys and the digest of the whole screen at each key read after the opening question:
no original byte.

    python3 tools/t260_newgame_record.py --arch <archaeology checkout> --originals <One-Nil96> records/T260/newgame-r0001.json
"""
import argparse
import hashlib
import importlib.util
import json
import struct
import subprocess
import sys
from pathlib import Path

sys.dont_write_bytecode = True
ESC, RETURN, TAB, UP, DOWN, LEFT, RIGHT, HOME, END, PGUP, PGDN, INS, SPACE = 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 32
NO = ord('n')
OPENING = [NO]
NAME = [ord('g'), ord('a'), ord('m'), ord('e'), RETURN]
SEASONS = [DOWN, DOWN, UP, END, HOME, PGDN, PGUP, DOWN, RETURN]
PLAYERS = [RIGHT, LEFT, DOWN, UP, END, HOME, RETURN]
BROWSER = ([DOWN, DOWN, UP, UP, UP, PGDN, PGUP] + [RIGHT] * 6 + [LEFT] * 6 + [HOME, END, HOME, INS, DOWN, INS, INS, TAB, TAB,
           SPACE, DOWN, INS, END, ESC, DOWN, SPACE, RETURN, RETURN])
MANAGER = [ord('j'), ord('o'), ord('e'), RETURN]
NATION = [DOWN, DOWN, UP, RIGHT, LEFT, PGDN, PGUP, END, DOWN, HOME, UP, ESC, DOWN, RETURN]
VISITS = {'prompts': NAME + SEASONS + PLAYERS + BROWSER + MANAGER + NATION}


def main():
    args = argparse.ArgumentParser()
    args.add_argument('--arch', type=Path, required=True)
    args.add_argument('--originals', type=Path, required=True)
    args.add_argument('--show', action='store_true')
    args.add_argument('record', type=Path)
    args = args.parse_args()
    spec = importlib.util.spec_from_file_location('t651', args.arch / 'runs/T651/oracle.py')
    oracle = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(oracle)
    machine = oracle.Machine()
    files = {path.name.upper(): path.read_bytes() for path in sorted(args.originals.glob('*.DAT'))}
    # the seed pointer and the clock's words (CX = 12:30, DX as the harness's DOS gives them)
    seeded = [(oracle.DS + 0xDE84, struct.pack('<HH', 0xA51C, oracle.DS_SEG)),
              (oracle.DS + 0xA51C, struct.pack('<HH', 0x0C1E, 0x1E32))]
    visits = {}
    for name, keys in VISITS.items():
        done = machine.start(files, OPENING + keys, patches=seeded, max_steps=2_000_000_000)
        shots = [s for s in done['shots'] if s['kind'] == 'wait'][len(OPENING):]
        visits[name] = {'keys': keys[:len(shots)], 'ended': done['ended'],
                        'screens': [hashlib.sha256(s['screen'][:4000]).hexdigest()[:16] for s in shots]}
        print(name, len(keys), 'keys', len(shots), 'reads, ended', done['ended'])
        if args.show:
            for i, shot in enumerate(shots):
                screen = shot['screen']
                text = [''.join(bytes([screen[160 * r + 2 * c] or 32]).decode('cp437') for c in range(80)) for r in (2, 22, 24)]
                print(' ', i, keys[i] if i < len(keys) else '-', '|'.join(t.strip()[:60] for t in text))
    commit = subprocess.check_output(['git', '-C', str(args.arch), 'rev-parse', 'HEAD'], text=True).strip()
    lines = ',\n'.join(f'{json.dumps(n)}:{json.dumps(v, separators=(",", ":"))}' for n, v in visits.items())
    args.record.write_text('{"schema":"onenil/t260-newgame/1","archaeology":"%s","visits":{\n%s\n}}\n' % (commit, lines))


if __name__ == '__main__':
    main()
