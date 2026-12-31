"""[designed:T293] Exercise the real scoped halftime decision and continuation."""

import os
import unittest
from unittest.mock import patch

from play_live_watched import HOLD, SUBSTITUTE, LiveMatch


class LiveWatchedTest(unittest.TestCase):
    def test_expanded_rules_are_refused_instead_of_silently_overridden(self):
        with patch.dict(os.environ, {'ONENIL_EXPANDED_SUBSTITUTIONS': '1'}):
            with self.assertRaisesRegex(ValueError, 'original substitution rules'):
                LiveMatch()

    def to_interval(self, match):
        self.assertEqual(match.phase, 'ready', match.error)
        self.assertIsNone(match.state()['decision'])
        match.action('start')
        while match.phase == 'first-half':
            match.action('step')
        self.assertEqual((match.phase, match.cursor, len(match.frames)), ('half-time', 1765, 1765))
        self.assertEqual(match.view['score'], [1, 1])
        self.assertIsNone(match.state()['native_return'])
        return match.state()['decision']

    def test_verified_exchange_and_hold_use_the_same_reached_first_half(self):
        hold = LiveMatch()
        original = self.to_interval(hold)
        first_half = hold.frames.copy()
        held = hold.decide({'club': original['club'], 'revision': original['revision'], 'action': HOLD})
        self.assertEqual(held['decision']['xi'], original['xi'])
        self.assertEqual(held['decision']['remaining_subs'], 7)
        hold.resume({'revision': held['decision']['revision']})
        first_hold = hold.action('step')
        self.assertEqual(first_hold['steps'], 1766)
        self.assertEqual(first_hold['view']['players'][1]['player'], 2582)
        while hold.phase == 'second-half':
            hold.action('step')
        self.assertEqual((hold.state()['native_return'], hold.view['score']), ('0AB9:EBE2', [1, 4]))

        hold.restart()
        original = self.to_interval(hold)
        self.assertEqual(hold.frames, first_half)
        self.assertEqual(original['club'], 130)
        self.assertEqual(original['legal_actions'], [HOLD, SUBSTITUTE])
        self.assertEqual(original['xi'][1], 2582)
        unchanged = hold.state()
        with self.assertRaisesRegex(ValueError, 'Choose a halftime decision'):
            hold.resume({'revision': original['revision']})
        for packet in (
                {'club': 17, 'revision': original['revision'], 'action': SUBSTITUTE},
                {'club': 130, 'revision': held['decision']['revision'], 'action': SUBSTITUTE},
                {'club': 130, 'revision': original['revision'], 'action': {'type': 'substitute', 'outgoing': 1}},
        ):
            with self.assertRaises(ValueError):
                hold.decide(packet)
        self.assertEqual(hold.state(), unchanged)

        packet = {'club': 130, 'revision': original['revision'], 'action': SUBSTITUTE}
        changed = hold.decide(packet)
        self.assertEqual(changed['phase'], 'half-time')
        self.assertEqual((hold.cursor, hold.frames), (1765, first_half))
        self.assertEqual(changed['view'], unchanged['view'])
        self.assertEqual(changed['decision']['xi'][1], 2592)
        self.assertEqual(changed['decision']['remaining_subs'], 6)
        self.assertEqual(changed['decision']['legal_actions'], [])
        self.assertEqual(changed['decision']['applied'], dict(SUBSTITUTE, boundary='0AB9:7E4F'))
        with self.assertRaisesRegex(ValueError, 'stale'):
            hold.decide(packet)
        with self.assertRaisesRegex(ValueError, 'stale'):
            hold.resume({'revision': original['revision']})
        self.assertEqual(hold.state(), changed)
        hold.resume({'revision': changed['decision']['revision']})
        first_change = hold.action('step')
        self.assertEqual(first_change['steps'], 1766)
        self.assertEqual(first_change['view']['players'][1]['player'], 2592)
        self.assertEqual([p['player'] for p in first_change['view']['players'] if p['scene'] != 2],
                         [p['player'] for p in first_hold['view']['players'] if p['scene'] != 2])
        while hold.phase == 'second-half':
            hold.action('step')
        self.assertEqual((hold.state()['native_return'], hold.view['score']), ('0AB9:EBE2', [1, 2]))


if __name__ == '__main__':
    unittest.main()
