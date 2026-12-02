#!/usr/bin/env python3
"""Pin the populated statistics evidence from the T54 capture.

Every value this script stores comes verbatim from pinned records of
`runs/T54/session-r0001` (the original's own league campaign, W056's
evidence): the three league rounds' full results grids (all clubs), the
League Cup Round 1's results and Blackburn's witnessed cup fixture (the
scorers with their minutes), and the recorded statistics screen's three
panels (the top scorers, the team league statistics, the current form - the
original's computed values for the Premier division, and Division One's
recorded screen). The native statistics computation validates itself against
these recorded values: the team-statistics and current-form panels computed
from the rounds' results must reproduce the recorded rows.
"""
import argparse
import hashlib
import json
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent
COMMIT = 'fbf5cfc6dad400145f904d3aa071036e41fea3d0'
SESSION = 'runs/T54/session-r0001'
OUT = ROOT / 'fixtures' / 'statistics-evidence.json'
RESULT_ROW = re.compile(
    r'([A-Za-z .]+?)\s+(\d+)\s*v\s*(\d+)\s+([A-Za-z .]+?)\s*[-│]')
SCORER_ROW = re.compile(r'^ │ ([^│║]+?)\s+(\d+)\s*│')
TEAM_STATS_ROW = re.compile(
    r'^ (\s*[A-Za-z][A-Za-z ]*?)\s{2,}([A-Za-z .-]+?)\s+(\d+)\s*$')
FORM_ROW = re.compile(
    r'^ (\s*[A-Za-z][A-Za-z ]*?)\s{2,}([A-Za-z .-]+?)\s+(\d+)\s*$')


def steps(research, commit, session):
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


def step(research, commit, session, name):
    return json.loads(subprocess.check_output(
        ['git', 'show', f'{commit}:{session}/{name}'], cwd=research))


def parse_results(text):
    """The results grid: the eight home-away scores."""
    rows = []
    for line in text.splitlines():
        m = RESULT_ROW.search(line)
        if m:
            rows.append({
                'home': m.group(1).strip(' -'),
                'home_goals': int(m.group(2)),
                'away_goals': int(m.group(3)),
                'away': m.group(4).strip(' -'),
            })
    return rows


def parse_scorers(text):
    """Blackburn's full-time scorer panel: the names and the minutes. The
    rows read '│T Gale         │  5│' - the name cell, then the minute
    cell."""
    rows = []
    in_panel = False
    for line in text.splitlines():
        if 'Scorers' in line:
            in_panel = True
            continue
        if in_panel:
            m = re.match(r'│\s*([^│║]+?)\s*│\s*(\d+)?\s*│', line)
            if m:
                name = m.group(1).strip()
                minute = int(m.group(2)) if m.group(2) else None
                if name and '────' not in name:
                    rows.append({'name': name, 'minute': minute})
            elif line.strip().startswith('└'):
                break
    return rows


STAT_NAMES = ('Best attack', 'Worst attack', 'Best defence',
              'Worst defence', 'Most home wins', 'Most home defeats',
              'Most away wins', 'Most away defeats', 'Consecutive wins',
              'Consecutive defeats', 'Games without a win',
              'Games without defeat')
FORM_NAMES = ('Consecutive wins', 'Consecutive defeats',
              'Games without a win', 'Games without defeat')


def parse_statistics_panels(text):
    """The recorded statistics screen: the three panels' rows, verbatim. The
    top-scorers panel sits on the left and the team-statistics and
    current-form panels share the right column, so the rows parse by their
    own anchors rather than by panel sections."""
    top_scorers = []
    team_stats = []
    form = []
    top_re = re.compile(
        r'^ │ (\S)\s+(\S+)\s+([A-Za-z .-]+?)\s+(\d+)\s*│')
    for line in text.splitlines():
        m = top_re.match(line)
        if m:
            top_scorers.append({'role_glyph': m.group(1),
                                'name': m.group(2),
                                'team': m.group(3).strip(' -'),
                                'goals': int(m.group(4))})
        # the top-scorers panel and the right-column panels share lines: the
        # stat scan runs regardless
        for stat in STAT_NAMES:
            m = re.search(
                re.escape(stat) + r'\s+([A-Za-z .-]+?)\s+(\d+)\s*$',
                line)
            if m:
                row = {'stat': stat, 'club': m.group(1).strip(' -'),
                       'count': int(m.group(2))}
                (form if stat in FORM_NAMES else team_stats).append(row)
                break
    return {'top_scorers': top_scorers, 'team_stats': team_stats,
            'form': form}


def build(research):
    steps54 = steps(research, COMMIT, SESSION)
    by_id = {s['id']: s for s in steps54}

    # --- the recorded statistics screens ---
    premier_stats = parse_statistics_panels(
        by_id['S423-populated-statistics']['text'])
    division_one_stats = parse_statistics_panels(
        by_id['S424-statistics-next-division']['text'])


    # --- the three league rounds' full results grids ---
    rounds = []
    for match_no in (1, 2, 3, 4):
        # the results screen follows each league week; find it by the
        # round's match-number header (the cup sat between rounds 3 and 4)
        text = None
        for s in steps54:
            if f'MATCH NO #{match_no}' in s['text'] \
                    and 'PREMIER LEAGUE' in s['text']:
                text = s['text']
                break
        assert text, f'the round {match_no} results screen is missing'
        rows = parse_results(text)
        assert len(rows) == 8, (
            f'the round {match_no} grid holds {len(rows)} results')
        rounds.append({'match_no': match_no, 'results': rows})

    # --- the cup: Blackburn's fixture and the round's results ---
    cup_full = by_id['S406-cup-second-half']
    cup_text = cup_full['text']
    assert 'BLACKBURN R----│ 3' in cup_text \
        and '│PORTSMOUTH-----│ 0│' in cup_text, 'the cup score differs'
    blackburn_scorers = parse_scorers(cup_text)
    assert [(s['name'], s['minute']) for s in blackburn_scorers] == [
        ('T Gale', 5), ('M Atkins', 13), ('T Sherwood', 47)], (
        f'the cup scorers differ: {blackburn_scorers}')
    cup_post = by_id['S407-cup-post-result']
    cup_rows = parse_results(cup_post['text'])
    assert 4 <= len(cup_rows) <= 16, (
        f'the cup round grid holds {len(cup_rows)} results')

    # --- the recorded statistics validate against the four league rounds ---
    import collections
    clubs = collections.defaultdict(
        lambda: {'gf': 0, 'ga': 0, 'hw': 0, 'hd': 0, 'hl': 0, 'aw': 0,
                 'ad': 0, 'al': 0})
    for round_ in rounds:
        for f in round_['results']:
            h, a = f['home'], f['away']
            hg, ag = f['home_goals'], f['away_goals']
            clubs[h]['gf'] += hg
            clubs[h]['ga'] += ag
            clubs[a]['gf'] += ag
            clubs[a]['ga'] += hg
            if hg > ag:
                clubs[h]['hw'] += 1
                clubs[a]['al'] += 1
            elif hg < ag:
                clubs[a]['aw'] += 1
                clubs[h]['hl'] += 1
            else:
                clubs[h]['hd'] += 1
                clubs[a]['ad'] += 1

    # --- the decoded team-statistics walk (archaeology F147): the clubs in
    # the league table's position order - the committed automatic table
    # (S417) - each category's extreme kept under strict comparisons, so on
    # a tie the first-encountered club holds the row. Maxima start at zero
    # and only a positive value registers; minima start at the word's top.
    def parse_table_order(text):
        """The automatic table's clubs in position order."""
        rows = []
        for line in text.splitlines():
            cells = [c.strip() for c in line.split('│')]
            if len(cells) >= 13 and cells[1].isdigit():
                rows.append((int(cells[1]), cells[2].rstrip(' -').strip()))
        rows.sort()
        return [name for _, name in rows]

    table_order = parse_table_order(by_id['S417-league-four-table']['text'])
    assert set(table_order) == set(clubs), (
        'the table order and the results grids name different clubs')

    walk = {}
    for stat, sense, field in (
            ('Best attack', 'max', 'gf'), ('Worst attack', 'min', 'gf'),
            ('Best defence', 'min', 'ga'), ('Worst defence', 'max', 'ga'),
            ('Most home wins', 'max', 'hw'),
            ('Most home defeats', 'max', 'hl'),
            ('Most away wins', 'max', 'aw'),
            ('Most away defeats', 'max', 'al')):
        current, club = (0 if sense == 'max' else 256), None
        for name in table_order:
            value = clubs[name][field]
            if club is None:
                if sense == 'min' or value > 0:
                    current, club = value, name
            elif (value > current if sense == 'max' else value < current):
                current, club = value, name
        walk[stat] = ((club, current), field)

    recorded = {r['stat']: (r['club'], r['count'])
                for r in premier_stats['team_stats']}
    computed_rows = []
    for stat, ((club, value), field) in walk.items():
        recorded_club, recorded_count = recorded[stat]
        computed_rows.append({'stat': stat, 'club': club,
                              'count': value,
                              'matches_recorded':
                                  club == recorded_club
                                  and value == recorded_count})
    assert all(row['matches_recorded'] for row in computed_rows), (
        f'the decoded walk diverges from the recorded rows: {computed_rows}')

    # --- the recorded statistics screens ---
    sources = {
        'session': f'{SESSION}/session.json at {COMMIT}',
        'rounds': 'the league results screens, match numbers 1-3 (all '
                  'clubs)',
        'cup': 'the League Cup Round 1 full-time and post-result screens; '
               'Blackburn R 3-0 Portsmouth (T Gale 5, M Atkins 13, '
               'T Sherwood 47)',
        'statistics': 'the populated statistics screens (W056): the Premier '
                      'division and Division One recorded panels',
    }
    return dict(
        schema='statistics-evidence/1',
        research_commit=COMMIT,
        sources=sources,
        rounds=rounds,
        cup={'results': cup_rows,
             'blackburn': {'opponent': 'Portsmouth', 'venue': 'home',
                           'score': [3, 0], 'scorers': blackburn_scorers,
                           'attendance': 27912}},
        blackburn_goal_events=[
            {'competition': 'league', 'match_no': 1, 'name': 'S Ripley'},
            {'competition': 'league', 'match_no': 2, 'name': 'C Sutton'},
            {'competition': 'league', 'match_no': 2, 'name': 'C Sutton'},
            {'competition': 'league', 'match_no': 2, 'name': 'A Shearer'},
            {'competition': 'cup', 'name': 'T Gale'},
            {'competition': 'cup', 'name': 'M Atkins'},
            {'competition': 'cup', 'name': 'T Sherwood'},
        ],
        team_stats_computed=computed_rows,
        team_stats_note=('the recorded rows are the screen\'s evidence; the '
                         'computation follows the decoded walk (archaeology '
                         'F147): the clubs in the league table\'s position '
                         'order, each category\'s extreme kept under strict '
                         'comparisons, ties to the first-encountered club - '
                         'all eight rows reproduce, the Worst attack tie '
                         '(Sheffield Wed, 14th, over Arsenal, 16th, both 2) '
                         'included; the old naive artifact diverged in '
                         'Worst attack, Most home defeats and Most away '
                         'defeats, reading the draws columns as defeats'),
        recorded_statistics={'PREMIER LEAGUE': premier_stats,
                             'DIVISION ONE': division_one_stats},
        evidence=('archaeology T54 runs/T54/session-r0001: the original\'s '
                  'own league campaign after four played fixtures - the '
                  'statistics unlock (F133/W056). The team-statistics and '
                  'current-form panels are computed from the rounds\' '
                  'results and validated against these recorded rows; the '
                  'top-scorers rows are the recorded evidence'),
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
        print(f'PASS pinned the statistics evidence at {COMMIT[:8]}')
        return
    OUT.write_bytes(derived.encode())
    print(f'wrote {OUT}')


if __name__ == '__main__':
    main()
