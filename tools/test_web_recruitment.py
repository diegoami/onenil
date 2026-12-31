#!/usr/bin/env python3
"""[designed: T304] Check native staff, the reserve pool and a youth trial in Chromium."""

import argparse
from pathlib import Path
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
    club = before[144_577]
    open_game(source)
    roster = click('Staff and youth', 'recruitment')['recruitment']
    chosen = next(person for person in roster['staff'][0] if person['available'] and person['club'] is None)
    page.get_by_label('Staff member').select_option(str(chosen['id']))
    expect(page.locator('#staff-terms')).to_contain_text('Per match')
    click('Hire staff member', 'manage')
    staff_club = 154_635 + 4 * chosen['id']
    assert save()[staff_club] == club
    click('Staff and youth', 'recruitment')
    page.get_by_label('Staff member').select_option(str(chosen['id']))
    click('Dismiss staff member', 'manage')
    assert save()[staff_club] == 0

    page.get_by_label('Move player').select_option('12')
    page.get_by_label('Exchange with').select_option('101')
    click('Exchange places', 'swap')
    expect(page.get_by_role('heading', name='Manager’s reserve pool')).to_be_visible()
    own = 144_042 + 0x58
    reserve = 90_186 + 62 * (club - 1) + 22
    assert save()[own:own + 2] == before[reserve:reserve + 2]

    click('Staff and youth', 'recruitment')
    page.get_by_label('Trial position').select_option('0')
    page.get_by_label('Trial length').select_option('1')
    invited = click('Invite trialist', 'manage')
    expect(page.locator('#reserve-rows')).to_contain_text('On trial')
    new_id = int.from_bytes(save()[own + 2:own + 4], 'little')
    trial = 31_371 + 15 * new_id + 12
    assert new_id and save()[trial:trial + 2] == bytes((1, 3))
    rejected = page.request.post(f'{url}/api/manage', data={'kind': 'trial', 'line': 0, 'period': 5},
        headers={'X-Onenil-Action': '1', 'X-Onenil-Revision': invited['revision']})
    assert rejected.status == 409 and save()[trial:trial + 2] == bytes((1, 3))
    with page.expect_download() as downloaded:
        page.get_by_role('link', name='Download save').click()
    exported = downloaded.value.path()
    assert open_game(exported)['state'] == invited['state']

    page.get_by_label('Ask about weekly decisions').check()
    state = click('Play quick week', 'play')
    asked = False
    for _ in range(45):
        prompt = state['interaction']
        if not prompt:
            break
        actions = dict(prompt['actions'])
        if prompt['title'] == 'Youth trial':
            state = click('Release player')
            asked = True
        else:
            choice = next(choice for choice in ('continue', 'no', 'enter', 'escape') if choice in actions)
            state = click(actions[choice])
    assert asked and state['state']['week'] == 1
    assert save()[3 + 8 * new_id] == 0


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
    print('PASS: staff hire and dismissal, reserve move, youth trial and weekly release, save reload')


if __name__ == '__main__':
    main()
