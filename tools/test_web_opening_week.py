#!/usr/bin/env python3
"""[designed:T295] Save a real browser match and reopen its native club week."""

import argparse
import json
import os
from pathlib import Path
import subprocess
import sys

from playwright.sync_api import expect, sync_playwright

ROOT = Path(__file__).resolve().parents[1]
ACTION = {'X-Onenil-Action': '1'}


def check(browser, url, campaign_bin):
    context = browser.new_context(accept_downloads=True)
    page = context.new_page()
    assert page.goto(url).ok
    phase = page.locator('#phase')
    primary = page.locator('#primary')
    expect(primary).to_have_text('Kick off', timeout=120_000)
    expect(page.get_by_role('button', name='Save completed week')).to_be_disabled()
    assert page.request.post(f'{url}/api/save-week', headers=ACTION).status == 409

    page.select_option('#speed', '8')
    primary.click()
    expect(phase).to_have_text('Half-time', timeout=60_000)
    page.locator('#substitute').click()
    expect(page.locator('#interval-xi [data-player="2592"]')).to_be_visible()
    primary.click()
    expect(phase).to_have_text('Full-time', timeout=90_000)
    assert page.request.post(f'{url}/api/save-week', headers=ACTION,
                             data={'score': [9, 0]}).status == 400
    save_button = page.get_by_role('button', name='Save completed week')
    save_button.focus()
    save_button.press('Enter')
    expect(page.locator('#week-status')).to_have_text('Week saved in this browser.')
    expect(page.locator('#saved-week-next')).to_have_text('Sevilla')

    # Reset the exhibition before opening the saved club week in a new tab.
    with page.expect_response(f'{url}/api/restart') as restarted:
        page.get_by_role('button', name='Restart').click()
    assert restarted.value.ok
    page.close()
    reopened = context.new_page()
    assert reopened.goto(url).ok
    expect(reopened.get_by_role('button', name='Download save')).to_be_disabled()
    assert reopened.request.post(f'{url}/api/open-week',
                                 headers=ACTION, data={'week_index': 1}).status == 409
    reopened.get_by_role('button', name='Open saved week').click()
    expect(reopened.locator('#week-status')).to_have_text('Saved week opened.')
    expect(reopened.locator('#saved-week-number')).to_have_text('1')
    expect(reopened.locator('#saved-week-result')).to_contain_text('1–2')
    expect(reopened.locator('#saved-week-next')).to_have_text('Sevilla')
    expect(reopened.locator('#saved-week-cash')).to_have_text('421,491')
    with reopened.expect_download() as downloaded:
        reopened.get_by_role('button', name='Download save').click()
    save = downloaded.value.path()
    native = json.loads(subprocess.check_output([campaign_bin, 'inspect', save]))
    assert native['club']['first_team'][1] == 2592
    assert native['club']['first_team'][11] == 2582
    assert native['played_fixture']['score'] == [1, 2]
    assert native['week_index'] == 1 and native['next_fixture']['opponent'] == 176
    context.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--campaign-bin', required=True, type=Path)
    parser.add_argument('--engine-python', default=sys.executable)
    parser.add_argument('--chromium', default='/usr/bin/chromium')
    args = parser.parse_args()
    campaign_bin = args.campaign_bin.resolve(strict=True)
    env = os.environ.copy()
    env.pop('ONENIL_EXPANDED_SUBSTITUTIONS', None)
    command = [args.engine_python, str(ROOT / 'tools/play_live_watched.py'), '--port', '0',
               '--campaign-bin', str(campaign_bin)]
    with subprocess.Popen(command, stdout=subprocess.PIPE, text=True, env=env) as host:
        try:
            announcement = host.stdout.readline().strip()
            assert 'http://127.0.0.1:' in announcement, announcement
            with sync_playwright() as playwright:
                browser = playwright.chromium.launch(executable_path=args.chromium)
                try:
                    check(browser, announcement.split()[-1], campaign_bin)
                finally:
                    browser.close()
        finally:
            host.terminate()
            try:
                host.wait(timeout=5)
            except subprocess.TimeoutExpired:
                host.kill()
    print('PASS: full-time save, next week in a fresh tab, and native campaign readback')


if __name__ == '__main__':
    main()
