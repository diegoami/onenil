#!/usr/bin/env python3
"""[designed: T310] Keep two real browser careers separate behind HTTPS."""

import argparse
from base64 import b64encode
from hashlib import sha256
from http.client import HTTPConnection
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
import ssl
import subprocess
import sys
from tempfile import TemporaryDirectory
from threading import Thread

from playwright.sync_api import expect, sync_playwright

from play_web_career import HEADER, IDLE_SECONDS, Sessions

ROOT = Path(__file__).resolve().parents[1]


def verify(browser, url, originals, references):
    first = browser.new_context(accept_downloads=True)
    second = browser.new_context()
    player, other = first.new_page(), second.new_page()

    def click(page, name, path):
        with page.expect_response(f'**/api/{path}') as event:
            page.get_by_role('button', name=name, exact=True).click()
        assert event.value.ok, event.value.text()
        return event.value.json()

    def load(page, file):
        assert page.goto(url).ok
        notice = page.locator('#hosted-session')
        expect(notice).to_contain_text('uploaded to a temporary session')
        for field, path in (('save', file), ('league', originals / 'ENGL-95.DAT'), ('exe', originals / '1-0.EXE')):
            page.locator(f'#{field}-file').set_input_files(path)
        page.locator('#rules').select_option('original')
        return click(page, 'Open career', 'load')

    def exported(page):
        status, data = page.evaluate('''async () => {
          const reply = await fetch('/api/save');
          return [reply.status, reply.ok ? Array.from(new Uint8Array(await reply.arrayBuffer())) : []];
        }''')
        return status, bytes(data)

    source = originals / 'SAVE1.1-0'
    before = references / 'week-4.1-0'
    try:
        assert load(player, source)['state']['week'] == 0
        assert load(other, before)['state']['week'] == 4
        first_cookie, = first.cookies()
        second_cookie, = second.cookies()
        assert first_cookie['name'] == '__Host-onenil-session'
        assert first_cookie['secure'] and first_cookie['httpOnly'] and first_cookie['sameSite'] == 'Strict'
        assert first_cookie['value'] != second_cookie['value']
        assert click(player, 'Play quick week', 'play')['state']['week'] == 1
        player.reload()
        expect(player.locator('#week-number')).to_have_text('1')
        with player.expect_download() as downloaded:
            player.get_by_role('link', name='Download save').click()
        assert downloaded.value.path().read_bytes() == (references / 'week-1.1-0').read_bytes()
        assert exported(other) == (200, before.read_bytes())

        player.once('dialog', lambda dialog: dialog.accept())
        assert click(player, 'End session', 'end-session')['state'] is None
        expect(player.locator('#club')).to_have_text('No career open')
        assert not first.cookies()
        assert exported(player)[0] == 404
        assert exported(other) == (200, before.read_bytes())
    finally:
        first.close()
        second.close()


def verify_expiry(worker, originals):
    sessions = Sessions(worker)
    with sessions.visit(None, create=True) as entry:
        files = [(originals / name).read_bytes() for name in ('SAVE1.1-0', 'ENGL-95.DAT', '1-0.EXE')]
        entry.career.load(HEADER.pack(*map(len, files)) + b''.join(files), 'original')
        process = entry.career.worker.process
        directory = entry.career.worker.root
    entry.last_used -= IDLE_SECONDS + 1
    try:
        sessions.expire()
        assert entry.token not in sessions.entries
        assert process.poll() is not None
        assert not directory.exists()
    finally:
        sessions.close()


def run(args, scratch):
    class TLSProxy(BaseHTTPRequestHandler):
        def forward(self):
            body = self.rfile.read(int(self.headers['Content-Length'])) if 'Content-Length' in self.headers else None
            headers = dict(self.headers)
            backend_connection = HTTPConnection('127.0.0.1', backend_port, timeout=100)
            try:
                backend_connection.request(self.command, self.path, body, headers)
                reply = backend_connection.getresponse()
                self.send_response(reply.status)
                for name, value in reply.getheaders():
                    if name.lower() not in ('server', 'date', 'connection'):
                        self.send_header(name, value)
                self.end_headers()
                self.wfile.write(reply.read())
            finally:
                backend_connection.close()

        do_GET = do_POST = forward

        def log_message(self, *_):
            pass

    cert = scratch / 'cert.pem'
    key = scratch / 'key.pem'
    subprocess.run(['openssl', 'req', '-x509', '-newkey', 'rsa:2048', '-nodes',
                    '-keyout', key, '-out', cert, '-days', '1', '-subj', '/CN=localhost', '-addext', 'subjectAltName=DNS:localhost'],
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=True)
    public_key = subprocess.check_output(['openssl', 'x509', '-in', cert, '-pubkey', '-noout'])
    spki = subprocess.run(['openssl', 'pkey', '-pubin', '-outform', 'DER'], input=public_key,
                          check=True, stdout=subprocess.PIPE).stdout
    trusted_key = b64encode(sha256(spki).digest()).decode()
    tls = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    tls.load_cert_chain(cert, key)
    with ThreadingHTTPServer(('127.0.0.1', 0), TLSProxy) as proxy:
        proxy.socket = tls.wrap_socket(proxy.socket, server_side=True)
        origin = f'https://localhost:{proxy.server_port}'
        command = ([args.launcher.resolve(strict=True)] if args.launcher
                   else [sys.executable, '-B', ROOT / 'tools/play_web_career.py', '--worker', args.worker])
        command.extend(['--port', '0', '--hosted-origin', origin])
        with subprocess.Popen(command, stdout=subprocess.PIPE, text=True) as backend:
            try:
                backend_port = int(backend.stdout.readline().strip().rsplit(':', 1)[-1])
                serving = Thread(target=proxy.serve_forever)
                serving.start()
                try:
                    with sync_playwright() as playwright:
                        browser = playwright.chromium.launch(
                            executable_path=args.chromium,
                            args=[f'--ignore-certificate-errors-spki-list={trusted_key}'],
                        )
                        try:
                            verify(browser, origin, args.originals, args.reference)
                        finally:
                            browser.close()
                finally:
                    proxy.shutdown()
                    serving.join()
            finally:
                backend.terminate()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--worker', required=True, type=Path)
    parser.add_argument('--launcher', type=Path, help='Use an extracted package launcher for browser play')
    parser.add_argument('--originals', required=True, type=Path)
    parser.add_argument('--reference', required=True, type=Path)
    parser.add_argument('--chromium', default='/usr/bin/chromium')
    args = parser.parse_args()
    args.worker = args.worker.resolve(strict=True)
    with TemporaryDirectory(prefix='onenil-hosted-test-') as scratch:
        run(args, Path(scratch))
    verify_expiry(args.worker, args.originals)
    print('PASS: HTTPS sessions, separate saves, refresh, explicit end and worker expiry')


if __name__ == '__main__':
    main()
