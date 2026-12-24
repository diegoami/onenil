"""[designed: T260] The player's panel as the original draws it, the whole screen.

`records/T202/panel-r0001.json` holds the columns 1 to 54 only. This runs the same routine (`0AB9:95B3`) on the same
cases and holds the digest of all 25 rows of 80 columns, both pages: no original byte.

    python3 tools/t260_panel_record.py --arch <archaeology checkout> --dump <dir> records/T260/panel-r0001.json
"""
import argparse
import hashlib
import importlib.util
import json
import subprocess
import sys
from pathlib import Path

sys.dont_write_bytecode = True


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def main():
    args = argparse.ArgumentParser()
    args.add_argument('--arch', type=Path, required=True)
    args.add_argument('--dump', type=Path, required=True)
    args.add_argument('record', type=Path)
    args = args.parse_args()
    panel = load('t202_panel', Path(__file__).with_name('t202_panel_record.py'))
    oracle = load('t629', args.arch / 'runs/T629/oracle.py')
    machine = oracle.Machine()
    base = bytearray(oracle.LISTING.data_bytes(0, 0x10000))
    for _, (at, seg) in oracle.REGIONS.items():
        base[at:at + 4] = bytes((0, 0, seg & 255, seg >> 8))
    for at, seg in list(panel.REGIONS.values()) + [panel.BACK]:
        base[at:at + 4] = bytes((0, 0, seg & 255, seg >> 8))
    dump = {name: (args.dump / name).read_bytes() for name in panel.REGIONS}
    base[panel.HUMANS:panel.HUMANS + 2] = (args.dump / 'humans').read_bytes()
    blank = {name: bytes(oracle.SIZE) for name in oracle.REGIONS}
    rows = []
    for player, patch in panel.cases(args.dump):
        regions = {name: bytearray(data) for name, data in dump.items()}
        for name, at, value in patch:
            regions[name][at] = value
        row = {'player': player, 'patch': patch}
        for view, key in ((0, 'details'), (1, 'skills')):
            ds = bytearray(base)
            ds[panel.VIEW] = view
            patches = [(seg * 16, bytes(regions[name])) for name, (_, seg) in panel.REGIONS.items()]
            patches.append((panel.BACK[1] * 16, bytes(4000)))
            done = machine.run('0AB9:95B3', [player], bytes(ds), blank, [], patches=patches)
            if not done['returned']:
                sys.exit(f'player {player} view {view}: the routine did not return')
            row[key] = hashlib.sha256(bytes(machine.uc.mem_read(panel.BACK[1] * 16, 4000))).hexdigest()[:16]
        rows.append(row)
    commit = subprocess.check_output(['git', '-C', str(args.arch), 'rev-parse', 'HEAD'], text=True).strip()
    lines = ',\n'.join(json.dumps(row, separators=(',', ':')) for row in rows)
    args.record.write_text('{"schema":"onenil/t260-panel/1","archaeology":"%s","cases":[\n%s\n]}\n' % (commit, lines))
    print(f'{len(rows)} cases')


if __name__ == '__main__':
    main()
