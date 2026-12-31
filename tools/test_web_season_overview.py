#!/usr/bin/env python3
"""[designed: T300] Compare the browser overview with its One-Nil 96 save."""

import argparse
from pathlib import Path
import subprocess
import sys

from playwright.sync_api import expect, sync_playwright

ROOT = Path(__file__).resolve().parents[1]


def verify(page, url, originals):
    league = (originals / 'ENGL-95.DAT').read_bytes()

    def open_game(path):
        page.goto(url)
        for field, file in (('save', path), ('league', originals / 'ENGL-95.DAT'), ('exe', originals / '1-0.EXE')):
            page.locator(f'#{field}-file').set_input_files(file)
        with page.expect_response('**/api/load') as event:
            page.get_by_role('button', name='Open career').click()
        assert event.value.ok

    def name(club):
        at = 118 + 16 * (club - 1)
        return league[at + 1:at + 1 + league[at]].decode('latin-1')

    def check_tables(save):
        club = save[144_577]
        expect(page.get_by_role('heading', name='League tables')).to_be_visible()
        for division in range(1, 6):
            page.get_by_role('region', name='Season overview').get_by_label('Division').select_option(str(division))
            rows = page.locator('#standings-body tr')
            order = save[144_289 + 16 * (division - 1):144_289 + 16 * division]
            expect(rows).to_have_count(sum(entry != 0 for entry in order))
            for row, (position, team) in zip(rows.all(), ((i, team) for i, team in enumerate(order, 1) if team)):
                at = 101_098 + 12 * (team - 1)
                values = save[at:at + 12]
                gf, ga = (int.from_bytes(values[i:i + 2], 'little') for i in (8, 10))
                expected = [
                    position, name(team), values[0], values[2] + values[3],
                    values[4] + values[5], values[6] + values[7], gf, ga, gf - ga, values[1],
                ]
                assert row.locator('th, td').all_text_contents() == list(map(str, expected))
                assert (row.get_attribute('class') == 'managed') == (team == club)

    def verify_first_fixture(save, played):
        club = save[144_577]
        opponent = save[103_210 + 174 * (club - 1) + 1]
        row = page.locator('#calendar-body tr[data-week="1"]')
        expect(row).to_contain_text(name(opponent))
        result = row.locator('[data-score]')
        if played:
            score = save[133_834 + 58 * (club - 1)]
            expect(result).to_have_text(f'{score & 15}–{score >> 4}')
        else:
            expect(result).to_have_text('Scheduled')

    source = originals / 'SAVE1.1-0'
    open_game(source)
    raw = source.read_bytes()
    check_tables(raw)
    page.get_by_text('Club calendar', exact=True).click()
    verify_first_fixture(raw, played=False)
    with page.expect_response('**/api/watch') as started:
        page.get_by_role('button', name='Watch match', exact=True).click()
    assert started.value.ok and started.value.json()['interaction']
    verify_first_fixture(raw, played=False)
    page.get_by_role('button', name='Pause playback').click()
    with page.expect_response(lambda response: response.url == f'{url}/api/respond'
                              and response.request.post_data == '"cancel"') as cancelled:
        page.get_by_role('button', name='Cancel week').click()
    assert cancelled.value.ok
    with page.expect_response('**/api/play') as event:
        page.get_by_role('button', name='Play quick week').click()
    assert event.value.ok
    with page.expect_download() as downloaded:
        page.get_by_role('link', name='Download save').click()
    export = downloaded.value.path()
    verify_first_fixture(export.read_bytes(), played=True)
    check_tables(export.read_bytes())

    open_game(export)
    page.get_by_text('Club calendar', exact=True).click()
    verify_first_fixture(export.read_bytes(), played=True)
    check_tables(export.read_bytes())
    page.set_viewport_size({'width': 390, 'height': 850})
    assert page.evaluate('document.documentElement.scrollWidth <= window.innerWidth')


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
    print('PASS: native standings and calendar before play, during a candidate week, after play and after reload')


if __name__ == '__main__':
    main()
