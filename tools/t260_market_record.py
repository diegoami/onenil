"""[designed: T260] The transfer market's messages as the original draws them, on the shipped save with declared changes.

`01EF:0EA4` runs whole as machine code from archaeology's committed listings (its T629 harness, nothing stubbed), the bid
(`0D49`) from it, on the regions of the player's own files (`ONENIL_T202_DUMP=<dir>`,
`desktop/faithful/tests/t202_panel.rs`). The record holds the changes, the keys and the digest of the whole screen at each
key read: no original byte. The contract screen is not reached.

The changes (and the same in `t260_market.rs`): `unwilling` every computer club's squad count 0; `full` the manager's two
lists with no free place; `enough` nineteen places of the manager's own list taken; `young` the player under the bar 17; `poor` the manager's
funds far below nothing.

    python3 tools/t260_market_record.py --arch <archaeology checkout> --dump <dir> --work <dir> records/T260/market-r0001.json
"""
import argparse
import json
import struct
import subprocess
import sys
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import t260_teams_record as teams  # noqa: E402

ESC, RETURN, UP, DOWN, END, SPACE = 1, 2, 5, 6, 10, 32
# a gate's message, closed, and the list left
GATE = [DOWN, RETURN, SPACE, RETURN, SPACE, ESC]
# the bid opened, offered as it stands, then offered with the most; every message closed
BID = [RETURN, RETURN, SPACE, ESC, ESC]
# the offer taken down to nothing before it is made
LOW = [RETURN] + [END] * 40 + [RETURN, SPACE, ESC, ESC]


def changed(dump, into, name, player):
    into.mkdir(exist_ok=True)
    for path in dump.iterdir():
        (into / path.name).write_bytes(path.read_bytes())
    own = (dump / 'humans').read_bytes()[0]
    clubs = bytearray((dump / 'clubs62').read_bytes())
    state = bytearray((dump / 'state').read_bytes())
    ages = bytearray((dump / 'players8').read_bytes())
    base = 62 * (own - 1)
    first = clubs[base:base + 2]
    if name == 'unwilling':
        for club in range(1, 177):
            if club != own:
                clubs[62 * (club - 1) + 0x32] = 0
    if name == 'full':
        for k in range(20):
            if clubs[base + 2 * k:base + 2 * k + 2] == b'\0\0':
                clubs[base + 2 * k:base + 2 * k + 2] = first
            state[0x28 + 0x30 + 2 * k:0x28 + 0x30 + 2 * k + 2] = first
    if name == 'enough':
        for k in range(19):
            state[0x28 + 0x30 + 2 * k:0x28 + 0x30 + 2 * k + 2] = first
    money = bytearray((dump / 'money').read_bytes())
    if name == 'poor':
        money[0x52:0x56] = struct.pack('<i', -5_000_000)
    if name == 'young':
        ages[8 * player + 1] = 17
    for file, data in (('clubs62', clubs), ('state', state), ('players8', ages), ('money', money)):
        (into / file).write_bytes(data)
    return into


def main():
    args = argparse.ArgumentParser()
    args.add_argument('--arch', type=Path, required=True)
    args.add_argument('--dump', type=Path, required=True)
    args.add_argument('--work', type=Path, required=True, help='a directory for the changed dumps')
    args.add_argument('record', type=Path)
    args.add_argument('--show', action='store_true')
    args = args.parse_args()
    teams.MORE['clubs58'] = (0xD7CE, 0xEA00)
    machine, base, blank, patches = teams.setup(args.arch, args.dump)
    done = machine.run('01EF:0EA4', [], base, blank, [ESC], patches=patches, max_steps=400_000_000)
    player = int.from_bytes(done['ds'][0xD1DC:0xD1DE], 'little')
    visits = {}
    for name, keys in (('shipped', BID), ('unwilling', GATE), ('full', GATE), ('enough', GATE), ('young', BID), ('poor', BID), ('low', LOW)):
        machine, base, blank, patches = teams.setup(args.arch, changed(args.dump, args.work / name, name, player))
        # the generator takes up where the save left it (`[DS:DE84]`): the contract's length is drawn
        seed = (args.dump / 'seed').read_bytes()
        blank = dict(blank, seed=seed + blank['seed'][len(seed):])
        done = machine.run('01EF:0EA4', [], base, blank, keys, patches=patches, max_steps=800_000_000)
        shots = done['shots']
        visits[name] = {'keys': keys[:len(shots)], 'returned': done['returned'],
                        'screens': [teams.digest(s['screen']) for s in shots]}
        print(name, len(keys), 'keys', len(shots), 'reads, returned', done['returned'])
        if args.show:
            for i, shot in enumerate(shots):
                row = shot['screen'][160 * 24:160 * 25:2]
                print(' ', i, bytes(c or 32 for c in row).decode('cp437'))
    commit = subprocess.check_output(['git', '-C', str(args.arch), 'rev-parse', 'HEAD'], text=True).strip()
    lines = ',\n'.join(f'{json.dumps(n)}:{json.dumps(v, separators=(",", ":"))}' for n, v in visits.items())
    args.record.write_text('{"schema":"onenil/t260-market/1","archaeology":"%s","player":%d,"visits":{\n%s\n}}\n'
                           % (commit, player, lines))


if __name__ == '__main__':
    main()
