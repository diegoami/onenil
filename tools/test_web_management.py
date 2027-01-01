#!/usr/bin/env python3
"""[designed: T302] Exercise the native tactics and configuration menus in Chromium."""

import argparse
from pathlib import Path
import subprocess
import sys
import re

from playwright.sync_api import expect, sync_playwright

ROOT = Path(__file__).resolve().parents[1]


def verify(page, url, originals):
    def open_game(path):
        page.goto(url)
        for field, file in (('save', path), ('league', originals / 'ENGL-95.DAT'), ('exe', originals / '1-0.EXE')):
            page.locator(f'#{field}-file').set_input_files(file)
        with page.expect_response('**/api/load') as event:
            page.get_by_role('button', name='Open career').click()
        assert event.value.ok
        return event.value.json()

    def edit(group, name):
        with page.expect_response('**/api/manage') as event:
            page.locator(group).get_by_role('button', name=re.compile(name)).click()
        assert event.value.ok, event.value.text()
        return event.value.json()

    def save():
        return page.request.get(f'{url}/api/save').body()

    source = originals / 'SAVE1.1-0'
    initial = open_game(source)
    raw = source.read_bytes()
    club = 90_186 + 62 * (raw[144_577] - 1)
    player = int.from_bytes(raw[club + 22:club + 24], 'little')
    position = 3 + 8 * player + 6
    tactics = 31_371 + 15 * player + 10
    team = club + 0x39
    sackings = 144_042 + 0xF3

    edit('#team-tactics', '^Positioning')
    assert save()[team] == raw[team] ^ 1
    page.get_by_label('Player', exact=True).select_option('12')
    expect(page.locator('#personal-tactics')).to_contain_text('Follow team')
    first = save()[tactics]
    edit('#personal-tactics', '^Positioning')
    assert save()[tactics] & 0x11 != first & 0x11
    edit('#personal-tactics', '^Later position$')
    assert save()[position] == (raw[position] + 1) % 14
    changed = edit('#career-settings', '^Manager sackings')
    before = save()
    assert before[sackings] == int(not raw[sackings])
    for revision, change in (
        (initial['revision'], {'kind': 'team', 'item': 1}),
        (changed['revision'], {'kind': 'role', 'slot': 0, 'direction': 'next'}),
    ):
        rejected = page.request.post(f'{url}/api/manage', data=change, headers={
            'X-Onenil-Action': '1', 'X-Onenil-Revision': revision,
        })
        assert rejected.status == 409
    assert save() == before and changed['state']['week'] == 0
    with page.expect_download() as downloaded:
        page.get_by_role('link', name='Download save').click()
    reopened = open_game(downloaded.value.path())
    assert reopened['state'] == changed['state']
    expect(page.locator('#career-settings')).to_contain_text('Manager sackings · Off')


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
    print('PASS: team and individual tactics, reserve role, career setting and save reload')


if __name__ == '__main__':
    main()
