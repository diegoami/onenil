#!/usr/bin/env python3
"""[designed: T311] Play One-Nil on a subpath served entirely as static files."""

import argparse
from functools import partial
from hashlib import sha256
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from threading import Thread

from playwright.sync_api import expect, sync_playwright


class StaticPages(SimpleHTTPRequestHandler):
    def log_message(self, *_):
        pass


def verify(page, url, originals, quick, watched):
    source = originals / 'SAVE1.1-0'
    exceptions = []
    network = []
    page.on('pageerror', lambda error: exceptions.append(str(error)))
    page.on('request', lambda request: network.append((request.method, request.url)))

    def files(save=None):
        for name, file in (('league', originals / 'ENGL-95.DAT'), ('exe', originals / '1-0.EXE'), ('save', save)):
            if file:
                page.locator(f'#{name}-file').set_input_files(file)
        page.locator('#rules').select_option('original')

    def button(name):
        return page.get_by_role('button', name=name, exact=True)

    def download(label='Download save'):
        with page.expect_download() as downloaded:
            page.get_by_role('link', name=label, exact=True).click()
        return downloaded.value.path()

    assert page.goto(url).ok
    assert page.evaluate('crossOriginIsolated') is False
    expect(page.locator('#browser-storage')).to_be_visible()
    files()
    button('Start new career').click()
    expect(page.get_by_role('heading', name='Choose your club')).to_be_visible(timeout=60000)
    page.locator('#setup-club').select_option('130')
    page.locator('#setup-manager').fill('B Test')
    button('Create career').click()
    expect(page.locator('#week-number')).to_have_text('0', timeout=30000)
    created = download()
    assert len(created.read_bytes()) == len(source.read_bytes())

    files(source)
    button('Open career').click()
    expect(page.locator('#play')).to_be_enabled(timeout=30000)
    assert download().read_bytes() == source.read_bytes()
    button('Play quick week').click()
    expect(page.locator('#week-number')).to_have_text('1', timeout=30000)
    assert download().read_bytes() == (quick / 'week-1.1-0').read_bytes()

    export = page.get_by_role('link', name='Download save')
    for week in range(2, 60):
        before = export.get_attribute('href')
        button('Play quick week').click()
        expect(export).not_to_have_attribute('href', before, timeout=30000)
        actual = export.evaluate('''async (link) => {
          const data = await (await fetch(link.href)).arrayBuffer();
          const digest = new Uint8Array(await crypto.subtle.digest('SHA-256', data));
          return Array.from(digest, byte => byte.toString(16).padStart(2, '0')).join('');
        }''')
        assert actual == sha256((quick / f'week-{week}.1-0').read_bytes()).hexdigest(), week
    print('PASS: all 59 original-rules quick-week exports, including rollover', flush=True)

    page.reload()
    files(source)
    button('Open career').click()
    button('Watch match').click()
    expect(page.locator('#live-score')).to_be_visible(timeout=30000)
    expect(page.get_by_role('heading', name='Interval')).to_be_visible(timeout=90000)
    assert download().read_bytes() == source.read_bytes()
    button('Open team screen').click()
    expect(page.locator('#interaction-rows')).to_contain_text('Remaining subs')
    page.locator('#interaction').focus()
    page.keyboard.press('Enter')
    expect(page.get_by_role('heading', name='Full time')).to_be_visible(timeout=90000)
    button('Finish week').click()
    expect(page.locator('#week-number')).to_have_text('1')
    game = download()
    assert game.read_bytes() == watched.read_bytes()

    page.reload()
    files(game)
    button('Open career').click()
    expect(page.locator('#week-number')).to_have_text('1')
    page.get_by_text('Open a past season', exact=True).click()
    page.locator('#season-file').set_input_files(quick / 'week-57.1-0')
    button('View past season').click()
    expect(page.get_by_role('table', name='Archived league tables')).to_be_visible(timeout=30000)
    page.locator('#archive-view').select_option('cups')
    assert page.locator('#archive-cup-rows tr').count() > 0
    button('Close past season').click()
    assert download().read_bytes() == watched.read_bytes()
    assert not exceptions, exceptions
    assert all(method == 'GET' and (address.startswith(url) or address.startswith('blob:'))
               for method, address in network), network


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--site', required=True, type=Path)
    parser.add_argument('--originals', required=True, type=Path)
    parser.add_argument('--quick-reference', required=True, type=Path)
    parser.add_argument('--watched-reference', required=True, type=Path)
    parser.add_argument('--chromium', default='/usr/bin/chromium')
    args = parser.parse_args()
    site = args.site.resolve(strict=True)
    with ThreadingHTTPServer(('127.0.0.1', 0), partial(StaticPages, directory=site.parent)) as host:
        serving = Thread(target=host.serve_forever)
        serving.start()
        try:
            url = f'http://127.0.0.1:{host.server_port}/{site.name}/'
            with sync_playwright() as playwright, playwright.chromium.launch(executable_path=args.chromium) as browser:
                verify(browser.new_page(), url, args.originals, args.quick_reference, args.watched_reference)
        finally:
            host.shutdown()
            serving.join()
    print('PASS: static Pages subpath, new career, watched prompts, export/reopen and archive without upload')


if __name__ == '__main__':
    main()
