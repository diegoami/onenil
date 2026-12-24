"""[designed: T202] The week's boxes beside the player's panel as the original draws them, on the shipped save.

`06E8:36EA`, `3B6B` and `3123` run whole as machine code from archaeology's committed listings (its T653 harness, nothing
stubbed) up to their first key, on the regions of the player's own save and league file that
`desktop/faithful/tests/t202_panel.rs` dumps (`ONENIL_T202_DUMP=<dir>`), under declared changes of the player where a box
asks for them. The record holds each case's changes, the sum the offer drew and the digest of the whole screen: no
original byte.

    python3 tools/t202_boxes_record.py --arch <archaeology checkout> --dump <dir> records/T202/boxes-r0001.json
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
REGIONS = {'players8': (0xD7BA, 0xA000), 'players15': (0xD7BE, 0xA800), 'clubs62': (0xD7C2, 0xB800),
           'initials': (0xD7AA, 0xBC00), 'countries': (0xD7AE, 0xBD00), 'names': (0xD7A2, 0xBE00),
           'offsets': (0xD7A6, 0xCE00), 'clubnames': (0xD7B2, 0xD100), 'state': (0xD7D2, 0xD300),
           'dcd4': (0xDCD4, 0xD800), 'staffnames': (0xDCCC, 0xD900)}
HUMANS, BACK, PAGE = 0xDCBA, (0xDD5C, 0x6100), 0x9A2A
LIST_AT, INS = 0x3000, 13


def main():
    args = argparse.ArgumentParser()
    args.add_argument('--arch', type=Path, required=True)
    args.add_argument('--dump', type=Path, required=True)
    args.add_argument('record', type=Path)
    args.add_argument('--pages', type=Path, help='also keep the screens, outside git')
    args = args.parse_args()
    assert not args.record.exists(), 'a record is never overwritten'
    spec = importlib.util.spec_from_file_location('t653', args.arch / 'runs/T653/oracle.py')
    oracle = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(oracle)
    machine = oracle.Machine(False)
    base = bytearray(oracle.LISTING.data_bytes(0, 0x10000))
    for _, (at, seg) in oracle.REGIONS.items():
        base[at:at + 4] = bytes((0, 0, seg & 255, seg >> 8))
    for at, seg in list(REGIONS.values()) + [BACK]:
        base[at:at + 4] = bytes((0, 0, seg & 255, seg >> 8))
    dump = {name: (args.dump / name).read_bytes() for name in REGIONS}
    base[HUMANS:HUMANS + 2] = (args.dump / 'humans').read_bytes()
    blank = {name: bytes(oracle.SIZE) for name in oracle.REGIONS}
    club = dump['clubs62']
    held = base[HUMANS]
    record = 62 * (held - 1)
    squad = [int.from_bytes(club[record + 2 * k:record + 2 * k + 2], 'little') for k in range(20)]
    squad = [p for p in squad if p]
    buyer = 1 if held != 1 else 2
    rows = []
    for player in (squad[0], squad[4], squad[9]):
        age = dump['players8'][8 * player + 1]
        cases = [('offer', {}), ('offer, free', {}), ('youth', {}), ('keep', {}), ('ten weeks', {}), ('retiring', {}),
                 ('retired', {})]
        for box, _ in cases:
            regions = {name: bytearray(data) for name, data in dump.items()}
            patch = []

            def change(name, at, value):
                regions[name][at] = value
                patch.append([name, at, value])
            words, frame, near = [player], [], False
            if box.startswith('offer'):
                change('players15', 15 * player + 0x0C, 0 if box == 'offer, free' else 20)
                routine, words, frame, near = '06E8:36EA', [player, oracle.CALLER_FRAME], [(6, buyer)], True
            elif box == 'ten weeks':
                # `01EF:00E4`-`00FC`: the two stored screens of the notice, then the player
                routine = '06E8:3082'
                words = [oracle.DS_SEG, 0x44E4, oracle.DS_SEG, 0x222E, player]
            elif box == 'youth':
                change('players8', 8 * player + 1, 17)
                change('players15', 15 * player + 0x0C, 0)
                routine = '06E8:3B6B'
            else:
                # the routine adds one to the age first: `limit` is byte 2 of the player's row
                after = age + 1
                if box == 'keep':
                    change('players8', 8 * player + 2, after)
                    change('players15', 15 * player + 0x0D, 1)
                elif box == 'retiring':
                    change('players8', 8 * player + 2, after - 5)
                else:
                    change('players8', 8 * player + 2, after - 6)
                # the list `3123` walks: one word, in the free part of the game record's segment
                regions['state'] = bytearray(regions['state']).ljust(LIST_AT + 40, b'\0')
                regions['state'][LIST_AT:LIST_AT + 2] = struct.pack('<H', player)
                routine, near = '06E8:3123', True
                words, frame = [REGIONS['state'][1], LIST_AT, oracle.CALLER_FRAME], [(4, 1 << 8)]
            ds = bytearray(base)
            ds[PAGE] = 0
            patches = [(seg * 16, bytes(regions[name])) for name, (_, seg) in REGIONS.items()]
            patches.append((BACK[1] * 16, bytes(4000)))
            done = machine.call(routine, words, bytes(ds), blank, [INS], near=near, frame=frame, patches=patches)
            shots = done['shots']
            if len(shots) != 2:
                sys.exit(f'{box} for player {player}: {len(shots)} key reads')
            screen = machine.uc.mem_read
            # the two pages, as they stood at the two keys
            pages = []
            for keys in ([], [INS]):
                again = machine.call(routine, words, bytes(ds), blank, keys, near=near, frame=frame, patches=patches)
                pages.append(bytes(screen(oracle.REGIONS['screen'][1] * 16, 4000)))
            # what the routine itself changed of the player before it drew (`3123` adds a year, and more)
            for name, width in (('players8', 8), ('players15', 15)):
                base_at = REGIONS[name][1] * 16
                now = screen(base_at + width * player, width)
                for k in range(width):
                    if now[k] != regions[name][width * player + k]:
                        patch.append([name, width * player + k, now[k]])
            if args.pages:
                for view, page in enumerate(pages):
                    (args.pages / f'{box.replace(", ", "-")}-{player}-{view}.bin').write_bytes(page)
            row = {'box': box, 'player': player, 'patch': patch,
                   'screens': [hashlib.sha256(p).hexdigest()[:16] for p in pages]}
            if box.startswith('offer'):
                # the digits of the sum: every second cell from column 76, in attribute 70h
                drawn = ''.join(chr(pages[0][160 * 11 + 2 * c]) for c in range(55, 80) if pages[0][160 * 11 + 2 * c + 1] == 0x70)
                row['buyer'] = buyer
                row['amount'] = int(''.join(ch for ch in drawn if ch.isdigit()))
            rows.append(row)
    # the job offer (`01EF:3A21`, near, the manager and the caller's frame): the offered club is the game record's byte
    for offered in (1, 12, 40, 100, 150):
        regions = {name: bytearray(data) for name, data in dump.items()}
        regions['state'][0x19] = offered
        patches = [(seg * 16, bytes(regions[name])) for name, (_, seg) in REGIONS.items()]
        patches.append((BACK[1] * 16, bytes(4000)))
        words = [1, oracle.CALLER_FRAME]
        done = machine.call('01EF:3A21', words, bytes(base), blank, [], near=True, patches=patches)
        if len(done['shots']) != 1:
            sys.exit(f'the job offer of club {offered}: {len(done["shots"])} key reads')
        screen = bytes(machine.uc.mem_read(oracle.REGIONS['screen'][1] * 16, 4000))
        if args.pages:
            for view in (0, 1):
                (args.pages / f'job-{offered}-{view}.bin').write_bytes(screen)
        rows.append({'box': 'job', 'player': offered, 'patch': [['state', 0x19, offered]],
                     'screens': [hashlib.sha256(screen).hexdigest()[:16]] * 2})
    # the managers of the month (`1B55:7090`, near, no argument): the clubs and staff words `7164` leaves in the game record
    held_club = base[HUMANS]
    for clubs, staff in (((1, 20, held_club, 100, 150), (1, 2, 3, 40, 200)), ((60, 61, 0, 99, held_club), (5, 0, 7, 8, 9))):
        regions = {name: bytearray(data) for name, data in dump.items()}
        state = regions['state']
        patch = []
        for k, (shown, person) in enumerate(zip(clubs, staff)):
            for at, value in ((0x21 + k, shown), (0x26 + 2 * k, person & 255), (0x27 + 2 * k, person >> 8)):
                state[at] = value
                patch.append(['state', at, value])
        ds = bytearray(base)
        # the seven division names stand in the data segment, read there from the league file
        ds[0xDCE6:0xDCE6 + 112] = (args.dump / 'divisions').read_bytes()[:112]
        patches = [(seg * 16, bytes(regions[name])) for name, (_, seg) in REGIONS.items()]
        patches.append((BACK[1] * 16, bytes(4000)))
        done = machine.call('1B55:7090', [], bytes(ds), blank, [], near=True, patches=patches)
        if len(done['shots']) != 1:
            sys.exit(f'the month: {len(done["shots"])} key reads')
        screen = bytes(machine.uc.mem_read(oracle.REGIONS['screen'][1] * 16, 4000))
        if args.pages:
            for view in (0, 1):
                (args.pages / f'month-{clubs[0]}-{view}.bin').write_bytes(screen)
        rows.append({'box': 'month', 'player': clubs[0], 'patch': patch,
                     'screens': [hashlib.sha256(screen).hexdigest()[:16]] * 2})
    commit = subprocess.check_output(['git', '-C', str(args.arch), 'rev-parse', 'HEAD'], text=True).strip()
    head = {'schema': 'onenil/t202-boxes/1', 'archaeology': commit}
    lines = ',\n'.join(json.dumps(row, separators=(',', ':')) for row in rows)
    args.record.write_text(json.dumps(head, separators=(',', ':'))[:-1] + ',"cases":[\n' + lines + '\n]}\n')
    print(f'{len(rows)} cases')


if __name__ == '__main__':
    main()
