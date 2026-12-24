"""[designed: T202] The transfer market's list and the bid as the original draws them, on the shipped save.

`01EF:0EA4` and `01EF:0D49` run whole as machine code from archaeology's committed listings (its T629 harness, nothing
stubbed), on the regions of the player's own files (`ONENIL_T202_DUMP=<dir>`, `desktop/faithful/tests/t202_panel.rs`).
The record holds the keys and the digest of the whole screen at each key read: no original byte.

    python3 tools/t202_market_record.py --arch <archaeology checkout> --dump <dir> records/T202/market-r0001.json
"""
import argparse
import hashlib
import importlib.util
import json
import subprocess
import sys
from pathlib import Path

sys.dont_write_bytecode = True
ESC, RETURN, UP, DOWN, LEFT, RIGHT, HOME, END, PGUP, PGDN, INS = 1, 2, 5, 6, 7, 8, 9, 10, 11, 12, 13
# the list walked: rows, pages, the ends, the panel turned, the other half; the last key leaves
WALK = ([DOWN] * 3 + [PGDN, PGDN] + [DOWN] * 25 + [PGUP] + [UP] * 22 + [PGUP, PGUP, END, DOWN, PGDN, UP, PGDN,
        HOME, UP, PGUP, INS, DOWN, INS, END] + [UP] * 21 + [PGDN, PGDN, RIGHT, DOWN, PGDN, END, PGUP, LEFT, ESC])
# the offer moved by each step, down to nothing and up, the panel turned
OFFER = [UP, UP, RIGHT, DOWN, LEFT, PGUP, PGDN, HOME, END, INS, INS] + [END] * 40 + [UP, HOME, HOME, ESC]
STATE = (0xD7D2, 0xD300)
TABLE_ORDER = 0xD7D6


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
    base[0x9A2A] = 0  # the panel on the details, as a screen before this one leaves it
    blank = {name: bytes(oracle.SIZE) for name in oracle.REGIONS}
    patches = [(seg * 16, (args.dump / name).read_bytes()) for name, (_, seg) in regions.items()]
    patches += [(panel.BACK[1] * 16, bytes(4000)), (0x5D00 * 16, bytes(4000))]

    done = machine.run('01EF:0EA4', [], bytes(base), blank, WALK, patches=patches, max_steps=400_000_000)
    shots = done['shots']
    if len(shots) != len(WALK) or not done['returned']:
        sys.exit(f'the walk: {len(shots)} key reads for {len(WALK)} keys, returned {done["returned"]}')
    walk = {'keys': WALK, 'screens': [digest(s['screen']) for s in shots]}

    # the bids: the players at these places of the list the screen opens on
    words = done['ds'][0xD1DC:0xD1DC + 2 * 400]
    count = int.from_bytes(done['ds'][0xD686:0xD688], 'little')
    done = machine.run('01EF:0EA4', [], bytes(base), blank, [ESC], patches=patches)
    words = done['ds'][0xD1DC:0xD1DC + 2 * 400]
    count = int.from_bytes(done['ds'][0xD686:0xD688], 'little')
    bids = []
    for place in (1, 2, 30, count // 2, count):
        player = int.from_bytes(words[2 * (place - 1):2 * place], 'little')
        done = machine.run('01EF:0D49', [player], bytes(base), blank, OFFER, patches=patches, near=True)
        bids.append({'place': place, 'player': player, 'keys': OFFER,
                     'screens': [digest(s['screen']) for s in done['shots']]})
    commit = subprocess.check_output(['git', '-C', str(args.arch), 'rev-parse', 'HEAD'], text=True).strip()
    record = {'schema': 'onenil/t202-market/1', 'archaeology': commit, 'count': count, 'walk': walk, 'bids': bids}
    args.record.write_text(json.dumps(record, separators=(',', ':')) + '\n')
    print(f'{len(WALK)} keys of the list of {count}; bids {[len(b["screens"]) for b in bids]}')


if __name__ == '__main__':
    main()
