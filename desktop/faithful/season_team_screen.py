#!/usr/bin/env python3
"""[designed: T204] The season runner's keys at the screen before a match, each answered by the window before the next.

A key there goes to the waiting week, and until the week waits again the window shows the main menu, "Playing the week
...", with no team page (`controller.rs` `route_key`, `application.rs` `send_match_key` and `show_match`); a key that
arrives then is dropped. So a key is answered only by a team screen with a higher wait than the one it was pressed on
(the week's waits are counted up, `Feed::waits`), or by the week having gone on: any other screen, or the menu with
another message. Nothing here rests on how long the window takes.
"""

PLAYING = 'Playing the week ...'
# the squad rows of the screen's list: the eleven, three substitutes, the rest
ROWS = {k: k + 1 + (k > 11) + (k > 14) for k in range(1, 21)}


def cell(page, row, column):
    at = 2 * (80 * (row - 1) + column - 1)
    return page[at], page[at + 1]


def bar(page):
    """The squad row under the list's bar; only a page with the list open has one."""
    found = next((k for k, row in ROWS.items() if cell(page, row, 62)[1] == 0x70), None)
    assert found is not None, 'the team screen has no list bar'
    return found


def waiting(s):
    """A team screen that the week waits at."""
    return s.get('screen') == 'TeamScreen' and s.get('wait') is not None and bool(s.get('team'))


def gone_on(s):
    """The week has left the team screen, which the menu between two of its waits is not."""
    return s.get('screen') != 'TeamScreen' and not (s.get('screen') == 'Main' and s.get('message') == PLAYING)


def pressed(session, name):
    """A key at the team screen: until the next wait there, or until the week has gone on."""
    before = session.wait(waiting, 'the team screen')['wait']
    session.key(name)
    return session.wait(lambda s: gone_on(s) or waiting(s) and s['wait'] != before, f'the answer to {name}')


def exchange(session, out, into):
    """Return on a row, then on the row to take its place; the bar is read from the page each key was answered with."""
    for target in (out, into):
        while (at := bar(session.wait(waiting, 'the team screen')['team'])) != target:
            pressed(session, 'Down' if at < target else 'Up')
        pressed(session, 'Return')


def listed(session):
    """The team screen with its squad list open."""
    return session.wait(lambda s: waiting(s) and any(cell(s['team'], row, 62)[1] == 0x70 for row in ROWS.values()), 'the squad list')


def refusal(s):
    """The refusal line of the team screen's row 25 (`0AB9:D29E`), else nothing."""
    if s['screen'] != 'TeamScreen':
        return ''
    line = ''.join(chr(c) for c in s['team'][2 * 80 * 24::2] if 32 <= c < 127).strip()
    return line if line.endswith('hit any key') else ''


def squad(page, known):
    """Each occupied row of the screen's list and whether its player cannot play (the list draws some in their
    position's colour); `known` says it by surname."""
    out = {}
    for k, row in ROWS.items():
        name = ''.join(chr(cell(page, row, c)[0]) for c in range(62, 73) if cell(page, row, c)[0] >= 32).strip()
        if name:
            out[k] = known[name]
    return out


def team_screen(session, week, said, unavailable, pick, made):
    """[F624 section 2.3] PLAY GAME; a refused eleven gets owner O8's repair at the screen's player list (the first starter
    who cannot play, else the first empty place, for the first of the bench who can), then O15's declared `pick`.
    `unavailable(session)` says by surname who cannot play; each exchange made is added to `made` as its two places."""
    s = pressed(session, 'Return')
    # the screen stands again for what follows too (extra time, another match): only the refusal is repaired
    if not refusal(s):
        return s
    said.append(refusal(s))
    pressed(session, 'Return')
    pressed(session, 'space')

    def swap(out, into):
        exchange(session, out, into)
        made.append([out, into])

    for _ in range(12):
        held = squad(listed(session)['team'], unavailable(session))
        out = next((k for k in range(1, 12) if held.get(k)), None) or next((k for k in range(1, 12) if k not in held), None)
        if out is None:
            break
        swap(out, next(k for k in range(12, 21) if held.get(k) is False))
    if pick:
        swap(*pick)
    pressed(session, 'Escape')
    s = pressed(session, 'Return')
    assert not refusal(s), f'week {week}: the eleven is still refused after the repair: {refusal(s)}'
    return s
