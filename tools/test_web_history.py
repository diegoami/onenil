#!/usr/bin/env python3
"""[designed: T308] Browse the original-format season archive from a real rollover."""

import argparse
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

from playwright.sync_api import expect, sync_playwright

ROOT = Path(__file__).resolve().parents[1]


def verify(page, url, originals, references, launch):
    def click(name, path='respond'):
        with page.expect_response(f'**/api/{path}') as event:
            page.get_by_role('button', name=name, exact=True).click()
        assert event.value.ok, event.value.text()
        return event.value.json()

    def files():
        page.locator('#league-file').set_input_files(originals / 'ENGL-95.DAT')
        page.locator('#exe-file').set_input_files(originals / '1-0.EXE')

    def save():
        return page.request.get(f'{url}/api/save').body()

    before = references / 'week-57.1-0'
    page.goto(url)
    files()
    page.locator('#save-file').set_input_files(before)
    page.locator('#rules').select_option('original')
    click('Open career', 'load')
    page.get_by_label('Ask about weekly decisions').check()
    state = click('Play quick week', 'play')
    for _ in range(100):
        prompt = state['interaction']
        if not prompt:
            break
        actions = dict(prompt['actions'])
        if prompt['title'] == 'Season archive':
            choice = 'yes'
        else:
            choice = next(choice for choice in ('continue', 'no', 'enter', 'escape') if choice in actions)
        state = click(actions[choice])
    assert state['interaction'] is None and state['season_archive']
    live = save()
    assert live == (references / 'week-58.1-0').read_bytes()

    with page.expect_download() as downloaded:
        page.get_by_role('link', name='Download season archive').click()
    archive = downloaded.value.path()
    data = archive.read_bytes()
    assert data[144_042] == 57
    opened = click('View saved archive', 'view-archive')
    history = opened['history']
    assert history['season'][1] == state['state']['season'][0]
    assert opened['state'] == state['state'] and opened['save_revision'] == state['save_revision']
    assert len(history['tables']) == 5 and len(history['clubs']) == 176
    assert history['tables'][0]['rows'][0]['played'] == 30
    expect(page.get_by_role('table', name='Archived league tables').locator('tbody tr')).to_have_count(16)
    page.locator('#archive-division').select_option('5')
    expect(page.locator('#archive-table-rows tr')).to_have_count(16)
    expect(page.get_by_role('button', name='Play quick week')).to_be_hidden()

    page.locator('#archive-view').select_option('calendar')
    managed = history['managed']
    club = next(club for club in history['clubs'] if club['id'] == managed)
    game = next(game for game in club['calendar'] if game['score'])
    offset = 133_834 + 58 * (managed - 1) + game['week'] - 1
    packed = data[offset]
    expect(page.locator(f'#archive-calendar-rows [data-week="{game["week"]}"] [data-score]')).to_have_text(
        f'{packed & 15}–{packed >> 4}')

    page.locator('#archive-view').select_option('squad')
    page.locator('#archive-club').select_option(str(managed))
    offset = 90_186 + 62 * (managed - 1)
    count = sum(data[i:i + 2] != bytes(2) for i in range(offset, offset + 40, 2))
    expect(page.locator('#archive-squad-rows tr')).to_have_count(count)
    page.locator('#archive-view').select_option('record')
    record = 146_351 + 46 * (managed - 1)
    for label, value in (
        ('Most league points', data[record + 9]),
        ('Most league goals', int.from_bytes(data[record + 10:record + 12], 'little')),
        ('Domestic cups won', data[record + 6]),
        ('European cups won', data[record + 8]),
        ('Longest unbeaten run', data[record + 0x12]),
    ):
        row = page.locator('#archive-record-rows tr').filter(has_text=label)
        expect(row.locator('td').last).to_have_text(str(value))
    page.locator('#archive-view').select_option('scorers')
    expect(page.locator('#archive-scorer-rows tr')).to_have_count(20)
    page.locator('#archive-view').select_option('cups')
    page.locator('#archive-cup').select_option('4')
    assert page.locator('#archive-cup-rows tr').count() > 20

    rejected = page.request.post(f'{url}/api/play', headers={
        'X-Onenil-Action': '1', 'X-Onenil-Revision': opened['revision'],
    })
    assert rejected.status == 409 and save() == live
    assert click('Close past season', 'close-history')['history'] is None
    assert save() == live and page.request.get(f'{url}/api/archive').body() == data

    with TemporaryDirectory() as scratch, subprocess.Popen(
        launch,
        stdout=subprocess.PIPE, text=True,
    ) as standalone:
        try:
            url = standalone.stdout.readline().strip().split()[-1]
            page.goto(url)
            files()
            page.get_by_text('Open a past season', exact=True).click()
            file = Path(scratch) / downloaded.value.suggested_filename
            file.write_bytes(data)
            page.locator('#season-file').set_input_files(originals / 'SAVE1.1-0')
            with page.expect_response('**/api/view-archive') as event:
                page.get_by_role('button', name='View past season').click()
            assert event.value.status == 409
            expect(page.get_by_role('alert')).to_contain_text('completed')
            page.locator('#season-file').set_input_files(file)
            reopened = click('View past season', 'view-archive')
            assert reopened['state'] is None and reopened['history'] == history
            assert page.request.get(f'{url}/api/save').status == 404
        finally:
            standalone.terminate()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--worker', required=True, type=Path)
    parser.add_argument('--originals', required=True, type=Path)
    parser.add_argument('--reference', required=True, type=Path)
    parser.add_argument('--chromium', default='/usr/bin/chromium')
    args = parser.parse_args()
    command = [sys.executable, ROOT / 'tools/play_web_career.py', '--port', '0',
               '--worker', args.worker.resolve(strict=True)]
    with subprocess.Popen(command, stdout=subprocess.PIPE, text=True) as host:
        try:
            url = host.stdout.readline().strip().split()[-1]
            with sync_playwright() as playwright:
                browser = playwright.chromium.launch(executable_path=args.chromium)
                try:
                    verify(browser.new_page(), url, args.originals, args.reference, command)
                finally:
                    browser.close()
        finally:
            host.terminate()
    print('PASS: archive tables, club fixtures, cups, scorers, records, squads and read-only reopen')


if __name__ == '__main__':
    main()
