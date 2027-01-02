#!/usr/bin/env python3
"""[designed: T311] Build the self-contained One-Nil GitHub Pages site."""

import argparse
from html import escape
import json
import os
from pathlib import Path
import shutil
import subprocess
from urllib.parse import urlsplit

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / 'web' / 'career'
TARGET = 'wasm32-unknown-unknown'


def originals_base_url(value):
    if not value:
        return ''
    invalid = 'The originals base URL must be an HTTPS directory without credentials.'
    try:
        url = urlsplit(value)
        port = url.port
    except ValueError as error:
        raise ValueError(invalid) from error
    localhost = url.hostname in ('localhost', '127.0.0.1', '::1')
    secure = url.scheme == 'https' or (url.scheme == 'http' and localhost)
    if (not secure or not url.hostname or url.username is not None or port == 0
            or any(char in value for char in ('?', '#', '\\'))
            or any(char.isspace() for char in value)):
        raise ValueError(invalid)
    return value.rstrip('/') + '/'


def build(output, originals_base=''):
    base = originals_base_url(originals_base)
    command = [
        'cargo', 'build', '--manifest-path', str(ROOT / 'desktop/faithful/Cargo.toml'),
        '--target', TARGET, '--release', '--locked', '--example', 'web_career',
        '--message-format=json',
    ]
    completed = subprocess.run(command, cwd=ROOT, check=True, stdout=subprocess.PIPE, text=True)
    for line in completed.stdout.splitlines():
        item = json.loads(line)
        if item.get('reason') == 'compiler-artifact' and item.get('target', {}).get('name') == 'web_career':
            if item.get('executable'):
                worker = Path(item['executable'])
                break
    else:
        raise RuntimeError('Cargo did not report the WebAssembly worker.')
    output.mkdir(parents=True, exist_ok=False)
    for name in ('app.js', 'style.css', 'wasm-worker.js', 'browser-career.js', 'hosted-originals.js'):
        shutil.copyfile(ASSETS / name, output / name)
    index = (ASSETS / 'index.html').read_text()
    attributes = 'data-static-career'
    if base:
        attributes += f' data-originals-base="{escape(base, quote=True)}"'
    (output / 'index.html').write_text(index.replace('<html lang="en">', f'<html lang="en" {attributes}>', 1))
    (output / '.nojekyll').touch()
    shutil.copyfile(worker, output / 'career.wasm')
    print(output)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True, help='New directory for the static site')
    parser.add_argument('--originals-base-url', default=os.environ.get('ONENIL_ORIGINALS_BASE_URL', ''),
                        help='Directory serving the authorized One-Nil 96 files')
    args = parser.parse_args()
    try:
        build(args.output.resolve(), args.originals_base_url)
    except ValueError as error:
        parser.error(str(error))
