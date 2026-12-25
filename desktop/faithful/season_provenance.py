#!/usr/bin/env python3
"""[designed: T204] Whose each expected image of a season run is, read from tables that grow as the original is run.

    python3 desktop/faithful/season_provenance.py records/T204/dryrun-on-r0006.json ...

With Watch on the expected images are the native career's; `records/T204/watched-original.json` names the weeks whose
image a run of the original has also given. A week turns "original" by a row added there, and this command counts an
earlier record again, without a new run. With Watch off every expected image is the original's.
"""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def watched_original():
    """Week -> the image the original gave."""
    table = json.loads((ROOT / 'records/T204/watched-original.json').read_text())
    return {row['week']: row['image_sha256'] for row in table['rows']}


def source(watch, week, expected, table):
    if expected is None:
        return None
    return 'original' if not watch or table.get(week) == expected else 'native'


def compared(watch, weeks, table):
    out = {}
    for name in ('original', 'native'):
        rows = [w for w in weeks if source(watch, w['week'], w['expected_sha256'], table) == name]
        out[name] = dict(rows=len(rows), equal=sum(w['sha256'] == w['expected_sha256'] for w in rows))
    return out


if __name__ == '__main__':
    table = watched_original()
    for path in sys.argv[1:]:
        record = json.loads(Path(path).read_text())
        print(path, compared(record['watch'], record['weeks'], table))
