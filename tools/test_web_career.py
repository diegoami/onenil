#!/usr/bin/env python3
"""[designed:T296, T297] Play both browser rule profiles through season rollover."""

import argparse
from pathlib import Path
import subprocess
import sys

from playwright.sync_api import expect, sync_playwright

ROOT = Path(__file__).resolve().parents[1]


def check(browser, url, originals, reference):
    source = originals / 'SAVE1.1-0'
    league = originals / 'ENGL-95.DAT'
    exe = originals / '1-0.EXE'
    context = browser.new_context(accept_downloads=True)
    page = context.new_page()
    assert page.goto(url).ok
    upload = page.get_by_role('button', name='Open career')
    play = page.get_by_role('button', name='Play quick week')

    def open_game(save, rules=None):
        page.locator('#save-file').set_input_files(save)
        page.locator('#league-file').set_input_files(league)
        page.locator('#exe-file').set_input_files(exe)
        if rules is not None:
            page.locator('#rules').select_option(rules)
        with page.expect_response(f'{url}/api/load') as posted:
            upload.click()
        assert posted.value.ok, posted.value.text()
        return posted.value.json()

    def advance():
        with page.expect_response(f'{url}/api/play') as posted:
            play.click()
        assert posted.value.ok, posted.value.text()
        return posted.value.json()

    def quick_week(previous):
        response = page.request.post(f'{url}/api/play', headers={
            'X-Onenil-Action': '1', 'X-Onenil-Revision': previous['revision'],
        })
        assert response.ok, response.text()
        return response.json()

    def exported():
        return page.request.get(f'{url}/api/save').body()

    def rollover(previous, first_week, rules):
        season = previous['state']['season']
        for week in range(first_week, 59):
            previous = quick_week(previous)
            if rules == 'original':
                assert exported() == (reference / f'week-{week}.1-0').read_bytes(), week
            if week < 58:
                assert previous['state']['week'] == week
                assert previous['state']['season'] == season
        assert previous['state']['season'] == [year + 1 for year in season]
        save = download()
        resumed = open_game(save, rules)
        assert resumed['state'] == previous['state']
        assert advance()['state']['week'] == resumed['state']['week'] + 1
        if rules == 'original':
            assert exported() == (reference / 'week-59.1-0').read_bytes()

    def download():
        with page.expect_download() as downloaded:
            page.get_by_role('link', name='Download save').click()
        return downloaded.value.path()

    initial = open_game(source)
    assert initial['rules'] == 'expanded' and initial['state']['week'] == 0
    assert download().read_bytes() == source.read_bytes()
    expect(page.locator('#active-rules')).to_have_text('Expanded substitution rules')
    expanded = advance()
    assert expanded['state']['week'] == 1 and expanded['result']['score'] is not None

    original = open_game(source, 'original')
    revision = original['revision']
    first = advance()
    assert first['state']['week'] == 1 and first['result']['score'] is not None
    assert page.request.post(
        f'{url}/api/play', headers={'X-Onenil-Action': '1', 'X-Onenil-Revision': revision}
    ).status == 409
    assert page.request.get(f'{url}/api/state').json() == first
    assert download().read_bytes() == (reference / 'week-1.1-0').read_bytes()

    page.locator('#league-file').set_input_files({
        'name': 'INVALID.DAT', 'mimeType': 'application/octet-stream', 'buffer': b'invalid',
    })
    with page.expect_response(f'{url}/api/load') as rejected:
        upload.click()
    assert rejected.value.status == 409
    assert page.request.get(f'{url}/api/state').json() == first

    second = advance()
    expect(page.locator('#week-number')).to_have_text('2')
    save = download()
    assert save.read_bytes() == (reference / 'week-2.1-0').read_bytes()
    reopened = open_game(save, 'original')
    assert reopened['state'] == second['state']
    third = advance()
    assert third['state']['week'] == 3
    assert exported() == (reference / 'week-3.1-0').read_bytes()
    rollover(third, 4, 'original')

    snapshot = open_game(source, 'expanded')
    for week in range(1, 22):
        snapshot = quick_week(snapshot)
        assert snapshot['state']['week'] == week
    before = exported()
    page.reload()
    expect(page.locator('#week-number')).to_have_text('21')
    with page.expect_response(f'{url}/api/play') as refused:
        play.click()
    assert refused.value.status == 409
    assert page.request.get(f'{url}/api/state').json() == snapshot
    assert download().read_bytes() == before
    expect(page.get_by_role('alert')).to_contain_text('Adjust the squad')
    expect(page.locator('#squad-rows tr')).to_have_count(20)

    page.get_by_label('Move player').select_option('15')
    page.get_by_label('Exchange with').select_option('16')
    with page.expect_response(f'{url}/api/swap') as posted:
        page.get_by_role('button', name='Exchange places').click()
    assert posted.value.ok, posted.value.text()
    edited = posted.value.json()
    assert edited['state']['week'] == 21 and edited['result'] == snapshot['result']
    assert edited['state']['squad'][14] == snapshot['state']['squad'][15]
    assert edited['state']['squad'][15] == snapshot['state']['squad'][14]
    changed = download().read_bytes()
    assert changed != before
    for revision, slots in (
        (snapshot['revision'], {'from': 15, 'to': 16}),
        (edited['revision'], {'from': 15, 'to': 21}),
        (edited['revision'], {'from': 15, 'to': 15}),
    ):
        response = page.request.post(f'{url}/api/swap', data=slots, headers={
            'X-Onenil-Action': '1', 'X-Onenil-Revision': revision,
        })
        assert response.status == 409
    assert page.request.get(f'{url}/api/state').json() == edited
    assert download().read_bytes() == changed
    repaired = advance()
    assert repaired['state']['week'] == 22
    rollover(repaired, 23, 'expanded')
    context.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--worker', required=True, type=Path)
    parser.add_argument('--originals', required=True, type=Path)
    parser.add_argument('--reference', required=True, type=Path,
                        help='Directory of 59 saves from the native week example with --watch 0')
    parser.add_argument('--chromium', default='/usr/bin/chromium')
    args = parser.parse_args()
    command = [sys.executable, str(ROOT / 'tools/play_web_career.py'), '--port', '0',
               '--worker', str(args.worker.resolve(strict=True))]
    with subprocess.Popen(command, stdout=subprocess.PIPE, text=True) as host:
        try:
            announcement = host.stdout.readline().strip()
            assert 'http://127.0.0.1:' in announcement, announcement
            with sync_playwright() as playwright:
                browser = playwright.chromium.launch(executable_path=args.chromium)
                try:
                    check(browser, announcement.split()[-1], args.originals, args.reference)
                finally:
                    browser.close()
        finally:
            host.terminate()
            try:
                host.wait(timeout=5)
            except subprocess.TimeoutExpired:
                host.kill()
    print('PASS: both 58-week careers, 59 native save comparisons, lineup repair, rejection safety, and resume')


if __name__ == '__main__':
    main()
