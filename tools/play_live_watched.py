#!/usr/bin/env python3
"""[designed:T293] Play one watched exhibition with an engine-owned halftime decision."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
from threading import RLock, Thread
from uuid import uuid4

from play_watched import ROOT, Match, project_frames, serve

FIXTURE = 'blackburn-psg'
CLUBS = (130, 17)
SUBSTITUTE = {'type': 'substitute', 'outgoing': 2582, 'incoming': 2592}
HOLD = {'type': 'hold'}


def pinned_input(path, digest):
    data = (ROOT / path).read_bytes()
    if hashlib.sha256(data).hexdigest() != digest:
        raise ValueError(f'Bundled fixture input differs: {path}')
    return json.loads(data)


def fixture_input():
    fixtures = 'engine/tests/fixtures/'
    prep = pinned_input(fixtures + 'fresh_preparation/admission.json',
                        'a8ae81c300a36835d3554687ef7ef87d12f4b563d560ec85f77a6e5abb9ecdad')['input']
    support = pinned_input(fixtures + 'fresh_watched/incoming.json',
                           'e47131f606129cdae8491f53465b6e5456da90c835b5402d4bf5d565657995bf')['support']
    replacement = pinned_input(fixtures + 'halftime_replacement/incoming.json',
                               '7c2b1f6854f639f26f793ab90548f2be111846bd36e49f4f632eb025ac44dda4')['support']
    return {'preparation': prep, 'support': support + replacement, 'no_pending_key': True}


class LiveMatch(Match):
    """Own one prepared engine image until the match reaches its result."""

    live_interval = True

    def __init__(self, background=False, campaign_bin=None):
        if os.environ.get('ONENIL_EXPANDED_SUBSTITUTIONS') == '1':
            raise ValueError('This exhibition supports the original substitution rules')
        self._lock = RLock()
        self.background = background
        self.campaign_bin = campaign_bin
        metadata = pinned_input('desktop/faithful/assets/campaign-match-names.json',
                                'a9100aabe62c67162a717864392fd8a7c30dd40b4032d5c2665a1253bd6f1d6c')
        self.meta = {key: metadata[key] for key in ('players', 'clubs')}
        self.clubs = CLUBS
        self.choices = {}
        self.phase = 'ready'
        self.restart()

    def _prepare_first_half(self):
        try:
            from onenil_engine import NativePreparedWatchedSession

            fixture = fixture_input()
            players = fixture['preparation']['setup']['legacy']['players']
            player_clubs = {row['id']: row['p8'][0] for row in players}
            native = NativePreparedWatchedSession.fresh(json.dumps(fixture))
            initial = json.loads(native.snapshot())
            interval = json.loads(native.pause_at_interval())
            timeline = project_frames(interval['history'], initial, self.meta, self.clubs, player_clubs)
            if not any(event['kind'] == 'half-time'
                       for frame in timeline['frames'] for event in frame['events']):
                raise ValueError('Unfinished native interval')
            snapshot = interval['snapshot']
            if snapshot['club'] != CLUBS[0]:
                raise ValueError('Native interval does not own the managed club')
            with self._lock:
                self._install(dict(timeline, selection=None))
                self._native = native
                self._initial = initial
                self._player_clubs = player_clubs
                self._snapshot = snapshot
                self._interval_end = len(self.frames)
        except Exception as error:
            with self._lock:
                self.phase = 'error'
                self.error = str(error)

    def restart(self):
        with self._lock:
            if self.phase == 'preparing':
                raise ValueError('wait for match preparation')
            self.phase = 'preparing'
            self.frames = []
            self.cursor = 0
            self.events = []
            self.view = self.selection = self.error = None
            self._native = None
            self._applied = None
            self._replacement = None
            self._revision = uuid4().hex
            if self.background:
                Thread(target=self._prepare_first_half, daemon=True).start()
            else:
                self._prepare_first_half()
            return self.state()

    def configure(self, choices):
        raise ValueError('The live exhibition uses its bundled lineup and match seed')

    def _legal_actions(self):
        if self._applied is not None:
            return []
        snapshot = self._snapshot
        roster = snapshot['roster']
        return [HOLD, SUBSTITUTE] if (snapshot['remaining_subs'] and roster[1] == SUBSTITUTE['outgoing']
                                      and roster[11] == SUBSTITUTE['incoming']) else [HOLD]

    def state(self):
        with self._lock:
            state = super().state()
            state.update(fixture=FIXTURE, rules={'profile': 'original', 'match_type': 'friendly'},
                         total=None, decision=None, native_return=None,
                         week_saves=self.campaign_bin is not None)
            if self.phase == 'half-time':
                state['decision'] = {
                    'club': self._snapshot['club'], 'revision': self._revision,
                    'xi': self._snapshot['roster'][:11], 'remaining_subs': self._snapshot['remaining_subs'],
                    'legal_actions': self._legal_actions(), 'applied': self._applied,
                }
            if self.phase == 'full-time':
                state['native_return'] = self._data['native_return']
            return state

    def _check_revision(self, revision):
        if self.phase != 'half-time' or revision != self._revision:
            raise ValueError('The halftime decision is stale or unavailable')

    def decide(self, packet):
        with self._lock:
            if type(packet) is not dict or set(packet) != {'revision', 'club', 'action'}:
                raise ValueError('Expected a side, revision and halftime action')
            self._check_revision(packet['revision'])
            if (type(packet['club']) is not int or packet['club'] != CLUBS[0] or
                    packet['action'] not in self._legal_actions()):
                raise ValueError('That action is unavailable for the managed club')
            if packet['action'] == HOLD:
                self._applied = HOLD
            else:
                try:
                    applied = json.loads(self._native.apply_interval_replacement())
                except ValueError as error:
                    self.phase = 'error'
                    self.error = str(error)
                    self._native = None
                    raise
                executed = applied['executed']
                self._snapshot = applied['snapshot']
                self._replacement = executed
                self._applied = {'type': 'substitute', 'outgoing': executed['out_id'],
                                 'incoming': executed['in_id'], 'boundary': applied['site']}
            self._revision = uuid4().hex
            return self.state()

    def _campaign_command(self, command, content):
        try:
            result = subprocess.run([self.campaign_bin, command], input=content,
                                    capture_output=True, timeout=15)
        except (OSError, subprocess.TimeoutExpired) as error:
            raise ValueError('The native campaign program could not check the week') from error
        if result.returncode:
            raise ValueError(result.stderr.decode(errors='replace').strip() or 'Invalid campaign save')
        saved = result.stdout.decode()
        campaign = json.loads(saved)
        return {
            'save': saved,
            'week': {
                'index': campaign['week_index'],
                'cash': campaign['cash'],
                'last_opponent': campaign['played_fixture']['fixture']['opponent_name'],
                'score': campaign['played_fixture']['score'],
                'next_opponent': campaign['next_fixture']['opponent_name'],
            },
        }

    def save_week(self):
        # [designed:T295] Only the retained match supplies the terminal result.
        with self._lock:
            if self.phase != 'full-time':
                raise ValueError('Finish the match before saving the week')
            receipt = {'score': self.view['score'], 'native_return': self._data['native_return'],
                       'replacement': self._replacement}
            return self._campaign_command('record-opening-week', json.dumps(receipt).encode())

    def open_week(self, saved):
        return self._campaign_command('open-opening-week', saved)

    def action(self, action):
        if action == 'continue':
            raise ValueError('Continuing requires the applied halftime revision')
        return super().action(action)

    def resume(self, packet):
        with self._lock:
            if type(packet) is not dict or set(packet) != {'revision'}:
                raise ValueError('Expected the applied halftime revision')
            self._check_revision(packet['revision'])
            if self._applied is None:
                raise ValueError('Choose a halftime decision before continuing')
            try:
                result = json.loads(self._native.finish())
                if 'error' in result:
                    raise ValueError(result['error']['message'])
                output = result['ok']
                timeline = project_frames(output, self._initial, self.meta, self.clubs, self._player_clubs)
                if (timeline['frames'][:self._interval_end] != self.frames or
                        timeline['setup_events'] != self._data['setup_events'] or
                        len(timeline['frames']) <= self._interval_end):
                    raise ValueError('Native continuation altered reached match history')
            except Exception as error:
                self.phase = 'error'
                self.error = str(error)
                self._native = None
                raise ValueError(self.error) from error
            self.frames = timeline['frames']
            self._data['native_return'] = output['return']
            self._native = None
            return super().action('continue')

    def at_interval(self, frame):
        return self.phase == 'first-half' and self.cursor == self._interval_end

    def step_size(self):
        return 1 if self.phase == 'second-half' and self.cursor == self._interval_end else super().step_size()


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--port', type=int, default=8041)
    parser.add_argument('--campaign-bin', type=Path, help='native onenil-campaign executable for week saves')
    args = parser.parse_args()
    campaign_bin = args.campaign_bin.resolve() if args.campaign_bin else None
    if campaign_bin is not None and not campaign_bin.is_file():
        parser.error(f'Campaign executable not found: {campaign_bin}')
    serve(args.port, LiveMatch(background=True, campaign_bin=campaign_bin))
