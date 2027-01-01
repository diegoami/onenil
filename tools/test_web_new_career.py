#!/usr/bin/env python3
"""[designed: T301] Compare a browser's new game and four weeks with the native builder."""

import argparse
import os
from pathlib import Path
import subprocess
import sys

from playwright.sync_api import expect, sync_playwright

ROOT = Path(__file__).resolve().parents[1]


def verify(page, url, originals, reference):
    page.goto(url)

    def inputs():
        page.locator('#league-file').set_input_files(originals / 'ENGL-95.DAT')
        page.locator('#exe-file').set_input_files(originals / '1-0.EXE')
        page.locator('#rules').select_option('original')

    def click(name, path):
        with page.expect_response(f'**/api/{path}') as event:
            page.get_by_role('button', name=name, exact=True).click()
        assert event.value.ok, event.value.text()
        return event.value.json()

    def save():
        return page.request.get(f'{url}/api/save').body()

    inputs()
    setup = click('Start new career', 'new')
    assert setup['state'] is None
    assert page.request.get(f'{url}/api/save').status == 404
    page.reload()
    expect(page.get_by_role('heading', name='Choose your club')).to_be_visible()
    page.locator('#setup-club').select_option('130')
    page.locator('#setup-manager').fill('B Test')
    page.locator('#setup-country').select_option(label='FRANCE')
    created = click('Create career', 'create')
    assert created['setup'] is None and created['state']['week'] == 0
    expect(page.locator('#manager-name')).to_have_text('Test')
    assert save() == (reference / 'week-0.1-0').read_bytes()

    for week in range(1, 5):
        completed = click('Play quick week', 'play')
        assert completed['state']['week'] == week
        assert save() == (reference / f'week-{week}.1-0').read_bytes(), week

    before = save()
    inputs()
    next_setup = click('Start new career', 'new')
    stale = page.request.post(f'{url}/api/create',
        data={'club': 130, 'manager': '', 'nationality': 0},
        headers={'X-Onenil-Action': '1', 'X-Onenil-Revision': setup['setup_revision']})
    assert stale.status == 409
    assert click('Cancel setup', 'discard-setup')['state']['week'] == 4
    page.locator('#league-file').set_input_files({
        'name': 'INVALID.DAT', 'mimeType': 'application/octet-stream', 'buffer': b'invalid',
    })
    with page.expect_response('**/api/new') as event:
        page.get_by_role('button', name='Start new career').click()
    assert event.value.status == 409
    assert save() == before and next_setup['setup_revision'] != setup['setup_revision']


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--worker', required=True, type=Path)
    parser.add_argument('--originals', required=True, type=Path)
    parser.add_argument('--reference', required=True, type=Path)
    parser.add_argument('--chromium', default='/usr/bin/chromium')
    args = parser.parse_args()
    command = [sys.executable, str(ROOT / 'tools/play_web_career.py'), '--port', '0',
               '--worker', str(args.worker.resolve(strict=True))]
    with subprocess.Popen(command, stdout=subprocess.PIPE, text=True,
                          env=dict(os.environ, ONENIL_NEW_GAME_CLOCKS='12:29,10:00')) as host:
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
    print('PASS: new career without a save, weeks zero through four match native, stale setup and cancellation preserve the save')


if __name__ == '__main__':
    main()
