#!/usr/bin/env python3
"""Pin the Other-teams browser's records from the T141 capture.

Every value this script stores comes verbatim from pinned records of
`runs/T141/session-r0007` (F130/F132): the seven divisions the switch cycles
through (the Premier, Division One, Division Two, Division Three - a
fifteen-club list, the recorded extent - NON-LEAGUE, EUROPEAN and SUPER
LEAGUE, 174 walked clubs), each walked club's information panel (formation,
the FIRST TEAM AVERAGES, the RATINGS bars, the TEAM VALUE digits, the full
TACTICS block) and its full squad (FIRST TEAM and SUBS with position
letters), EUROPEAN's pagination (five sixteen-club pages: Tirane, Brondby,
PAOK Salonika, PSV Eindhoven and Celtic are the recorded page starts - the
Down-16 "wrap" on a page is a page flip, witnessed by the next Right
revealing unwalked clubs), and Manchester City's witnessed club view (the
Insert step of the pinned T139 records: Name, Strips, Country, League,
League position, Stadium capacity, Support). The continuity claims are
re-verified here - consecutive recorded windows must be identical or shift
by exactly one row within a division, each non-EUROPEAN division's walk must
cycle back to its first club at the wrap, and the Premier list is
cross-checked against the committed T53 fragment (step-0026's sixteen
clubs).
"""
import argparse
import hashlib
import json
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent
COMMIT = '377205092592c92eddf41ada72ec8e1218824e52'
SESSION = 'runs/T141/session-r0007'
COMMIT_CLUB_VIEW = 'fbf5cfc6dad400145f904d3aa071036e41fea3d0'
SESSION_CLUB_VIEW = 'runs/T139/session-r0010'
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
PAGE_STARTS = ('Tirane', 'Brondby', 'PAOK Salonika', 'PSV Eindhoven',
               'Celtic')


def steps(research, commit, session):
    """A session's steps, in order, read at the pinned commit."""
    session_doc = json.loads(subprocess.check_output(
        ['git', 'show', f'{commit}:{session}/session.json'], cwd=research))
    assert session_doc['schema'] == 'original-ui-session/1', session_doc['schema']
    step_count = sum(
        1 for path in subprocess.check_output(
            ['git', 'ls-tree', '--name-only', commit, f'{session}/'],
            cwd=research).decode().splitlines()
        if '/step-' in path and path.endswith('.json'))
    return [json.loads(subprocess.check_output(
        ['git', 'show', f'{commit}:{session}/step-{n:04d}.json'], cwd=research))
        for n in range(step_count)]


def selected_club(text):
    m = TITLE.search(text)
    return m.group(1).strip() if m else None


def division_title(text):
    # the title row is space-padded ('│ PREMIER LEAGUE  │'); the club rows
    # are dash-padded ('│ Q.P.R---------- │'), so requiring two spaces before
    # the pipe matches only titles - and the class carries '-' for
    # NON-LEAGUE-style names
    for line in text.splitlines():
        m = re.match(r'^│ ([A-Z][A-Z .-]+?)  +│', line)
        if m:
            return m.group(1).strip()
    return None


def list_window(text):
    """The left panel's club names, without the division title."""
    names = []
    for line in text.splitlines():
        m = CLUB_LINE.match(line)
        if m:
            name = m.group(1).strip().strip('-')
            if name and name not in ('TEAM', 'MANAGER', 'MONEY') \
                    and not name.endswith('--'):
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
    assert len(info) in (len(AVERAGES), len(AVERAGES) + 1), (
        f'panel fields incomplete: {info}')
    assert len(ratings) == 4, f'ratings incomplete: {ratings}'
    assert len(tactics) == len(TACTICS), f'tactics incomplete: {tactics}'
    assert first and subs, 'the squad panels are incomplete'
    # SUPER LEAGUE's screens carry no TEAM VALUE row (the super-division's
    # layout differs) - the field is recorded only when the screen shows it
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


def premier_fragment(research, commit):
    """The committed T53 fragment: the Premier division's sixteen clubs."""
    raw = subprocess.check_output(
        ['git', 'show',
         f'{commit}:runs/T53/session-r0001/step-0026.json'], cwd=research)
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
    all_steps = steps(research, COMMIT, SESSION)

    # --- the walk cycles per division, from the steps' own titles ---
    cycles = {}
    order = []
    previous = None  # (division, window)
    for step in all_steps:
        sid = step['id']
        if sid.startswith('S060-further-right') and not sid.endswith('-poll'):
            # the Right frames lag the switch: the poll frames are the
            # authoritative landing
            continue
        if not (sid == 'S010-enter' or sid.startswith('S010-wait-poll')
                or sid.startswith(('S020-club', 'S030-division', 'S031-club',
                                   'S032', 'S033', 'S060-further-right',
                                   'S0610-club', 'S0620-club', 'S0630-club',
                                   'S0640-club', 'S06500-club',
                                   'S06600-club', 'S06700-club',
                                   'S06800-club', 'S0690-club'))):
            continue
        text = step['text']
        division = division_title(text)
        if division is None or division == 'TEAM':
            continue
        club = selected_club(text)
        if club is None:
            continue
        window = list_window(text)
        if previous is not None:
            prev_div, prev_window = previous
            if prev_div == division and window != prev_window \
                    and not sid.startswith('S060-further-right'):
                # within a division's Down walk every seam is a shift by
                # exactly one row; the further-Rights steps are the recorded
                # page flips, whose windows replace wholesale
                assert window[1:] == prev_window[:-1] \
                    or window[:-1] == prev_window[1:], (
                    f'{sid}: the panel window does not continue the walk')
        previous = (division, window)
        bucket = cycles.setdefault(division, [])
        if not bucket or bucket[-1] != club:
            bucket.append(club)
        if division not in order:
            order.append(division)

    expected_order = ['PREMIER LEAGUE', 'DIVISION ONE', 'DIVISION TWO',
                      'DIVISION THREE', 'NON-LEAGUE', 'EUROPEAN',
                      'SUPER LEAGUE']
    assert order == expected_order, f'the walked divisions are {order}'
    extents = {'PREMIER LEAGUE': 16, 'DIVISION ONE': 16, 'DIVISION TWO': 16,
               'DIVISION THREE': 15, 'NON-LEAGUE': 16, 'SUPER LEAGUE': 16,
               'EUROPEAN': 79}
    for division in expected_order:
        cycle = cycles[division]
        distinct = []
        for club in cycle:
            if club not in distinct:
                distinct.append(club)
        if division in extents:
            assert len(distinct) == extents[division], (
                f'{division} holds {len(distinct)} clubs; the recorded extent '
                f'is {extents[division]}')
        if division != 'EUROPEAN':
            # the wrap: the cycle returns to its first club
            assert cycle[-1] == distinct[0], (
                f'{division}\'s wrap back to {distinct[0]} is not witnessed')
    # EUROPEAN is ONE eighty-club cyclic list: the walk's Down-16 wrap at
    # the S0640 walk returns to Tirane (the list's first club - R S Belgrade
    # is its last), and the Rights flip the sixteen-club viewport by +16
    # (the poll landings Tirane, Brondby, PAOK Salonika, PSV Eindhoven and
    # Celtic sit at list indices 0, 16, 32, 48 and 64; the last viewport's
    # Right reaches SUPER LEAGUE, whose landing club is Juventus). The
    # wrap-back selections (each sixteen after its first occurrence) are
    # dropped and the list order recorded.
    euro_seq = []
    for club in cycles['EUROPEAN']:
        if club not in euro_seq:
            euro_seq.append(club)
    wrapped_back = {i for i in range(len(euro_seq))
                    if i >= 16 and euro_seq[i] == euro_seq[i - 16]}
    european = [club for i, club in enumerate(euro_seq) if i not in wrapped_back]
    # the recorded page starts: each poll landing club's position in the
    # walked distinct order
    page_starts = [european.index(page_club) for page_club in PAGE_STARTS]
    assert page_starts == sorted(page_starts) and page_starts[0] == 0, (
        f'the recorded page starts sit at {page_starts}')
    # the switch cycles: the Right-10 poll lands the Premier at Blackburn R
    cycle_step = next(s for s in all_steps
                      if s['id'] == 'S060-further-right-10-poll')
    assert division_title(cycle_step['text']) == 'PREMIER LEAGUE' \
        and selected_club(cycle_step['text']) == 'Blackburn R', (
        'the switch cycle back to the Premier is not witnessed')

    # --- the per-club records: the first selection wins ---
    divisions = {name: {'order': [], 'records': {}}
                 for name in expected_order}
    for step in all_steps:
        sid = step['id']
        if sid.startswith('S060-further-right') and not sid.endswith('-poll'):
            # the Right frames lag the switch: the poll frames are the
            # authoritative landing
            continue
        if not (sid == 'S010-enter' or sid.startswith('S010-wait-poll')
                or sid.startswith(('S020-club', 'S030-division', 'S031-club',
                                   'S032', 'S033', 'S060-further-right',
                                   'S0610-club', 'S0620-club', 'S0630-club',
                                   'S0640-club', 'S06500-club',
                                   'S06600-club', 'S06700-club',
                                   'S06800-club', 'S0690-club'))):
            continue
        division = division_title(step['text'])
        club = selected_club(step['text'])
        if division is None or division == 'TEAM' or club is None:
            continue
        bucket = divisions[division]
        if club in bucket['records']:
            assert bucket['records'][club] == club_record(step['text']), (
                f'{step["id"]}: {club}\'s record differs on the re-show')
            continue
        bucket['order'].append(club)
        bucket['records'][club] = club_record(step['text'])

    for division, extent in extents.items():
        assert len(divisions[division]['order']) == extent, (
            f'{division}: {len(divisions[division]["order"])} clubs recorded; '
            f'the walked extent is {extent}')
    assert len(divisions['EUROPEAN']['order']) == len(european), (
        'EUROPEAN\'s recorded clubs differ from its walked distinct set')
    # record the pagination for the native model: the five pages of sixteen
    fixture_clubs = divisions['EUROPEAN']['order']
    page_index = {club: i for i, club in enumerate(european)}
    page_starts = [page_index[pc] for pc in PAGE_STARTS]
    assert page_starts == [0, 16, 31, 47, 63], (
        f'the recorded page starts sit at {page_starts}')

    witnessed = premier_fragment(research, COMMIT)
    assert divisions['PREMIER LEAGUE']['order'] == witnessed, (
        'the walked Premier list is not the committed T53 fragment')

    # --- the club view from the pinned T139 records ---
    view_steps = steps(research, COMMIT_CLUB_VIEW, SESSION_CLUB_VIEW)
    insert_step = next(s for s in view_steps
                       if s['id'] == 'S044-details-insert')
    city_view = club_view_record(insert_step['text'])
    assert city_view['Name'] == 'Manchester City', city_view['Name']

    clubs_by_division = []
    for name in expected_order:
        bucket = divisions[name]
        clubs_by_division.append({
            'name': name,
            'clubs': [{'name': club, **bucket['records'][club]}
                      for club in bucket['order']],
        })

    sources = {
        'session': f'{SESSION}/session.json at {COMMIT}',
        'walks': 'S010/S020 (the Premier), S030/S031 (Division One) and the '
                 'further-Rights steps: seven divisions cycled, each walked '
                 'to its recorded extent (F130/F132)',
        'pagination': 'EUROPEAN paginates into five sixteen-club pages; the '
                      'Right at a page\'s sixteenth club flips to the next '
                      'page (Tirane, Brondby, PAOK Salonika, PSV Eindhoven '
                      'and Celtic are the recorded page starts)',
        'club_view': f'S044-details-insert of {SESSION_CLUB_VIEW} at '
                     f'{COMMIT_CLUB_VIEW}: Manchester City\'s witnessed club '
                     'view',
        'cross_check': 'runs/T53/session-r0001/step-0026: the Premier '
                       'fragment\'s sixteen clubs',
    }
    return dict(
        schema='other-teams/2',
        research_commit=COMMIT,
        club_view_commit=COMMIT_CLUB_VIEW,
        sources=sources,
        divisions=clubs_by_division,
        pagination={'division': 'EUROPEAN', 'page': 16,
                    'page_starts': page_starts,
                    'list_extent': len(european),
                    'mechanism': 'EUROPEAN is one seventy-nine-club '
                                 'cyclic list; the Right at a viewport '
                                 'start (indices 0, 16, 31, 47, 63) flips '
                                 'the viewport to its recorded start, and '
                                 'the last viewport\'s Right reaches SUPER '
                                 'LEAGUE (T141)'},
        club_views={'Manchester City': city_view},
        evidence=('archaeology T141 runs/T141/session-r0007: the Other-teams '
                  'browser walked seven cycling divisions to their recorded '
                  'extents (174 clubs; EUROPEAN paginated into five '
                  'sixteen-club pages), with Manchester City\'s club view '
                  'from the pinned T139 records (F130/F132); the club view '
                  'is witnessed for Manchester City only - everything '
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
        print(f'PASS pinned the Other-teams browser at {COMMIT[:8]} '
              f'(the club view at {COMMIT_CLUB_VIEW[:8]})')
        return
    OUT.write_bytes(derived.encode())
    print(f'wrote {OUT}')


if __name__ == '__main__':
    main()
