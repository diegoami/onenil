"""[designed: T260] The contract's pages as the original draws them, from the Players screen and from the market's bid.

`0AB9:CBF0` and `01EF:0EA4` run whole as machine code from archaeology's committed listings (its T629 harness, nothing
stubbed) on the regions of the player's own files (`ONENIL_T202_DUMP=<dir>`, `desktop/faithful/tests/t202_panel.rs`). The
record holds the keys and the digest of the whole screen at each key read: no original byte.

The changes (and the same in `t260_contract.rs`): `young` every player of the manager's club is 17 (the Players screen) or
the market's first player is (the bid).

    python3 tools/t260_contract_record.py --arch <archaeology checkout> --dump <dir> --work <dir> records/T260/contract-r0001.json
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

ESC, NEXT, FIVE, SIX, LEFT, RIGHT, HOME, END, PAGE, SPACE, N = 1, 2, 5, 6, 7, 8, 9, 10, 13, 32, ord('n')
OUT = [ESC] * 9
# the contract's five fields forth and back; each value changed; the offer accepted; refused for the money
STEPS = [NEXT] * 4 + [ESC] * 4
CHANGE = [SIX, NEXT, FIVE, FIVE, SIX, NEXT, SIX, NEXT, SIX, NEXT, FIVE, PAGE, PAGE, HOME, END]
# the fifth field offers; a key closes the message and another the end screen
ACCEPT = [NEXT] * 7
POOR = [NEXT, HOME, NEXT, NEXT, END, NEXT, NEXT, SPACE, SPACE]
SQUAD = {'steps': [N] + STEPS + OUT, 'change': [N] + CHANGE + OUT, 'accept': [N] + ACCEPT + OUT,
         'refused': [N] + POOR + OUT}
BID = [NEXT, NEXT]
MARKET = {'steps': BID + STEPS + OUT, 'change': BID + CHANGE + OUT, 'accept': BID + ACCEPT + OUT,
          'refused': BID + POOR + OUT}


def changed(dump, into, players):
    into.mkdir(parents=True, exist_ok=True)
    for path in dump.iterdir():
        (into / path.name).write_bytes(path.read_bytes())
    ages = bytearray((dump / 'players8').read_bytes())
    for player in players:
        ages[8 * player + 1] = 17
    (into / 'players8').write_bytes(ages)
    return into


def main():
    args = argparse.ArgumentParser()
    args.add_argument('--arch', type=Path, required=True)
    args.add_argument('--dump', type=Path, required=True)
    args.add_argument('--work', type=Path, required=True, help='a directory for the changed dumps')
    args.add_argument('--show', action='store_true')
    args.add_argument('record', type=Path)
    args = args.parse_args()
    teams.MORE['clubs58'] = (0xD7CE, 0xEA00)
    machine, base, blank, patches = teams.setup(args.arch, args.dump)
    done = machine.run('01EF:0EA4', [], base, blank, [ESC], patches=patches, max_steps=400_000_000)
    target = int.from_bytes(done['ds'][0xD1DC:0xD1DE], 'little')
    own = (args.dump / 'humans').read_bytes()[0]
    squad = [p for p in struct.unpack_from('<20H', (args.dump / 'clubs62').read_bytes(), 62 * (own - 1)) if p]
    groups = [('squad', '0AB9:CBF0', [1], SQUAD, args.dump),
              ('market', '01EF:0EA4', [], MARKET, args.dump),
              ('squad', '0AB9:CBF0', [1], {'young': [N, SPACE, ESC]}, changed(args.dump, args.work / 'squad', squad)),
              ('market', '01EF:0EA4', [], {'young': BID + ACCEPT + OUT}, changed(args.dump, args.work / 'market', [target]))]
    visits = {}
    for group, routine, words, lists, dump in groups:
        for name, keys in lists.items():
            machine, base, blank, patches = teams.setup(args.arch, dump)
            # the generator takes up where the save left it (`[DS:DE84]`), as the window's does: the contract's length is drawn
            seed = (dump / 'seed').read_bytes()
            blank = dict(blank, seed=seed + blank['seed'][len(seed):])
            done = machine.run(routine, words, base, blank, keys, patches=patches, max_steps=800_000_000)
            shots = done['shots']
            visits[f'{group}-{name}'] = {'keys': keys[:len(shots)], 'returned': done['returned'],
                                         'screens': [teams.digest(s['screen']) for s in shots]}
            print(group, name, len(keys), 'keys', len(shots), 'reads, returned', done['returned'])
            if args.show:
                for i, shot in enumerate(shots):
                    row = shot['screen'][160 * 24:160 * 25:2]
                    print(' ', i, keys[i] if i < len(keys) else '-', bytes(c or 32 for c in row).decode('cp437'))
    commit = subprocess.check_output(['git', '-C', str(args.arch), 'rev-parse', 'HEAD'], text=True).strip()
    lines = ',\n'.join(f'{json.dumps(n)}:{json.dumps(v, separators=(",", ":"))}' for n, v in visits.items())
    args.record.write_text('{"schema":"onenil/t260-contract/1","archaeology":"%s","player":%d,"visits":{\n%s\n}}\n'
                           % (commit, target, lines))


if __name__ == '__main__':
    main()
