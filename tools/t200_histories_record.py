"""[designed: T200] The player history list and the team histories as the original draws them, on the shipped save's
clubs and players.

`0006:0F7B` runs whole as machine code from archaeology's committed listings (its T684 harness, nothing stubbed) on the
regions that `desktop/faithful/tests/t200_histories.rs` dumps (`ONENIL_T200_DUMP=<dir>`), under a made-up transfer log,
club records and squads both sides build from the same formulas. The record holds each case's inputs and the digest of
the whole screen: no original byte.

    python3 tools/t200_histories_record.py --arch <archaeology checkout> --dump <dir> records/T200/histories-r0001.json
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
RETURN, UP, DOWN, LEFT, RIGHT, HOME, END, PGUP, PGDN = 2, 5, 6, 7, 8, 9, 10, 11, 12
# [designed] the whole save's regions are longer than the harness's made-up ones: they stand high in memory, above it
REGIONS = {'players8': (0xD7BA, 0xA000), 'players15': (0xD7BE, 0xA800), 'clubs62': (0xD7C2, 0xB800),
           'initials': (0xD7AA, 0xBC00), 'names': (0xD7A2, 0xBE00), 'offsets': (0xD7A6, 0xCE00),
           'clubnames': (0xD7B2, 0xD100), 'state': (0xD7D2, 0xD300), 'clubs46': (0xDCC0, 0xD700),
           'log': (0xDCE2, 0xD900), 'countries': (0xD7B6, 0xDE00)}


def season(dump, seed, entries, club, foreign=False):
    """The made-up log, records and squads. The Rust test builds the same."""
    r = {name: bytearray(data) for name, data in dump.items()}
    if foreign:
        # a foreign club at the eightieth place: the page sorts the rest by country as it opens
        order = r['tableorder']
        j = next(j for j in range(80, 176) if r['countries'][order[j] - 1] != r['home'][0])
        order[79], order[j] = order[j], order[79]
    slot = min(max(r['state'][4], 1), 2)
    if not club:
        r['humans'][slot - 1] = 0
    base = 9018 * (slot - 1)
    r['log'][base + 18:base + 18 * 501] = bytes(18 * 500)
    for i in range(1, entries + 1):
        n = i + seed
        age = 14 if i % 13 == 5 else 17 + n % 18
        position = 0 if n % 5 == 0 else 1 + n % 13
        fee = 0 if n % 11 == 10 else 25000 * (1 + n * n % 90)
        r['log'][base + 18 * i:base + 18 * i + 18] = struct.pack(
            '<BHBBBBIHHHB', ord('A') + n % 26, 1 + 7 * n % 1000, n % 2, 1 + (13 * n + 2) % 80, age, position, fee,
            3 * n % 200, n % 40, 1 + i // 20, 1 + n % 50)
    for c in range(1, 81):
        rec = bytearray(46)
        for k in range(0x14):
            rec[k] = (c * (k + 3) + seed) % 90
        for start, skip, step in ((0x14, 3, 7), (0x18, 4, 11)):
            if (c + seed) % skip != 0:
                rec[start] = 1 + (c * step) % 80
                rec[start + 1] = c % 5
                rec[start + 2] = (c * 5 + seed + start) % 256
        for k, start in enumerate((0x1C, 0x22, 0x28)):
            if (c + k + seed) % 2 == 0:
                rec[start:start + 6] = struct.pack('<HHBB', c * 3 + k, (c * (k + 1)) % 25, ord('A') + c % 26, (c + k) % 14)
        r['clubs46'][46 * (c - 1):46 * c] = rec
    for p in range(1, 3921):
        r['players15'][15 * p:15 * p + 4] = struct.pack('<HH', (p * 3 + seed) % 300, (p * 11 + seed) % 200)
        r['players15'][15 * p + 5] = (p + seed) % 30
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
    names = ('players8', 'players15', 'clubs62', 'clubs46', 'initials', 'names', 'offsets', 'clubnames', 'state', 'log',
             'tableorder', 'divisions', 'humans', 'year', 'countries', 'home')
    dump = {name: (args.dump / name).read_bytes() for name in names}
    base = bytearray(oracle.LISTING.data_bytes(0, 0x10000))
    for at, seg in list(oracle.REGIONS.values()) + list(REGIONS.values()):
        base[at:at + 4] = bytes((0, 0, seg & 255, seg >> 8))
    base[0xDE1E:0xDE22] = struct.pack('<HH', 0, oracle.REGIONS['screen'][1])
    cases = []
    for seed, entries, keys in [(1, 0, []), (1, 3, [DOWN]), (2, 9, []), (1, 40, []), (1, 40, [DOWN, DOWN]),
                                (1, 40, [DOWN, DOWN, UP, PGDN]), (1, 40, [PGDN, PGDN, PGDN, PGUP]),
                                (2, 40, [END]), (2, 40, [END, HOME])]:
        cases.append(('list', seed, entries, True, keys))
    cases.append(('list no club', 1, 9, False, []))
    for n, keys in enumerate([[RETURN], [RETURN, DOWN, DOWN], [RETURN, UP], [RETURN, PGDN], [RETURN, PGDN, PGUP],
                              [RETURN, RIGHT], [RETURN, RIGHT, RIGHT, RIGHT, RIGHT, RIGHT], [RETURN, LEFT],
                              [RETURN, END, DOWN], [RETURN, HOME, DOWN, DOWN, DOWN], [RETURN, DOWN, RETURN],
                              [RETURN, DOWN, RETURN, DOWN]]):
        for seed in (1, 2):
            cases.append(('team', seed, 9 + n, True, keys))
    cases.append(('team no club', 1, 9, False, [RETURN]))
    cases = [(*c, False) for c in cases]
    cases += [('team foreign', 1, 9, True, [RETURN, END], True), ('team foreign', 2, 9, True, [RETURN, END, PGDN], True)]
    rows = []
    for number, (name, seed, entries, club, keys, foreign) in enumerate(cases):
        regions = season(dump, seed, entries, club, foreign)
        ds = bytearray(base)
        ds[0xD7D6:0xD7D6 + len(regions['tableorder'])] = regions['tableorder']
        ds[0xDCE6:0xDCE6 + 112] = regions['divisions'][:112]
        ds[0xDCBA:0xDCBA + 2] = regions['humans']
        ds[0xDCD8] = regions['home'][0]
        ds[0xDCDA:0xDCDA + 2] = regions['year']
        given = {n: bytes(oracle.SIZE) for n in oracle.REGIONS}
        patches = [(seg * 16, bytes(regions[n])) for n, (_, seg) in REGIONS.items()]
        done = machine.run('0006:0F7B', [], bytes(ds), given, keys, patches=patches, near=True)
        shots = done['shots']
        if len(shots) != len(keys) + 1:
            sys.exit(f'{name} {number}: {len(shots)} key reads')
        screen = shots[-1]['screen']
        label = f'{name.replace(" ", "-")}-{number}'
        if args.pages:
            (args.pages / f'{label}.bin').write_bytes(screen)
        rows.append({'case': label, 'seed': seed, 'entries': entries, 'club': club, 'foreign': foreign, 'keys': keys,
                     'screen': hashlib.sha256(screen).hexdigest()[:16]})
    commit = subprocess.check_output(['git', '-C', str(args.arch), 'rev-parse', 'HEAD'], text=True).strip()
    head = {'schema': 'onenil/t200-histories/1', 'archaeology': commit}
    lines = ',\n'.join(json.dumps(row, separators=(',', ':')) for row in rows)
    args.record.write_text(json.dumps(head, separators=(',', ':'))[:-1] + ',"cases":[\n' + lines + '\n]}\n')
    print(f'{len(rows)} cases')


if __name__ == '__main__':
    main()
