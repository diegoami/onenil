#!/usr/bin/env python3
"""[designed: T204] The season runner's keys at the screen before a match, each answered by the window before the next.

A key there goes to the waiting week, and until the week waits again the window shows the main menu, "Playing the week
...", with no team page (`controller.rs` `route_key`, `application.rs` `send_match_key` and `show_match`); a key that
arrives then is dropped. So a key is answered only by a team screen with another wait than the one it was pressed on
(the week's waits are counted up, `Feed::waits`), or, for a key that leaves the screen, by the week having gone on.
Nothing here rests on how long the window takes.
"""

PLAYING = 'Playing the week ...'
# the squad rows of the screen's list: the eleven, three substitutes, the rest
ROWS = {k: k + 1 + (k > 11) + (k > 14) for k in range(1, 21)}


def team_ready(state):
    return state['screen'] == 'TeamScreen' and state['wait'] is not None and state['team'] is not None


def pressed(session, name, *, may_leave=False):
    """Press one team-screen key and wait until the game has handled it."""
    before = session.wait(team_ready, 'a team-screen key wait')['wait']
    session.key(name)
    # [derived: T253] Main can be visible briefly while the key travels to the worker.
    return session.wait(
        lambda s: (team_ready(s) and s['wait'] != before)
        or (may_leave and s['screen'] != 'TeamScreen'
            and (s['screen'] != 'Main' or s['message'] != PLAYING)),
        f'the team screen response to {name}',
    )


def cell(page, row, column):
    at = 2 * (80 * (row - 1) + column - 1)
    return page[at], page[at + 1]


def bar(page):
    """The squad row under the list's bar."""
    found = next((k for k, row in ROWS.items() if cell(page, row, 62)[1] == 0x70), None)
    assert found is not None, 'the team screen has no list bar'
    return found


def listed(session):
    """The team screen with its squad list open."""
    return session.wait(lambda s: team_ready(s) and any(cell(s['team'], row, 62)[1] == 0x70 for row in ROWS.values()),
                        'the squad list')


def squad(page, known):
    """Each occupied row of the screen's list and whether its player cannot play (the list draws some in their
    position's colour); `known` says it by surname."""
    out = {}
    for k, row in ROWS.items():
        name = ''.join(chr(cell(page, row, c)[0]) for c in range(62, 73) if cell(page, row, c)[0] >= 32).strip()
        if name:
            out[k] = known[name]
    return out


def exchange(session, out, into):
    """Return on a row, then on the row to take its place."""
    for target in (out, into):
        while (at := bar(session.wait(team_ready, 'the team screen')['team'])) != target:
            pressed(session, 'Down' if at < target else 'Up')
        pressed(session, 'Return')


def refusal(s):
    """The refusal line of the team screen's row 25 (`0AB9:D29E`), else nothing."""
    if s['screen'] != 'TeamScreen':
        return ''
    line = ''.join(chr(c) for c in s['team'][2 * 80 * 24::2] if 32 <= c < 127).strip()
    return line if line.endswith('hit any key') else ''


def team_screen(session, week, said, unavailable, pick, made, inspect=None):
    """[F624 section 2.3] PLAY GAME; a refused eleven gets owner O8's repair at the screen's player list (the first starter
    who cannot play, else the first empty place, for the first of the bench who can), then O15's declared `pick`.
    `unavailable(session)` says by surname who cannot play; each exchange made is added to `made` as its two places."""
    s = pressed(session, 'Return', may_leave=True)
    # the screen stands again for what follows too (extra time, another match): only the refusal is repaired
    if not refusal(s):
        return s
    said.append(refusal(s))
    if inspect is not None:
        inspect(s)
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
    s = pressed(session, 'Return', may_leave=True)
    assert not refusal(s), f'week {week}: the eleven is still refused after the repair: {refusal(s)}'
    return s
