#!/usr/bin/env python3
"""[designed: T307] Confirm native squad contracts and release costs in the browser."""

import argparse
from pathlib import Path
import re
import subprocess
import sys

from playwright.sync_api import expect, sync_playwright

ROOT = Path(__file__).resolve().parents[1]


def verify(page, url, originals, references):
    def click(name, path='respond'):
        with page.expect_response(f'**/api/{path}') as event:
            page.get_by_role('button', name=name, exact=True).click()
        assert event.value.ok, event.value.text()
        return event.value.json()

    def open_game(path):
        page.goto(url)
        for field, file in (('save', path), ('league', originals / 'ENGL-95.DAT'), ('exe', originals / '1-0.EXE')):
            page.locator(f'#{field}-file').set_input_files(file)
        return click('Open career', 'load')

    def save():
        return page.request.get(f'{url}/api/save').body()

    before = (references / 'week-4.1-0').read_bytes()
    open_game(references / 'week-4.1-0')
    club = before[144_577]
    squad = 90_186 + 62 * (club - 1)
    player = 2596
    chosen = next(row + 1 for row in range(20)
                  if int.from_bytes(before[squad + 2 * row:squad + 2 * row + 2], 'little') == player)
    page.get_by_label('Player', exact=True).select_option(str(chosen))
    initial = click('Renew contract', 'squad-action')
    expect(page.get_by_role('heading', name='Squad contract')).to_be_visible()
    click('Next field')
    stale = page.request.post(f'{url}/api/respond', data='"enter"', headers={
        'X-Onenil-Action': '1', 'X-Onenil-Revision': initial['revision'],
    })
    assert stale.status == 409
    click('Cancel negotiation')
    assert save() == before

    click('Renew contract', 'squad-action')
    for _ in range(4):
        click('Next field')
    click('Confirm contract')
    expect(page.locator('#interaction-rows')).to_contain_text('CONTRACT ACCEPTED')
    assert save() == before
    click('Continue')
    ended = click('Continue')
    expiry = 31_371 + 15 * player + 12
    assert ended['interaction'] is None and ended['state']['week'] == 4
    assert save()[expiry] > before[expiry]

    shipped = originals / 'SAVE1.1-0'
    open_game(shipped)
    page.get_by_label('Move player').select_option('12')
    page.get_by_label('Exchange with').select_option('101')
    click('Exchange places', 'swap')
    held = save()
    slot = 144_042 + 0x58
    placed = int.from_bytes(held[slot:slot + 2], 'little')
    assert placed != 0
    page.get_by_label('Player', exact=True).select_option('101')
    click('Release from squad', 'squad-action')
    click('Yes')
    expect(page.locator('#interaction-rows')).to_contain_text('It will cost you')
    click('No')
    assert save() == held
    click('Release from squad', 'squad-action')
    payoff = click('Yes')['interaction']['rows'][0][0]
    cost = int(re.search(r'It will cost you (\d+)', payoff)[1])
    finished = click('Yes')
    after = save()
    assert finished['interaction'] is None and finished['state']['week'] == 0
    assert after[3 + 8 * placed:3 + 8 * placed + 8] == bytes(8)
    pending = 154_447 + 0x3A
    assert int.from_bytes(after[pending:pending + 4], 'little', signed=True) == (
        int.from_bytes(held[pending:pending + 4], 'little', signed=True) + cost)
    with page.expect_download() as downloaded:
        page.get_by_role('link', name='Download save').click()
    assert open_game(downloaded.value.path())['state'] == finished['state']


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--worker', required=True, type=Path)
    parser.add_argument('--originals', required=True, type=Path)
    parser.add_argument('--reference', required=True, type=Path)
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
                    verify(browser.new_page(), url, args.originals, args.reference)
                finally:
                    browser.close()
        finally:
            host.terminate()
            try:
                host.wait(timeout=5)
            except subprocess.TimeoutExpired:
                host.kill()
                host.wait()
    print('PASS: native renewal, cancel and stale handling, release pay-off and save reload')


if __name__ == '__main__':
    main()
