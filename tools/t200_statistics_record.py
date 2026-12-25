"""[designed: T200] The statistics pages as the original draws them, on the shipped save's clubs and players.

`01EF:1D7A` runs whole as machine code from archaeology's committed listings (its T684 harness, nothing stubbed) on the
regions that `desktop/faithful/tests/t200_statistics_pages.rs` dumps (`ONENIL_T200_DUMP=<dir>`), under a made-up season
both sides build from the same formula. The record holds each case's inputs and the digest of the whole screen: no
original byte.

    python3 tools/t200_statistics_record.py --arch <archaeology checkout> --dump <dir> records/T200/statistics-r0001.json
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
RETURN = 2
# [designed] the whole save's regions are longer than the harness's made-up ones: they stand high in memory, above it
REGIONS = {'players8': (0xD7BA, 0xA000), 'players15': (0xD7BE, 0xA800), 'clubs62': (0xD7C2, 0xB800),
           'initials': (0xD7AA, 0xBC00), 'names': (0xD7A2, 0xBE00), 'offsets': (0xD7A6, 0xCE00),
           'clubnames': (0xD7B2, 0xD100), 'state': (0xD7D2, 0xD300), 'clubs12': (0xD7C6, 0xD500),
           'clubs46': (0xDCC0, 0xD700)}


def season(dump, seed, week):
    """The made-up season: goals, the league records and the form rows. The Rust test builds the same."""
    r = {name: bytearray(data) for name, data in dump.items()}
    for p in range(1, 3921):
        r['players15'][15 * p + 5] = (p * 7 + seed) % 23
    for c in range(1, 81):
        at = 12 * (c - 1)
        r['clubs12'][at + 2] = (c * 5 + seed) % 11
        r['clubs12'][at + 3] = (c * 3 + seed) % 9
        r['clubs12'][at + 6] = (c * 7 + seed) % 8
        r['clubs12'][at + 7] = (c * 11 + seed) % 10
        r['clubs12'][at + 8:at + 12] = struct.pack('<HH', (c * 13 + seed) % 60, (c * 17 + seed) % 55)
    r['state'][0] = week
    for d in range(5):
        for row in range(1, 5):
            r['state'][0x2F + 4 * d + row] = 0 if (d + row + seed) % 7 == 0 else r['tableorder'][16 * d + (row * seed) % 16]
            r['state'][0x43 + 4 * d + row] = row + d + seed % 9
    return r


def main():
    args = argparse.ArgumentParser()
    args.add_argument('--arch', type=Path, required=True)
    args.add_argument('--dump', type=Path, required=True)
    args.add_argument('record', type=Path)
    args.add_argument('--pages', type=Path, help='also keep the screens, outside git')
    args = args.parse_args()
    assert not args.record.exists(), 'a record is never overwritten'
    spec = importlib.util.spec_from_file_location('t684', args.arch / 'runs/T684/oracle.py')
    oracle = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(oracle)
    machine = oracle.Machine()
    names = ('players8', 'players15', 'clubs62', 'clubs12', 'clubs46', 'initials', 'names', 'offsets', 'clubnames', 'state',
             'tableorder', 'divisions', 'humans', 'year')
    dump = {name: (args.dump / name).read_bytes() for name in names}
    base = bytearray(oracle.LISTING.data_bytes(0, 0x10000))
    for at, seg in list(oracle.REGIONS.values()) + list(REGIONS.values()):
        base[at:at + 4] = bytes((0, 0, seg & 255, seg >> 8))
    # [confirmed: F625] what the start sets for the row 25's messages
    for at, value in ((0xE0DC, 80), (0xDE82, 0x781), (0xF872, 25)):
        base[at:at + 2] = struct.pack('<H', value)
    base[0xDE1E:0xDE22] = struct.pack('<HH', 0, oracle.REGIONS['screen'][1])
    rows = []
    cases = [('locked', 3, 8, 0)] + [(f'division {d}', seed, 20, d) for seed in (3, 8) for d in range(1, 6)]
    for name, seed, week, division in cases:
        regions = season(dump, seed, week)
        ds = bytearray(base)
        ds[0xD7D6:0xD7D6 + len(regions['tableorder'])] = regions['tableorder']
        ds[0xDCE6:0xDCE6 + 112] = regions['divisions'][:112]
        ds[0xDCBA:0xDCBA + len(regions['humans'])] = regions['humans']
        ds[0xDCDA:0xDCDA + len(regions['year'])] = regions['year']
        given = {n: bytes(oracle.SIZE) for n in oracle.REGIONS}
        patches = [(seg * 16, bytes(regions[n])) for n, (_, seg) in REGIONS.items()]
        keys = []
        if division:
            # the page opens on the manager's club's division; `Return` steps to the next one
            club = regions['humans'][regions['state'][4] - 1]
            start = 1 + regions['clubs62'][62 * (club - 1) + 0x37]
            keys = [RETURN] * ((division - start) % 5)
        done = machine.run('01EF:1D7A', [], bytes(ds), given, keys, patches=patches)
        shots = done['shots']
        if len(shots) != len(keys) + 1:
            sys.exit(f'{name}: {len(shots)} key reads')
        screen = shots[-1]['screen']
        if args.pages:
            (args.pages / f'{name.replace(" ", "-")}-{seed}.bin').write_bytes(screen)
        rows.append({'case': name, 'seed': seed, 'week': week, 'division': division,
                     'screen': hashlib.sha256(screen).hexdigest()[:16]})
    commit = subprocess.check_output(['git', '-C', str(args.arch), 'rev-parse', 'HEAD'], text=True).strip()
    head = {'schema': 'onenil/t200-statistics/1', 'archaeology': commit}
    lines = ',\n'.join(json.dumps(row, separators=(',', ':')) for row in rows)
    args.record.write_text(json.dumps(head, separators=(',', ':'))[:-1] + ',"cases":[\n' + lines + '\n]}\n')
    print(f'{len(rows)} cases')


if __name__ == '__main__':
    main()
