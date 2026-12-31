#!/usr/bin/env python3
"""[designed:T296] Loopback single-manager quick career using the native desktop week."""

import argparse
import json
from pathlib import Path
from queue import Empty, SimpleQueue
import signal
import struct
import subprocess
from tempfile import TemporaryDirectory
from threading import Thread
from uuid import uuid4

from web_host import LocalHandler, serve_local

ASSETS = Path(__file__).resolve().parents[1] / 'web' / 'career'
FILES = ('career.1-0', 'league.dat', '1-0.EXE')
MAX_FILE = 1024 * 1024
HEADER = struct.Struct('>III')


def split_files(packet, fresh=False):
    if len(packet) < HEADER.size:
        raise ValueError('Choose a save, its league file and your 1-0.EXE.')
    sizes = HEADER.unpack_from(packet)
    if (fresh != (sizes[0] == 0) or not all(0 < size <= MAX_FILE for size in sizes[1:])
            or sizes[0] > MAX_FILE or sum(sizes) != len(packet) - HEADER.size):
        raise ValueError('The career files are incomplete or too large.')
    offset = HEADER.size
    for size in sizes:
        yield packet[offset:offset + size]
        offset += size


class Worker:
    def __init__(self, binary, files, rules, mode=None):
        self.directory = TemporaryDirectory(prefix='onenil-web-career-')
        self.root = Path(self.directory.name)
        self.rules = rules
        self.process = None
        self.reader = None
        self.replies = SimpleQueue()
        try:
            for name, file in zip(FILES, files, strict=True):
                (self.root / name).write_bytes(file)
            self.process = subprocess.Popen(
                [binary, self.root, rules, *([mode] if mode else [])],
                stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                stderr=subprocess.DEVNULL)
            self.reader = Thread(target=self._receive, daemon=True)
            self.reader.start()
            self.snapshot = self._reply()
        except (Exception, KeyboardInterrupt):
            self.close()
            raise

    def _receive(self):
        try:
            for line in self.process.stdout:
                self.replies.put(line)
        finally:
            self.replies.put(None)

    def _reply(self):
        try:
            line = self.replies.get(timeout=90)
        except Empty:
            self.close()
            raise RuntimeError('The native week timed out. Download the last saved week.') from None
        if line is None:
            raise RuntimeError('The native career worker stopped. Download the last saved week.')
        result = json.loads(line)
        if 'error' in result:
            raise ValueError(result['error'])
        return result

    def command(self, command):
        try:
            self.process.stdin.write(json.dumps(command).encode() + b'\n')
            self.process.stdin.flush()
        except (OSError, ValueError):
            raise RuntimeError('Reopen the last saved week to restart the native worker.') from None
        return self._reply()

    def close(self):
        if self.process is not None:
            if self.process.poll() is None:
                self.process.terminate()
                try:
                    self.process.wait(timeout=3)
                except subprocess.TimeoutExpired:
                    self.process.kill()
                    self.process.wait()
            if self.reader is not None:
                self.reader.join()
            self.process.stdin.close()
            self.process.stdout.close()
        self.directory.cleanup()


class Career:
    def __init__(self, binary):
        self.binary = binary
        self.worker = self.snapshot = self.save = self.rules = self.revision = None
        self.save_revision = None
        self.interaction = None
        self.archive = self.history = None
        self.setup = self.setup_revision = None

    def state(self):
        return dict(self.snapshot or {'state': None}, revision=self.revision, rules=self.rules,
                    save_revision=self.save_revision,
                    interaction=self.interaction,
                    season_archive=self.archive['name'] if self.archive else None,
                    history=self.history,
                    setup=self.setup.snapshot['setup'] if self.setup else None,
                    setup_revision=self.setup_revision)

    def load(self, packet, rules, fresh=False):
        if self.interaction is not None or self.history is not None:
            raise ValueError('Close the current decision or past season before opening a career.')
        if rules not in ('expanded', 'original'):
            raise ValueError('Choose original or expanded substitution rules.')
        files = tuple(split_files(packet, fresh))
        candidate = Worker(self.binary, files, rules, 'new' if fresh else None)
        self.discard_setup()
        if fresh:
            self.setup, self.setup_revision = candidate, uuid4().hex
            return self.state()
        return self.install(candidate, candidate.snapshot, files[0])

    def discard_setup(self):
        if self.setup is not None:
            self.setup.close()
        self.setup = self.setup_revision = None

    def finish_setup(self, revision, choices):
        candidate = self.setup
        if candidate is None or revision != self.setup_revision:
            raise ValueError('The setup changed. Choose from the current club list.')
        if choices is None:
            self.discard_setup()
            return self.state()
        try:
            snapshot = candidate.command({'action': 'create', **choices})
            save = (candidate.root / FILES[0]).read_bytes()
        except (OSError, RuntimeError):
            self.discard_setup()
            raise
        self.setup = self.setup_revision = None
        return self.install(candidate, snapshot, save)

    def install(self, candidate, snapshot, save):
        if self.worker is not None:
            self.worker.close()
        self.worker, self.rules = candidate, candidate.rules
        self.snapshot, self.save = snapshot, save
        self.archive = self.history = None
        self.revision = uuid4().hex
        self.save_revision = self.revision
        return self.state()

    def view_archive(self, packet):
        if self.setup or self.interaction:
            raise ValueError('Close the current setup or decision before viewing a season.')
        if packet:
            files = tuple(split_files(packet))
        elif self.archive is not None:
            files = (self.archive['bytes'], *((self.worker.root / name).read_bytes() for name in FILES[1:]))
        else:
            raise ValueError('Choose a season archive, its league file and your 1-0.EXE.')
        candidate = Worker(self.binary, files, 'original', 'archive')
        try:
            self.history = candidate.snapshot['history']
        finally:
            candidate.close()
        return self.state()

    def close_history(self):
        self.history = None
        return self.state()

    def catalogue(self, revision, action):
        if self.worker is None or self.setup or self.interaction or self.history or revision != self.revision:
            raise ValueError('Open this menu from the current career screen.')
        result = self.worker.command({'action': action})
        field = 'transfer_market' if action == 'market' else action
        return dict(self.state(), **{field: result[action]})

    def act(self, revision, command):
        if self.history is not None:
            raise ValueError('Close the past season to return to the active career.')
        if self.setup is not None:
            raise ValueError('Finish or cancel the new career setup first.')
        if self.worker is None or revision != self.revision:
            raise ValueError('The career changed. Use the current screen.')
        if (self.interaction is not None) != (command['action'] == 'respond'):
            raise ValueError('Use the actions on the current screen.')
        try:
            snapshot = self.worker.command(command)
        except RuntimeError:
            self.interaction = None
            self.revision = uuid4().hex
            raise
        if 'interaction' in snapshot or 'cancelled' in snapshot or 'failed' in snapshot:
            was_waiting = self.interaction is not None
            self.interaction = snapshot.get('interaction')
            if was_waiting or self.interaction is not None:
                self.revision = uuid4().hex
            if 'failed' in snapshot:
                raise ValueError(snapshot['failed'])
            return self.state()
        # Publish state and export together, only after the native commit.
        try:
            save = (self.worker.root / FILES[0]).read_bytes()
        except OSError:
            self.worker.close()
            self.worker = None
            raise
        self.snapshot, self.save = snapshot, save
        archive = snapshot.pop('archive', None)
        if archive is not None:
            self.archive = {'name': archive['name'], 'bytes': bytes(archive['bytes'])}
        self.interaction = None
        self.revision = uuid4().hex
        self.save_revision = self.revision
        return self.state()


def serve(port, binary):
    career = Career(binary)
    assets = {
        '/': ('index.html', 'text/html; charset=utf-8'),
        '/app.js': ('app.js', 'text/javascript; charset=utf-8'),
        '/style.css': ('style.css', 'text/css; charset=utf-8'),
    }

    class Handler(LocalHandler):
        def do_GET(self):
            if not self.local():
                return self.reply(403, {'error': 'Localhost only.'})
            if self.path == '/api/state':
                return self.reply(200, career.state())
            if self.path == '/api/save' and career.save is not None:
                return self.reply(200, career.save, 'application/octet-stream',
                                  download='One-Nil-career.1-0')
            if self.path == '/api/archive' and career.archive is not None:
                return self.reply(200, career.archive['bytes'], 'application/octet-stream',
                                  download=career.archive['name'])
            if self.path in assets:
                name, mime = assets[self.path]
                return self.reply(200, (ASSETS / name).read_bytes(), mime)
            self.reply(404, {'error': 'Not found.'})

        def do_POST(self):
            if not self.local() or self.headers.get('X-Onenil-Action') != '1':
                return self.reply(403, {'error': 'Same-origin action required.'})
            try:
                size = int(self.headers.get('Content-Length', '0'))
            except ValueError:
                return self.reply(400, {'error': 'Invalid request length.'})
            revision = self.headers.get('X-Onenil-Revision')
            try:
                if self.path in ('/api/load', '/api/new') and 0 < size <= 3 * MAX_FILE + HEADER.size:
                    state = career.load(self.rfile.read(size), self.headers.get('X-Onenil-Rules'),
                                        fresh=self.path == '/api/new')
                elif self.path == '/api/view-archive' and 0 <= size <= 3 * MAX_FILE + HEADER.size:
                    state = career.view_archive(self.rfile.read(size))
                elif self.path == '/api/close-history' and size == 0:
                    state = career.close_history()
                elif self.path == '/api/create' and 0 < size <= 128:
                    fields = json.loads(self.rfile.read(size))
                    if not isinstance(fields, dict) or fields.keys() != {'club', 'manager', 'nationality'}:
                        raise ValueError('Choose a club and nationality and enter a manager name.')
                    state = career.finish_setup(revision, fields)
                elif self.path == '/api/discard-setup' and size == 0:
                    state = career.finish_setup(revision, None)
                elif self.path == '/api/manage' and 0 < size <= 192:
                    edit = json.loads(self.rfile.read(size))
                    state = career.act(revision, {'action': 'manage', 'edit': edit})
                elif self.path == '/api/squad-action' and 0 < size <= 96:
                    fields = json.loads(self.rfile.read(size))
                    if not isinstance(fields, dict) or fields.keys() != {'slot', 'operation'}:
                        raise ValueError('Choose a player and a squad action.')
                    state = career.act(revision, {'action': 'squad_action', **fields})
                elif self.path in ('/api/market', '/api/recruitment', '/api/scout-search', '/api/jobs') and size == 0:
                    state = career.catalogue(revision, self.path.removeprefix('/api/').replace('-', '_'))
                elif self.path == '/api/apply-job' and 0 < size <= 32:
                    club = json.loads(self.rfile.read(size))
                    state = career.act(revision, {'action': 'apply_job', 'club': club})
                elif self.path == '/api/bid' and 0 < size <= 128:
                    bid = json.loads(self.rfile.read(size))
                    if not isinstance(bid, dict) or bid.keys() != {'kind', 'player'}:
                        raise ValueError('Choose a player on the current transfer list.')
                    state = career.act(revision, {'action': 'bid', **bid})
                elif self.path in ('/api/play', '/api/watch') and size == 0:
                    state = career.act(revision, {
                        'action': self.path.removeprefix('/api/'),
                        'decisions': self.headers.get('X-Onenil-Decisions') == 'manual',
                    })
                elif self.path == '/api/respond' and 0 < size <= 128:
                    choice = json.loads(self.rfile.read(size))
                    if not isinstance(choice, str) or not choice.isascii() or not choice.isalpha():
                        raise ValueError('Choose an action on the current screen.')
                    state = career.act(revision, {'action': 'respond', 'choice': choice})
                elif self.path == '/api/swap' and 0 < size <= 128:
                    places = json.loads(self.rfile.read(size))
                    if not isinstance(places, dict) or places.keys() != {'from', 'to'} or any(
                        type(place) is not int or not (1 <= place <= 20 or 101 <= place <= 120)
                        for place in places.values()
                    ):
                        raise ValueError('Choose two places in your squad.')
                    state = career.act(revision, {'action': 'swap', **places})
                else:
                    return self.reply(400, {'error': 'Unsupported career request or size.'})
            except (OSError, RuntimeError, ValueError) as error:
                return self.reply(409, {'error': str(error)})
            self.reply(200, state)

    try:
        serve_local(port, Handler, 'One-Nil web career')
    finally:
        career.discard_setup()
        if career.worker is not None:
            career.worker.close()


def shutdown(*_):
    raise KeyboardInterrupt


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--worker', required=True, type=Path)
    parser.add_argument('--port', type=int, default=8042)
    args = parser.parse_args()
    if not args.worker.is_file():
        parser.error('Build the native web_career example and pass its executable as --worker.')
    signal.signal(signal.SIGTERM, shutdown)
    serve(args.port, args.worker.resolve())
