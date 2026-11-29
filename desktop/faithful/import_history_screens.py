#!/usr/bin/env python3
"""Pin the history chapter's recorded screens from the archaeology T53 evidence.

Every line this script stores comes verbatim from a pinned record of
`runs/T53/session-r0001` (W043/W044/W045): the two refusal notices, the empty
PLAYER TRANSFER HISTORY page and the three recorded team-history panels
(Blackburn R, Manchester Utd, Aston Villa). Movement edges carry only what the
capture performed: Down Blackburn->Manchester Utd and Right Manchester
Utd->Aston Villa; the reverses are derived in the Rust browser, never stored.
"""
import argparse
import hashlib
import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent
COMMIT = 'b815a525553359fda1cdda9993650296dea81bf8'
SESSION = 'runs/T53/session-r0001'
RECORDS = [
    ('step-0013.json', 'd0b8d3c0ce39c1c86c1362f4eac299e476b9899dc2631c96df11b072d08098dc'),
    ('step-0016.json', '171a173b471735009d09a652b58011914f6625b78fb3e602a13f93446aa39f47'),
    ('step-0018.json', '4ae1d4f72c7b05968efffcc411d671a31d50f906b9e91bf7b166be1acfe1ba8a'),
    ('step-0019.json', 'cc7c50532d508ed3f79a71db2afc684b815a5f98b7f7af7f9a30fee4b0e608d1'),
    ('step-0020.json', 'c5f1a14ba33a0d996306e2df15c556ba6f20e514cad579faeecb61e4ab5934ec'),
    ('step-0023.json', '116c89de75d4b218fa8914b04ffc5c42d534d3e0bbbc431523e84964e4dcb153'),
]
STATISTICS_REFUSAL = 'Not available until after league match #4 : hit any key'
SEASONAL_REFUSAL = 'No history available until a full season is completed : hit any key'
OUT = ROOT / 'fixtures' / 'history-screens.json'


def read(research, name):
    """The record's bytes at the pinned commit, checked against the pinned digest."""
    path = f'{SESSION}/{name}'
    raw = subprocess.check_output(['git', 'show', f'{COMMIT}:{path}'], cwd=research)
    digest = dict(RECORDS)[name]
    assert hashlib.sha256(raw).hexdigest() == digest, path
    return json.loads(raw)


def notice_line(text, expected):
    """The recorded notice line: the last non-empty line of its capture."""
    lines = [line.strip() for line in text.splitlines() if line.strip()]
    assert lines[-1] == expected, (lines[-1], expected)
    return lines[-1]


def verbatim(text):
    """The recorded screen's own lines, unchanged."""
    return text.splitlines()


def build(research):
    statistics = read(research, 'step-0013.json')
    transfer = read(research, 'step-0016.json')
    blackburn = read(research, 'step-0018.json')
    manchester = read(research, 'step-0019.json')
    villa = read(research, 'step-0020.json')
    seasonal = read(research, 'step-0023.json')

    refusal = notice_line(statistics['text'], STATISTICS_REFUSAL)
    seasonal_refusal = notice_line(seasonal['text'], SEASONAL_REFUSAL)
    assert 'Statistics' in statistics['text'] and 'Seasonal history' in statistics['text']
    assert 'PLAYER TRANSFER HISTORY' in transfer['text']
    assert 'team histories' in transfer['text'] and 'Esc-exit' in transfer['text']

    panels = [
        ('premier-blackburn', 'PREMIER LEAGUE', 'Blackburn R', blackburn,
         {'down': 'premier-manchester-utd'},
         ('A Shearer', 'N Marker', '33', '111')),
        ('premier-manchester-utd', 'PREMIER LEAGUE', 'Manchester Utd', manchester,
         {'right': 'division-one-aston-villa'},
         ('B McLair', '121', '204')),
        ('division-one-aston-villa', 'DIVISION ONE', 'Aston Villa', villa,
         {},
         ('D Atkinson', 'P McGrath', '57', '184')),
    ]
    team_screens = []
    for identifier, division, club, record, edges, markers in panels:
        assert division in record['text'] and club in record['text'], identifier
        for marker in markers:
            assert marker in record['text'], (identifier, marker)
        team_screens.append(dict(
            id=identifier,
            division=division,
            club=club,
            lines=verbatim(record['text']),
            **edges,
        ))

    value = dict(
        schema='history-screens/1',
        research_commit=COMMIT,
        source_sha256={f'{SESSION}/{name}': digest for name, digest in RECORDS},
        statistics_refusal=refusal,
        seasonal_refusal=seasonal_refusal,
        transfer_history=dict(lines=verbatim(transfer['text'])),
        team_screens=team_screens,
        evidence=(
            'archaeology T53 runs/T53/session-r0001 steps 0013/0016/0018/0019/0020/0023 '
            '(W043/W044/W045) at b815a52; the supplied save has played no league match, '
            'so every league counter and NOW value is 0'
        ),
    )
    return (json.dumps(value, indent=2) + '\n').encode()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--research-root', type=Path, required=True)
    parser.add_argument('--build', action='store_true')
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    raw = build(args.research_root)
    if args.build:
        OUT.parent.mkdir(parents=True, exist_ok=True)
        with OUT.open('xb') as handle:
            handle.write(raw)
    else:
        assert OUT.read_bytes() == raw, 'fixture differs from the captured history screens'
    print(f'PASS pinned history screens at {COMMIT[:8]}')


if __name__ == '__main__':
    main()
