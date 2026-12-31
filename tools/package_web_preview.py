#!/usr/bin/env python3
"""[designed: T306] Build a portable One-Nil browser preview for Linux x86-64."""

import argparse
import gzip
import hashlib
import io
import json
from pathlib import Path
import subprocess
import tarfile

ROOT = Path(__file__).resolve().parents[1]
TARGET = 'x86_64-unknown-linux-musl'
VERSION = '0.2.0-preview'
FILES = ('tools/play_web_career.py', 'tools/web_host.py',
         'web/career/index.html', 'web/career/app.js', 'web/career/style.css')

LAUNCHER = '''#!/bin/sh
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
exec python3 -B "$root/tools/play_web_career.py" --worker "$root/bin/web_career" "$@"
'''

GUIDE = '''# One-Nil 0.2 browser preview

This preview runs on Linux x86-64, including WSL. It uses Python 3.10 or
later and a browser. The browser host uses only Python's standard library.

From the extracted directory, run `./start-web`. Open the address printed
by the launcher. The default is http://127.0.0.1:8042/.

Choose your One-Nil 96 league DAT and 1-0.EXE. Use **Start new career** to
choose a club and manager or use **Open career** with a .1-0 save. The game
keeps working copies on your machine while the host runs. Download your
save before closing the host. You can reopen it from Career files.

**Watch match** follows the native match. Turn on **Ask about weekly
decisions** when you want to make the decisions yourself.

Use your own One-Nil 96 files. The archive contains the rebuilt game and
its browser host. The manifest records the source commit.
'''


def build_worker():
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
                return Path(item['executable'])
    raise RuntimeError('Cargo did not report the browser worker executable.')


def git(*args):
    return subprocess.check_output(['git', *args], cwd=ROOT, text=True).strip()


def package(output):
    worker = build_worker()
    commit = git('rev-parse', 'HEAD')
    dirty = bool(git('status', '--porcelain'))
    suffix = '-dirty' if dirty else ''
    name = f'One-Nil-{VERSION}-linux-x86_64-{commit[:8]}{suffix}'
    manifest = json.dumps({
        'version': VERSION, 'target': TARGET, 'source_commit': commit, 'worktree_dirty': dirty,
    }, indent=2) + '\n'
    output.mkdir(parents=True, exist_ok=True)
    path = output / f'{name}.tar.gz'
    members = [(relative, (ROOT / relative).read_bytes(), 0o644) for relative in FILES]
    members.extend([
        ('bin/web_career', worker.read_bytes(), 0o755),
        ('start-web', LAUNCHER.encode(), 0o755),
        ('README.md', GUIDE.encode(), 0o644),
        ('manifest.json', manifest.encode(), 0o644),
    ])
    with path.open('xb') as raw, gzip.GzipFile(filename='', fileobj=raw, mode='wb', mtime=0) as zipped:
        with tarfile.open(fileobj=zipped, mode='w') as archive:
            for relative, content, mode in sorted(members):
                info = tarfile.TarInfo(f'{name}/{relative}')
                info.size, info.mode = len(content), mode
                archive.addfile(info, io.BytesIO(content))
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    checksum = output / f'{name}.sha256'
    checksum.write_text(f'{digest}  {path.name}\n')
    print(path)
    print(checksum)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True)
    package(parser.parse_args().output.resolve())
