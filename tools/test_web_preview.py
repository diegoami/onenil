#!/usr/bin/env python3
"""[designed: T306, T309] Verify the contents and play the extracted Linux package."""

import argparse
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from playwright.sync_api import sync_playwright

from package_web_preview import VERSION, extract
from test_web_career import check as quick_career
from test_web_career_decisions import verify as decisions
from test_web_directory import verify as directory
from test_web_history import verify as history
from test_web_management import verify as tactics
from test_web_new_career import verify as new_career
from test_web_recruitment import verify as recruitment
from test_web_season_overview import verify as overview
from test_web_squad_actions import verify as squad_actions
from test_web_transfers import verify as transfers
from test_web_watched_career import verify as watched_career


def play(root, args, version):
    launch = [root / 'start-web', '--port', '0']
    with subprocess.Popen(launch, cwd=root.parent,
                          stdout=subprocess.PIPE, text=True,
                          env=dict(os.environ, ONENIL_NEW_GAME_CLOCKS='12:29,10:00')) as host:
        try:
            url = host.stdout.readline().strip().split()[-1]
            assert url.startswith('http://127.0.0.1:')
            with sync_playwright() as playwright:
                browser = playwright.chromium.launch(executable_path=args.chromium)
                try:
                    checks = (
                        (new_career, (args.new_reference,)),
                        (tactics, ()),
                        (transfers, ()),
                        (recruitment, ()),
                        (directory, ()),
                        (overview, ()),
                        (decisions, (args.quick_reference, args.watched_reference)),
                        (watched_career, (args.watched_reference,)),
                    )
                    if version != VERSION:
                        checks += (
                            (squad_actions, (args.quick_reference,)),
                            (history, (args.quick_reference, launch)),
                        )
                    for case, references in checks:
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
        root, manifest = extract(args.archive, Path(scratch))
        print(f"PASS: archive contents and SHA-256 for {manifest['source_commit']}", flush=True)
        play(root, args, manifest['version'])
