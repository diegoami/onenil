"""[designed: T202] The dismissal's screen as the original draws it: `01EF:291E` run whole as machine code from
archaeology's committed listings (its T629 harness, nothing stubbed) to its key read. The record holds the digest of the
whole screen: no original byte.

    python3 tools/t202_dismissal_record.py --arch <archaeology checkout> records/T202/dismissal-r0001.json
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


def main():
    args = argparse.ArgumentParser()
    args.add_argument('--arch', type=Path, required=True)
    args.add_argument('record', type=Path)
    args = args.parse_args()
    assert not args.record.exists(), 'a record is never overwritten'
    spec = importlib.util.spec_from_file_location('t629', args.arch / 'runs/T629/oracle.py')
    oracle = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(oracle)
    machine = oracle.Machine()
    ds = bytearray(oracle.LISTING.data_bytes(0, 0x10000))
    for at, seg in oracle.REGIONS.values():
        ds[at:at + 4] = bytes((0, 0, seg & 255, seg >> 8))
    ds[0xDE1E:0xDE22] = struct.pack('<HH', 0, oracle.REGIONS['screen'][1])
    given = {name: bytes(oracle.SIZE) for name in oracle.REGIONS}
    done = machine.run('01EF:291E', [], bytes(ds), given, [], near=True)
    if len(done['shots']) != 1:
        sys.exit(f'{len(done["shots"])} key reads')
    screen = done['shots'][0]['screen']
    commit = subprocess.check_output(['git', '-C', str(args.arch), 'rev-parse', 'HEAD'], text=True).strip()
    args.record.write_text(json.dumps({'schema': 'onenil/t202-dismissal/1', 'archaeology': commit,
                                       'screen': hashlib.sha256(screen).hexdigest()[:16]}) + '\n')


if __name__ == '__main__':
    main()
