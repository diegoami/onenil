#!/usr/bin/env python3
"""[designed: T312] Play with hosted originals and recover from a bad response."""

import argparse
from functools import partial
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from tempfile import TemporaryDirectory
from threading import Thread

from playwright.sync_api import expect, sync_playwright

from build_web_pages import build
from test_web_pages import StaticPages


def verify(page, url, data_url, originals, quick_reference, data_host):
    requests = []
    page.on('request', lambda request: requests.append((request.method, request.url)))
    assert page.goto(url).ok
    expect(page.locator('#original-files')).to_have_js_property('open', False)
    start = page.get_by_role('button', name='Start new career')
    start.click()
    expect(page.get_by_role('heading', name='Choose your club')).to_be_visible(timeout=60000)
    page.locator('#setup-club').select_option('130')
    page.get_by_role('button', name='Create career').click()
    expect(page.locator('#week-number')).to_have_text('0', timeout=30000)
    assert page.locator('#exe-file').evaluate('(input) => input.files.length') == 0
    assert page.locator('#league-file').evaluate('(input) => input.files.length') == 0

    page.locator('#rules').select_option('original')
    page.locator('#save-file').set_input_files(originals / 'SAVE1.1-0')
    page.get_by_role('button', name='Open career', exact=True).click()
    play = page.get_by_role('button', name='Play quick week')
    expect(play).to_be_enabled(timeout=30000)
    play.click()
    expect(page.locator('#week-number')).to_have_text('1', timeout=30000)
    with page.expect_download() as downloaded:
        page.get_by_role('link', name='Download save').click()
    assert downloaded.value.path().read_bytes() == quick_reference.read_bytes()
    assert sorted(address for method, address in requests if address.startswith(data_url)) == [
        data_url + '1-0.EXE', data_url + 'ENGL-95.DAT',
    ]
    assert all(method == 'GET' for method, _ in requests)

    # Serve a same-length corruption on a fresh page. The hash guard must
    # refuse it before opening the native worker or changing the current save.
    data_host.bad = True
    page.reload()
    start.click()
    alert = page.get_by_role('alert')
    expect(alert).to_contain_text('could not be verified')
    expect(page.locator('#original-files')).to_have_js_property('open', True)
    expect(page.locator('#club')).to_have_text('No career open')
    assert not page.locator('#setup').is_visible()
    page.locator('#exe-file').set_input_files(originals / '1-0.EXE')
    page.locator('#league-file').set_input_files(originals / 'ENGL-95.DAT')
    page.locator('#save-file').set_input_files(quick_reference)
    page.get_by_role('button', name='Open career', exact=True).click()
    expect(page.locator('#week-number')).to_have_text('1', timeout=30000)
    with page.expect_download() as before:
        page.get_by_role('link', name='Download save').click()
    page.locator('#exe-file').set_input_files([])
    page.locator('#league-file').set_input_files([])
    for bad, missing in ((True, False), (False, True)):
        data_host.bad, data_host.missing = bad, missing
        start.click()
        expect(alert).to_contain_text('could not be verified')
        with page.expect_download() as after:
            page.get_by_role('link', name='Download save').click()
        assert after.value.path().read_bytes() == before.value.path().read_bytes() == quick_reference.read_bytes()
    data_host.missing = False
    start.click()
    expect(page.get_by_role('heading', name='Choose your club')).to_be_visible(timeout=60000)
    assert all(method == 'GET' for method, _ in requests)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--originals', required=True, type=Path)
    parser.add_argument('--quick-reference', required=True, type=Path)
    parser.add_argument('--chromium', default='/usr/bin/chromium')
    args = parser.parse_args()
    files = {f'/{name}': (args.originals / name).read_bytes() for name in ('1-0.EXE', 'ENGL-95.DAT')}

    class Data(BaseHTTPRequestHandler):
        def do_GET(self):
            data = files.get(self.path)
            if data is None or self.server.missing:
                self.send_error(404)
                return
            if self.server.bad and self.path == '/ENGL-95.DAT':
                data = bytes([data[0] ^ 1]) + data[1:]
            self.send_response(200)
            self.send_header('Content-Type', 'application/octet-stream')
            self.send_header('Content-Length', str(len(data)))
            self.send_header('Access-Control-Allow-Origin', self.server.app_origin)
            self.end_headers()
            self.wfile.write(data)

        def log_message(self, *_):
            pass

    with TemporaryDirectory(prefix='onenil-hosted-data-') as scratch:
        root = Path(scratch)
        with (ThreadingHTTPServer(('127.0.0.1', 0), partial(StaticPages, directory=root)) as pages,
              ThreadingHTTPServer(('127.0.0.1', 0), Data) as data):
            data.app_origin = f'http://127.0.0.1:{pages.server_port}'
            data.bad = data.missing = False
            base = f'http://127.0.0.1:{data.server_port}/'
            build(root / 'onenil', base)
            assert not any((root / 'onenil' / name.lstrip('/')).exists() for name in files)
            threads = [Thread(target=server.serve_forever) for server in (pages, data)]
            for thread in threads:
                thread.start()
            try:
                with sync_playwright() as playwright, playwright.chromium.launch(executable_path=args.chromium) as browser:
                    verify(browser.new_page(), data.app_origin + '/onenil/', base,
                           args.originals, args.quick_reference, data)
            finally:
                for server, thread in zip((pages, data), threads):
                    server.shutdown()
                    thread.join()
    print('PASS: no-file start, native save import and export, corrupt/missing data fallback and save preservation')


if __name__ == '__main__':
    main()
