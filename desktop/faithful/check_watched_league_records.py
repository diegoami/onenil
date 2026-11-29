#!/usr/bin/env python3
"""T122: authenticate the real-X11 watched league route and its T121 week."""
import argparse
import hashlib
import json
import re
from pathlib import Path

from capture_lock import capture_lock_digest

ROOT = Path(__file__).resolve().parents[2]
SAVE = ROOT / 'desktop/faithful/fixtures/league-week28.json'
SAVE_SHA = '8f97f0ad04f6e1943483f0f93b0e63fb28f4c2124d8f315645e6d6060db213e3'
WATCHED_TABLE = json.loads((ROOT / 'desktop/faithful/fixtures/league-week28-watched-table.json').read_text())
PAGE_LINES = 18
FIXED_STEPS = ['league-main', 'configuration', 'main-after-configuration', 'preparation',
               'preparing', 'interval-kickoff', 'half-time', 'bench', 'match-squad',
               'exchange-refused', 'bench-after-refusal', 'resuming', 'second-half',
               'full-whistle', 'history-open', 'full-time', 'cash-flow', 'transfer-news',
               'management-after-week', 'watched-tables', 'watched-results']
SHOTS = ['league-main', 'configuration-watch-on', 'preparation', 'interval-kickoff',
         'half-time', 'match-squad', 'exchange-refused', 'full-time', 'cash-flow',
         'transfer-news', 'management-after-week', 'watched-tables', 'watched-results']


def sha(data):
    return hashlib.sha256(data).hexdigest()


def stitch(pages):
    """Rebuild the reached action list from the recorded abutting pages."""
    lines = {}
    for top in sorted(pages):
        for offset, line in enumerate(pages[top]):
            lines[top + offset] = line
    return [lines[offset] for offset in sorted(lines)]


def check(path):
    record = json.loads(path.read_text())
    assert record['schema'] == 'watched-league-window-check/1'
    assert record['status'] == 'passed' and record['error'] is None and not record['stderr']
    assert re.fullmatch(r'[0-9a-f]{40}', record['producer'])
    capture_lock_digest(record)
    assert re.fullmatch(r'[0-9a-f]{64}', record['binary_sha256'])
    assert re.fullmatch(r'[0-9a-f]{64}', record['font_sha256'])
    assert sha(SAVE.read_bytes()) == SAVE_SHA == record['save_sha256']
    assert record['screenshots']
    for shot in record['screenshots']:
        image = path.parent / shot['path']
        assert image.exists() and sha(image.read_bytes()) == shot['sha256']
    assert [shot['name'] for shot in record['screenshots']] == SHOTS

    steps = record['steps']
    names = [step['name'] for step in steps]
    fixed = [name for name in names if not name.startswith('history-page-')]
    assert fixed == FIXED_STEPS, names
    states = {step['name']: step['state'] for step in steps}
    played_missing = lambda campaign: campaign.get('league_played') is None

    main = states['league-main']
    assert main['screen'] == 'Main' and main['watch_match'] is True
    campaign = main['campaign']
    assert campaign['week_index'] == 54 and campaign['cash'] == 1_045_060
    assert campaign['next_fixture']['slot'] == 55
    assert campaign['next_fixture']['opponent_name'] == 'Chelsea'
    assert campaign['prepared_fixture']['name'] == 'Newcastle Utd'
    assert played_missing(campaign)

    assert states['configuration']['screen'] == 'Configuration'
    assert states['configuration']['watch_match'] is True
    assert states['main-after-configuration']['screen'] == 'Main'
    assert states['preparation']['screen'] == 'Preparation'

    preparing = states['preparing']
    assert preparing['screen'] == 'Preparing'
    assert preparing['live_worker'] is True and preparing['resuming'] is False
    assert preparing['watch_match'] is True

    kickoff = states['interval-kickoff']
    assert kickoff['screen'] == 'Pitch' and kickoff['phase'] == 'FirstHalf'
    assert kickoff['score'] == [0, 0] and kickoff['clock'] == 0
    assert kickoff['players'] == 22
    assert kickoff['match_clubs'] == ['Blackburn R', 'Newcastle Utd']
    assert played_missing(kickoff['campaign'])

    half = states['half-time']
    assert half['screen'] == 'HalfTime' and half['score'] == [0, 0]
    assert played_missing(half['campaign'])

    assert states['bench']['screen'] == 'Bench'
    squad = states['match-squad']
    assert squad['screen'] == 'MatchSquad' and squad['squad_open'] is True
    assert played_missing(squad['campaign'])
    refused = states['exchange-refused']
    assert refused['screen'] == 'MatchSquad' and refused['squad_open'] is True
    assert 'no replacement' in refused['message']
    assert played_missing(refused['campaign'])
    assert states['bench-after-refusal']['screen'] == 'Bench'
    assert states['bench-after-refusal']['squad_open'] is False

    resuming = states['resuming']
    assert resuming['screen'] == 'Preparing' and resuming['resuming'] is True
    second = states['second-half']
    assert second['screen'] == 'Pitch' and second['phase'] == 'SecondHalf'
    whistle = states['full-whistle']
    assert whistle['screen'] == 'Pitch'

    # The history pages: consecutive descending pages of PAGE_LINES lines from
    # the opening (newest) page down to 0, stitched into one action list.
    pages = {step['state']['history_top']: step['state']['visible_history']
             for step in steps if step['name'].startswith('history-page-')}
    assert len(pages) == len([n for n in names if n.startswith('history-page-')])
    opened = states['history-open']
    assert opened['screen'] == 'History'
    tops = sorted(pages)
    assert tops[-1] == opened['history_top'] > 0
    descending = list(reversed(tops))
    for previous, current in zip(descending, descending[1:]):
        expected = previous - PAGE_LINES if previous >= PAGE_LINES else 0
        assert current == expected
    assert tops[0] == 0
    history = stitch(pages)
    for top in tops:
        assert pages[top] == history[top:top + len(pages[top])]
    # The witnessed watched match: the three goals, no substitution, both
    # whistles — the unwitnessed identity renders by its id.
    assert [line for line in history if 'Goal!' in line] == [
        '56 Goal! G Le Saux scores.', '79 Goal! S Howey scores.', '83 Goal! #2436 scores.']
    assert not [line for line in history if ' replaces ' in line]
    assert [line for line in history if 'referee ends' in line] == [
        '46 The referee ends the first half.', '91 The referee ends the match.']
    assert history[0] == '0 P Warhurst wins the coin toss.'
    assert history[1] == '0 P Warhurst gets ready for kickoff.'

    full = states['full-time']
    assert full['screen'] == 'FullTime' and full['score'] == [1, 2]
    assert full['clock'] == 91 and full['players'] == 22
    assert full['events'] == len(history) == 840
    assert full['match_clubs'] == ['Blackburn R', 'Newcastle Utd']
    assert played_missing(full['campaign'])

    # The commit: T121's watched transaction, once, with the T102 gate totals
    # and the unchanged following fixture.
    cash = states['cash-flow']
    assert cash['screen'] == 'CashFlow' and campaign_of(cash)['cash'] == 1_691_393
    played = campaign_of(cash)['league_played']
    assert played['score'] == [1, 2] and played['native_return'] == '0AB9:EBE2'
    assert played['prepared']['name'] == 'Newcastle Utd'
    assert campaign_of(cash)['week_index'] == 54
    assert campaign_of(cash)['next_fixture']['slot'] == 55
    assert campaign_of(cash)['next_fixture']['opponent'] == 103
    assert campaign_of(cash)['next_fixture']['opponent_name'] == 'Chelsea'

    news = states['transfer-news']
    assert news['screen'] == 'TransferNews'
    management = states['management-after-week']
    assert management['screen'] == 'Main'
    after = campaign_of(management)
    assert after['cash'] == 1_691_393
    assert after['league_played']['score'] == [1, 2]
    assert after['next_fixture']['opponent_name'] == 'Chelsea'

    # The watched tables and results are the T121 model projection.
    tables = states['watched-tables']
    assert tables['screen'] == 'LeagueTables' and tables['league_division'] == 0
    assert tables['league_played'] == WATCHED_TABLE
    rows = {(row['club']): (row['position'], row['row']['goals_against'], row['row']['goals_for'])
            for row in tables['league_played']['rows']}
    assert rows['Newcastle Utd'][0] == 1 and rows['Newcastle Utd'][1] == 31
    assert rows['Blackburn R'][0] == 2 and rows['Blackburn R'][2] == 61
    results = states['watched-results']
    assert results['screen'] == 'LeagueResults'
    assert results['league_played'] == WATCHED_TABLE
    assert {'home': 'Newcastle Utd', 'away': 'Blackburn R', 'home_goals': 2, 'away_goals': 1} \
        in results['league_played']['results']


def campaign_of(state):
    campaign = state['campaign']
    assert 'league_played' in campaign
    return campaign


p = argparse.ArgumentParser()
p.add_argument('record', type=Path)
args = p.parse_args()
check(args.record)
print('ok', args.record)
