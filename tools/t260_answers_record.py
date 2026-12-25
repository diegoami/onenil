"""[designed: T260] The Players screen's answers of yes and its refusals, as the original draws them.

`0AB9:CBF0` runs whole as machine code from archaeology's committed listings (its T629 harness, nothing stubbed) on the
regions of the player's own files (`ONENIL_T202_DUMP=<dir>`, `desktop/faithful/tests/t202_panel.rs`), of two states: the
shipped save and the same game after 30 weeks. The record holds the keys and the digest of the whole screen at each key
read: no original byte.

The changes (and the same in `t260_answers.rs`): `poor` the manager's funds far below nothing; `full` no free place in
either list; `trialists` eleven of the squad on trial; `listed` every player of the squad listed, with `poor`.

    python3 tools/t260_answers_record.py --arch <archaeology checkout> --shipped <dir> --later <dir> --work <dir> records/T260/answers-r0001.json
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

ESC, RETURN, DOWN, SPACE = 1, 2, 6, 32
S, U, F, H, Y, N = (ord(c) for c in 'sufhyn')
TO = [DOWN] * 12
VISITS = {
    'sell': ('', TO + [S, Y, SPACE, S, U, DOWN, S, Y, SPACE, ESC]),
    'release': ('', TO + [F, N, F, Y, Y, SPACE, ESC]),
    'release-poor': ('poor', TO + [F, Y, Y, SPACE, ESC]),
    'listed-poor': ('listed', TO + [U, SPACE, ESC]),
    'full': ('full', [H, SPACE, ESC]),
    'trialists': ('trialists', [H, SPACE, ESC]),
}


def changed(dump, into, change):
    into.mkdir(parents=True, exist_ok=True)
    for path in dump.iterdir():
        (into / path.name).write_bytes(path.read_bytes())
    own = (dump / 'humans').read_bytes()[0]
    base = 62 * (own - 1)
    clubs = bytearray((dump / 'clubs62').read_bytes())
    state = bytearray((dump / 'state').read_bytes())
    money = bytearray((dump / 'money').read_bytes())
    players = bytearray((dump / 'players15').read_bytes())
    squad = [p for p in struct.unpack_from('<20H', clubs, base) if p]
    if change in ('poor', 'listed'):
        money[0x52:0x56] = struct.pack('<i', -5_000_000)
    if change == 'listed':
        for player in squad:
            players[15 * player + 0x0D] = 2
    if change == 'trialists':
        for player in squad[:11]:
            players[15 * player + 0x0D] = 3
    if change == 'full':
        first = struct.pack('<H', squad[0])
        for k in range(20):
            if clubs[base + 2 * k:base + 2 * k + 2] == b'\0\0':
                clubs[base + 2 * k:base + 2 * k + 2] = first
            state[0x28 + 0x30 + 2 * k:0x28 + 0x30 + 2 * k + 2] = first
    for name, data in (('clubs62', clubs), ('state', state), ('money', money), ('players15', players)):
        (into / name).write_bytes(data)
    return into


def main():
    args = argparse.ArgumentParser()
    args.add_argument('--arch', type=Path, required=True)
    args.add_argument('--shipped', type=Path, required=True)
    args.add_argument('--later', type=Path, required=True)
    args.add_argument('--work', type=Path, required=True)
    args.add_argument('--show', action='store_true')
    args.add_argument('record', type=Path)
    args = args.parse_args()
    teams.MORE['clubs58'] = (0xD7CE, 0xEA00)
    visits = {}
    for state, dump in (('shipped', args.shipped), ('later', args.later)):
        for name, (change, keys) in VISITS.items():
            used = changed(dump, args.work / f'{state}-{name}', change)
            machine, base, blank, patches = teams.setup(args.arch, used)
            seed = (used / 'seed').read_bytes()
            blank = dict(blank, seed=seed + blank['seed'][len(seed):])
            done = machine.run('0AB9:CBF0', [1], base, blank, keys, patches=patches, max_steps=800_000_000)
            shots = done['shots']
            visits[f'{state}-{name}'] = {'state': state, 'change': change, 'keys': keys[:len(shots)],
                                         'screens': [teams.digest(s['screen']) for s in shots]}
            print(state, name, len(keys), 'keys', len(shots), 'reads')
            if args.show and state == 'shipped':
                for i, shot in enumerate(shots):
                    row = shot['screen'][160 * 24:160 * 25:2]
                    print(' ', i, keys[i] if i < len(keys) else '-', bytes(c or 32 for c in row).decode('cp437'))
    commit = subprocess.check_output(['git', '-C', str(args.arch), 'rev-parse', 'HEAD'], text=True).strip()
    lines = ',\n'.join(f'{json.dumps(n)}:{json.dumps(v, separators=(",", ":"))}' for n, v in visits.items())
    args.record.write_text('{"schema":"onenil/t260-answers/1","archaeology":"%s","visits":{\n%s\n}}\n' % (commit, lines))


if __name__ == '__main__':
    main()
