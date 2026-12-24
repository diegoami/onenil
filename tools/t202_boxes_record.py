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
    base[PAGE] = 0  # the panel on the details, as a screen before this one leaves it
    # [confirmed: F625] what the start sets for the row 25's messages (`24BC:1A25`, `1A31`)
    for at, value in ((0xE0DC, 80), (0xDE82, 0x781), (0xF872, 25)):
        base[at:at + 2] = struct.pack('<H', value)
    base[0xDE1E:0xDE22] = struct.pack('<HH', 0, oracle.REGIONS['screen'][1])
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
    def stand(routine, words, regions, keys, near=False, frame=()):
        """The screen as it stands when the key after `keys` is asked for."""
        patches = [(seg * 16, bytes(regions[name])) for name, (_, seg) in REGIONS.items()]
        patches.append((BACK[1] * 16, bytes(4000)))
        done = machine.call(routine, words, bytes(base), blank, keys, near=near, frame=frame, patches=patches)
        if len(done['shots']) != len(keys) + 1:
            sys.exit(f'{routine} with {keys}: {len(done["shots"])} key reads')
        return bytes(machine.uc.mem_read(oracle.REGIONS['screen'][1] * 16, 4000))

    def number(screen, row):
        """The digits printed from column 59 of a row."""
        text = ''.join(chr(screen[160 * (row - 1) + 2 * c]) for c in range(58, 80))
        return int(text.split()[0]) if text.split() and text.split()[0].isdigit() else 0

    def terms(screen):
        """The contract's fields as the screen shows them: the length and yes or no are the cells lit in 70h."""
        def lit(row):
            return ''.join(chr(screen[160 * (row - 1) + 2 * c]) for c in range(56, 80) if screen[160 * (row - 1) + 2 * c + 1] == 0x70)
        return {'length': int(lit(7)[0]), 'offered': number(screen, 10), 'clause': lit(13).startswith('y'),
                'fee': number(screen, 16)}

    def add(box, player, patch, screen, **more):
        if args.pages:
            for view in (0, 1):
                (args.pages / f'{box.replace(" ", "-")}-{player}-{view}.bin').write_bytes(screen)
        rows.append({'box': box, 'player': player, 'patch': patch, **more,
                     'screens': [hashlib.sha256(screen).hexdigest()[:16]] * 2})

    # `3B6B` with the wage at its highest (End), then Return: signed (F648 section 2)
    END, HOME, RETURN = 10, 9, 2
    for player in (squad[0], squad[4], squad[9]):
        regions = {name: bytearray(data) for name, data in dump.items()}
        patch = [['players8', 8 * player + 1, 17], ['players15', 15 * player + 0x0C, 0]]
        for name, at, value in patch:
            regions[name][at] = value
        screen = stand('06E8:3B6B', [player], regions, [END, RETURN])
        # what the signing changed of the player before the words were drawn
        for name, width in (('players8', 8), ('players15', 15)):
            now = bytes(machine.uc.mem_read(REGIONS[name][1] * 16 + width * player, width))
            patch = patch + [[name, width * player + k, now[k]] for k in range(width) if now[k] != regions[name][width * player + k]]
        add('signed', player, patch, screen, wage=255)
    # `0AB9:C0A3(player, 0)` (F624 section 1): the fifth field confirmed, its message, and the end screen
    for player in (squad[0], squad[4], squad[9]):
        regions = {name: bytearray(data) for name, data in dump.items()}
        patch = [['players8', 8 * player + 1, 25]]
        for name, at, value in patch:
            regions[name][at] = value
        words = [player, 0, 0]

        def said(keys):
            screen = stand('0AB9:C0A3', words, regions, keys)
            return screen, screen[160 * 24:160 * 25:2].decode('cp437').strip()

        def verdict(box, keys):
            screen, row = said(keys)
            add(box, player, patch, screen, **terms(screen))
            return row

        def ending(box, keys):
            # a key takes the message away; with rounds left the screen is confirmed again (five times Return)
            for _ in range(5):
                screen, row = said(keys + [RETURN])
                if row == 'press any key':
                    return add(box, player, patch, screen, **terms(screen))
                keys = keys + [RETURN] + [RETURN] * 5
            sys.exit(f'player {player}: no end screen')

        # the screen as it opens and with each further field in hand
        for field in (1, 2, 3, 4, 5):
            screen, _ = said([RETURN] * (field - 1))
            add(f'field {field}', player, patch, screen, **terms(screen))

        # the wage at 1: refused as too little; at 255: the chairman
        low = [RETURN, HOME, RETURN, RETURN, RETURN, RETURN]
        row = verdict('refused', low)
        assert row.startswith('REJECTED'), row
        ending('refused end', low)
        row = verdict('chairman', [RETURN, END, RETURN, RETURN, RETURN, RETURN])
        # the wage raised step by step until it is taken
        for up in range(0, 60, 3):
            keys = [RETURN] + [5] * up + [RETURN] * 4
            if said(keys)[1].startswith('CONTRACT'):
                verdict('accepted', keys)
                ending('accepted end', keys)
                break
        else:
            sys.exit(f'player {player}: no offer is accepted')
        regions = {name: bytearray(data) for name, data in dump.items()}
        patch = [['players8', 8 * player + 1, 17]]
        regions['players8'][8 * player + 1] = 17
        add('under 18', player, patch, stand('0AB9:C0A3', [player, 0, 0], regions, []))
    # the week 58 question (`232A:06E5` with the string at `01EF:4CB6`, F645 section 1): the row 25 alone
    add('save', 0, [], stand('232A:06E5', [0x01EF, 0x4CB6], dump, []))
    commit = subprocess.check_output(['git', '-C', str(args.arch), 'rev-parse', 'HEAD'], text=True).strip()
    head = {'schema': 'onenil/t202-boxes/1', 'archaeology': commit}
    lines = ',\n'.join(json.dumps(row, separators=(',', ':')) for row in rows)
    args.record.write_text(json.dumps(head, separators=(',', ':'))[:-1] + ',"cases":[\n' + lines + '\n]}\n')
    print(f'{len(rows)} cases')


if __name__ == '__main__':
    main()
