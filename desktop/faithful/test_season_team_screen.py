#!/usr/bin/env python3
"""[designed: T204] `season_team_screen` against a model of the window whose frames and week take times drawn at random:
the repair asked is the repair made, and the exchanges are those, however late a key is taken or a screen drawn.

    python3 desktop/faithful/test_season_team_screen.py
"""
import random
import unittest

import season_team_screen as team


class Window:
    """The team screen as `controller.rs` and `application.rs` have it. Each frame the window takes the keys that have
    arrived, in order, then updates and draws (`egui_window.rs`): a key taken on the team screen leaves for the menu
    ("Playing the week ...", no team page) and goes to the week; a key taken on the menu is dropped (`application.rs`
    `key`). The week acts in its own time and waits again with the next number; the next frame shows that wait.

    The page: the menu of the screen, the refusal line, or the squad list with the bar, as the original's screen goes."""

    def __init__(self, rng, frame, week, injured):
        self.rng, self.frame_time, self.week_time, self.injured = rng, frame, week, injured
        self.now, self.order, self.at, self.picked, self.waits = 0.0, list(range(1, 21)), 1, None, 1
        self.stage, self.screen, self.queue, self.week = 'menu', 'TeamScreen', [], None
        self.seen = self.page()
        self.next_frame = self.step()

    def step(self):
        return self.now + self.frame_time(self.rng)

    def refused(self):
        return any(player in self.injured for player in self.order[:11])

    def page(self):
        if self.screen != 'TeamScreen':
            message = 'Week played.' if self.screen == 'Main' and self.stage == 'gone' else team.PLAYING
            return dict(screen=self.screen, message=message, wait=None, team=None)
        cells = [32, 7] * 2000

        def put(row, column, text):
            for i, letter in enumerate(text):
                cells[2 * (80 * (row - 1) + column - 1 + i)] = ord(letter)

        if self.stage == 'list':
            for k, row in team.ROWS.items():
                put(row, 62, f'P{self.order[k - 1]:02}')
            cells[2 * (80 * (team.ROWS[self.at] - 1) + 61) + 1] = 0x70
        if self.stage == 'refusal':
            put(25, 1, 'You cannot play an injured man : hit any key')
        return dict(screen=self.screen, message=team.PLAYING, wait=f'Screen {self.waits}', team=cells)

    def act(self, name):
        """The week's answer to a key; whether it goes on from the team screen."""
        if self.stage == 'refusal':
            self.stage = 'menu'
        elif self.stage == 'menu' and name == 'Return':
            if not self.refused():
                return True
            self.stage = 'refusal'
        elif self.stage == 'menu' and name == 'space':
            self.stage, self.at, self.picked = 'list', 1, None
        elif self.stage == 'list' and name == 'Escape':
            self.stage = 'menu'
        elif self.stage == 'list' and name in ('Up', 'Down'):
            self.at = (self.at - 1 + (1 if name == 'Down' else -1)) % 20 + 1
        elif self.stage == 'list' and name == 'Return':
            if self.picked is None:
                self.picked = self.at
            else:
                a, b = self.picked - 1, self.at - 1
                self.order[a], self.order[b] = self.order[b], self.order[a]
                self.picked = None
        self.waits += 1
        return False

    def run(self, until):
        while self.next_frame <= until:
            self.now = self.next_frame
            while self.queue and self.queue[0][0] <= self.now:
                _, name = self.queue.pop(0)
                if self.screen == 'TeamScreen':
                    self.screen, self.week = 'Main', (self.now + self.week_time(self.rng), name)
            if self.week and self.week[0] <= self.now:
                if self.act(self.week[1]):
                    self.stage = 'gone'
                else:
                    self.screen = 'TeamScreen'
                self.week = None
            self.seen = self.page()
            self.next_frame = self.step()
        self.now = until

    # the runner's side of the window
    def state(self):
        self.run(self.now + 0.0005)
        return self.seen

    def key(self, name):
        self.queue.append((self.now + self.rng.uniform(0.0, 0.005), name))
        self.run(self.now + 0.16)

    def wait(self, check, what):
        for _ in range(20_000):
            self.run(self.now + 0.02)
            if check(self.seen):
                return self.seen
        raise AssertionError(what)


def unavailable(injured):
    return lambda session: {f'P{p:02}': p in injured for p in range(1, 21)}


def wanted(injured):
    """O8's repair done with no window: the order and the exchanges."""
    order, made = list(range(1, 21)), []
    while True:
        out = next((k for k in range(1, 12) if order[k - 1] in injured), None)
        if out is None:
            return order, made
        into = next(k for k in range(12, 21) if order[k - 1] not in injured)
        order[out - 1], order[into - 1] = order[into - 1], order[out - 1]
        made.append([out, into])


def speed(rng):
    """A window from fast to starved, steady or with stalls."""
    slow = rng.choice((0.016, 0.05, 0.1, 0.2, 0.5, 1.5))
    stall = rng.choice((0.0, 0.01, 0.1, 1.0))
    frame = lambda r: r.uniform(0.3 * slow, slow) if r.random() < stall else r.uniform(0.008, 0.02)
    week = rng.choice((0.002, 0.05, 0.5))
    return frame, lambda r: r.uniform(0.001, week)


class Repair(unittest.TestCase):
    def test_the_repair_asked_is_the_one_made_at_any_speed(self):
        for seed in range(1500):
            rng = random.Random(seed)
            injured = set(rng.sample(range(1, 12), rng.randrange(0, 4)))
            frame, week = speed(rng)
            window = Window(rng, frame, week, injured)
            made, said = [], []
            team.team_screen(window, 1, said, unavailable(injured), None, made)
            order, exchanges = wanted(injured)
            self.assertEqual((window.order, made, window.stage, len(said)), (order, exchanges, 'gone', 1 if injured else 0),
                             f'seed {seed}')


if __name__ == '__main__':
    unittest.main()
