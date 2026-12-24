"""[designed: T202] The player's panel as the original draws it, on the shipped save and on declared changes of it.

`0AB9:95B3` (the details `8D6F` or the skills `1B55:478C`) runs whole as machine code from archaeology's committed
listings (its T629 harness, nothing stubbed), on the regions of the player's own save and league file, which
`desktop/faithful/tests/t202_panel.rs` dumps (`ONENIL_T202_DUMP=<dir>`). The record holds each case's patches and the
digest of the cells of the columns 1 to 54, rows 1 to 24 (code and attribute), and of the whole screen of one player
(`0AB9:C4CD`) with the bar on a declared item, and of the youth hire's two boxes: no original byte.

    python3 tools/t202_panel_record.py --arch <archaeology checkout> --dump <dir> records/T202/panel-r0001.json
"""
import argparse
import hashlib
import importlib.util
import json
import random
import subprocess
import sys
from pathlib import Path

sys.dont_write_bytecode = True
# the regions of the dump, the data segment's cell pointing at each, and a free segment for it
REGIONS = {'players8': (0xD7BA, 0xA000), 'players15': (0xD7BE, 0xA800), 'clubs62': (0xD7C2, 0xB800),
           'initials': (0xD7AA, 0xBC00), 'countries': (0xD7AE, 0xBD00), 'names': (0xD7A2, 0xBE00),
           'offsets': (0xD7A6, 0xCE00), 'clubnames': (0xD7B2, 0xD100)}
HUMANS, BACK, VIEW = 0xDCBA, (0xDD5C, 0x6100), 0x9A2A


def cases(dump):
    """(player, patches): the manager's squad and every 41st player as they are, then each under declared changes."""
    clubs = (dump / 'clubs62').read_bytes()
    club = (dump / 'humans').read_bytes()[0]
    squad = [clubs[62 * (club - 1) + 2 * k] + 256 * clubs[62 * (club - 1) + 2 * k + 1] for k in range(20)]
    players = [p for p in squad if p] + list(range(1, 3921, 41))
    out = [(0, [])] + [(p, []) for p in players]
    rng = random.Random(202)
    for p in players:
        for _ in range(2):
            p8, p15 = 8 * p, 15 * p
            patch = [('players8', p8, rng.choice([0, club, rng.randrange(1, 177)])),
                     ('players8', p8 + 1, rng.choice([16, 17, 18, 20, 21, rng.randrange(16, 38)])),
                     ('players8', p8 + 6, rng.choice([0, 1, 2, rng.randrange(14)])),
                     ('players8', p8 + 7, rng.choice([0, rng.randrange(14)])),
                     ('players15', p15 + 6, rng.randrange(0, 34)), ('players15', p15 + 7, rng.randrange(1, 33)),
                     ('players15', p15 + 8, rng.choice([0, rng.randrange(1, 33)])),
                     ('players15', p15 + 0xA, rng.randrange(256)), ('players15', p15 + 0xB, rng.randrange(256)),
                     ('players15', p15 + 0xC, rng.randrange(0, 200)), ('players15', p15 + 0xD, rng.randrange(4)),
                     ('players15', p15 + 0xE, rng.randrange(0, 20))]
            patch += [('players15', p15 + k, rng.randrange(256)) for k in (0, 2, 4, 5, 9)]
            patch += [('players15', p15 + k, rng.randrange(3)) for k in (1, 3)]
            out.append((p, patch))
    return out


def main():
    args = argparse.ArgumentParser()
    args.add_argument('--arch', type=Path, required=True)
    args.add_argument('--dump', type=Path, required=True)
    args.add_argument('record', type=Path)
    args = args.parse_args()
    spec = importlib.util.spec_from_file_location('t629', args.arch / 'runs/T629/oracle.py')
    oracle = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(oracle)
    machine = oracle.Machine()
    base = bytearray(oracle.LISTING.data_bytes(0, 0x10000))
    for _, (at, seg) in oracle.REGIONS.items():
        base[at:at + 4] = bytes((0, 0, seg & 255, seg >> 8))
    for at, seg in list(REGIONS.values()) + [BACK]:
        base[at:at + 4] = bytes((0, 0, seg & 255, seg >> 8))
    dump = {name: (args.dump / name).read_bytes() for name in REGIONS}
    base[HUMANS:HUMANS + 2] = (args.dump / 'humans').read_bytes()
    blank = {name: bytes(oracle.SIZE) for name in oracle.REGIONS}
    rows = []
    for player, patch in cases(args.dump):
        regions = {name: bytearray(data) for name, data in dump.items()}
        for name, at, value in patch:
            regions[name][at] = value
        digests = []
        for view in (0, 1):
            ds = bytearray(base)
            ds[VIEW] = view
            patches = [(seg * 16, bytes(regions[name])) for name, (_, seg) in REGIONS.items()]
            patches.append((BACK[1] * 16, bytes(4000)))
            # `run` writes the harness's own regions after the patches: ours stand above them
            done = machine.run('0AB9:95B3', [player], bytes(ds), blank, [], patches=patches)
            if not done['returned']:
                sys.exit(f'player {player} view {view}: the routine did not return')
            screen = bytes(machine.uc.mem_read(BACK[1] * 16, 4000))
            cells = b''.join(screen[160 * r:160 * r + 108] for r in range(24))
            digests.append(hashlib.sha256(cells).hexdigest()[:16])
        # the screen of one player (`0AB9:C4CD`, called `push cs; call`: a far frame), at its first key read, the bar on the item the case gives
        item = 1 + len(rows) % 8
        ds = bytearray(base)
        ds[0x0CD4] = item
        patches = [(seg * 16, bytes(regions[name])) for name, (_, seg) in REGIONS.items()]
        patches += [(BACK[1] * 16, bytes(4000)), (0x5D00 * 16, bytes(4000))]
        done = machine.run('0AB9:C4CD', [player], bytes(ds), blank, [], patches=patches)
        if not done['shots']:
            sys.exit(f'player {player}: the screen read no key')
        screen = done['shots'][0]['screen']
        digests.append(hashlib.sha256(screen[:4000]).hexdigest()[:16])
        rows.append({'player': player, 'patch': patch, 'details': digests[0], 'skills': digests[1],
                     'item': item, 'screen': digests[2]})
    # the youth hire's boxes: the positions (`1B55:5A60`, its check of the squad off) at each cursor, and the trial's
    # length (`0AB9:95D1`, near) beside the panel of a player at each of its four
    DOWN = 6
    boxes = []
    ds = bytearray(base)
    ds[0x12E0] = 1
    patches = [(seg * 16, bytes(regions_of[name])) for name, (_, seg) in REGIONS.items() for regions_of in [dump]]
    patches += [(BACK[1] * 16, bytes(4000)), (0x5D00 * 16, bytes(4000))]
    done = machine.run('1B55:5A60', [0], bytes(ds), blank, [DOWN] * 13, patches=patches)
    for item, shot in enumerate(done['shots'][:14], 1):
        boxes.append({'box': 'positions', 'item': item, 'screen': hashlib.sha256(shot['screen'][:4000]).hexdigest()[:16]})
    player = rows[1]['player']
    ds = bytearray(base)
    ds[0x0BE8], ds[0x9A2A] = 1, 0
    ds[0xD684:0xD686] = player.to_bytes(2, 'little')
    done = machine.run('0AB9:95D1', [], bytes(ds), blank, [DOWN] * 3, patches=patches, near=True)
    for item, shot in enumerate(done['shots'][:4], 1):
        boxes.append({'box': 'length', 'item': item, 'player': player,
                      'screen': hashlib.sha256(shot['screen'][:4000]).hexdigest()[:16]})
    if len(boxes) != 18:
        sys.exit(f'{len(boxes)} boxes captured, not 18')
    commit = subprocess.check_output(['git', '-C', str(args.arch), 'rev-parse', 'HEAD'], text=True).strip()
    head = {'schema': 'onenil/t202-panel/1', 'archaeology': commit, 'seed': 202}
    lines = ',\n'.join(json.dumps(row, separators=(',', ':')) for row in rows)
    drawn = ',\n'.join(json.dumps(box, separators=(',', ':')) for box in boxes)
    args.record.write_text(json.dumps(head, separators=(',', ':'))[:-1] + ',"cases":[\n' + lines
                           + '\n],"boxes":[\n' + drawn + '\n]}\n')
    print(f'{len(rows)} cases')


if __name__ == '__main__':
    main()
