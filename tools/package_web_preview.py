#!/usr/bin/env python3
"""[designed: T306, T309] Build a portable One-Nil browser package for Linux x86-64."""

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
VERSIONS = (VERSION, '0.2.0-rc.1', '0.2.0-rc.2', '0.2.0')
FILES = ('tools/play_web_career.py', 'tools/web_host.py',
         'web/career/index.html', 'web/career/app.js', 'web/career/style.css')

LAUNCHER = '''#!/bin/sh
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
exec python3 -B "$root/tools/play_web_career.py" --worker "$root/bin/web_career" "$@"
'''

GUIDE = '''# One-Nil 0.2 browser edition

This build runs on Linux x86-64, including WSL. It uses Python 3.10 or
later and a browser. The browser host uses only Python's standard library.

From the extracted directory, run `./start-web`. Open the address printed
by the launcher. The default is http://127.0.0.1:8042/.

Choose your One-Nil 96 league DAT and 1-0.EXE. Use **Start new career** to
choose a club and manager or use **Open career** with a .1-0 save. The game
keeps working copies on your machine while the host runs. Download your
save before closing the host. You can reopen it from Career files.

**Watch match** follows the native match. Turn on **Ask about weekly
decisions** when you want to make the decisions yourself.

Select a player under **Tactics and settings** to renew their contract or
release them. To browse saved standings and results, choose **Open a past
season** under Career files.

Use your own One-Nil 96 files. The archive contains the rebuilt game and
its browser host. The manifest records the source commit.

For a hosted installation, put the server behind an HTTPS reverse proxy and
pass its exact origin, for example
`./start-web --hosted-origin https://game.example.org`. Keep the backend port
private and put its session files in a private, disposable temp directory.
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


def package(output, version):
    worker = build_worker()
    commit = git('rev-parse', 'HEAD')
    dirty = bool(git('status', '--porcelain'))
    if dirty and version != VERSION:
        raise SystemExit('Commit all source changes before building a release candidate or release.')
    suffix = '-dirty' if dirty else ''
    name = f'One-Nil-{version}-linux-x86_64-{commit[:8]}{suffix}'
    manifest = json.dumps({
        'version': version, 'target': TARGET, 'source_commit': commit, 'worktree_dirty': dirty,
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
    assert manifest['version'] in VERSIONS and manifest['target'] == TARGET
    assert not manifest['worktree_dirty']
    assert name == f"One-Nil-{manifest['version']}-linux-x86_64-{manifest['source_commit'][:8]}"
    return root, manifest


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--version', choices=VERSIONS, default=VERSION)
    args = parser.parse_args()
    package(args.output.resolve(), args.version)
