#!/usr/bin/env python3
"""[designed: T298] Play the imported watched career through the browser."""

import argparse
from pathlib import Path
import subprocess
import sys

from playwright.sync_api import expect, sync_playwright

ROOT = Path(__file__).resolve().parents[1]


def verify(page, url, originals, expected):
    def open_game(rules):
        page.goto(url)
        for field, name in (('save', 'SAVE1.1-0'), ('league', 'ENGL-95.DAT'), ('exe', '1-0.EXE')):
            page.locator(f'#{field}-file').set_input_files(originals / name)
        page.locator('#rules').select_option(rules)
        with page.expect_response('**/api/load') as loaded:
            page.get_by_role('button', name='Open career').click()
        assert loaded.value.ok

    def state():
        return page.request.get(f'{url}/api/state').json()

    def save():
        return page.request.get(f'{url}/api/save').body()

    def click(name, path='respond'):
        with page.expect_response(f'**/api/{path}') as event:
            page.get_by_role('button', name=name, exact=True).click()
        assert event.value.ok, event.value.text()
        return event.value.json()

    def respond(snapshot, choice):
        return page.request.post(f'{url}/api/respond', data=f'"{choice}"', headers={
            'X-Onenil-Action': '1', 'X-Onenil-Revision': snapshot['revision'],
            'Content-Type': 'application/json',
        })

    def fast_play(snapshot):
        for _ in range(600):
            if snapshot['interaction']['kind'] != 'play':
                return snapshot
            response = respond(snapshot, 'continue')
            assert response.ok, response.text()
            snapshot = response.json()
        raise AssertionError('The fixture did not reach its next break.')

    source = (originals / 'SAVE1.1-0').read_bytes()
    open_game('original')
    click('Watch match', 'watch')
    expect(page.locator('#live-score')).to_be_visible()
    pixels = page.locator('#pitch').evaluate('(pitch) => pitch.toDataURL()')
    page.wait_for_function(
        '(pixels) => document.querySelector("#pitch").toDataURL() !== pixels', arg=pixels)
    expect(page.get_by_role('heading', name='Interval')).to_be_visible(timeout=60000)
    assert save() == source
    click('Keep lineup')
    expect(page.locator('#commentary li').first).to_be_visible()
    expect(page.get_by_role('heading', name='Full time')).to_be_visible(timeout=60000)
    assert save() == source
    result = click('Finish week')
    assert result['state']['week'] == 1 and result['interaction'] is None
    assert save() == expected.read_bytes()

    open_game('expanded')
    click('Watch match', 'watch')
    page.get_by_role('button', name='Pause playback').click()
    interval = fast_play(state())
    assert interval['interaction']['kind'] == 'interval'
    page.reload()
    expect(page.get_by_role('heading', name='Interval')).to_be_visible()
    team = click('Open team screen')
    assert respond(interval, 'hold').status == 409
    assert state() == team and save() == source
    expect(page.locator('#interaction-rows')).to_contain_text('Remaining subs 7')
    page.locator('#interaction').focus()
    for key in ['Space', 'ArrowDown', 'Enter'] + ['ArrowDown'] * 10 + ['Enter', 'Escape']:
        with page.expect_response('**/api/respond') as action:
            page.keyboard.press(key)
        assert action.value.ok, action.value.text()
    expect(page.locator('#interaction-rows')).to_contain_text('Remaining subs 6')
    assert save() == source
    with page.expect_response('**/api/respond') as leave:
        page.keyboard.press('Enter')
    assert leave.value.ok
    expect(page.get_by_role('heading', name='Full time')).to_be_visible(timeout=60000)
    played = click('Finish week')
    assert played['state']['week'] == 1
    completed = save()
    assert completed != source
    click('Watch match', 'watch')
    page.get_by_role('button', name='Pause playback').click()
    with page.expect_response(lambda response: response.url == f'{url}/api/respond'
                              and response.request.post_data == '"cancel"') as event:
        page.get_by_role('button', name='Cancel week').click()
    assert event.value.ok, event.value.text()
    cancelled = event.value.json()
    assert cancelled['state'] == played['state'] and cancelled['interaction'] is None
    assert save() == completed
    assert respond(team, 'enter').status == 409


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--worker', required=True, type=Path)
    parser.add_argument('--originals', required=True, type=Path)
    parser.add_argument('--reference', required=True, type=Path, help='Week 1 native Watch-on save')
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
    print('PASS: live pitch and commentary, byte-identical result, halftime exchange, reload and cancellation')


if __name__ == '__main__':
    main()
