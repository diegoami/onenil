#!/usr/bin/env python3
"""[designed: T299] Verify the browser's weekly decisions with One-Nil 96."""

import argparse
from pathlib import Path
import subprocess
import sys

from playwright.sync_api import expect, sync_playwright

ROOT = Path(__file__).resolve().parents[1]


def verify(page, url, originals, reference, watched_reference):
    def open_game(path):
        page.goto(url)
        for field, file in (('save', path), ('league', originals / 'ENGL-95.DAT'), ('exe', originals / '1-0.EXE')):
            page.locator(f'#{field}-file').set_input_files(file)
        page.locator('#rules').select_option('original')
        with page.expect_response('**/api/load') as event:
            page.get_by_role('button', name='Open career').click()
        assert event.value.ok
        page.get_by_label('Ask about weekly decisions').check()

    def click(name, path='respond'):
        with page.expect_response(f'**/api/{path}') as event:
            page.get_by_role('button', name=name, exact=True).click()
        assert event.value.ok, event.value.text()
        return event.value.json()

    def drive(state, until=None):
        for _ in range(100):
            prompt = state['interaction']
            if prompt is None or prompt['title'] == until:
                return state
            actions = dict(prompt['actions'])
            if prompt['title'] == 'Youth trial':
                choice = 'escape'
            else:
                choice = next(choice for choice in ('continue', 'no', 'enter', 'escape') if choice in actions)
            state = click(actions[choice])
        raise AssertionError('The week did not reach its expected question.')

    def save():
        return page.request.get(f'{url}/api/save').body()

    source = originals / 'SAVE1.1-0'
    open_game(source)
    statement = drive(click('Play quick week', 'play'), 'Weekly statement')
    assert statement['interaction']['title'] == 'Weekly statement'
    expect(page.locator('#interaction-rows')).to_contain_text('Player salaries', ignore_case=True)
    opened = click('Stadium work')
    assert opened['interaction']['title'].startswith('Stadium')
    stale = page.request.post(f'{url}/api/respond', data='"continue"', headers={
        'X-Onenil-Action': '1', 'X-Onenil-Revision': statement['revision'],
    })
    assert stale.status == 409
    assert click('Cancel week')['interaction'] is None
    assert save() == source.read_bytes()

    fixture = reference / 'week-4.1-0'
    for renew in (True, False):
        open_game(fixture)
        contract = drive(click('Play quick week', 'play'), 'Contract renewal')
        assert contract['interaction']['title'] == 'Contract renewal'
        assert save() == fixture.read_bytes()
        if renew:
            for _ in range(4):
                click('Next field')
            answered = click('Confirm contract')
        else:
            answered = click('Leave contract')
        decided = drive(answered)
        assert decided['state']['week'] == 5
        after = save()
        if renew:
            assert after == (reference / 'week-5.1-0').read_bytes()
        else:
            # F326 and t202_the_week_asks identify the expired contract by its native record.
            fields = 31_371 + 15 * 2596 + 12
            assert after[fields:fields + 2] == bytes((0, 2))

    before = reference / 'week-57.1-0'
    for archive in (False, True):
        open_game(before)
        prompt = drive(click('Play quick week', 'play'), 'Season archive')
        assert prompt['interaction']['title'] == 'Season archive'
        assert save() == before.read_bytes()
        assert page.request.get(f'{url}/api/archive').status == 404
        completed = drive(click('Yes' if archive else 'No'))
        assert completed['state']['season'] != prompt['state']['season']
        assert save() == (reference / 'week-58.1-0').read_bytes()
        if archive:
            with page.expect_download() as downloaded:
                page.get_by_role('link', name='Download season archive').click()
            file = downloaded.value
            assert file.suggested_filename == completed['season_archive']
            data = file.path().read_bytes()
            # F240: the seasonal file records week 57, before the new-season reset.
            assert len(data) == len(save()) and data[144_042] == 57
        else:
            assert completed['season_archive'] is None
            assert page.request.get(f'{url}/api/archive').status == 404

    open_game(source)
    state = click('Watch match', 'watch')
    watched = answered = False
    for _ in range(600):
        interaction = state['interaction']
        if interaction is None:
            break
        kind = interaction['kind']
        if kind == 'play' and not watched:
            page.get_by_role('button', name='Pause playback').click()
            state = page.request.get(f'{url}/api/state').json()
            watched = True
            continue
        if kind == 'decision':
            answered = True
        actions = dict(interaction['actions'])
        choice = next(choice for choice in ('continue', 'hold', 'no', 'enter', 'escape') if choice in actions)
        if not watched:
            state = click(actions[choice])
            continue
        response = page.request.post(f'{url}/api/respond', data=f'"{choice}"', headers={
            'X-Onenil-Action': '1', 'X-Onenil-Revision': state['revision'],
        })
        assert response.ok, response.text()
        state = response.json()
    assert watched and answered and state['state']['week'] == 1
    assert save() == watched_reference.read_bytes()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--worker', required=True, type=Path)
    parser.add_argument('--originals', required=True, type=Path)
    parser.add_argument('--reference', required=True, type=Path)
    parser.add_argument('--watched-reference', required=True, type=Path)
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
                    verify(browser.new_page(), url, args.originals, args.reference, args.watched_reference)
                finally:
                    browser.close()
        finally:
            host.terminate()
            try:
                host.wait(timeout=5)
            except subprocess.TimeoutExpired:
                host.kill()
    print('PASS: statement, stadium, contract renewal and refusal, stale decisions, cancellation and season archive')


if __name__ == '__main__':
    main()
