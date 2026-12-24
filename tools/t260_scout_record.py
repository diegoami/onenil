"""[designed: T260] The scout's screens as the original draws them, on the shipped save and declared changes of it.

`01EF:1569` runs whole as machine code from archaeology's committed listings (its T629 harness, nothing stubbed), on the
regions of the player's own files (`ONENIL_T202_DUMP=<dir>`, `desktop/faithful/tests/t202_panel.rs`). The record holds
each visit's patches and keys and the digest of the whole screen at each key read: no original byte.

    python3 tools/t260_scout_record.py --arch <archaeology checkout> --dump <dir> records/T260/scout-r0001.json
"""
import argparse
import hashlib
import importlib.util
import json
import subprocess
import sys
from pathlib import Path

sys.dont_write_bytecode = True
ESC, RETURN, UP, DOWN, LEFT, RIGHT, HOME, END, PGUP, PGDN, INS, SPACE = 1, 2, 5, 6, 7, 8, 9, 10, 11, 12, 13, 32
STATE, TABLE_ORDER = (0xD7D2, 0xD300), 0xD7D6
# the manager's 37 condition bytes (`State + 0x83 + 37 m`), the first manager's
CONDITIONS, DONE = 0x83 + 37, 0x1D
TO_DONE = [HOME] + [DOWN] * (DONE - 1)
# the cursor walked over the graph, the wraps and the ends; flags flipped, each pair's rule; the list; no one found
WALK = ([LEFT, RIGHT, LEFT, LEFT, LEFT, UP, UP, DOWN, HOME, UP, DOWN, END, DOWN, UP, PGUP, PGDN, RIGHT, LEFT]
        + [HOME] + [DOWN] * 7 + [RIGHT] * 4 + [LEFT] * 4 + [HOME, RIGHT, RIGHT, LEFT]
        + [HOME, RETURN, DOWN, RETURN, RETURN]
        + [END] + [UP] * 7 + [RETURN, DOWN, RETURN, RETURN, UP, RETURN, RETURN]
        + [DOWN, RETURN, RETURN, SPACE, ESC])
EVERY = ([HOME] + [DOWN] * 8 + [RETURN, RETURN] + TO_DONE + [RETURN]
         + [DOWN] * 3 + [PGDN, DOWN, PGDN, PGUP, END, UP, HOME, INS, DOWN, INS, LEFT, RIGHT, ESC]
         # the six age bands off, and the search: nobody
         + [HOME] + [DOWN] * 22 + [RETURN, DOWN] * 6 + TO_DONE + [RETURN, SPACE, ESC])
MARKED = TO_DONE + [RETURN] + [DOWN] * 4 + [INS, UP, UP, ESC, ESC]


def digest(screen):
    return hashlib.sha256(screen[:4000]).hexdigest()[:16]


def main():
    args = argparse.ArgumentParser()
    args.add_argument('--arch', type=Path, required=True)
    args.add_argument('--dump', type=Path, required=True)
    args.add_argument('record', type=Path)
    args = args.parse_args()

    def load(name, path):
        spec = importlib.util.spec_from_file_location(name, path)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        return module

    panel = load('t202_panel', Path(__file__).with_name('t202_panel_record.py'))
    oracle = load('t629', args.arch / 'runs/T629/oracle.py')
    machine = oracle.Machine()
    regions = dict(panel.REGIONS, state=STATE)
    base = bytearray(oracle.LISTING.data_bytes(0, 0x10000))
    for _, (at, seg) in oracle.REGIONS.items():
        base[at:at + 4] = bytes((0, 0, seg & 255, seg >> 8))
    for at, seg in list(regions.values()) + [panel.BACK]:
        base[at:at + 4] = bytes((0, 0, seg & 255, seg >> 8))
    base[panel.HUMANS:panel.HUMANS + 2] = (args.dump / 'humans').read_bytes()
    base[TABLE_ORDER:TABLE_ORDER + 176] = (args.dump / 'tableorder').read_bytes()[:176]
    base[0xDCD8] = (args.dump / 'header').read_bytes()[0]
    base[0x9A2A] = 0
    # the message line (as T629's states set it): the video pointer is the screen's buffer, its cell row 25, column 1,
    # 25 rows of 80 columns
    base[0xDE1E:0xDE22] = bytes((0, 0, 0x00, 0x5D))
    base[0xDE82:0xDE84] = (24 * 80 + 1).to_bytes(2, 'little')
    base[0xE0DC:0xE0DE] = (80).to_bytes(2, 'little')
    base[0xF872:0xF874] = (25).to_bytes(2, 'little')
    blank = {name: bytes(oracle.SIZE) for name in oracle.REGIONS}
    dump = {name: (args.dump / name).read_bytes() for name in regions}
    every = [('state', CONDITIONS + k, 1) for k in range(37) if k != DONE - 1]

    def visit(name, patch, keys):
        now = {n: bytearray(d) for n, d in dump.items()}
        for region, at, value in patch:
            now[region][at] = value
        patches = [(seg * 16, bytes(now[n])) for n, (_, seg) in regions.items()]
        patches += [(panel.BACK[1] * 16, bytes(4000)), (0x5D00 * 16, bytes(4000))]
        done = machine.run('01EF:1569', [], bytes(base), blank, keys, patches=patches, max_steps=400_000_000)
        if len(done['shots']) != len(keys) or not done['returned']:
            sys.exit(f'{name}: {len(done["shots"])} key reads for {len(keys)} keys, returned {done["returned"]}')
        return done, {'patch': patch, 'keys': keys, 'screens': [digest(s['screen']) for s in done['shots']]}

    visits = {}
    _, visits['walk'] = visit('walk', [], WALK)
    _, visits['every'] = visit('every', every, EVERY)
    # the list's first three players marked: injured, suspended, on duty (F690)
    found, _ = visit('found', every, TO_DONE + [RETURN, ESC, ESC])
    words = found['ds'][0xD1DC:0xD1DC + 6]
    first = [int.from_bytes(words[2 * k:2 * k + 2], 'little') for k in range(3)]
    marks = [('players15', 15 * first[0] + 8, 0), ('players15', 15 * first[1] + 0xB, 0x80),
             ('players15', 15 * first[2] + 0xB, 0x02)]
    _, visits['marked'] = visit('marked', every + marks, MARKED)
    commit = subprocess.check_output(['git', '-C', str(args.arch), 'rev-parse', 'HEAD'], text=True).strip()
    lines = ',\n'.join(f'{json.dumps(n)}:{json.dumps(v, separators=(",", ":"))}' for n, v in visits.items())
    args.record.write_text('{"schema":"onenil/t260-scout/1","archaeology":"%s","visits":{\n%s\n}}\n' % (commit, lines))
    print({n: len(v['keys']) for n, v in visits.items()})


if __name__ == '__main__':
    main()
