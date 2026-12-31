#!/usr/bin/env python3
"""[designed: T306] Verify the contents and play the extracted Linux preview."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tarfile
from tempfile import TemporaryDirectory

from playwright.sync_api import sync_playwright

from package_web_preview import FILES, TARGET, VERSION
from test_web_career import check as quick_career
from test_web_career_decisions import verify as decisions
from test_web_directory import verify as directory
from test_web_management import verify as tactics
from test_web_new_career import verify as new_career
from test_web_recruitment import verify as recruitment
from test_web_season_overview import verify as overview
from test_web_transfers import verify as transfers
from test_web_watched_career import verify as watched_career


def extract(archive, directory):
    name = archive.name.removesuffix('.tar.gz')
    checksum = archive.with_name(f'{name}.sha256').read_text().split()
    assert checksum == [hashlib.sha256(archive.read_bytes()).hexdigest(), archive.name]
    wanted = {f'{name}/{file}' for file in (*FILES, 'bin/web_career', 'start-web', 'README.md', 'manifest.json')}
    with tarfile.open(archive, 'r:gz') as package:
        members = package.getmembers()
        assert len(members) == len(wanted)
        assert {info.name for info in members} == wanted
        for info in members:
            assert info.isfile()
            path = directory / info.name
            path.parent.mkdir(parents=True, exist_ok=True)
            with package.extractfile(info) as content:
                path.write_bytes(content.read())
            path.chmod(info.mode & 0o777)
    root = directory / name
    manifest = json.loads((root / 'manifest.json').read_text())
    assert manifest['version'] == VERSION and manifest['target'] == TARGET
    assert not manifest['worktree_dirty']
    return root, manifest['source_commit']


def play(root, args):
    with subprocess.Popen([root / 'start-web', '--port', '0'], cwd=root.parent,
                          stdout=subprocess.PIPE, text=True,
                          env=dict(os.environ, ONENIL_NEW_GAME_CLOCKS='12:29,10:00')) as host:
        try:
            url = host.stdout.readline().strip().split()[-1]
            assert url.startswith('http://127.0.0.1:')
            with sync_playwright() as playwright:
                browser = playwright.chromium.launch(executable_path=args.chromium)
                try:
                    for case, references in (
                        (new_career, (args.new_reference,)),
                        (tactics, ()),
                        (transfers, ()),
                        (recruitment, ()),
                        (directory, ()),
                        (overview, ()),
                        (decisions, (args.quick_reference, args.watched_reference)),
                        (watched_career, (args.watched_reference,)),
                    ):
                        page = browser.new_page(accept_downloads=True)
                        try:
                            case(page, url, args.originals, *references)
                        finally:
                            page.close()
                        print(f'PASS: {case.__module__}', flush=True)
                    quick_career(browser, url, args.originals, args.quick_reference)
                    print('PASS: both quick-career seasons', flush=True)
                finally:
                    browser.close()
        finally:
            host.terminate()
            try:
                host.wait(timeout=5)
            except subprocess.TimeoutExpired:
                host.kill()
                host.wait()


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--archive', required=True, type=Path)
    parser.add_argument('--originals', required=True, type=Path)
    parser.add_argument('--new-reference', required=True, type=Path)
    parser.add_argument('--quick-reference', required=True, type=Path)
    parser.add_argument('--watched-reference', required=True, type=Path)
    parser.add_argument('--chromium', default='/usr/bin/chromium')
    args = parser.parse_args()
    with TemporaryDirectory(prefix='verify-onenil-preview-', dir=args.archive.resolve().parent) as scratch:
        root, commit = extract(args.archive, Path(scratch))
        print(f'PASS: archive contents and SHA-256 for {commit}', flush=True)
        play(root, args)
