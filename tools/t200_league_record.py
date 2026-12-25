"""[designed: T200] The league table, the league results and the weekly fixtures as the original draws them, on the
shipped game played on.

`01EF:4743`, `01EF:3EE3` and `1B55:42D7` run whole as machine code from archaeology's committed listings (its T629
harness, nothing stubbed) on the regions that `desktop/faithful/tests/t200_league_pages.rs` dumps for each week played
(`ONENIL_T200_DUMP=<dir>`). The record holds each case and the digest of the whole screen: no original byte.

    python3 tools/t200_league_record.py --arch <archaeology checkout> --dump <dir> records/T200/league-r0001.json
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
UP, DOWN, RIGHT, HOME, END, PGUP, PGDN = 5, 6, 8, 9, 10, 11, 12
# [designed] the whole save's regions are longer than the harness's made-up ones: they stand high in memory, above it
REGIONS = {'players8': (0xD7BA, 0xA000), 'players15': (0xD7BE, 0xA800), 'clubs62': (0xD7C2, 0xB800),
           'initials': (0xD7AA, 0xBC00), 'names': (0xD7A2, 0xBE00), 'offsets': (0xD7A6, 0xCE00),
           'clubnames': (0xD7B2, 0xD100), 'state': (0xD7D2, 0xD300), 'clubs12': (0xD7C6, 0xD500),
           'countries': (0xD7B6, 0xDE00), 'clubs174': (0xD7CA, 0xE000), 'clubs58': (0xD7CE, 0xE800)}
NAMES = tuple(REGIONS) + ('tableorder', 'year', 'home', 'humans', 'divisions')


def main():
    args = argparse.ArgumentParser()
    args.add_argument('--arch', type=Path, required=True)
    args.add_argument('--dump', type=Path, required=True)
    args.add_argument('record', type=Path)
    args.add_argument('--ticks', action='store_true', help='only the fixtures, every third club ticked to be watched')
    args.add_argument('--pages', type=Path, help='also keep the screens, outside git')
    args = args.parse_args()
    assert not args.record.exists(), 'a record is never overwritten'
    spec = importlib.util.spec_from_file_location('t629', args.arch / 'runs/T629/oracle.py')
    oracle = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(oracle)
    machine = oracle.Machine()
    base = bytearray(oracle.LISTING.data_bytes(0, 0x10000))
    for at, seg in list(oracle.REGIONS.values()) + list(REGIONS.values()):
        base[at:at + 4] = bytes((0, 0, seg & 255, seg >> 8))
    for at, value in ((0xE0DC, 80), (0xDE82, 0x781), (0xF872, 25)):
        base[at:at + 2] = struct.pack('<H', value)
    base[0xDE1E:0xDE22] = struct.pack('<HH', 0, oracle.REGIONS['screen'][1])
    rows = []
    for folder in sorted(args.dump.iterdir()):
        after = int(folder.name[1:])
        regions = {name: (folder / name).read_bytes() for name in NAMES}
        week = regions['state'][0]
        if args.ticks:
            if after not in (2, 9):
                continue
            clubs = bytearray(regions['clubs62'])
            for c in range(1, 81, 3):
                clubs[62 * (c - 1) + 0x3A] = 1
            regions['clubs62'] = bytes(clubs)
        ds = bytearray(base)
        ds[0xD7D6:0xD7D6 + len(regions['tableorder'])] = regions['tableorder']
        ds[0xDCE6:0xDCE6 + 112] = regions['divisions'][:112]
        ds[0xDCBA:0xDCBA + 2] = regions['humans']
        ds[0xDCD8] = regions['home'][0]
        ds[0xDCDA:0xDCDA + 2] = regions['year']
        given = {n: bytes(oracle.SIZE) for n in oracle.REGIONS}
        patches = [(seg * 16, bytes(regions[n])) for n, (_, seg) in REGIONS.items()]
        club = regions['humans'][regions['state'][4] - 1]
        own = 1 + regions['clubs62'][62 * (club - 1) + 0x37] if club else 1
        # week's own league: byte 0 of `DS:A26A + week`
        league_week = week > 0 and ds[0xA26A + week] == 0

        def run(screen, page, routine, words, keys, near=False):
            done = machine.run(routine, words, bytes(ds), given, keys, patches=patches, near=near)
            shots = done['shots']
            if len(shots) != len(keys) + 1:
                sys.exit(f'{screen} {page} after week {after}: {len(shots)} key reads')
            shot = shots[-1]['screen']
            if args.pages:
                (args.pages / f'{len(rows)}.bin').write_bytes(shot)
            rows.append({'screen': screen, 'page': page, 'after': after, 'keys': keys,
                         'digest': hashlib.sha256(shot).hexdigest()[:16]})

        for page in range(0 if args.ticks else 1, 0 if args.ticks else 6):
            steps = [RIGHT] * ((page - own) % 5)
            run('table', page, '01EF:4743', [1], steps)
            if league_week:
                run('results', page, '01EF:3EE3', [week, 0], steps)
        if league_week and not args.ticks:
            run('table of the week', own, '01EF:4743', [0], [])
            run('results of the week', own, '01EF:3EE3', [week, 1], [])
        if args.ticks or after in (0, 2, 5, 9):
            for keys in ([], [DOWN], [DOWN] * 17, [PGDN], [PGDN, PGDN], [END], [END, UP], [END, PGUP], [PGDN, HOME]):
                run('fixtures', 0, '1B55:42D7', [week + 1], keys)
    commit = subprocess.check_output(['git', '-C', str(args.arch), 'rev-parse', 'HEAD'], text=True).strip()
    head = {'schema': 'onenil/t200-league/1', 'archaeology': commit}
    lines = ',\n'.join(json.dumps(row, separators=(',', ':')) for row in rows)
    args.record.write_text(json.dumps(head, separators=(',', ':'))[:-1] + ',"cases":[\n' + lines + '\n]}\n')
    print(f'{len(rows)} cases')


if __name__ == '__main__':
    main()
