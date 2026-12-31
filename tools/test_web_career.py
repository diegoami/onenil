#!/usr/bin/env python3
"""[designed:T296] Compare browser exports with a native One-Nil 96 week run."""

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
    assert advance()['state']['week'] == 3
    context.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--worker', required=True, type=Path)
    parser.add_argument('--originals', required=True, type=Path)
    parser.add_argument('--reference', required=True, type=Path)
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
    print('PASS: real file import, native weekly save parity, stale and invalid request rejection, and resume')


if __name__ == '__main__':
    main()
