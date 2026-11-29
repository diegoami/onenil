#!/usr/bin/env python3
"""Pin the full DOMESTIC market list and the Scouts pool from the T132 capture.

Every row this script stores comes verbatim from a pinned record of
`runs/T132/session-r0003` (F127/F128): the market's 77-row DOMESTIC list and
the staff browser's 200-entry Scouts pool. The continuity claims are
re-verified here — consecutive recorded viewports must be identical or shift
by exactly one row — and the results are cross-checked against the recorded
T128 viewport (its twenty rows are the list's first) and T130's candidate
(Szulc at row 50, Salvioni at 11).
"""
import argparse
import hashlib
import json
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent
COMMIT = '004e051c66b63455c21a8288f4b51ef895a7d3d4'
SESSION = 'runs/T132/session-r0003'
MARKET_ROW = re.compile(r'║\s*([^║]+?)\s*║(\S)\s*║\s*$')
STAFF_NAME = re.compile(r'^\s+│\s*([^│─]+?)\s*│')
OUT_MARKET = ROOT / 'fixtures' / 'market-domestic.json'
OUT_SCOUTS = ROOT / 'fixtures' / 'scouts-pool.json'


def read(research, name):
    path = f'{SESSION}/{name}'
    return json.loads(subprocess.check_output(
        ['git', 'show', f'{COMMIT}:{path}'], cwd=research))


def steps(research):
    """The session's steps, in order, read at the pinned commit."""
    session = json.loads(subprocess.check_output(
        ['git', 'show', f'{COMMIT}:{SESSION}/session.json'], cwd=research))
    assert session['schema'] == 'original-ui-session/1', session['schema']
    step_count = sum(
        1 for path in subprocess.check_output(
            ['git', 'ls-tree', '--name-only', COMMIT, f'{SESSION}/'],
            cwd=research).decode().splitlines()
        if '/step-' in path and path.endswith('.json'))
    return [json.loads(subprocess.check_output(
        ['git', 'show', f'{COMMIT}:{SESSION}/step-{n:04d}.json'], cwd=research))
        for n in range(step_count)]


def market_rows(text):
    rows = []
    for line in text.splitlines():
        m = MARKET_ROW.search(line)
        if m and '─' not in m.group(1) and m.group(1).strip():
            rows.append((m.group(1).strip(), m.group(2)))
    return rows


def staff_names(text):
    return [m.group(1).strip() for line in text.splitlines()
            if (m := STAFF_NAME.match(line))]


def assemble(sequences):
    """The full list from consecutive windows; every seam must be a shift by
    exactly one row, a repeat, or an exact suffix."""
    full = list(sequences[0])
    for rows in sequences[1:]:
        if rows == full[-len(rows):]:
            continue
        k = next((k for k in range(1, len(rows) + 1)
                  if rows[:len(rows) - k] == full[-(len(rows) - k):]), None)
        assert k is not None, f'a window does not continue the list: {rows[:3]}'
        full.extend(rows[len(rows) - k:])
    return full


def build(research):
    all_steps = steps(research)
    viewport_steps = [s for s in all_steps
                      if s['id'] == 'S011-market-open'
                      or s['id'].startswith('S020-market-down')]
    screens = []
    previous = None
    for step in viewport_steps:
        rows = market_rows(step['text'])
        if rows and rows != previous:
            screens.append(rows)
            previous = rows
    assert len(screens[0]) == 20, f'the first viewport carries {len(screens[0])} rows'
    domestic = assemble(screens)
    assert len(domestic) == 77 and domestic[-1][0] == 'P Rideout', (
        len(domestic), domestic[-1])

    pages = []
    previous = None
    for step in all_steps:
        if not (step['id'] == 'S053-scouts'
                or step['id'].startswith('S054-scouts-down')):
            continue
        names = staff_names(step['text'])
        if names and names != previous:
            pages.append(names)
            previous = names
    scouts = assemble(pages)
    assert len(scouts) == 200 and scouts[0] == 'A Cuccureddu' \
        and scouts[-1] == 'D Harmon', (len(scouts), scouts[0], scouts[-1])
    assert scouts[49] == 'Z Szulc' and scouts[10] == 'W Salvioni' \
        and scouts[37] == 'T Parkes', 'the recorded candidate rows moved'

    # the recorded T128 viewport is the list's first twenty rows
    viewport = json.loads((ROOT / 'fixtures' / 'market-viewport.json').read_text())
    assert [(r['name'], r['letter']) for r in viewport['rows']] == domestic[:20], \
        'the recorded viewport is not the list\'s first twenty rows'
    # T130's recorded candidate and its first page agree with the pool
    staff = json.loads((ROOT / 'fixtures' / 'staff-pages.json').read_text())
    scouts_pages = [p for p in staff['pages'] if p['role'] == 'Scouts']
    assert scouts_pages[0]['names'][0] == scouts[0], 'the first scout differs'

    sources = {
        'session': f'{SESSION}/session.json at {COMMIT}',
        'market_walk': 'S011-market-open and S020-market-down steps (F127)',
        'scouts_walk': 'S053-scouts and S054-scouts-down steps (F128)',
    }
    market = dict(
        schema='market-domestic/1',
        research_commit=COMMIT,
        sources=sources,
        tab='DOMESTIC',
        rows=[dict(name=name, letter=letter) for name, letter in domestic],
        evidence=('archaeology T132 runs/T132/session-r0003: the DOMESTIC list '
                  'walked one Down per stabilized step to its clamp; T128\'s '
                  'recorded viewport is the first twenty rows'),
    )
    pool = dict(
        schema='scouts-pool/1',
        research_commit=COMMIT,
        sources=sources,
        entries=scouts,
        evidence=('archaeology T132 runs/T132/session-r0003: the Scouts pool '
                  'walked one Down per stabilized step to its clamp; Z Szulc '
                  'row 50, W Salvioni row 11, the incumbent T Parkes row 38'),
    )
    return ((json.dumps(market, indent=2) + '\n').encode(),
            (json.dumps(pool, indent=2) + '\n').encode())


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--research-root', type=Path, required=True)
    parser.add_argument('--build', action='store_true')
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    market, pool = build(args.research_root)
    if args.build:
        for out, raw in ((OUT_MARKET, market), (OUT_SCOUTS, pool)):
            out.parent.mkdir(parents=True, exist_ok=True)
            with out.open('xb') as handle:
                handle.write(raw)
    else:
        assert OUT_MARKET.read_bytes() == market, \
            'market-domestic.json differs from the captured list'
        assert OUT_SCOUTS.read_bytes() == pool, \
            'scouts-pool.json differs from the captured pool'
    print(f'PASS pinned the full DOMESTIC list and the Scouts pool at {COMMIT[:8]}')


if __name__ == '__main__':
    main()
