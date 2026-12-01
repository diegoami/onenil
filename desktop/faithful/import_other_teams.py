#!/usr/bin/env python3
"""Pin the Other-teams browser's records from the T139 capture.

Every value this script stores comes verbatim from a pinned record of
`runs/T139/session-r0010` (F132): both walked divisions' sixteen-club lists
(the Down-16 wraps witnessed by the confirming no-key polls), each walked
club's information panel (formation, the FIRST TEAM AVERAGES, the RATINGS
bars, the TEAM VALUE digits, the full TACTICS block) and its full squad
(FIRST TEAM and SUBS with position letters), and Manchester City's witnessed
club view (the Insert step: Name, Strips, Country, League, League position,
Stadium capacity, Support). The continuity claims are re-verified here —
consecutive recorded windows must be identical or shift by exactly one row,
each division's walk must cycle back to its first club at Down 16 with the
same record — and the Premier list is cross-checked against the committed
T53 fragment (step-0026's sixteen clubs).
"""
import argparse
import hashlib
import json
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent
COMMIT = 'fbf5cfc6dad400145f904d3aa071036e41fea3d0'
SESSION = 'runs/T139/session-r0010'
OUT = ROOT / 'fixtures' / 'other-teams.json'
TITLE = re.compile(r'┌─([A-Z][A-Za-z .]*?)-*─+')
CLUB_LINE = re.compile(r'^│ ([^│]+?) │')
SQUAD_ROW = re.compile(r'║\s*([^║]+?)\s*║(\S)\s*║')
LOWER_FIELD = re.compile(r'│ ([a-z][a-z ]*?)\s{2,}([^│]*?) │')
RATING = re.compile(r'│ (goalkeeper|defence|midfield|attack)\s+│(■*)│')
CLUB_VIEW_FIELD = re.compile(r'│ ([A-Za-z ]+?)\s{2,}([^│]*?) │')
AVERAGES = ('formation', 'confidence', 'fitness', 'energy', 'hardness')
TACTICS = ('positioning', 'possession', 'passing', 'aggression', 'defence',
           'protection', 'offside', 'marking')
DIVISIONS = ('PREMIER LEAGUE', 'DIVISION ONE')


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


def selected_club(text):
    for line in text.splitlines():
        m = TITLE.search(line)
        if m:
            return m.group(1).strip()
    return None


def division_of(text):
    for name in DIVISIONS:
        if f'│ {name}  ' in text or f'│ {name} │' in text:
            return name
    return None


def list_window(text):
    """The left panel's club names, without the division title."""
    names = []
    for line in text.splitlines():
        m = CLUB_LINE.match(line)
        if m:
            name = m.group(1).strip().strip('-')
            if name and name not in DIVISIONS:
                names.append(name)
    return names


def club_record(text):
    """The middle panel's fields and the right panel's squad, verbatim."""
    info, ratings, tactics = {}, {}, {}
    section = 'averages'
    for line in text.splitlines():
        m = RATING.search(line)
        if m:
            ratings[m.group(1)] = m.group(2).count('■')
            continue
        if '├─RATINGS' in line:
            section = 'ratings'
            continue
        if '├─TEAM VALUE' in line:
            m = re.search(r'├─TEAM VALUE─*┤\s*((?:│[ 0-9,]*)+)', line)
            if m:
                info['team_value'] = m.group(1).rstrip()
                section = 'team_value_done'
            continue
        if '├─TACTICS' in line:
            section = 'tactics'
            continue
        if section == 'team_value':
            m = re.search(r'│ │([^│]+)│', line)
            if m:
                info['team_value'] = m.group(1)
                section = 'team_value_done'
            continue
        m = LOWER_FIELD.search(line)
        if m:
            field, value = m.group(1).strip(), m.group(2).strip()
            if section == 'averages' and field in AVERAGES:
                info[field] = value
            elif section == 'tactics' and field in TACTICS:
                tactics[field] = value
    first, subs, in_subs = [], [], False
    for line in text.splitlines():
        if '╟─SUBS' in line:
            in_subs = True
            continue
        m = SQUAD_ROW.search(line)
        if m and '─' not in m.group(1):
            name, letter = m.group(1).strip(), m.group(2)
            if not name:
                continue
            (subs if in_subs else first).append({'name': name,
                                                 'letter': letter})
    assert len(info) == len(AVERAGES) + 1, f'panel fields incomplete: {info}'
    assert len(ratings) == 4, f'ratings incomplete: {ratings}'
    assert len(tactics) == len(TACTICS), f'tactics incomplete: {tactics}'
    assert first and subs, 'the squad panels are incomplete'
    return {'info': info, 'ratings': ratings, 'tactics': tactics,
            'first': first, 'subs': subs}


def club_view_record(text):
    """The Insert step's club view fields (witnessed for Manchester City)."""
    view = {}
    for line in text.splitlines():
        m = CLUB_VIEW_FIELD.search(line)
        if m:
            field, value = m.group(1).strip(), m.group(2).strip()
            if field in ('Name', 'Strips', 'Country', 'League',
                         'League position', 'Stadium capacity', 'Support'):
                view[field] = value
    assert set(view) == {'Name', 'Strips', 'Country', 'League',
                         'League position', 'Stadium capacity',
                         'Support'}, f'the club view is incomplete: {view}'
    return view


def premier_fragment(research):
    """The committed T53 fragment: the Premier division's sixteen clubs."""
    raw = subprocess.check_output(
        ['git', 'show',
         f'{COMMIT}:runs/T53/session-r0001/step-0026.json'], cwd=research)
    step = json.loads(raw)
    clubs = []
    for line in step['text'].splitlines():
        m = re.match(r'^│ ([A-Z][^│]*?) │', line)
        if not m:
            continue
        name = m.group(1).strip(' -')
        if name == 'PREMIER LEAGUE' or name in clubs:
            continue
        clubs.append(name)
    assert len(clubs) == 16, f'the T53 fragment holds {len(clubs)} clubs'
    return clubs


def build(research):
    all_steps = steps(research)

    browser_ids = ('S010-enter', 'S010-wait-poll', 'S020-club-down',
                   'S020-club-poll', 'S020-club-wrap-poll',
                   'S030-division-switch', 'S030-division-poll',
                   'S031-club-down', 'S031-club-poll', 'S031-club-wrap-poll',
                   'S032-division-left-probe', 'S033-division-right-restore',
                   'S043-skills-escape')
    divisions = {name: {'order': [], 'records': {}}
                 for name in DIVISIONS}
    previous_window = None
    previous_division = None
    for step in all_steps:
        if not step['id'].startswith(browser_ids):
            continue
        text = step['text']
        division = division_of(text)
        club = selected_club(text)
        if division is None or club is None:
            continue
        window = list_window(text)
        if previous_division == division and previous_window is not None \
                and window != previous_window:
            # every seam within a division must be a shift by exactly one
            # row (the continuity claim), a repeat, or an exact suffix of
            # the walked list; a division switch replaces the window
            walked = divisions[division]['order']
            assert window[:len(window) - 1] == previous_window[1:] \
                or window == (walked + walked[:1])[-len(window):], (
                f'{step["id"]}: the panel window does not continue the walk')
        previous_window = window
        previous_division = division
        bucket = divisions[division]
        if club not in bucket['records']:
            bucket['order'].append(club)
            bucket['records'][club] = club_record(text)
        else:
            # the wrap polls re-show the first club: the record must be
            # identical (the panel is stable across the cycle)
            assert bucket['records'][club] == club_record(text), (
                f'{step["id"]}: {club}\'s record differs on the re-show')

    for name, bucket in divisions.items():
        assert len(bucket['order']) == 16, (
            f'{name}\'s walked list holds {len(bucket["order"])} clubs')
    assert divisions['PREMIER LEAGUE']['order'][0] == 'Blackburn R', (
        divisions['PREMIER LEAGUE']['order'][0])
    assert divisions['DIVISION ONE']['order'][0] == 'Manchester City', (
        divisions['DIVISION ONE']['order'][0])
    assert divisions['PREMIER LEAGUE']['order'][-1] == 'Coventry City'
    assert divisions['DIVISION ONE']['order'][-1] == 'Grimsby Town'

    witnessed = premier_fragment(research)
    assert divisions['PREMIER LEAGUE']['order'] == witnessed, (
        'the walked Premier list is not the committed T53 fragment')

    insert_step = next(s for s in all_steps if s['id'] == 'S044-details-insert')
    city_view = club_view_record(insert_step['text'])
    assert city_view['Name'] == 'Manchester City', city_view['Name']

    clubs_by_division = []
    for name in DIVISIONS:
        bucket = divisions[name]
        clubs_by_division.append({
            'name': name,
            'clubs': [{'name': club, **bucket['records'][club]}
                      for club in bucket['order']],
        })

    sources = {
        'session': f'{SESSION}/session.json at {COMMIT}',
        'walks': 'S010/S020 (Premier) and S030/S031 (Division One) steps; the '
                 'wraps witnessed at Down 16 by the confirming no-key polls '
                 '(F132)',
        'probe': 'S032/S033: the witnessed division switch\'s reverse - each '
                 'division\'s cursor is preserved',
        'club_view': 'S044-details-insert: Manchester City\'s witnessed club '
                     'view',
        'cross_check': 'runs/T53/session-r0001/step-0026: the Premier '
                       'fragment\'s sixteen clubs',
    }
    return dict(
        schema='other-teams/1',
        research_commit=COMMIT,
        sources=sources,
        divisions=clubs_by_division,
        club_views={'Manchester City': city_view},
        evidence=('archaeology T139 runs/T139/session-r0010: the Other-teams '
                  'browser walked one Down per stabilized step; both '
                  'divisions\' club lists wrap at Down 16; the division '
                  'switch preserves each division\'s cursor (F132); the club '
                  'view is witnessed for Manchester City only - everything '
                  'unwitnessed refuses'),
    )


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--research-root', type=Path, required=True)
    parser.add_argument('--check', action='store_true',
                        help='re-derive and compare against the committed '
                             'fixture byte-for-byte')
    args = parser.parse_args()
    derived = json.dumps(build(args.research_root), indent=2,
                         ensure_ascii=False) + '\n'
    if args.check:
        assert OUT.read_bytes() == derived.encode(), (
            f'{OUT.name} differs from the captured records')
        print(f'PASS pinned the Other-teams browser at {COMMIT[:8]}')
        return
    OUT.write_bytes(derived.encode())
    print(f'wrote {OUT}')


if __name__ == '__main__':
    main()
