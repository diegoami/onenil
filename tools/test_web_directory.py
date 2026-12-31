#!/usr/bin/env python3
"""[designed: T305] Check browser scout filters, bidding and club applications."""

import argparse
from pathlib import Path
import re
import subprocess
import sys

from playwright.sync_api import expect, sync_playwright

ROOT = Path(__file__).resolve().parents[1]


def verify(page, url, originals):
    source = originals / 'SAVE1.1-0'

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

    before = source.read_bytes()
    open_game(source)
    page.get_by_text('Search conditions', exact=True).click()
    goalkeeper = page.locator('#scout-conditions').get_by_role('button', name=re.compile('^goalkeeper$', re.I))
    expect(goalkeeper).to_have_attribute('aria-pressed', 'false')
    with page.expect_response('**/api/manage') as edited:
        goalkeeper.click()
    assert edited.value.ok
    expect(goalkeeper).to_have_attribute('aria-pressed', 'true')
    changed = save()
    assert changed[144_042 + 0x83 + 37 + 8] == 1
    found = click('Search for players', 'scout-search')['scout_search']
    assert found and save() == changed
    expect(page.get_by_label('Market', exact=True)).to_have_value('2')
    page.get_by_label('Transfer-listed player').select_option(str(found[0]['id']))
    assert click('Open bid', 'bid')['interaction']['title'] in ('Transfer bid', 'Transfer notice')
    click('Cancel transfer')
    assert save() == changed

    open_game(source)
    for accept in (False, True):
        available = click('Club jobs', 'jobs')['jobs']
        assert any(club['id'] == 2 for club in available)
        page.get_by_label('Apply to a club').select_option('2')
        pending = click('Apply for job', 'apply-job')
        assert [action for action, _ in pending['interaction']['actions']] == ['accept', 'decline']
        assert save() == before
        state = click('Accept job' if accept else 'Decline')
        assert state['interaction'] is None and state['state']['week'] == 0
        assert save()[144_577] == (2 if accept else before[144_577])
    with page.expect_download() as downloaded:
        page.get_by_role('link', name='Download save').click()
    assert open_game(downloaded.value.path())['state'] == state['state']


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
    print('PASS: scout conditions, results and bid; job decline, acceptance and save reload')


if __name__ == '__main__':
    main()
