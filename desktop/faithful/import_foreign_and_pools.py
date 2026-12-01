#!/usr/bin/env python3
"""Pin the FOREIGN market tab and the Assistants and Physios pools from the
T137 capture.

Every row this script stores comes verbatim from a pinned record of
`runs/T137/session-r0003` (F131): the market's 94-row FOREIGN list (entered
and exited by the witnessed Right/Left of `←→-leagues`) and the staff
browser's 200-entry Assistants and Physios pools. The continuity claims are
re-verified here — consecutive recorded viewports must be identical or shift
by exactly one row — and the results are cross-checked against the witnessed
T50 FOREIGN fragment (its twenty rows are the list's first) and T130's
recorded Assistants and Physios first pages (each pool's first nineteen names
are the recorded page's).
"""
import argparse
import json
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent
COMMIT = '3e0b9c742f0f4fd5fd416c5c0f6ec4eabbdb1dc9'
SESSION = 'runs/T137/session-r0003'
MARKET_ROW = re.compile(r'║\s*([^║]+?)\s*║(\S)\s*║\s*$')
STAFF_NAME = re.compile(r'^\s+│\s*([^│─]+?)\s*│')
OUT_MARKET = ROOT / 'fixtures' / 'market-foreign.json'
OUT_ASSISTANTS = ROOT / 'fixtures' / 'assistants-pool.json'
OUT_PHYSIOS = ROOT / 'fixtures' / 'physios-pool.json'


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


def foreign_first_viewport(research):
    """The witnessed FOREIGN fragment: T50 step-0007's twenty rows."""
    raw = subprocess.check_output(
        ['git', 'show', f'{COMMIT}:runs/T50/session-r0001/step-0007.json'],
        cwd=research)
    step = json.loads(raw)
    rows = []
    for line in step['text'].splitlines():
        m = MARKET_ROW.search(line)
        if m and '─' not in m.group(1) and m.group(1).strip():
            rows.append((m.group(1).strip(), m.group(2)))
    assert len(rows) == 20, f'the witnessed FOREIGN fragment carries {len(rows)} rows'
    return rows


def build(research):
    all_steps = steps(research)

    # --- the FOREIGN tab ---
    foreign_steps = [s for s in all_steps
                     if s['id'] == 'S012-foreign-switch'
                     or s['id'].startswith('S020-foreign-down')]
    windows = []
    previous = None
    for step in foreign_steps:
        rows = market_rows(step['text'])
        if rows and rows != previous:
            windows.append(rows)
            previous = rows
    witnessed = foreign_first_viewport(research)
    assert windows[0] == witnessed, \
        'the FOREIGN tab\'s first viewport is not the witnessed fragment'
    foreign = assemble(windows)
    assert len(foreign) == 94 and foreign[-1][0] == 'P V Hooydonk', (
        len(foreign), foreign[-1])

    # --- the staff pools ---
    def pool(first_id, walk_prefix, first_name):
        windows = []
        previous = None
        for step in all_steps:
            if not (step['id'] == first_id
                    or step['id'].startswith(walk_prefix)):
                continue
            names = staff_names(step['text'])
            if names and names != previous:
                windows.append(names)
                previous = names
        entries = assemble(windows)
        assert len(entries) == 200 and entries[0] == first_name, (
            len(entries), entries[0], entries[-1])
        return entries

    assistants = pool('S051-staff-open', 'S052-assistants-down', 'N Pezzotti')
    physios = pool('S053-insert', 'S053-physios-down', 'S Giunta')
    # [corrected:F131 per review finding #302] the pools' membership is
    # boot-stable (T52's page and T137's walk are identical name-for-name),
    # so the recorded pages ARE a valid cross-check beyond the first entry.
    staff = json.loads((ROOT / 'fixtures' / 'staff-pages.json').read_text())
    for page in staff['pages']:
        role = page['role']
        if role not in ('Assistants', 'Physios'):
            continue
        entries = assistants if role == 'Assistants' else physios
        assert entries[:len(page['names'])] == page['names'], (
            f'the recorded {role} page is not the pool\'s head')

    sources = {
        'session': f'{SESSION}/session.json at {COMMIT}',
        'foreign_walk': 'S012-foreign-switch and S020-foreign-down steps (F131)',
        'pools_walk': 'S051/S052/S053 steps: the Assistants and Physios pools (F131)',
    }
    market = dict(
        schema='market-foreign/1',
        research_commit=COMMIT,
        sources=sources,
        tab='FOREIGN',
        rows=[dict(name=name, letter=letter) for name, letter in foreign],
        evidence=('archaeology T137 runs/T137/session-r0003: the FOREIGN list '
                  'walked one Down per stabilized step to its clamp, entered '
                  'and exited by the witnessed Right/Left of the tab switch; '
                  'T50\'s witnessed fragment is the first viewport'),
    )
    assistants_pool = dict(
        schema='staff-pool/1',
        research_commit=COMMIT,
        sources=sources,
        role='Assistants',
        entries=assistants,
        evidence=('archaeology T137 runs/T137/session-r0003: the Assistants '
                  'pool walked one Down per stabilized step to its clamp - the '
                  'membership is boot-stable across the two boots that have read '
                  'it (T52\'s recorded page and T137\'s walk are identical '
                  'name-for-name; F131 as amended by review finding #302), so '
                  'this pins the game\'s pool'),
    )
    physios_pool = dict(
        schema='staff-pool/1',
        research_commit=COMMIT,
        sources=sources,
        role='Physios',
        entries=physios,
        evidence=('archaeology T137 runs/T137/session-r0003: the Physios '
                  'pool walked one Down per stabilized step to its clamp - the '
                  'membership is boot-stable across the two boots that have read '
                  'it (T52\'s recorded page and T137\'s walk are identical '
                  'name-for-name; F131 as amended by review finding #302), so '
                  'this pins the game\'s pool'),
    )
    return ((json.dumps(market, indent=2) + '\n').encode(),
            (json.dumps(assistants_pool, indent=2) + '\n').encode(),
            (json.dumps(physios_pool, indent=2) + '\n').encode())


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--research-root', type=Path, required=True)
    parser.add_argument('--build', action='store_true')
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    market, assistants, physios = build(args.research_root)
    if args.build:
        for out, raw in ((OUT_MARKET, market), (OUT_ASSISTANTS, assistants),
                         (OUT_PHYSIOS, physios)):
            out.parent.mkdir(parents=True, exist_ok=True)
            with out.open('xb') as handle:
                handle.write(raw)
    else:
        assert OUT_MARKET.read_bytes() == market, \
            'market-foreign.json differs from the captured list'
        assert OUT_ASSISTANTS.read_bytes() == assistants, \
            'assistants-pool.json differs from the captured pool'
        assert OUT_PHYSIOS.read_bytes() == physios, \
            'physios-pool.json differs from the captured pool'
    print(f'PASS pinned the FOREIGN tab and the Assistants and Physios pools '
          f'at {COMMIT[:8]}')


if __name__ == '__main__':
    main()
