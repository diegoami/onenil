#!/usr/bin/env python3
"""[designed: T303] Run the browser market through a refusal and a purchase."""

import argparse
from pathlib import Path
import subprocess
import sys

from playwright.sync_api import expect, sync_playwright

ROOT = Path(__file__).resolve().parents[1]


def verify(page, url, originals):
    source = originals / 'SAVE1.1-0'

    def open_game(path):
        page.goto(url)
        for field, file in (('save', path), ('league', originals / 'ENGL-95.DAT'), ('exe', originals / '1-0.EXE')):
            page.locator(f'#{field}-file').set_input_files(file)
        return click('Open career', 'load')

    def click(name, path='respond'):
        with page.expect_response(f'**/api/{path}') as event:
            page.get_by_role('button', name=name, exact=True).click()
        assert event.value.ok, event.value.text()
        return event.value.json()

    def save():
        return page.request.get(f'{url}/api/save').body()

    before = source.read_bytes()
    open_game(source)
    page.get_by_label('Player', exact=True).select_option('1')
    click('List for transfer', 'manage')
    raw_club = before[144_577]
    club_offset = 90_186 + 62 * (raw_club - 1)
    player = int.from_bytes(before[club_offset:club_offset + 2], 'little')
    contract_flag = 31_371 + 15 * player + 13
    assert save()[contract_flag] == 2
    click('Remove transfer listing', 'manage')
    assert save()[contract_flag] == 0

    starting = open_game(source)
    response = click('Transfer market', 'market')
    assert response['revision'] == starting['revision'] and save() == before
    catalogue = response['transfer_market']
    assert catalogue['domestic'] and catalogue['foreign']
    page.get_by_label('Market', exact=True).select_option('0')
    expect(page.locator('#market-player option')).to_have_count(len(catalogue['foreign']) + 1)
    page.get_by_label('Market', exact=True).select_option('1')
    player = catalogue['domestic'][0]['id']
    page.get_by_label('Transfer-listed player').select_option(str(player))
    first = click('Open bid', 'bid')
    assert first['interaction']['title'] == 'Transfer bid'
    click('Lower by larger step')
    stale = page.request.post(f'{url}/api/respond', data='"enter"', headers={
        'X-Onenil-Action': '1', 'X-Onenil-Revision': first['revision'],
    })
    assert stale.status == 409
    click('Lower by larger step')
    click('Submit bid')
    expect(page.locator('#interaction-rows')).to_contain_text('refused this offer')
    click('Cancel transfer')
    assert save() == before

    click('Transfer market', 'market')
    page.get_by_label('Transfer-listed player').select_option(str(player))
    click('Open bid', 'bid')
    opened = click('Submit bid')
    assert opened['interaction']['title'] == 'Transfer contract'
    for _ in range(4):
        click('Next field')
    answer = click('Confirm contract')
    assert 'ACCEPTED' in ' '.join(text for text, _ in answer['interaction']['rows']).upper()
    assert save() == before
    click('Continue')
    completed = click('Continue')
    assert completed['interaction'] is None and completed['state']['week'] == 0
    assert save()[3 + 8 * player] == raw_club
    with page.expect_download() as downloaded:
        page.get_by_role('link', name='Download save').click()
    exported = downloaded.value.path()
    assert open_game(exported)['state'] == completed['state']
    assert save()[3 + 8 * player] == raw_club


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--worker', required=True, type=Path)
    parser.add_argument('--originals', required=True, type=Path)
    parser.add_argument('--chromium', default='/usr/bin/chromium')
    args = parser.parse_args()
    command = [sys.executable, str(ROOT / 'tools/play_web_career.py'), '--port', '0',
               '--worker', str(args.worker.resolve(strict=True))]
    with subprocess.Popen(command, stdout=subprocess.PIPE, text=True) as host:
        try:
            url = host.stdout.readline().strip().split()[-1]
            with sync_playwright() as playwright:
                browser = playwright.chromium.launch(executable_path=args.chromium)
                try:
                    verify(browser.new_page(), url, args.originals)
                finally:
                    browser.close()
        finally:
            host.terminate()
            try:
                host.wait(timeout=5)
            except subprocess.TimeoutExpired:
                host.kill()
    print('PASS: both markets, listing, native refusal, accepted contract, cancellation and reload')


if __name__ == '__main__':
    main()
