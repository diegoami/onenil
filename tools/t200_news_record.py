"""[designed: T200] The week's transfer news page as the original draws it, on the shipped save's clubs and players.

`06E8:346F` draws one line of the page for a caller that keeps its count and row in the caller's frame, so it is run
once a line on the same memory (archaeology's T643 harness over its committed listings, nothing stubbed) with a frame made
up as the caller's: the count, the row, the seller and the buyer. Lines and marks of the players are made up here and in
`desktop/faithful/tests/t200_news_pages.rs`, from the same formulas. No original byte is kept.

    python3 tools/t200_news_record.py --arch <archaeology checkout> --dump <dir>/w00 records/T200/news-r0001.json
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
FRAME = 0xE000
REGIONS = {'players8': (0xD7BA, 0xA000), 'players15': (0xD7BE, 0xA800), 'clubs62': (0xD7C2, 0xB800),
           'initials': (0xD7AA, 0xBC00), 'names': (0xD7A2, 0xBE00), 'offsets': (0xD7A6, 0xCE00),
           'clubnames': (0xD7B2, 0xD100), 'state': (0xD7D2, 0xD300)}
# [designed] the lines of each case: how many, and the step the made-up players and clubs go by
CASES = [(1, 3), (3, 7), (5, 11), (12, 13), (13, 17), (15, 19)]


def lines(count, step):
    """(player, seller, buyer) for each line. The Rust test builds the same."""
    return [(1 + (step * (i + 1) * 37) % 3900, (step * (i + 1)) % 81, (step * (i + 2) * 3) % 81) for i in range(count)]


def marked(players15):
    """The made-up marks on the players: every fifth without fitness, then bit 7 and bit 1 of the flags."""
    r = bytearray(players15)
    for p in range(1, 3921):
        if p % 5 == 0:
            r[15 * p + 8] = 0
        elif p % 5 == 1:
            r[15 * p + 8] = 50
            r[15 * p + 0xB] = 0x80
        elif p % 5 == 2:
            r[15 * p + 8] = 50
            r[15 * p + 0xB] = 2
    return r


def main():
    args = argparse.ArgumentParser()
    args.add_argument('--arch', type=Path, required=True)
    args.add_argument('--dump', type=Path, required=True)
    args.add_argument('record', type=Path)
    args.add_argument('--pages', type=Path, help='also keep the screens, outside git')
    args = args.parse_args()
    assert not args.record.exists(), 'a record is never overwritten'
    spec = importlib.util.spec_from_file_location('t643', args.arch / 'runs/T643/oracle.py')
    oracle = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(oracle)
    machine = oracle.Machine()
    regions = {name: (args.dump / name).read_bytes() for name in list(REGIONS) + ['humans', 'home', 'divisions']}
    regions['players15'] = bytes(marked(regions['players15']))
    ds = bytearray(oracle.LISTING.data_bytes(0, 0x10000))
    for at, seg in list(oracle.REGIONS.values()) + list(REGIONS.values()):
        ds[at:at + 4] = bytes((0, 0, seg & 255, seg >> 8))
    ds[0xDCBA:0xDCBA + 2] = regions['humans']
    ds[0xDCD8] = regions['home'][0]
    ds[0xDCE6:0xDCE6 + 112] = regions['divisions'][:112]
    given = {n: bytes(oracle.SIZE) for n in oracle.REGIONS}
    patches = [(seg * 16, bytes(regions[n])) for n, (_, seg) in REGIONS.items()]
    rows = []
    for count, step in CASES:
        machine.start(bytes(ds), given, patches=patches)
        at = oracle.SS_SEG * 16 + FRAME
        machine.poke(at - 0x0E, bytes(2))
        machine.poke(at - 2, bytes(2))
        for player, seller, buyer in lines(count, step):
            machine.poke(at - 8, struct.pack('<H', seller))
            machine.poke(at - 6, struct.pack('<H', buyer))
            machine.call('06E8:346F', [player, FRAME], near=True)
        screen = machine.read(oracle.REGIONS['back'][1] * 16, 4000)
        if args.pages:
            (args.pages / f'{count}.bin').write_bytes(screen)
        rows.append({'lines': count, 'step': step, 'digest': hashlib.sha256(screen).hexdigest()[:16]})
    commit = subprocess.check_output(['git', '-C', str(args.arch), 'rev-parse', 'HEAD'], text=True).strip()
    head = {'schema': 'onenil/t200-news/1', 'archaeology': commit}
    body = ',\n'.join(json.dumps(row, separators=(',', ':')) for row in rows)
    args.record.write_text(json.dumps(head, separators=(',', ':'))[:-1] + ',"cases":[\n' + body + '\n]}\n')
    print(f'{len(rows)} cases')


if __name__ == '__main__':
    main()
