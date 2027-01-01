#!/usr/bin/env python3
"""[designed: T311] Build the self-contained One-Nil GitHub Pages site."""

import argparse
import json
from pathlib import Path
import shutil
import subprocess

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / 'web' / 'career'
TARGET = 'wasm32-unknown-unknown'


def build(output):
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
    for name in ('app.js', 'style.css', 'wasm-worker.js', 'browser-career.js'):
        shutil.copyfile(ASSETS / name, output / name)
    index = (ASSETS / 'index.html').read_text()
    (output / 'index.html').write_text(index.replace('<html lang="en">', '<html lang="en" data-static-career>', 1))
    (output / '.nojekyll').touch()
    shutil.copyfile(worker, output / 'career.wasm')
    print(output)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True, help='New directory for the static site')
    build(parser.parse_args().output.resolve())
