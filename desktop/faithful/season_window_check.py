#!/usr/bin/env python3
"""[designed: T204] Gate F: a season played in the real window, with XTest keys (Xvfb).

    xvfb-run -a -s '-screen 0 1280x900x24' python3 desktop/faithful/season_window_check.py \
        --binary desktop/faithful/target/release/onenil-desktop --record records/T204/season-off-r0001.json --shots DIR \
        [--watch] [--weeks 58] [--reload-at 30] [--work DIR [--resume]]

From the shipped save the window plays a week at a time, past the rollover with `--weeks` above 58, Watch match off or on
(`--watch`); with `--reload-at N` it saves after week N, closes the window and goes on from the saved file in a new one.
With `--new-game` it starts instead at the opening question, answers N, types a game's name, takes the choices of
archaeology's set A (ENGLAND 1994/95, Arsenal, the default manager, ENGLAND) under its declared clocks, and plays on.
`--clocks H:M,H:M` and `--club N` (the club's number in the league file) make another new game, with Watch
match off or on; no expected image exists for one, so it passes by reaching its last week.
Each box of a week is answered with the headless week's reply (owner O10-O13). After every week the game is saved with F7
and the file's digest is set beside the expected image of that week where there is one: the original's (`records/T182` and
`records/T193`, Watch off, and past them `records/T204/original-weeks-r0001.json`, the weeks 37 to 126 of one career of
archaeology's F687; `records/T212`, the new game) or the native career's (`records/T210/career-r0004.jsonl`, Watch
on; `records/T204/watched-original.json` says which of its weeks the original has also given). A week that differs is listed, and the run goes on. The record holds
keys, weeks, screens and digests only (per week the keys sent and the exchanges of the eleven, as places); screenshots go
to `--shots`, outside git (rule 14). One key is sent for each thing the window shows, and again only after 60 s without a
change; the screen before a match is answered as `season_team_screen.py` says.

With `--work DIR` the game is played there and each week is appended to `DIR/progress.jsonl` as it ends. A run that stops
is taken up with the same command and `--resume`: a new window loads the game saved after the last week written there and
goes on, which the record names among its steps.

With `--check-week-prompts JOB_SAVE` the run checks the visible bottom row instead of playing a season. JOB_SAVE is
the private original week-13 save from F667. This check uses Tesseract and a 1440x900 window on an Xvfb screen
of at least 1440x900. With `--check-space` the run checks Space on the Players, Other teams, Fixture list and
team history screens. With `--check-redraw CUP_SAVE` the run checks the pixels displayed after list navigation in
the actual window. CUP_SAVE is a One-Nil 96 save with multiple cup pages available, such as the league24 fixture.
With `--check-watch-off-extra-time CUP_SAVE COMBINED_SAVE`, two One-Nil 96 cup weeks check actual extra-time team
input, the penalty notice, order, result and a late injury. Input digests are in `records/T263/watch-off-extra-r0001.json`.
With `--check-week-order LEAGUE_SAVE CUP_SAVE ROLLOVER_SAVE`, X11 checks the rendered league, cup and seasonal
page order against `records/T264/week-order-r0001.json`.
With `--check-honours CUP_SAVE TITLE_SAVE PROMOTION_SAVE`, check the congratulations page and its place
in each run against the original One-Nil 96 cells in `records/T265/honours-r0001.json`.
With `--check-season-movement DISMISSAL_SAVE PROMOTION_SAVE`, check the two movement lists at rollover
against the original cells and order in `records/T266/season-movement-r0001.json`.
With `--check-original-discovery`, launch from another folder without ONENIL_EXE. Check the installed
files together, the executable beside a separate league file, the missing-file message, and a fresh game.
With `--check-quit`, play a week and press F10 with and without Auto save. Check the original's two
question rows, the rest of the painted menu, the exit and the file left behind.
With `--check-menu-keys LEAGUE_SAVE`, check the main and team menus and two division browsers with
the actual keys and painted pages. LEAGUE_SAVE is the One-Nil 96 week-28 save from T264.
With `--check-week-backdrops NEWS_SAVE ACCOUNTS_SAVE JOB_SAVE`, check the manager award, job offer, and weekly
seat purchase against the preceding painted page, then save and open the menu's Cashflow.
With `--check-offer-panel WEEK_FIVE_SAVE`, check the opening, turned and reopened player panels on the actual
week-six bid and tribunal windows, including an Insert on the pre-match squad list.
With `--check-own-tactics`, open the player's tactics from the list and the player's menu, then check what
Insert and Escape display when they return.
With `--check-contract-bid-display`, check the player's contract ink, the refused bid and the rejection before
kick-off. Append `contract`, `bid` or `rejection` to check only that case.
With `--check-release-player`, check both release questions against the original's player menu and finish a held
exchange after release. Append `cancel`, `cost` or `exchange` to check only that case.
With `--check-main-menu-notices`, check Seasonal history, empty league results and E on the loaded main menu.
Append `history`, `results` or `exhibition` to check only that case.
With `--check-archived-squads ARCHIVE_DIR`, visit the original first rollover's archive and verify the squad controls.
With `--check-archive-panels LIVE_WITH_CLUB ARCHIVE_DIR`, check Insert and the remembered viewer panel.
With `--check-job-announcement PRIOR_SAVE`, check the incoming job notice and the next week's decision.
With `--check-watched-events`, open the commentary list during watched play and check it in the X11 window.
With `--check-stop-watching`, press R in the first half and verify the interval board still takes its own key.
With `--check-substitution-banner WEEK_ONE_SAVE`, check the computer substitution in the next watched week.
With `--check-substitution-timeout`, leave one offer unanswered and accept the next.
With `--check-chairman-overrules WEEK_FIVE_SAVE`, refuse the same bid with and without overdraft debt.
With `--check-team-match-statistics`, open Match stats before kickoff and from the watched team menu.
With `--check-quit-watched`, press F10 on the live pitch and reload the unchanged save.
For these checks, build with both `egui,software` and use `--egui` to select the egui window.
"""
import argparse, ctypes as C, hashlib, json, os, shutil, struct, subprocess, tempfile, time
from pathlib import Path
from PIL import Image, ImageOps
from season_provenance import source, watched_original
import season_team_screen
from season_team_screen import PLAYING, bar, cell, exchange, pressed, refusal, team_ready

ROOT = Path(__file__).resolve().parents[2]
p = argparse.ArgumentParser()
p.add_argument('--binary', type=Path, required=True)
p.add_argument('--record', type=Path, required=True)
p.add_argument('--shots', type=Path, required=True)
p.add_argument('--originals', type=Path, default=Path(os.environ.get('ONENIL_ORIGINALS') or ROOT / '.cache'))
p.add_argument('--font', type=Path, default=ROOT / '.cache/T51-font/PxPlus_IBM_VGA_8x16.ttf')
checks = p.add_mutually_exclusive_group()
checks.add_argument('--check-week-prompts', type=Path, metavar='JOB_SAVE',
               help='read the team notices and job offer from the actual window')
checks.add_argument('--check-space', action='store_true', help='check the screens opened by pressing Space')
checks.add_argument('--check-watched-events', action='store_true', help='check the commentary list during watched play')
checks.add_argument('--check-stop-watching', action='store_true', help='check the halftime board after R')
checks.add_argument('--check-substitution-banner', type=Path, metavar='WEEK_ONE_SAVE',
                    help='check the computer substitution in the second watched week')
checks.add_argument('--check-substitution-timeout', action='store_true',
                    help='check the watched substitution offer timing and its Return key')
checks.add_argument('--check-chairman-overrules', type=Path, metavar='WEEK_FIVE_SAVE',
                    help='check the chairman notice over a refused bid when the club is in debt')
checks.add_argument('--check-team-match-statistics', action='store_true',
                    help='check the statistics and the return to the team menu')
checks.add_argument('--check-quit-watched', action='store_true', help='check that F10 quits watched play')
checks.add_argument('--check-redraw', type=Path, metavar='CUP_SAVE',
                    help='check the actual window after changes to lists and settings')
checks.add_argument('--check-watch-off', action='store_true',
                    help='read the actual half-time and full-time boards with Watch match off')
checks.add_argument('--check-watch-off-injury', type=Path, metavar='START_SAVE',
                    help='play the original week-12 injury with and without a substitution')
checks.add_argument('--check-watch-off-extra-time', type=Path, nargs=2, metavar=('CUP_SAVE', 'COMBINED_SAVE'),
                    help='play two Watch-off cup ties through extra time and penalties')
checks.add_argument('--check-week-order', type=Path, nargs=3, metavar=('LEAGUE_SAVE', 'CUP_SAVE', 'ROLLOVER_SAVE'),
                    help='check the actual sequence of league, cup and season-end pages')
checks.add_argument('--check-honours', type=Path, nargs=3, metavar=('CUP_SAVE', 'TITLE_SAVE', 'PROMOTION_SAVE'),
                    help='check the congratulations page for a cup, a title and promotion')
checks.add_argument('--check-season-movement', type=Path, nargs=2, metavar=('DISMISSAL_SAVE', 'PROMOTION_SAVE'),
                    help='check the two division movement pages at rollover')
checks.add_argument('--check-original-discovery', action='store_true',
                    help="find the player's own executable beside a save or league file")
checks.add_argument('--check-quit', action='store_true',
                    help="check the original F10 confirmations and the saved file on exit")
checks.add_argument('--check-menu-keys', type=Path, metavar='LEAGUE_SAVE',
                    help='check the actual menu and division navigation keys')
checks.add_argument('--check-week-backdrops', type=Path, nargs=3,
                    metavar=('NEWS_SAVE', 'ACCOUNTS_SAVE', 'JOB_SAVE'),
                    help='check the pages behind the weekly award, job offer and stadium notice')
checks.add_argument('--check-offer-panel', type=Path, metavar='WEEK_FIVE_SAVE',
                    help='check the remembered player panel on bid and tribunal screens')
checks.add_argument('--check-own-tactics', action='store_true',
                    help='check the two return keys from the own tactics box')
checks.add_argument('--check-contract-bid-display', nargs='?', const='all',
                    choices=('all', 'contract', 'bid', 'rejection'),
                    help='check the contract name, refused bid, and pre-match rejection row')
checks.add_argument('--check-release-player', nargs='?', const='all', choices=('all', 'cancel', 'cost', 'exchange'),
                    help='check the drawn release questions and finish a held exchange after release')
checks.add_argument('--check-main-menu-notices', nargs='?', const='all',
                    choices=('all', 'history', 'results', 'exhibition'),
                    help='check the two main-menu notices and E in a loaded original game')
checks.add_argument('--check-archived-squads', type=Path, metavar='ARCHIVE_DIR',
                    help='check the squad routes in a saved 1994/95 season and in a live game')
checks.add_argument('--check-archive-panels', type=Path, nargs=2, metavar=('LIVE_WITH_CLUB', 'ARCHIVE_DIR'),
                    help='check the drawn past-season viewer panels and their shared mode')
checks.add_argument('--check-job-announcement', type=Path, metavar='PRIOR_SAVE',
                    help="check the incoming job notice and the following week's decision")
p.add_argument('--egui', action='store_true', help='select egui in a build with both window backends')
p.add_argument('--watch', action='store_true', help='play with Watch match on')
p.add_argument('--weeks', type=int, default=58)
p.add_argument('--reload-at', type=int, help='save, close and load again after this week')
p.add_argument('--work', type=Path, help='keep the game and the weeks played here, so that a stopped run is taken up')
p.add_argument('--resume', action='store_true', help='go on from the last week in --work')
p.add_argument('--new-game', action='store_true', help='start from the opening question instead of the shipped save')
p.add_argument('--clocks', help="a new game of its own: the program's start and the builder's seeding, H:M,H:M")
p.add_argument('--club', type=int, help="a new game of its own: the club's number, one of the browser's eighty")
a = p.parse_args()
a.watch = a.watch or a.check_watched_events or a.check_stop_watching or bool(a.check_substitution_banner) or a.check_substitution_timeout or a.check_team_match_statistics or a.check_quit_watched
assert (a.clocks is None) == (a.club is None), '--clocks and --club go together'
assert a.clocks is None or a.new_game, '--clocks is for --new-game'
OWN = a.clocks is not None
CLOCKS = a.clocks or '12:29,10:00'


def browser_keys(club):
    """The keys that put the bar on a club: the browser lists the league file's block of 176 clubs at offset 3110, in
    five pages of sixteen, and a new game opens on the second."""
    order = (a.originals / 'One-Nil96' / 'ENGL-95.DAT').read_bytes()[3110:3286]
    place = order.index(club)
    assert place < 80, f'the browser does not reach club {club}'
    return ['Right'] * ((place // 16 - 1) % 5) + ['Down'] * (place % 16)


# set A's club, Arsenal, is the twelfth of the page the browser opens on
CLUB_KEYS = browser_keys(a.club) if OWN else ['Down'] * 11
assert not a.record.exists(), 'a record is never overwritten'
assert not a.resume or a.work, '--resume needs --work'
# a record named for one Watch setting is not made under the other
assert f'-{"off" if a.watch else "on"}' not in a.record.stem, f'{a.record.name} names the other Watch setting than asked (--watch {a.watch})'
if not (a.check_week_prompts or a.check_space or a.check_watched_events or a.check_stop_watching or a.check_substitution_banner or a.check_substitution_timeout or a.check_chairman_overrules or a.check_team_match_statistics or a.check_quit_watched or a.check_redraw or a.check_watch_off or a.check_watch_off_injury or a.check_watch_off_extra_time or a.check_week_order or a.check_honours or a.check_season_movement or a.check_original_discovery or a.check_quit or a.check_menu_keys or a.check_week_backdrops or a.check_offer_panel or a.check_own_tactics or a.check_contract_bid_display or a.check_release_player or a.check_main_menu_notices or a.check_archived_squads or a.check_archive_panels or a.check_job_announcement):
    assert not subprocess.check_output(['git', 'status', '--porcelain', '--', 'desktop/faithful', 'season', 'campaign', 'engine'], cwd=ROOT), 'commit the producer first'

# the expected image of each week
ORACLE = {}
if OWN:
    pass
elif a.new_game:
    assert not a.watch, 'set A has rows for Watch off only'
    for row in json.loads((ROOT / 'records/T212/weeks-r0001.json').read_text())['rows']:
        if row['set'] == 'A':
            ORACLE[row['week']] = row['original_image_sha256']
elif a.watch:
    for line in (ROOT / 'records/T210/career-r0004.jsonl').read_text().splitlines():
        row = json.loads(line)
        ORACLE[row['week']] = row['image_sha256']
else:
    for row in json.loads((ROOT / 'records/T182/weeks-r0001.json').read_text())['weeks']:
        ORACLE[row['week']] = row['oracle_image_sha256']
    for line in (ROOT / 'records/T193/weeks-r0001.jsonl').read_text().splitlines():
        row = json.loads(line)
        ORACLE[row['week']] = row['original_image_sha256']
    for row in json.loads((ROOT / 'records/T204/original-weeks-r0001.json').read_text())['rows']:
        assert ORACLE.setdefault(row['week'], row['image_sha256']) == row['image_sha256'], f'two rows differ at week {row["week"]}'

x = C.CDLL('libX11.so.6'); xt = C.CDLL('libXtst.so.6'); P = C.c_void_p; U = C.c_ulong; I = C.c_int
for lib, name, res, args in [
        (x, 'XOpenDisplay', P, [C.c_char_p]), (x, 'XDefaultRootWindow', U, [P]), (x, 'XFetchName', I, [P, U, C.POINTER(C.c_char_p)]),
        (x, 'XQueryTree', I, [P, U, C.POINTER(U), C.POINTER(U), C.POINTER(C.POINTER(U)), C.POINTER(C.c_uint)]), (x, 'XFree', I, [P]),
        (x, 'XStringToKeysym', U, [C.c_char_p]), (x, 'XKeysymToKeycode', C.c_ubyte, [P, U]), (x, 'XFlush', I, [P]),
        (x, 'XSetInputFocus', I, [P, U, I, U]), (x, 'XGetImage', P, [P, U, I, I, C.c_uint, C.c_uint, U, I]),
        (x, 'XDestroyImage', I, [P]),
        (x, 'XGetGeometry', I, [P, U, C.POINTER(U), C.POINTER(I), C.POINTER(I), C.POINTER(C.c_uint), C.POINTER(C.c_uint), C.POINTER(C.c_uint), C.POINTER(C.c_uint)]),
        (xt, 'XTestFakeKeyEvent', I, [P, C.c_uint, I, U])]:
    f = getattr(lib, name); f.restype = res; f.argtypes = args


class XImage(C.Structure):
    _fields_ = [('width', I), ('height', I), ('xoffset', I), ('format', I), ('data', P), ('byte_order', I), ('bitmap_unit', I),
                ('bitmap_bit_order', I), ('bitmap_pad', I), ('depth', I), ('bytes_per_line', I), ('bits_per_pixel', I)]


class WindowAttributes(C.Structure):
    _fields_ = [('x', I), ('y', I), ('width', I), ('height', I), ('border_width', I), ('depth', I), ('visual', P),
                ('root', U), ('window_class', I), ('bit_gravity', I), ('win_gravity', I), ('backing_store', I),
                ('backing_planes', U), ('backing_pixel', U), ('save_under', I), ('colormap', U),
                ('map_installed', I), ('map_state', I), ('all_event_masks', C.c_long), ('your_event_mask', C.c_long),
                ('do_not_propagate_mask', C.c_long), ('override_redirect', I), ('screen', P)]


x.XGetWindowAttributes.restype = I
x.XGetWindowAttributes.argtypes = [P, U, C.POINTER(WindowAttributes)]
display = x.XOpenDisplay(None); assert display, 'no X11 display'
root = x.XDefaultRootWindow(display)
sha = lambda b: hashlib.sha256(b).hexdigest()


def windows():
    r = U(); parent = U(); children = C.POINTER(U)(); count = C.c_uint()
    x.XQueryTree(display, root, C.byref(r), C.byref(parent), C.byref(children), C.byref(count))
    ids = [children[i] for i in range(count.value)]
    if children:
        x.XFree(children)
    return ids


def title(w):
    name = C.c_char_p(); x.XFetchName(display, w, C.byref(name)); s = name.value or b''
    if name:
        x.XFree(name)
    return s


# whose each expected image is: a run of the original, or the port's own (`season_provenance.py`)
TABLE = watched_original()
SOURCE = {week: source(a.watch, week, digest, TABLE) for week, digest in ORACLE.items()}

a.shots.mkdir(parents=True, exist_ok=True)
a.record.parent.mkdir(parents=True, exist_ok=True)
steps, keys, weeks, exchanges = [], [], [], []
# a key the window has not answered in this long is sent again
RESEND = 60


class Session:
    def __init__(self, tmp, save='SAVE1.1-0', load=True, *, league=None, local_exe=False):
        self.tmp = tmp
        self.game = tmp / save
        league = league if league is not None else tmp / 'ENGL-95.DAT'
        self.statepath = tmp / 'state.json'
        self.statepath.unlink(missing_ok=True)
        self.stderr = tmp / 'stderr.txt'
        # Compare with the recorded 96 rules even when the installed game defaults to expanded play.
        env = {**os.environ, 'ONENIL_EXE': str((a.originals / 'One-Nil96' / '1-0.EXE').resolve()),
               'ONENIL_NEW_GAME_CLOCKS': CLOCKS, 'ONENIL_EXPANDED_SUBSTITUTIONS': '0'}
        if local_exe:
            env.pop('ONENIL_EXE', None)
        with self.stderr.open('a') as err:
            self.process = subprocess.Popen(
                [str(a.binary.resolve()), '--root', str(ROOT), '--font', str(a.font.resolve()), '--save', str(tmp / save),
                 '--league', str(league), *(['--load'] if load else []),
                 *(['--egui'] if a.egui else []), '--observe', str(self.statepath)],
                stderr=err, stdout=subprocess.DEVNULL, env=env, cwd=tmp if local_exe else None)
        self.window = None
        end = time.monotonic() + 20
        while self.window is None and time.monotonic() < end:
            self.window = next((w for w in windows() if b'One-Nil' in title(w)), None)
            time.sleep(.05)
        assert self.window, 'no window: ' + self.stderr.read_text()
        self.wait(lambda s: s.get('screen') == ('Main' if load else 'Startup'), 'the first screen')
        attributes = WindowAttributes()
        deadline = time.monotonic() + 10
        while not (x.XGetWindowAttributes(display, self.window, C.byref(attributes)) and attributes.map_state == 2):
            assert time.monotonic() < deadline, 'the X11 window did not become viewable'
            time.sleep(.02)
        x.XSetInputFocus(display, self.window, 1, 0)
        x.XFlush(display)
        time.sleep(.3)

    def state(self):
        try:
            return json.loads(self.statepath.read_text())
        except (FileNotFoundError, json.JSONDecodeError):
            return {}

    def wait(self, check, what, timeout=120):
        end = time.monotonic() + timeout
        while time.monotonic() < end:
            s = self.state()
            if s and check(s):
                return s
            assert self.process.poll() is None, 'the window closed: ' + self.stderr.read_text()
            time.sleep(.02)
        raise AssertionError(f'{what}: {self.state().get("screen")} {self.state().get("message")}')

    def key(self, name):
        code = x.XKeysymToKeycode(display, x.XStringToKeysym(name.encode()))
        assert code
        for press in (1, 0):
            assert xt.XTestFakeKeyEvent(display, code, press, 0)
            x.XFlush(display)
            time.sleep(.08)
        keys.append(name)

    def close(self):
        self.process.terminate()
        self.process.wait(10)
        deadline = time.monotonic() + 10
        while self.window in windows():
            assert time.monotonic() < deadline, 'the previous X11 window did not close'
            time.sleep(.02)


def set_watch(session, on):
    """The configuration box's first row, as the T199 check reaches it."""
    if session.state()['watch_match'] == on:
        return
    session.key('Up')
    session.key('Up')
    session.wait(lambda s: s['menus'][0] == 15, 'the menu row')
    session.key('Return')
    session.wait(lambda s: s['screen'] == 'Configuration', 'the configuration')
    session.key('Return')
    session.wait(lambda s: s['watch_match'] == on, 'the setting')
    session.key('Escape')
    session.wait(lambda s: s['screen'] == 'Main', 'back')
    session.key('Down')
    session.key('Down')
    session.wait(lambda s: s['menus'][0] == 0, 'the play row')


# the headless week's reply to each box (O10-O13), as keys: a contract is offered as proposed (Return on each field), a
# question is answered N, a notice or a trial is left with Escape
ANSWERS = {'Contract': 'Return', 'Offer': 'n', 'ChairmanOverrules': 'Escape', 'Job': 'n', 'JobAnnouncement': 'Escape', 'TenWeeks': 'n', 'KeepYouth': 'n', 'SaveSeason': 'n',
           'Trial': 'Escape', 'Debt': 'Escape', 'Retiring': 'Escape', 'Retired': 'Escape', 'Dismissed': 'Escape',
           'AssistantLeaves': 'Escape', 'MonthAward': 'Escape', 'Statement': 'Escape', 'StadiumReady': 'Escape',
           'ContractTold': 'Escape', 'ContractOver': 'Escape', 'YouthSigned': 'Escape'}


# [designed: owner O15] the exchanges the watched career declares where the line-up O8 leaves is still refused
PICKS = {}
if a.watch:
    for line in (ROOT / 'records/T210/career-r0004.jsonl').read_text().splitlines():
        row = json.loads(line)
        pick = row.get('declared_pick')
        if pick:
            PICKS[row['week']] = (pick['out']['place'], pick['in']['place'])
def unavailable(session):
    """Who of the manager's squad cannot play (`1B55:4F89`: the signed fitness below 1, or a card or duty bit), by surname,
    from the game saved after the last week and the league file's name pool."""
    save, league = session.game.read_bytes(), (session.tmp / 'ENGL-95.DAT').read_bytes()
    pool = 16299
    offsets = pool + int.from_bytes(league[4:6], 'little') + 1
    word = lambda data, at: int.from_bytes(data[at:at + 2], 'little')
    club_words, held = 31371 + 58815, {}
    club = save[144577]  # the first manager's club (R37)
    for k in range(20):
        player = word(save, club_words + 62 * (club - 1) + 2 * k)
        if not player:
            continue
        name = league[pool + word(league, offsets + 2 * player):pool + word(league, offsets + 2 * player + 2)]
        fitness, flags = save[31371 + 15 * player + 8], save[31371 + 15 * player + 0xB]
        held[name[:11].decode('latin-1').strip()] = fitness == 0 or fitness > 127 or bool(flags & 0xA6)
    return held


def team_screen(session, week, said, inspect=None):
    """The team screen's keys (`season_team_screen`), with this run's injuries, declared picks and record of exchanges."""
    return season_team_screen.team_screen(session, week, said, unavailable, PICKS.get(week), exchanges, inspect)


def play_week(session, week, inspect=None):
    """Return on the play row, then every screen and box the week shows until the main menu."""
    session.key('Return')
    # The observer can still show the previous F7 confirmation while Return is in flight.
    session.wait(lambda s: s['screen'] != 'Main' or s['message'] != 'Game saved.', f'week {week} to start', 30)
    return continue_week(session, week, inspect)


def continue_week(session, week, inspect=None):
    """Finish a week that has already started."""
    seen, said = [], []
    last, sent = None, 0.0

    def once(shown, name):
        # the window takes a key a frame or more later: the same state read again asks for no second one, which could
        # answer the next box, or from the main menu start the next week before the save
        nonlocal last, sent
        if shown != last or time.monotonic() - sent > RESEND:
            session.key(name)
            last, sent = shown, time.monotonic()

    deadline = time.monotonic() + 1800
    while time.monotonic() < deadline:
        s = session.wait(lambda s: s['message'] != PLAYING or s['screen'] != 'Main', 'the week', 900)
        screen = s['screen']
        if screen == 'Main':
            if s['message'].startswith('Week played'):
                break
            # a key still on its way to a match can overwrite the refusal on the menu, so the window's log is told too
            assert not s['message'], f'week {week} was refused: {s["message"]} (log: {session.stderr.read_text()[-200:].strip()})'
            time.sleep(.1)
            continue
        label = f"{screen}:{s['asked']}" if s.get('asked') else screen
        if label not in seen:
            seen.append(label)
        if inspect is not None:
            inspect(s)
        if screen == 'TeamScreen':
            if team_ready(s):
                team_screen(session, week, said, inspect)
                last = None
        elif screen in ('MatchNotice', 'MatchBoard'):
            session.key('Escape' if screen == 'MatchNotice' else 'space')
            session.wait(lambda next_state: (next_state['screen'], next_state['wait']) != (screen, s['wait']),
                         f'{screen} to take its key')
        elif screen == 'Watched':
            shown, wait = (s.get('watched') or {}).get('shown'), s.get('wait')
            which = (s.get('watched') or {}).get('match')
            if wait:
                # a screen or an order of the match is left as it stands; a notice passes
                # [confirmed: F635] Return on the result opens the bench and then returns here.
                answer = 'Escape' if wait.startswith(('Notice', 'Result')) else 'Return'
                once(('wait', wait), answer)
            elif shown == 'Play':
                # asks for the result; the original reads no such key
                once(('play', which), 'End')
            else:
                once(('shown', shown, which), 'Return')
        elif screen == 'Asked':
            once((screen, s['asked'], s.get('raster_sha256')), ANSWERS[s['asked']])
        elif screen in ('CupDraw', 'FriendlyNotice', 'Honours', 'Promoted', 'Relegated', 'WeekNews'):
            session.key('space' if screen in ('Promoted', 'Relegated') else 'Escape')
            session.wait(lambda next_state: (next_state['screen'], next_state['raster_sha256'])
                         != (screen, s['raster_sha256']), f'{screen} to take its key')
        elif screen == 'Season':
            # week 58 asks before it is played: N (the seasonal game is not kept)
            once((screen, s.get('raster_sha256')), 'n')
        else:
            # the week's own pages
            once((screen, s.get('raster_sha256')), 'Return')
        time.sleep(.2)
    else:
        raise AssertionError(f'week {week} never reached the menu')
    if said:
        seen.append('refused: ' + '; '.join(said))
    return s, seen


def start_new_game(session, choose_season=True):
    """The prompts with a typed game name and set A's choices, or the club `--club` names."""
    stage = lambda name: session.wait(lambda s: (s.get('new_game') or '').startswith(name), name)
    session.key('n')
    stage('GameName')
    for letter in 'gatef':
        session.key(letter)
    session.key('Return')
    if choose_season:
        stage('Seasons')
        session.key('Down')
        session.key('Return')
    stage('Players')
    session.key('Return')
    stage('Club')
    for key in CLUB_KEYS:
        session.key(key)
    session.key('Return')
    stage('ManagerName')
    session.key('Return')
    stage('Nationality')
    session.key('Return')
    s = session.wait(lambda s: s['screen'] == 'Main', 'the new game')
    assert 'Gatef.1-0' in s['message'], s['message']
    return 'Gatef.1-0'


def drawn_frame(session):
    """Read the finished X11 game image at twice the native raster size."""
    window_root, left, top = U(), I(), I()
    width, height, border, depth = (C.c_uint() for _ in range(4))
    assert x.XGetGeometry(display, session.window, C.byref(window_root), C.byref(left), C.byref(top),
                          C.byref(width), C.byref(height), C.byref(border), C.byref(depth))
    assert (width.value, height.value) == (1440, 900), 'use an Xvfb screen large enough for a 1440x900 window'
    deadline = time.monotonic() + 10
    while time.monotonic() < deadline:
        expected = session.state()['raster_sha256']
        # The 1440x800 game image is centred vertically. Read it from the X11 window and undo the 2x scaling.
        frame = x.XGetImage(display, session.window, 0, 50, 1440, 800, U(-1), 2)
        assert frame
        try:
            meta = C.cast(frame, C.POINTER(XImage)).contents
            assert meta.bits_per_pixel == 32
            raw = C.string_at(meta.data, meta.bytes_per_line * meta.height)
            game = Image.frombytes('RGB', (meta.width, meta.height), raw, 'raw', 'BGRX', meta.bytes_per_line, 1)
        finally:
            x.XDestroyImage(frame)
        if sha(game.resize((720, 400), Image.Resampling.NEAREST).tobytes()) == expected:
            return game
        time.sleep(.02)
    raise AssertionError('the window did not draw the current frame')


def read_drawn_text(picture, name):
    path = a.shots / f'{name}.png'
    # Use the brightest channel to keep the original's blue and red lettering in the OCR input.
    picture.save(path)
    channels = [ch.tobytes() for ch in picture.split()]
    ink = Image.frombytes('L', picture.size, bytes(255 - max(rgb) for rgb in zip(*channels)))
    input_path = path.with_name(f'{name}-ocr.png')
    ImageOps.expand(ink, border=16, fill=255).save(input_path)
    return subprocess.check_output(['tesseract', str(input_path), 'stdout', '--psm', '7'], text=True).strip()


def drawn_bottom_row(session, name):
    return read_drawn_text(drawn_frame(session).crop((0, 768, 1440, 800)), name)


def check_week_prompts(tmp):
    # [confirmed: F624 §2, F625 job offer, F667 at 88078834 in onenil-archaeology]
    assert sha(a.check_week_prompts.read_bytes()) == '4a98e38402aa55124d4d1c737f0bbba3cb2d213c3e32263297bc2538aa79bc3f'
    rows = {}

    def on_row(name, expected):
        drawn = drawn_bottom_row(session, name)
        normal = ' '.join(drawn.lower().split())
        rows[name] = dict(drawn=drawn, passed=all(word in normal for word in expected))

    shutil.copyfile(a.originals / 'One-Nil96/ENGL-95.DAT', tmp / 'ENGL-95.DAT')
    for name in ('SAVE1.1-0', 'JOB.1-0'):
        shutil.copyfile(a.originals / 'One-Nil96/SAVE1.1-0' if name == 'SAVE1.1-0' else a.check_week_prompts, tmp / name)
        session = Session(tmp, name)
        try:
            set_watch(session, False)
            if name == 'SAVE1.1-0':
                session.key('Return')
                session.wait(lambda s: s['screen'] == 'TeamScreen', 'team screen', 30)
                for key in ('space', 'Home', 'r'):
                    pressed(session, key)
                on_row('goalkeeper', ('goalkeepers cannot be repositioned', 'hit any key'))
            else:
                def inspect(s):
                    if 'lineup' not in rows and refusal(s):
                        on_row('lineup', ('ineligible player in the first team', 'hit any key'))
                    if s.get('asked') == 'Job' and 'job' not in rows:
                        on_row('job', ('do you want to join', '/n'))
                play_week(session, 14, inspect)
        finally:
            session.close()
    with a.record.open('x') as out:
        json.dump(rows, out, indent=2)
        out.write('\n')
    assert set(rows) == {'goalkeeper', 'lineup', 'job'} and all(row['passed'] for row in rows.values()), rows


def check_space(tmp):
    # [confirmed: onenil-archaeology 88078834, F624 §2, F254, F676, F679 §3, F682]
    # Menu positions are zero-based. Down in a club browser picks a club other than the manager's.
    routes = [
        ('players', 1, 'Squad', ['Down'], (1044, 608, 1386, 640), 'continue'),
        ('other-teams', 14, 'Teams', ['Down'], (0, 768, 324, 800), 'buy player'),
        ('fixture-list', 10, 'Teams', ['Down'], (0, 768, 324, 800), 'buy player'),
        ('team-history', 12, 'TeamHistory', ['Return'], (1260, 768, 1440, 800), 'esc'),
    ]
    rows = {}
    for name, menu, screen, before_space, area, expected in routes:
        folder = tmp / name
        folder.mkdir()
        for filename in ('SAVE1.1-0', 'ENGL-95.DAT'):
            shutil.copyfile(a.originals / 'One-Nil96' / filename, folder / filename)
        session = Session(folder)
        try:
            for _ in range(menu if menu < 9 else 17 - menu):
                session.key('Down' if menu < 9 else 'Up')
            session.wait(lambda s: s['menus'][0] == menu, f'{name}: main menu selection')
            session.key('Return')
            session.wait(lambda s: s['screen'] == screen, f'{name}: open')
            before_selection = session.state()['raster_sha256']
            for key in before_space:
                session.key(key)
            if name != 'team-history':
                session.wait(lambda s: s['raster_sha256'] != before_selection, f'{name}: move the bar')
            before = drawn_frame(session)
            before_space_sha = session.state()['raster_sha256']
            session.key('space')
            # An ignored key leaves the frame unchanged. Give a responding window time to paint.
            deadline = time.monotonic() + 2
            while session.state()['raster_sha256'] == before_space_sha and time.monotonic() < deadline:
                time.sleep(.02)
            after = drawn_frame(session)
            drawn = read_drawn_text(after.crop(area), name)
            normal = ' '.join(drawn.lower().split())
            changed = before.tobytes() != after.tobytes()
            screen_after = session.state()['screen']
            expected_screen = 'Squad' if name == 'players' else 'Teams'
            rows[name] = dict(drawn=drawn, changed=changed, screen=screen_after,
                              passed=screen_after == expected_screen and changed and expected in normal)
        finally:
            session.close()
    with a.record.open('x') as out:
        json.dump(rows, out, indent=2)
        out.write('\n')
    assert all(row['passed'] for row in rows.values()), rows



def check_watched_events(tmp):
    """[confirmed: F634 §2, F378] The commentary list takes the keys and holds the pitch."""
    for name in ('SAVE1.1-0', 'ENGL-95.DAT'):
        shutil.copyfile(a.originals / 'One-Nil96' / name, tmp / name)
    session = Session(tmp)
    try:
        set_watch(session, True)
        session.key('Return')
        session.wait(team_ready, 'the pre-match team screen')
        team_screen(session, 1, [])

        def pitch(state):
            view = state.get('watched')
            return state['screen'] == 'Watched' and not state['wait'] and view and view['shown'] == 'Play'

        def open_list():
            session.wait(lambda s: pitch(s) and s['watched']['lines'] >= 19, 'a pitch with 19 events')
            playing = drawn_bottom_row(session, 'watched-events-pitch').lower()
            session.key('space')
            opened = session.state()
            time.sleep(.5)
            still = session.state()
            assert pitch(still) and still['watched']['at'] == opened['watched']['at'], (
                'Space did not pause the pitch for the commentary list')
            newest = drawn_frame(session).tobytes()
            assert drawn_bottom_row(session, 'watched-events-list').lower() != playing, (
                'the window did not draw the list controls')
            return still['watched']['at'], newest

        paused, newest = open_list()
        session.key('Home')
        oldest = drawn_frame(session).tobytes()
        assert oldest != newest, 'Home did not draw the older events'
        session.key('Down')
        assert drawn_frame(session).tobytes() != oldest, 'Down did not scroll the list'
        session.key('End')
        assert drawn_frame(session).tobytes() == newest, 'End did not restore the newest events'
        session.key('r')
        assert session.state()['watched']['at'] == paused, 'R reached the match through the list'
        session.key('Escape')
        session.wait(lambda s: pitch(s) and s['watched']['at'] > paused, 'play after Escape')

        paused, _ = open_list()
        session.key('Return')
        session.wait(lambda s: pitch(s) and s['watched']['at'] > paused, 'play after Return')
        continue_week(session, 1)
        session.key('F7')
        session.wait(lambda s: s['message'] == 'Game saved.', 'the completed week')
        completed = sha(session.game.read_bytes())
        assert completed == ORACLE[1], 'opening the list changed the played week'
    finally:
        session.close()
    with a.record.open('x') as out:
        json.dump(dict(keys=keys, completed_sha256=completed), out, indent=2)
        out.write('\n')


def check_stop_watching(tmp):
    """[confirmed: F635 §4, F672 §1] R leaves watching and keeps the interval and team screen."""
    for name in ('SAVE1.1-0', 'ENGL-95.DAT'):
        shutil.copyfile(a.originals / 'One-Nil96' / name, tmp / name)
    session = Session(tmp)
    try:
        set_watch(session, True)
        session.key('Return')
        session.wait(team_ready, 'the pre-match team screen')
        team_screen(session, 1, [])

        def pitch_in_first_half(state):
            watched = state.get('watched') or {}
            return (state['screen'] == 'Watched' and not state['wait'] and watched.get('shown') == 'Play'
                    and watched.get('lines', 0) >= 19 and (watched.get('clock') or 0) > 45)

        def shown(state):
            return (state.get('watched') or {}).get('shown', '')

        session.wait(pitch_in_first_half, 'the watched pitch in the first half')
        session.key('r')
        first = session.wait(lambda s: shown(s).startswith('Statistics'), 'the interval statistics')
        assert shown(first) == 'Statistics(0)'
        frame = drawn_frame(session)
        assert 'key' in drawn_bottom_row(session, 'r-interval').lower(), 'the interval has no key prompt'
        time.sleep(.4)
        assert drawn_frame(session).tobytes() == frame.tobytes(), 'the interval left without a key'
        session.key('Return')
        session.wait(lambda s: s['screen'] == 'Watched' and (s['wait'] or '').startswith('Screen'),
                     'the team screen after the interval board')
        later = {}

        def inspect(state):
            if shown(state).startswith('Statistics') and shown(state) not in later:
                drawn = drawn_frame(session)
                later[shown(state)] = sha(drawn.tobytes())
                assert 'key' in drawn_bottom_row(session, 'r-full-time').lower(), 'full time has no key prompt'

        continue_week(session, 1, inspect)
        assert list(later) == ['Statistics(1)'], f'expected just the full-time board, saw {list(later)}'
        session.key('F7')
        session.wait(lambda s: s['message'] == 'Game saved.', 'the completed week')
        completed = sha(session.game.read_bytes())
    finally:
        session.close()
    with a.record.open('x') as out:
        json.dump(dict(keys=keys, completed_sha256=completed, interval_raster_sha256=sha(frame.tobytes()),
                       full_time_raster_sha256=later['Statistics(1)']),
                  out, indent=2)
        out.write('\n')


def check_substitution_banner(tmp):
    """[confirmed: F389, F499, F690] The computer substitution draws its timed line over the live pitch."""
    shutil.copyfile(a.check_substitution_banner, tmp / 'SAVE1.1-0')
    assert sha((tmp / 'SAVE1.1-0').read_bytes()) == ORACLE[1], 'use the recorded first watched week'
    shutil.copyfile(a.originals / 'One-Nil96/ENGL-95.DAT', tmp / 'ENGL-95.DAT')
    session = Session(tmp)
    try:
        set_watch(session, True)
        session.key('Return')
        session.wait(team_ready, 'the second week team screen')
        team_screen(session, 2, [])
        # T249's recorded opponent substitution occurs after this turn.
        frame = 75790
        deadline = time.monotonic() + 260
        answered = set()
        samples = {}
        while time.monotonic() < deadline:
            state = session.state()
            watched = state.get('watched') or {}
            at = watched.get('at', 0)
            around = frame - 150 <= at <= frame + 150
            if state['screen'] == 'Watched' and watched.get('shown') == 'Play':
                if around:
                    footer = drawn_frame(session).crop((0, 768, 1440, 800))
                    digest = sha(footer.tobytes())
                    now = time.monotonic()
                    sample = samples.setdefault(digest, dict(image=footer, first=now, last=now))
                    sample['last'] = now
                if at > frame + 150:
                    break
            wait = state.get('wait')
            shown = watched.get('shown', '')
            if state['screen'] == 'Watched' and not around and (wait or shown.startswith('Statistics')):
                signature = (wait, shown)
                if signature not in answered:
                    answered.add(signature)
                    session.key('Escape' if (wait or '').startswith('Notice') else 'Return')
            time.sleep(.025)
        else:
            raise AssertionError('the window did not play past the recorded substitution frame')
        for i, (banner, sample) in enumerate(samples.items()):
            # [confirmed: 96 DS:2EB8] The template puts "on for" between columns 29 and 38.
            words = sample['image'].crop((29 * 18, 0, 37 * 18, 32))
            text = read_drawn_text(words, f'substitution-footer-{i}')
            if ' '.join(text.lower().split()) == 'on for':
                assert sample['last'] - sample['first'] >= 1, 'the timed line left too soon'
                break
        else:
            raise AssertionError('the original substitution announcement was not drawn')
        continue_week(session, 2)
        session.key('F7')
        session.wait(lambda s: s['message'] == 'Game saved.', 'the completed week')
        completed = sha(session.game.read_bytes())
        assert completed == ORACLE[2], 'the substitution line changed the played week'
    finally:
        session.close()
    with a.record.open('x') as out:
        json.dump(dict(keys=keys, banner_sha256=banner, completed_sha256=completed), out, indent=2)
        out.write('\n')


def check_substitution_timeout(tmp):
    """[confirmed: F499, F636] An offered notice clears after four seconds unless a key answers it."""
    for filename in ('SAVE1.1-0', 'ENGL-95.DAT'):
        shutil.copyfile(a.originals / 'One-Nil96' / filename, tmp / filename)
    session = Session(tmp)
    try:
        set_watch(session, True)
        session.key('Return')
        session.wait(team_ready, 'the pre-match team screen')
        team_screen(session, 1, [])

        def play(s):
            watched = s.get('watched') or {}
            return s['screen'] == 'Watched' and watched.get('shown') == 'Play' and not s['wait']

        def team(s):
            return s['screen'] == 'Watched' and (s['wait'] or '').startswith('Screen')

        def notice(s):
            return s['screen'] == 'Watched' and (s['wait'] or '').startswith('Notice')

        session.wait(play, 'watched play')
        session.key('Escape')
        opened = session.wait(team, 'the team screen during play')
        for key in ('space', 'Return', 'Escape'):
            wait = opened['wait']
            session.key(key)
            opened = session.wait(lambda s: team(s) and s['wait'] != wait, 'the next team page')
        session.key('Return')

        first = session.wait(notice, 'the requested substitution notice')
        start = time.monotonic()
        footer = drawn_frame(session).crop((0, 768, 1440, 800))
        session.wait(play, 'play to resume without a key after the offered notice', 6)
        seconds = time.monotonic() - start
        assert 3.2 <= seconds <= 6, f'the notice cleared after {seconds:.2f} seconds'

        session.wait(lambda s: notice(s) and s['wait'] != first['wait'], 'the next substitution notice')
        another = drawn_frame(session).crop((0, 768, 1440, 800))
        session.key('Return')
        session.wait(team, 'Return on the next offer to open the team screen', 4)
        for name, image in [('timeout', footer), ('return', another)]:
            text = read_drawn_text(image, f'substitution-{name}')
            assert 'substitution' in text.lower(), 'the reached screen was not the substitution offer'
    finally:
        session.close()
    with a.record.open('x') as out:
        json.dump(dict(keys=keys, seconds=round(seconds, 3), timeout_sha256=sha(footer.tobytes()),
                       return_sha256=sha(another.tobytes())), out, indent=2)
        out.write('\n')


def check_chairman_overrules(tmp):
    """[confirmed: F648 §1] A refused bid draws the veto on the same panel only when over the limit."""
    fixture = a.check_chairman_overrules.read_bytes()
    known = json.loads((ROOT / 'records/T271/offer-panel-r0001.json').read_text())
    assert sha(fixture) == known['input_sha256'], 'use the recorded week-five save'
    # [derived: R41 + 0x52, F204] Only the cash balance changes in the overdrawn case.
    manager_balance = 154447 + 0x52
    player_club = 3 + 8 * 2590
    completed = ('9b14398a8990ec88d6b0d0a9b61f4f0a0afae4fb2889e672f75e9202bba2cdc6',
                 '497b1804cde2b05cc11e8192897cf11d1362bee434b065cf269cf1e498a40f14')
    rows = {}
    ANSWERS['ChairmanOverrules'] = 'Insert'
    for debt, expected in zip((False, True), completed):
        tag = 'overdrawn' if debt else 'within_limit'
        folder = tmp / tag
        folder.mkdir()
        shutil.copyfile(a.originals / 'One-Nil96/ENGL-95.DAT', folder / 'ENGL-95.DAT')
        start = bytearray(fixture)
        if debt:
            struct.pack_into('<i', start, manager_balance, -99_000_000)
        (folder / 'SAVE1.1-0').write_bytes(start)
        session = Session(folder)
        try:
            set_watch(session, False)
            offer, veto = None, None

            def inspect(s):
                nonlocal offer, veto
                if s['screen'] != 'Asked':
                    return
                if s['asked'] == 'Offer' and offer is None:
                    offer = drawn_frame(session).crop((0, 0, 1440, 768)).tobytes()
                if s['asked'] == 'ChairmanOverrules' and veto is None:
                    page = drawn_frame(session)
                    assert page.crop((0, 0, 1440, 768)).tobytes() == offer, 'the notice changed the bid panel'
                    footer = page.crop((0, 768, 1440, 800))
                    text = ' '.join(read_drawn_text(footer, 'chairman').lower().split())
                    assert 'chairman overrules you' in text and 'hit any key' in text, 'the veto was not drawn'
                    veto = sha(footer.tobytes())

            _, screens = play_week(session, 6, inspect)
            session.key('F7')
            session.wait(lambda s: s['message'] == 'Game saved.', 'the completed week')
            final = session.game.read_bytes()
            sold = final[player_club] != start[player_club]
            assert sha(final) == expected and sold == debt, 'the veto changed which sale took place'
            assert offer is not None, 'the bid did not appear'
            assert (veto is not None) == debt, 'the veto must appear only after the refusal over the limit'
            rows[tag] = dict(input_sha256=sha(start), completed_sha256=sha(final), sold=sold,
                             veto_sha256=veto, offer_panel_sha256=sha(offer), screens=screens)
        finally:
            session.close()
    with a.record.open('x') as out:
        json.dump(rows, out, indent=2)
        out.write('\n')


def check_team_match_statistics(tmp):
    """[confirmed: F624 §2.3, F635 §1] The statistics wait for one key before returning to the team menu."""
    for filename in ('SAVE1.1-0', 'ENGL-95.DAT'):
        shutil.copyfile(a.originals / 'One-Nil96' / filename, tmp / filename)
    session = Session(tmp)
    boards = {}
    try:
        set_watch(session, True)
        session.key('Return')
        session.wait(team_ready, 'the pre-match team screen')

        def play(s):
            watched = s.get('watched') or {}
            return (s['screen'] == 'Watched' and watched.get('shown') == 'Play'
                    and not s['wait'] and watched.get('at', 0) > 22)

        def check_menu(label, screen):
            def press(name):
                state = session.state()
                session.key(name)
                # The worker can report its new wait before the window redraws it.
                session.wait(lambda s: s['screen'] == screen and (s['wait'] or '').startswith('Screen')
                             and s['wait'] != state['wait'] and s['raster_sha256'] != state['raster_sha256'],
                             f'{label} to redraw after {name}', 10)
                time.sleep(.4)

            before = drawn_frame(session).tobytes()
            press('Up')
            selected = drawn_frame(session).tobytes()
            assert selected != before, 'the match stats selection did not move'
            press('Return')
            board = drawn_frame(session)
            assert board.tobytes() != selected, 'the match statistics were not drawn'
            corners = board.crop((0, 8 * 32, 1440, 9 * 32))
            assert 'corners' in read_drawn_text(corners, f'stats-{label}-corners').lower(), 'the statistics have no corners row'
            assert 'key' in drawn_bottom_row(session, f'stats-{label}-footer').lower(), 'the statistics have no key prompt'
            press('Down')
            assert drawn_frame(session).tobytes() == selected, 'the dismissal key also moved the team menu'
            press('Down')
            assert drawn_frame(session).tobytes() == before, 'the next key did not move the team menu'
            boards[label] = sha(board.tobytes())

        check_menu('pre-match', 'TeamScreen')
        session.key('Return')
        session.wait(play, 'watched play')
        session.key('Escape')
        session.wait(lambda s: s['screen'] == 'Watched' and (s['wait'] or '').startswith('Screen'),
                     'the watched team screen')
        time.sleep(.4)
        check_menu('watched', 'Watched')
        session.key('Return')
        session.wait(play, 'watched play after the team screen')
        continue_week(session, 1)
        session.key('F7')
        session.wait(lambda s: s['message'] == 'Game saved.', 'the completed week')
        completed = sha(session.game.read_bytes())
        assert completed == ORACLE[1], 'opening the statistics changed the played week'
    finally:
        session.close()
    with a.record.open('x') as out:
        json.dump(dict(keys=keys, board_sha256=boards, completed_sha256=completed), out, indent=2)
        out.write('\n')


def check_quit_watched(tmp):
    """[confirmed: F634 §2] F10 from the live pitch closes the window without saving the week."""
    for filename in ('SAVE1.1-0', 'ENGL-95.DAT'):
        shutil.copyfile(a.originals / 'One-Nil96' / filename, tmp / filename)
    save = tmp / 'SAVE1.1-0'
    original = save.read_bytes()
    session = Session(tmp)
    try:
        menu = sha(drawn_frame(session).tobytes())
        set_watch(session, True)
        session.key('Return')
        session.wait(team_ready, 'the pre-match team screen')
        team_screen(session, 1, [])

        def playing(state):
            watched = state.get('watched') or {}
            return (state['screen'] == 'Watched' and watched.get('shown') == 'Play' and not state['wait']
                    and watched.get('at', 0) > 22)

        session.wait(playing, 'watched play before quitting')
        pitch = sha(drawn_frame(session).tobytes())
        session.key('F10')
        try:
            status = session.process.wait(6)
        except subprocess.TimeoutExpired as error:
            raise AssertionError(f'F10 left the game open: {session.state().get("message")}') from error
        assert status == 0, f'the window exited with status {status}'
        assert save.read_bytes() == original, 'F10 modified the saved game'
    finally:
        session.close()
    session = Session(tmp)
    try:
        assert sha(drawn_frame(session).tobytes()) == menu, 'the saved game reopened on a different main screen'
    finally:
        session.close()
    with a.record.open('x') as out:
        json.dump(dict(keys=keys, exit_status=status, saved_sha256=sha(original),
                       pitch_sha256=pitch, reopened_sha256=menu), out, indent=2)
        out.write('\n')


def redraw_history_save(source):
    # [derived: F679 §2, onenil-archaeology 88078834, T200] A synthetic log long enough to scroll.
    # R51 contains two 9018-byte logs. Each starts with a reserved 18-byte entry.
    entries = b''.join(
        struct.pack('<BHBBBBIHHHB', ord('A') + i, 1 + i, i % 2, 1 + i, 24, 4,
                    25_000 * i, i, 0, 1, i)
        for i in range(1, 21)
    )
    log_size = 9018
    log = (bytes(18) + entries).ljust(log_size, b'\0')
    return source[:-2 * log_size] + log * 2


def check_redraw(tmp):
    # [confirmed: onenil-archaeology 88078834, F228, F644 §3, F679 §2–3, F229, F681 and F523]
    # The window must display these movements before the next key. #577, #273.
    routes = [
        ('fixtures', 9, 'WeekFixtures', ('Down', 'Down', 'Next', 'Home')),
        ('cups', 8, 'CupResults', ('Down', 'Right', 'Home')),
        ('history', 12, 'TeamHistory', ('Down', 'Next', 'Home', 'Return', 'Down', 'Right')),
        ('configuration', 15, 'Configuration', ('Down', 'Return', 'Up')),
        ('market', 3, 'Market', ('Right', 'Down', 'Left', 'Return', 'Up')),
        ('staff', 5, 'Hiring', ('Right', 'Down')),
    ]
    text_checks = {
        ('market', 0): ((1044, 32, 1440, 64), 'domestic'),
        ('market', 1): ((1044, 32, 1440, 64), 'foreign'),
        ('market', 3): ((1044, 32, 1440, 64), 'domestic'),
        ('market', 4): ((0, 32, 396, 64), 'gould'),
    }
    original = a.originals / 'One-Nil96'
    shipped = (original / 'SAVE1.1-0').read_bytes()
    rows = {}
    for name, menu, screen, route in routes:
        folder = tmp / name
        folder.mkdir()
        save = a.check_redraw.read_bytes() if name == 'cups' else shipped
        if name == 'history':
            save = redraw_history_save(save)
        (folder / 'SAVE1.1-0').write_bytes(save)
        shutil.copyfile(original / 'ENGL-95.DAT', folder / 'ENGL-95.DAT')
        session = Session(folder)
        try:
            for _ in range(menu if menu < 9 else 17 - menu):
                session.key('Down' if menu < 9 else 'Up')
            session.wait(lambda s: s['menus'][0] == menu, f'{name}: main menu selection')
            session.key('Return')
            session.wait(lambda s: s['screen'] == screen, f'{name}: open')
            previous = None
            steps = []
            for i, key in enumerate(('open', *route)):
                if key != 'open':
                    old_digest = session.state()['raster_sha256']
                    session.key(key)
                    deadline = time.monotonic() + 1.5
                    while session.state()['raster_sha256'] == old_digest and time.monotonic() < deadline:
                        time.sleep(.02)
                picture = drawn_frame(session)
                digest = sha(picture.tobytes())
                changed = digest != previous
                previous = digest
                state = session.state()
                row = dict(key=key, sha256=digest, changed=changed,
                           passed=changed and state['screen'] == screen)
                check = text_checks.get((name, i))
                if check:
                    area, expected = check
                    row['text'] = read_drawn_text(picture.crop(area), f'{name}-{i}')
                    row['passed'] &= expected in row['text'].lower()
                if (name, key) == ('market', 'Up'):
                    row['passed'] &= ' Bid ' in state['market_screen']
                picture.save(a.shots / f'{name}-frame-{i}.png')
                steps.append(row)
            rows[name] = steps
        finally:
            session.close()
    with a.record.open('x') as out:
        json.dump(rows, out, indent=2)
        out.write('\n')
    failures = [f'{name} {i} {step["key"]}' for name, steps in rows.items()
                for i, step in enumerate(steps) if not step['passed']]
    assert not failures, f'window redraw checks failed: {", ".join(failures)}'


def check_watch_off(tmp):
    """[confirmed: F635] The two regulation boards, with the original's shipped friendly."""
    # [measured: T261] The text cells match the One-Nil 96 capture exactly. Pin the
    # painted pixels as well, so stale frames and missing or obscured cells fail.
    boards = {
        'half': ('f2f0fccca5d6ac67bd80d69d2e869d4dab274c5ec723f46e0959f2b0937128cd',
                 '2e850672bd40d6d40e3a0df5574e6cdb1abd0b31f2a3366139d8fb07e12bbd8f'),
        'full': ('b01f8b4f6a2e5eb7969bad407ac51a671d27bf950c3bf832334634b5c28cf17b',
                 'd6ec60e50e2cb0800ef8263ab921132c7607a25a13e44b02338e0060c0e37e33'),
    }
    original = a.originals / 'One-Nil96'
    for name in ('SAVE1.1-0', 'ENGL-95.DAT'):
        shutil.copyfile(original / name, tmp / name)
    session = Session(tmp)
    evidence = []
    try:
        set_watch(session, False)
        session.key('Return')
        session.wait(team_ready, 'the opening team screen')
        session.key('Return')
        for phase in ('half', 'full'):
            state = session.wait(lambda s: s['screen'] in ('MatchBoard', 'Asked'),
                                 f'the {phase}-time match board')
            assert state['screen'] == 'MatchBoard', f'{phase} time: went straight to {state["asked"]}'
            picture = drawn_frame(session)
            picture.save(a.shots / f'{phase}-time-board.png')
            cells = sha(bytes(state['match_board']))
            raster = sha(picture.tobytes())
            evidence.append({'phase': phase, 'cells_sha256': cells, 'raster_sha256': raster})
            assert (cells, raster) == boards[phase], f'{phase} time: unexpected board cells or pixels'
            # Space answers the board and does not also open the team screen's squad.
            session.key('space')
            if phase == 'half':
                team = session.wait(team_ready, 'the half-time team screen')
                cells = sha(bytes(team['team']))
                assert cells == '0c352266b60c3e345d7f4b14539840b742c6f02ea3b541fdc0e3c5eab825488d'
                menu = drawn_frame(session)
                menu.save(a.shots / 'half-time-team.png')
                evidence.append({'phase': 'interval', 'cells_sha256': cells, 'raster_sha256': sha(menu.tobytes())})
                squad = pressed(session, 'space')
                cells = sha(bytes(squad['team']))
                assert cells == '7807b1cd579f9aea74027e61c6795cfb551d87805c17bb81b839df850c95b2fc'
                roster = drawn_frame(session)
                roster.save(a.shots / 'half-time-squad.png')
                assert sha(roster.tobytes()) != sha(menu.tobytes()), 'Space did not redraw the squad'
                evidence.append({'phase': 'squad', 'cells_sha256': cells, 'raster_sha256': sha(roster.tobytes())})
                pressed(session, 'Escape')
                assert sha(drawn_frame(session).tobytes()) == sha(menu.tobytes()), 'Escape did not restore the team screen'
                session.key('Return')
        session.wait(lambda s: s['screen'] == 'Asked' and s['asked'] == 'Statement', 'the accounts after full time')
        session.key('space')
        session.wait(lambda s: s['screen'] == 'WeekNews', 'the transfer news')
        session.key('space')
        session.wait(lambda s: s['screen'] == 'Main', 'the menu after the week')
        session.key('F7')
        session.wait(lambda s: s['message'] == 'Game saved.', 'the completed save')
        digest = sha(session.game.read_bytes())
        assert digest == '2e602c4e96ea113b060935bccee71329cbc185a757c5aa6c18f19fef96d188f6', f'the completed save differs: {digest}'
        evidence.append({'save_sha256': digest})
    finally:
        session.close()
        with a.record.open('x') as out:
            json.dump(evidence, out, indent=2)
            out.write('\n')


if a.check_watch_off:
    with tempfile.TemporaryDirectory(prefix='onenil-watch-off-') as scratch:
        check_watch_off(Path(scratch))
    raise SystemExit


def check_watch_off_injury(tmp):
    """[confirmed: F636 §1] A natural offered substitution in the second leg against IFK Gothenburg."""
    data = a.check_watch_off_injury.read_bytes()
    assert sha(data) == '520402e3adc22936fa3762e74179a8abbe78444ae9b9559794714ef8ff0bad65', 'use the original week-11 save'
    original = a.originals / 'One-Nil96'
    results = {}
    for action in ('replace', 'dismiss'):
        work = tmp / action
        work.mkdir()
        (work / 'SAVE1.1-0').write_bytes(data)
        shutil.copyfile(original / 'ENGL-95.DAT', work / 'ENGL-95.DAT')
        session = Session(work)
        screens = {}
        results[action] = {'drawn': screens}

        def capture(name, state, page):
            image = drawn_frame(session)
            image.save(a.shots / f'{action}-{name}.png')
            screens[name] = dict(cells_sha256=sha(bytes(state[page])), raster_sha256=sha(image.tobytes()))

        try:
            set_watch(session, False)
            session.key('Return')
            session.wait(team_ready, 'the opening team screen')
            refused = []
            team_screen(session, 12, refused)
            assert len(refused) == 1, refused
            notice = session.wait(lambda s: s['screen'] in ('MatchNotice', 'MatchBoard', 'Asked'),
                                  'the first stoppage after kick-off')
            assert notice['screen'] == 'MatchNotice', f'injury offer missed at {notice["screen"]}'
            capture('offer', notice, 'match_board')
            if action == 'replace':
                session.key('space')
                team = session.wait(team_ready, 'the injury team screen')
                capture('team', team, 'team')
                squad = pressed(session, 'space')
                capture('squad', squad, 'team')
                exchange(session, 10, 13)
                capture('replaced', session.wait(team_ready, 'the changed squad'), 'team')
                pressed(session, 'Escape')
                pressed(session, 'Return', may_leave=True)
            else:
                session.key('Escape')
                continued = session.wait(lambda s: (s.get('wait') and s['wait'] != notice['wait'])
                                          or s['screen'] == 'Asked', 'play to resume without the team screen')
                assert continued['screen'] != 'TeamScreen', 'Escape opened the team screen'
                assert continued['screen'] == 'MatchNotice', 'the original offers another substitution'
                expired = session.wait(lambda s: (s.get('wait') and s['wait'] != continued['wait'])
                                        or s['screen'] == 'Asked', 'the repeated offer to expire', 12)
                assert expired['screen'] != 'TeamScreen', 'an expired offer opened the team screen'
            continue_week(session, 12)
            session.key('F7')
            session.wait(lambda s: s['message'] == 'Game saved.', 'the completed save')
            results[action]['save_sha256'] = sha(session.game.read_bytes())
        finally:
            session.close()
    with a.record.open('x') as out:
        json.dump(results, out, indent=2)
        out.write('\n')
    expected = {
        'offer': ('6d9ad12fe402e6294fc648f0fb15c74e05b170cd58fbc618149d3fa7bbda57ce',
                  'dc6531d46cb74d9de787c98273b97b861b03d1a0785349e14949cba69e73c8b7'),
        'team': ('d11c46175f520732a1bd5336e81a6df007d4838f455267447d44dba93a007a6f',
                 '11168ec3b0241d8013d201c77dad68cf0ac8c4de8269647ed2a5a99c2e2e63fe'),
        'squad': ('13ef5c364ec9e7b11a8c8760fd3ec07aff6749649fbb8361769eb7bf16c67424',
                  '75fa79d5c2edee31d4f7b4c7d764fac0e08dc847ecab97757a0dcd746c47d2c0'),
        'replaced': ('924827f046628a363fcc87e38d129bc5f8e19d6a02e28f6bc6d108525ce88cb3',
                     'b7811368e9aa9610c8e7a98772732497d67cc4aaef2ec00721b96065f6dd50b6'),
    }
    for action, result in results.items():
        for name, actual in result['drawn'].items():
            assert (actual['cells_sha256'], actual['raster_sha256']) == expected[name], f'{action} {name}: {actual}'
    assert results['replace']['save_sha256'] == '7e619282c8051aacc7beaa76fc45bf92451c5415cdcee4bff25d7fcf48f997cc', results
    assert results['dismiss']['save_sha256'] == '543ce08c25e03adb5b6cfcc85015669707ccc779ef73f646412eac8aada4b508', results


if a.check_watch_off_injury:
    with tempfile.TemporaryDirectory(prefix='onenil-watch-off-injury-') as scratch:
        check_watch_off_injury(Path(scratch))
    raise SystemExit


def check_watch_off_extra_time(tmp):
    """[confirmed: F276, F635, F636] The original's extra halves, penalty order and an injury during extra time."""
    oracle = json.loads((ROOT / 'records/T263/watch-off-extra-r0001.json').read_text())
    results = {}

    def opening(name, start):
        ref = oracle[name]
        data = start.read_bytes()
        assert sha(data) == ref['input_sha256'], f"use the original week {ref['week'] - 1} save for {name}"
        work = tmp / name
        work.mkdir()
        (work / 'SAVE1.1-0').write_bytes(data)
        shutil.copyfile(a.originals / 'One-Nil96' / 'ENGL-95.DAT', work / 'ENGL-95.DAT')
        return Session(work)

    def capture(name, label, session, state):
        key = 'match_board' if state['screen'] in ('MatchBoard', 'MatchNotice') else 'team'
        frame = drawn_frame(session)
        frame.save(a.shots / f'{name}-{label}.png')
        cells = sha(bytes(state[key]))
        results[name]['drawn'][label] = dict(cells_sha256=cells, raster_sha256=sha(frame.tobytes()))
        if name == 'cup' and not label.startswith('order-'):
            expected = oracle[name]['cells'][label]
            assert cells == expected, f'{name} {label}: {cells} differs from original {expected}'
        return cells

    def next_wait(session, previous=None):
        return session.wait(
            lambda s: s['screen'] in ('TeamScreen', 'MatchBoard', 'MatchNotice')
            and s['wait'] and s['wait'] != previous, 'the next stop in the cup tie')

    def saved(name, session):
        continue_week(session, oracle[name]['week'])
        session.key('F7')
        session.wait(lambda s: s['message'] == 'Game saved.', 'the completed save')
        digest = sha(session.game.read_bytes())
        results[name]['save_sha256'] = digest
        assert digest == oracle[name]['save_sha256'], f'{name}: the completed save differs: {digest}'

    def cup(session):
        state = next_wait(session)
        assert state['screen'] == 'MatchBoard' and state['wait'].startswith('Interval'), state['wait']
        capture('cup', 'regulation', session, state)
        session.key('space')
        for stage in ('regulation_team', 'extra_first', 'extra_interval'):
            state = next_wait(session, state['wait'])
            assert state['screen'] == 'TeamScreen' and state['wait'].startswith('Screen'), (stage, state['wait'])
            capture('cup', stage, session, state)
            if stage == 'extra_interval':
                *change, resume = oracle['cup']['extra_interval_keys']
                for key in change:
                    state = pressed(session, key)
                capture('cup', 'edited_extra_interval', session, state)
            else:
                resume = 'Return'
            pressed(session, resume, may_leave=True)
        state = next_wait(session, state['wait'])
        assert state['screen'] == 'MatchBoard' and state['wait'].startswith('Result'), state['wait']
        capture('cup', 'penalty_notice', session, state)
        session.key('space')
        for i, expected in enumerate(oracle['cup']['order'], 1):
            state = next_wait(session, state['wait'])
            assert state['screen'] == 'TeamScreen' and state['wait'].startswith('Order'), (i, state['wait'])
            cells = capture('cup', f'order-{i:02}', session, state)
            assert cells == expected, f'penalty order {i}: {cells} differs from original {expected}'
            session.key('Return')
        state = next_wait(session, state['wait'])
        assert state['screen'] == 'MatchBoard' and state['wait'].startswith('Result'), state['wait']
        capture('cup', 'result', session, state)

    def combined(session):
        previous, team_count, orders = None, 0, 0
        regulation = penalty = opened_injury = False
        deadline = time.monotonic() + 900
        while time.monotonic() < deadline:
            state = next_wait(session, previous)
            previous = state['wait']
            if state['screen'] == 'MatchNotice':
                if team_count == 3 and not opened_injury:
                    capture('combined', 'injury_offer', session, state)
                    offer, open_squad, down, leave, resume = oracle['combined']['injury_keys_after_extra_interval']
                    session.key(offer)
                    state = next_wait(session, previous)
                    assert state['screen'] == 'TeamScreen' and state['wait'].startswith('Screen'), state['wait']
                    capture('combined', 'injury_team', session, state)
                    squad = pressed(session, open_squad)
                    before = capture('combined', 'injury_squad', session, squad)
                    moved = pressed(session, down)
                    after = capture('combined', 'injury_squad_moved', session, moved)
                    assert before != after, 'Down did not change the selected player'
                    frames = results['combined']['drawn']
                    assert (frames['injury_squad']['raster_sha256'] != frames['injury_squad_moved']['raster_sha256']), \
                        'Down did not redraw the injury squad'
                    state = pressed(session, leave)
                    previous = state['wait']
                    pressed(session, resume, may_leave=True)
                    opened_injury = True
                else:
                    session.key('Escape')
            elif state['screen'] == 'TeamScreen':
                if previous.startswith('Order'):
                    assert penalty and opened_injury, 'penalty order before the notice or injury team'
                    orders += 1
                    if orders == 1:
                        capture('combined', 'order', session, state)
                    session.key('Return')
                else:
                    assert regulation and previous.startswith('Screen') and team_count < 3, previous
                    stage = ('regulation_team', 'extra_first', 'extra_interval')[team_count]
                    capture('combined', stage, session, state)
                    team_count += 1
                    pressed(session, 'Return', may_leave=True)
            elif previous.startswith('Interval'):
                assert not regulation, 'another regulation board'
                capture('combined', 'regulation', session, state)
                regulation = True
                session.key('space')
            elif orders:
                capture('combined', 'result', session, state)
                assert orders == 9, orders
                return
            else:
                assert opened_injury and not penalty and previous.startswith('Result'), previous
                capture('combined', 'penalty_notice', session, state)
                penalty = True
                session.key('space')
        raise AssertionError('the combined week never finished the match')

    try:
        for name, start, visit in zip(('cup', 'combined'), a.check_watch_off_extra_time, (cup, combined)):
            session = opening(name, start)
            results[name] = {'drawn': {}}
            try:
                set_watch(session, False)
                session.key('Return')
                session.wait(team_ready, 'the opening team screen')
                team_screen(session, oracle[name]['week'], [])
                visit(session)
                saved(name, session)
            finally:
                session.close()
        for name, result in results.items():
            expected = oracle['x11']['results'][name]['drawn']
            for label, frame in result['drawn'].items():
                assert frame == expected[label], f'{name} {label}: the actual window frame differs from the recorded frame'
    finally:
        with a.record.open('x') as out:
            json.dump(results, out, indent=2)
            out.write('\n')


def check_week_order(tmp):
    oracle = json.loads((ROOT / 'records/T264/week-order-r0001.json').read_text())
    league, cup, rollover = (path.read_bytes() for path in a.check_week_order)
    # [confirmed: F523 / T714] Revisit the rollover with no club. A computer club's sale then gives it transfer news.
    no_club = bytearray(rollover)
    no_club[144577] = 0  # F03, first human club (DS:DCBA)
    inputs = dict(league=league, cup=cup, rollover=rollover, rollover_with_news=no_club)
    results = {}
    try:
        for name, initial in inputs.items():
            expected = oracle['cases'][name]
            assert sha(initial) == expected['input_sha256'], f'{name}: wrong input save'
            work = tmp / name
            work.mkdir()
            (work / 'SAVE1.1-0').write_bytes(initial)
            shutil.copyfile(a.originals / 'One-Nil96/ENGL-95.DAT', work / 'ENGL-95.DAT')
            session = Session(work)
            frames = []
            results[name] = dict(frames=frames)

            def inspect(state):
                screen = state['screen']
                if screen not in ('Asked', 'CupDraw', 'FriendlyNotice', 'WeekNews'):
                    return
                image = drawn_frame(session)
                # The worker may have advanced while X11 was reading the pixels. Label the frame that was painted.
                state = session.state()
                if sha(image.resize((720, 400), Image.Resampling.NEAREST).tobytes()) != state['raster_sha256']:
                    return
                screen = state['screen']
                if screen not in ('Asked', 'CupDraw', 'FriendlyNotice', 'WeekNews'):
                    return
                label = state['asked'] if screen == 'Asked' else screen
                frame = dict(label=label, raster_sha256=sha(image.tobytes()))
                if frames and frames[-1] == frame:
                    return
                frames.append(frame)
                image.save(a.shots / f'{name}-{len(frames):02}-{label}.png')
                if screen == 'FriendlyNotice':
                    # [confirmed: F160] Ordinary keys are ignored and Esc leaves the notice.
                    session.key('Return')
                    time.sleep(.15)
                    assert session.state()['screen'] == screen
                    assert sha(drawn_frame(session).tobytes()) == frame['raster_sha256']

            try:
                set_watch(session, False)
                play_week(session, expected['week'], inspect)
                session.key('F7')
                session.wait(lambda s: s['message'] == 'Game saved.', 'the completed save')
                results[name]['save_sha256'] = sha(session.game.read_bytes())
                assert frames == expected['frames'], f'{name}: actual screen order {frames}'
                assert results[name]['save_sha256'] == expected['save_sha256'], f'{name}: completed save differs'
            finally:
                session.close()
    finally:
        with a.record.open('x') as out:
            json.dump(results, out, indent=2)
            out.write('\n')


def check_honours(tmp):
    oracle = json.loads((ROOT / 'records/T265/honours-r0001.json').read_text())
    results = {}
    try:
        for name, start in zip(('cup', 'title', 'promotion'), a.check_honours, strict=True):
            expected = oracle['cases'][name]
            assert sha(start.read_bytes()) == expected['input_sha256'], f'{name}: wrong input save'
            work = tmp / name
            work.mkdir()
            shutil.copyfile(start, work / 'SAVE1.1-0')
            shutil.copyfile(a.originals / 'One-Nil96/ENGL-95.DAT', work / 'ENGL-95.DAT')
            session = Session(work)
            sequence, drawn = [], []
            results[name] = dict(sequence=sequence, honours=drawn)

            def inspect(state):
                screen, question = state['screen'], state['asked']
                if screen == 'MatchBoard' and (state['wait'] or '').startswith('Result'):
                    stage = 'full time'
                elif screen == 'CupDraw':
                    stage = 'cup results'
                elif screen == 'Asked' and question in ('Statement', 'SaveSeason', 'Retired', 'Retiring'):
                    stage = question
                elif screen == 'Honours':
                    stage = 'honours'
                    image = drawn_frame(session)
                    time.sleep(.15)
                    assert session.state()['screen'] == 'Honours', 'the page did not wait for a key'
                    assert image.tobytes() == drawn_frame(session).tobytes(), 'the page changed before its key'
                    cells = bytes(session.state()['week_page_cells'])
                    assert len(cells) == 4000
                    drawn.append(dict(cells_sha256=sha(cells), raster_sha256=sha(image.tobytes())))
                    image.save(a.shots / f'{name}-honours.png')
                else:
                    return
                if stage not in sequence:
                    sequence.append(stage)

            try:
                set_watch(session, False)
                play_week(session, expected['week'], inspect)
                session.key('F7')
                session.wait(lambda s: s['message'] == 'Game saved.', 'the completed save')
                results[name]['save_sha256'] = sha(session.game.read_bytes())
                assert sequence == expected['sequence'], f'{name}: actual screen order {sequence}'
                assert drawn == [expected['honours']], f'{name}: the drawn congratulations page differs: {drawn}'
                assert results[name]['save_sha256'] == expected['save_sha256'], f'{name}: completed save differs'
            finally:
                session.close()
    finally:
        with a.record.open('x') as out:
            json.dump(results, out, indent=2)
            out.write('\n')


def check_season_movement(tmp):
    oracle = json.loads((ROOT / 'records/T266/season-movement-r0001.json').read_text())
    results = {}
    try:
        for name, start in zip(('dismissal', 'promotion'), a.check_season_movement, strict=True):
            expected = oracle['cases'][name]
            assert sha(start.read_bytes()) == expected['input_sha256'], f'{name}: wrong input save'
            work = tmp / name
            work.mkdir()
            shutil.copyfile(start, work / 'SAVE1.1-0')
            shutil.copyfile(a.originals / 'One-Nil96/ENGL-95.DAT', work / 'ENGL-95.DAT')
            session = Session(work)
            sequence, drawn = [], {}
            results[name] = dict(sequence=sequence, drawn=drawn)

            def inspect(state):
                screen = state['screen']
                stage = state['asked'] if screen == 'Asked' else screen
                if stage in ('SaveSeason', 'Dismissed', 'Promoted', 'Relegated', 'Honours', 'Retired', 'Retiring') and stage not in sequence:
                    sequence.append(stage)
                if screen not in ('Promoted', 'Relegated'):
                    return
                before = drawn_frame(session)
                cells = bytes(session.state()['week_page_cells'])
                assert len(cells) == 4000
                session.key('Insert')
                time.sleep(.2)
                assert session.state()['screen'] == screen, f'{screen}: Insert left the page'
                assert bytes(session.state()['week_page_cells']) == cells, f'{screen}: Insert changed cells'
                assert drawn_frame(session).tobytes() == before.tobytes(), f'{screen}: Insert changed pixels'
                drawn[screen] = dict(cells_sha256=sha(cells), raster_sha256=sha(before.tobytes()))
                before.save(a.shots / f'{name}-{screen.lower()}.png')

            try:
                set_watch(session, False)
                play_week(session, 58, inspect)
                session.key('F7')
                session.wait(lambda s: s['message'] == 'Game saved.', 'the completed save')
                results[name]['save_sha256'] = sha(session.game.read_bytes())
                assert sequence == expected['sequence'], f'{name}: actual screen order {sequence}'
                for screen in ('Promoted', 'Relegated'):
                    assert drawn[screen]['cells_sha256'] == expected['cells_sha256'][screen], (
                        f'{name}: {screen} cells differ: {drawn[screen]}')
                    assert drawn[screen]['raster_sha256'] == expected['raster_sha256'][screen], (
                        f'{name}: {screen} pixels differ: {drawn[screen]}')
                assert results[name]['save_sha256'] == expected['save_sha256'], f'{name}: completed save differs'
            finally:
                session.close()
    finally:
        with a.record.open('x') as out:
            json.dump(results, out, indent=2)
            out.write('\n')


if a.check_season_movement:
    with tempfile.TemporaryDirectory(prefix='onenil-season-movement-') as scratch:
        check_season_movement(Path(scratch))
    raise SystemExit


def check_original_discovery(tmp):
    source_dir = a.originals / 'One-Nil96'
    original_week = json.loads((ROOT / 'records/T182/weeks-r0001.json').read_text())['weeks'][0]
    reference = json.loads((ROOT / 'records/T267/original-discovery-r0001.json').read_text())
    assert sha((source_dir / 'SAVE1.1-0').read_bytes()) == reference['input_sha256'], 'wrong original save'
    expected_new = next(row['original_image_sha256'] for row in
                        json.loads((ROOT / 'records/T212/weeks-r0001.json').read_text())['rows']
                        if row['set'] == 'A' and row['week'] == 0)
    results = {}
    try:
        for name in ('installed', 'beside-save', 'beside-league', 'missing', 'new-game'):
            work, saves, leagues = (tmp / name / part for part in ('work', 'saves', 'leagues'))
            for folder in (work, saves, leagues):
                folder.mkdir(parents=True)
            league = (saves if name == 'installed' else leagues) / 'ENGL-95.DAT'
            shutil.copyfile(source_dir / league.name, league)
            save = saves / 'SAVE1.1-0'
            if name != 'new-game':
                shutil.copyfile(source_dir / save.name, save)
            if name != 'missing':
                # The league-side case also exercises DOS filenames extracted in lowercase.
                program = saves if name == 'beside-save' else league.parent
                shutil.copyfile(source_dir / '1-0.EXE', program /
                                ('1-0.exe' if name == 'beside-league' else '1-0.EXE'))
                shutil.copyfile(source_dir / '1-0.PAL', program / '1-0.PAL')
            session = Session(work, save=save, load=name != 'new-game', league=league, local_exe=True)
            results[name] = {}
            try:
                if name == 'missing':
                    session.key('Return')
                    state = session.wait(lambda s: '1-0.EXE' in s['message'], 'the executable refusal')
                    frame = drawn_frame(session)
                    frame.save(a.shots / 'missing.png')
                    assert sha(frame.tobytes()) == reference['missing_raster_sha256'], (
                        'the drawn missing-file message differs')
                    results[name]['message'] = state['message'].split(' Searched:')[0]
                    assert 'beside save or league' in state['message'], state['message']
                    assert str(saves / '1-0.EXE') in state['message'], state['message']
                    assert str(leagues / '1-0.EXE') in state['message'], state['message']
                    assert '.cache/One-Nil96/1-0.EXE' in state['message'], state['message']
                    assert save.read_bytes() == (source_dir / save.name).read_bytes(), 'the game changed'
                elif name == 'new-game':
                    new_name = start_new_game(session, choose_season=False)
                    drawn_frame(session).save(a.shots / 'new-game.png')
                    session.key('F7')
                    session.wait(lambda s: s['message'] == 'Game saved.', 'the new save')
                    results[name]['save_sha256'] = sha((saves / new_name).read_bytes())
                    assert results[name]['save_sha256'] == expected_new, results[name]
                else:
                    before = drawn_frame(session)
                    before.save(a.shots / f'{name}.png')
                    assert sha(before.tobytes()) == reference['override_main_raster_sha256'], (
                        f'{name}: the drawn menu differs from the original-file override')
                    set_watch(session, False)
                    _, screens = play_week(session, 1)
                    assert 'TeamScreen' in screens and 'MatchBoard' in screens, screens
                    session.key('F7')
                    session.wait(lambda s: s['message'] == 'Game saved.', 'the completed save')
                    results[name].update(main_raster_sha256=sha(before.tobytes()), screens=screens,
                                         save_sha256=sha(session.game.read_bytes()))
                    assert results[name]['save_sha256'] == original_week['oracle_image_sha256'], results[name]
            finally:
                session.close()
    finally:
        with a.record.open('x') as out:
            json.dump(results, out, indent=2)
            out.write('\n')


if a.check_original_discovery:
    with tempfile.TemporaryDirectory(prefix='onenil-original-discovery-') as scratch:
        check_original_discovery(Path(scratch))
    raise SystemExit


def check_quit(tmp):
    oracle = json.loads((ROOT / 'records/T268/quit-r0001.json').read_text())
    source_dir = a.originals / 'One-Nil96'
    image = bytearray((source_dir / 'SAVE1.1-0').read_bytes())
    # F248's Auto save byte. The original run uses the same unsaved-week input.
    image[144042 + 0xF4] = 0
    assert sha(image) == oracle['input_sha256'], 'wrong original save'
    results = {}
    try:
        for name in ('cancel', 'save', 'discard', 'autosave', 'failed-write'):
            work = tmp / name
            work.mkdir()
            (work / 'SAVE1.1-0').write_bytes(image)
            shutil.copyfile(source_dir / 'ENGL-95.DAT', work / 'ENGL-95.DAT')
            session = Session(work)
            result = results[name] = dict(pages={})
            expected = oracle['cases']['save' if name == 'failed-write' else name]

            def read_prompt(screen, label, menu):
                session.wait(lambda s: s['screen'] == screen, label)
                frame = drawn_frame(session)
                frame.save(a.shots / f'{name}-{label}.png')
                assert frame.crop((0, 0, 1440, 768)).tobytes() == menu, f'{name}: F10 replaced the main menu'
                cells = bytes(session.state()['quit_row_cells'])
                assert len(cells) == 160
                result['pages'][label] = dict(row_sha256=sha(cells), raster_sha256=sha(frame.tobytes()))
                assert sha(cells) == expected['rows'][label], f'{name}: {label} row differs: {result["pages"][label]}'
                return frame

            try:
                set_watch(session, False)
                play_week(session, 1)
                assert session.game.read_bytes() == image, 'week one was saved before F10'
                if name == 'autosave':
                    session.key('Up')
                    session.key('Up')
                    session.wait(lambda s: s['menus'][0] == 15, 'the configuration row')
                    session.key('Return')
                    session.wait(lambda s: s['screen'] == 'Configuration', 'the game configuration')
                    for key in ('Home', 'Down', 'Down', 'Return', 'Escape', 'Down', 'Down'):
                        session.key(key)
                    session.wait(lambda s: s['screen'] == 'Main' and s['menus'][0] == 0, 'the play row')
                else:
                    session.key('Down')
                    session.wait(lambda s: s['menus'][0] == 1, 'the players row')
                    session.key('Up')
                    session.wait(lambda s: s['menus'][0] == 0, 'the play row')
                frame = drawn_frame(session)
                menu = frame.crop((0, 0, 1440, 768)).tobytes()
                session.key('F10')
                prompt = read_prompt('Quit', 'quit', menu)
                session.key('Return')
                assert drawn_frame(session).tobytes() == prompt.tobytes(), 'Return answered the quit question'
                if name == 'cancel':
                    session.key('Escape')
                    session.wait(lambda s: s['screen'] == 'Main', 'the same menu after Escape')
                    assert drawn_frame(session).tobytes() == frame.tobytes(), 'the menu changed after cancelling'
                    assert session.process.poll() is None
                else:
                    session.key('y')
                    if name != 'autosave':
                        read_prompt('QuitSave', 'save', menu)
                        assert session.game.read_bytes() == image, 'the game was saved before the second answer'
                        if name == 'failed-write':
                            # Force only the atomic temporary write to fail, leaving the old save in place.
                            blocked = session.game.with_suffix('.1-0.new')
                            blocked.mkdir()
                            session.key('y')
                            session.wait(lambda s: s['screen'] == 'Main' and s['message'].startswith('Save refused:'),
                                         'the failed save to leave the window open')
                            assert session.game.read_bytes() == image, 'the failed write changed the previous save'
                            assert session.process.poll() is None
                            blocked.rmdir()
                            session.key('F10')
                            session.wait(lambda s: s['screen'] == 'Quit', 'the retried quit')
                            session.key('y')
                            session.wait(lambda s: s['screen'] == 'QuitSave', 'the retried save')
                            session.key('y')
                        else:
                            session.key('n' if name == 'discard' else 'y')
                    assert session.process.wait(timeout=20) == 0, session.stderr.read_text()
                result['file_sha256'] = sha(session.game.read_bytes())
                assert result['file_sha256'] == expected['file_sha256'], f'{name}: saved game differs'
            finally:
                session.close()
    finally:
        with a.record.open('x') as out:
            json.dump(results, out, indent=2)
            out.write('\n')


if a.check_quit:
    with tempfile.TemporaryDirectory(prefix='onenil-quit-') as scratch:
        check_quit(Path(scratch))
    raise SystemExit


def check_job_announcement(tmp):
    start = '3fa0fa561bcdf6d34f761a7719fcda8ad4cf7835ca79c4d0cb604250ee65a780'
    assert sha(a.check_job_announcement.read_bytes()) == start, 'use the original career after advance 169'
    shutil.copyfile(a.check_job_announcement, tmp / 'SAVE1.1-0')
    shutil.copyfile(a.originals / 'One-Nil96/ENGL-95.DAT', tmp / 'ENGL-95.DAT')
    results = {}
    session = Session(tmp)

    footer = (0, 768, 1440, 800)

    def capture(name, expected_footer=None):
        deadline = time.monotonic() + 10
        image = drawn_frame(session)
        # The observer can report the question before the window has drawn its row.
        while expected_footer and sha(image.crop(footer).tobytes()) != expected_footer:
            image.save(a.shots / f'{name}.png')
            assert time.monotonic() < deadline, f'{name}: the expected footer was not drawn'
            time.sleep(.02)
            image = drawn_frame(session)
        image.save(a.shots / f'{name}.png')
        results[name] = sha(image.tobytes())
        return image

    def save():
        session.key('F7')
        session.wait(lambda s: s['message'] == 'Game saved.', 'save')
        return sha(session.game.read_bytes())

    try:
        assert not session.state()['watch_match']
        opening = capture('before')
        session.key('Return')
        s = session.wait(lambda s: s['screen'] == 'Asked' or s['message'].startswith('Week played'),
                         'the job announcement', 15)
        assert s['asked'] == 'JobAnnouncement', f'advance 170 reached {s["screen"]} without the job announcement'
        # [measured: T279] The drawn Watford announcement and the later decision have distinct rows.
        notice = capture('announcement', 'c8fd54d89184af41f972033383ac3567b753bf68a50e558c7dc941f7d7b7f04f')
        top = (0, 0, 1440, 768)
        assert opening.crop(top).tobytes() == notice.crop(top).tobytes(), 'the menu behind the notice changed'
        for key in ('Return', 'y', 'n'):
            session.key(key)
            assert session.state()['asked'] == 'JobAnnouncement', f'{key} dismissed the job announcement'
            assert capture(f'after-{key}').tobytes() == notice.tobytes(), f'{key} changed the notice'
        assert sha(session.game.read_bytes()) == start, 'the pending week saved before Escape'
        session.key('Escape')
        session.wait(lambda s: s['screen'] == 'Main' and s['message'].startswith('Week played'),
                     'Escape dismisses the notice')
        capture('dismissed')
        assert results['dismissed'] != results['announcement']
        results['notice_save'] = save()
        assert results['notice_save'] == 'a3c087d5afbb09a721be10761c44b003be07766e79ec4dc7045f84a75e51cd53'

        def inspect(state):
            if state['asked'] == 'Job':
                capture('decision', '927d7869aa4c2fb9c02d2884dff193b9f0709df3811823ffbafd268550e72cc2')
        _, seen = play_week(session, 171, inspect)
        assert 'Asked:Job' in seen and 'decision' in results
        results['decision_save'] = save()
        assert results['decision_save'] == '65c6f3293ac67a2dd476a02658dd50e7f8cc6eefb05b2aeaa6dfa1257813fb02'
    finally:
        session.close()
    a.record.write_text(json.dumps(results, indent=2) + '\n')


if a.check_job_announcement:
    with tempfile.TemporaryDirectory(prefix='onenil-job-announcement-') as scratch:
        check_job_announcement(Path(scratch))
    raise SystemExit


def check_archive_panels(tmp):
    live_with_club, archive_dir = a.check_archive_panels
    live = 'SAVE1.1-0'
    first, last = 'SAVE1.95', 'SAVE1.97'
    fixture = {
        live: '3507cc4940c06c7e992be216f2f1b97db0b43295fafe127b8f442ded047d616d',
        first: '7a72fc1575a3ff42d5b0533cc3ee1c514304687d363d182cac44f8f2d4307c58',
        last: '458db19e9edab011909fe953b763174b0ff15ad0f2373faa35c048c8ec93f19d',
    }
    for name, digest in fixture.items():
        assert sha((archive_dir / name).read_bytes()) == digest, f'{name}: use the audited three-season career'
    assert sha(live_with_club.read_bytes()) == '13a98f575baaddffe0fcabda32a27b45d30e0e603edf28e3a9ceaa34fe185037'
    frames = {}

    def copy_game(label, save, archives=()):
        folder = tmp / label
        folder.mkdir()
        shutil.copyfile(save, folder / live)
        shutil.copyfile(a.originals / 'One-Nil96/ENGL-95.DAT', folder / 'ENGL-95.DAT')
        for name in archives:
            shutil.copyfile(archive_dir / name, folder / name)
        return folder

    def capture(session, name):
        image = drawn_frame(session)
        image.save(a.shots / f'{name}.png')
        row = dict(full=sha(image.tobytes()), middle=sha(image.crop((22 * 18, 32, 55 * 18, 22 * 32)).tobytes()),
                   right=sha(image.crop((58 * 18, 0, 1440, 800)).tobytes()))
        frames[name] = row
        return row

    def history(session):
        session.key('Home')
        for _ in range(13):
            session.key('Down')
        session.wait(lambda s: s['menus'][0] == 13, 'Seasonal history')
        session.key('Return')
        session.wait(lambda s: s['screen'] == 'Season', 'history list')

    def leave_to(session, screen):
        session.key('Escape')
        session.wait(lambda s: s['screen'] == screen, f'back to {screen}')

    def assert_same_files(session, before):
        session.key('F7')
        session.wait(lambda s: s['message'] == 'Game saved.', 'save')
        assert {name: sha((session.tmp / name).read_bytes()) for name in before} == before

    # Render the same club and season as an ordinary live game. Its Insert cycle is already supported.
    session = Session(copy_game('panel-reference', archive_dir / first))
    try:
        reference = {}
        for panel in ('team', 'club', 'staff'):
            reference[panel] = capture(session, f'live-reference-{panel}')['middle']
            session.key('Insert')
        assert len(set(reference.values())) == 3
    finally:
        session.close()

    session = Session(copy_game('with-club', live_with_club, (first,)))
    try:
        before = {name: sha((session.tmp / name).read_bytes()) for name in (live, first)}
        live_before = capture(session, 'live-team')
        history(session)
        session.key('Return')
        session.wait(lambda s: s['campaign']['club']['id'] == 130, 'load the archived club')
        opening = capture(session, 'archive-team')
        session.key('Insert')
        information = capture(session, 'archive-club')
        assert opening['middle'] != information['middle'], 'Insert left the archive panel unchanged'
        assert opening['middle'] == reference['team'] and information['middle'] == reference['club']
        assert opening['right'] == information['right'], 'Insert moved or repainted the menu'

        session.key('Return')
        session.wait(lambda s: s['screen'] == 'LeagueTables', 'archived league tables')
        leave_to(session, 'Season')
        assert capture(session, 'archive-after-table') == information
        session.key('Escape')
        session.wait(lambda s: s['campaign']['club']['id'] == 121, 'restore the current club')
        leave_to(session, 'Main')
        assert session.state()['club_view'] == 1
        assert capture(session, 'live-after-viewer')['middle'] != live_before['middle']
        history(session)
        session.key('Return')
        session.wait(lambda s: s['campaign']['club']['id'] == 130, 'reopen the archived club')
        assert capture(session, 'archive-reopened') == information
        session.key('Insert')
        staff = capture(session, 'archive-staff')
        assert staff['middle'] == reference['staff'] and staff['right'] == opening['right']
        session.key('Insert')
        assert capture(session, 'archive-wrapped') == opening
        session.key('Escape')
        session.wait(lambda s: s['campaign']['club']['id'] == 121, 'restore the current club again')
        leave_to(session, 'Main')
        assert_same_files(session, before)
    finally:
        session.close()

    session = Session(copy_game('without-club', archive_dir / live, (first, last)))
    try:
        history(session)
        list_raster = session.state()['raster_sha256']
        session.key('Return')
        session.wait(lambda s: s['raster_sha256'] != list_raster, 'open the no-club archive')
        assert session.state()['club_view'] == 3, 'initial shared panel'
        no_club = capture(session, 'without-club')
        session.key('Insert')
        assert capture(session, 'without-club-insert') == no_club
        assert session.state()['club_view'] == 1, 'Insert did not advance the mode while without a club'
        session.key('Escape')
        session.key('End')
        session.key('Return')
        session.wait(lambda s: s['campaign']['club']['id'] == 130, 'open the older archive with a club')
        assert capture(session, 'older-club')['middle'] == reference['club']
        session.key('Escape')
        session.wait(lambda s: s['campaign']['club']['id'] == 0, 'restore the current no-club save')
        leave_to(session, 'Main')
        assert_same_files(session, fixture)
    finally:
        session.close()
    a.record.write_text(json.dumps(frames, indent=2) + '\n')


if a.check_archive_panels:
    with tempfile.TemporaryDirectory(prefix='onenil-archive-panels-') as scratch:
        check_archive_panels(Path(scratch))
    raise SystemExit


def check_archived_squads(tmp):
    source_dir = a.check_archived_squads
    live, archive = 'SAVE1.1-0', 'SAVE1.95'
    fixture = {
        live: '8a08d8fba48fdd5dddfcf76e740c699e144111e461711390b20a6eef705fef3d',
        archive: '7a72fc1575a3ff42d5b0533cc3ee1c514304687d363d182cac44f8f2d4307c58',
    }
    for name, digest in fixture.items():
        assert sha((source_dir / name).read_bytes()) == digest, f'{name}: use the T692 first rollover with Y'
    results = {}

    def copy_game(label, save):
        folder = tmp / label
        folder.mkdir()
        shutil.copyfile(source_dir / save, folder / live)
        shutil.copyfile(a.originals / 'One-Nil96/ENGL-95.DAT', folder / 'ENGL-95.DAT')
        return folder

    def capture(session, name):
        image = drawn_frame(session)
        image.save(a.shots / f'{name}.png')
        results[name] = sha(image.tobytes())
        return image

    def menu(session, row, screen):
        session.key('Home')
        for _ in range(row):
            session.key('Down')
        session.wait(lambda s: s['menus'][0] == row, f'main menu row {row}')
        session.key('Return')
        session.wait(lambda s: s['screen'] == screen, screen)

    def browser_key(session, key):
        previous = session.state()['teams_screen']
        session.key(key)
        session.wait(lambda s: s['teams_screen'] != previous, f'{key} in the club browser')

    def leave_to(session, screen):
        session.key('Escape')
        session.wait(lambda s: s['screen'] == screen, f'back to {screen}')

    def save(session):
        session.key('F7')
        session.wait(lambda s: s['message'] == 'Game saved.', 'save')
        return sha(session.game.read_bytes())

    # [measured: T277] Crop the text inside each legend, clear of the border.
    def has_job_legend(image):
        return len(image.crop((54, 706, 324, 734)).getcolors()) > 1

    def has_buy_legend(image):
        return len(image.crop((0, 768, 252, 800)).getcolors()) > 1

    # Load the same season as a live game to check the ordinary editing and buying controls.
    session = Session(copy_game('live', archive))
    try:
        menu(session, 1, 'Squad')
        capture(session, 'live-squad')
        session.key('Return')
        session.wait(lambda s: 'Picked' in (s['squad_screen'] or ''), 'live squad picks up the player')
        capture(session, 'live-picked')
        assert results['live-picked'] != results['live-squad']
        session.key('Escape')
        session.wait(lambda s: 'List' in (s['squad_screen'] or ''), 'live squad list')
        leave_to(session, 'Main')

        menu(session, 14, 'Teams')
        browser_key(session, 'Down')
        assert has_job_legend(capture(session, 'live-clubs')), 'live club browser lost the job legend'
        leave_to(session, 'Main')

        menu(session, 10, 'Teams')
        browser_key(session, 'Down')
        browser_key(session, 'space')
        assert has_buy_legend(capture(session, 'live-fixture-squad')), 'live fixture lost the buy legend'
        browser_key(session, 'Return')
        capture(session, 'live-bid')
        assert results['live-bid'] != results['live-fixture-squad'], 'live fixture squad did not take Return'
    finally:
        session.close()

    visited = copy_game('visited', live)
    shutil.copyfile(source_dir / archive, visited / archive)
    session = Session(visited)
    try:
        menu(session, 13, 'Season')
        capture(session, 'year')
        session.key('Return')
        session.wait(lambda s: s['campaign']['club']['id'] == 130, 'load the archived club')
        for row, name in [(5, 'archived-clubs'), (2, 'archived-fixtures')]:
            session.key('Home')
            for _ in range(row):
                session.key('Down')
            capture(session, f'{name}-row')
            session.key('Return')
            opened = session.wait(lambda s: s['screen'] != 'Season', name, 5)
            capture(session, f'{name}-initial')
            assert opened['screen'] == 'Teams', f'{name} opened {opened["screen"]}, expected the club browser'
            browser_key(session, 'Down')
            club = capture(session, name)
            assert results[name] != results[f'{name}-initial'], 'Down did not move to another team'
            if name == 'archived-clubs':
                assert not has_job_legend(club), 'the archived club browser offers a job'
                browser_key(session, 'Return')
                capture(session, 'archived-no-job')
                assert results['archived-no-job'] == results[name], 'Return opened a job application'
            browser_key(session, 'space')
            assert not has_buy_legend(capture(session, f'{name}-squad')), 'the archived squad offers to buy'
            browser_key(session, 'Return')
            capture(session, f'{name}-no-bid')
            assert results[f'{name}-no-bid'] == results[f'{name}-squad'], 'Return edited the archived squad'
            browser_key(session, 'Escape')
            capture(session, f'{name}-back')
            assert results[f'{name}-back'] == results[name], 'Escape did not return to the same club'
            leave_to(session, 'Season')
            capture(session, f'{name}-return')
            assert results[f'{name}-return'] == results[f'{name}-row'], 'the viewer lost its selected row'
        session.key('Escape')
        session.wait(lambda s: s['campaign']['club']['id'] == 0, 'restore the active save')
        leave_to(session, 'Main')
        assert save(session) == fixture[live]
        session.key('Home')
        play_week(session, 59)
        results['next_after_visit'] = save(session)
        assert sha((visited / archive).read_bytes()) == fixture[archive], 'the archive changed on disk'
    finally:
        session.close()

    session = Session(copy_game('untouched', live))
    try:
        play_week(session, 59)
        results['next_without_visit'] = save(session)
        assert results['next_without_visit'] == results['next_after_visit']
    finally:
        session.close()
    a.record.write_text(json.dumps(results, indent=2) + '\n')


if a.check_archived_squads:
    with tempfile.TemporaryDirectory(prefix='onenil-archived-squads-') as scratch:
        check_archived_squads(Path(scratch))
    raise SystemExit


def check_main_menu_notices(tmp):
    from PIL import ImageChops

    fixture = json.loads((ROOT / 'records/T275/main-menu-notices-r0001.json').read_text())
    cases = ('history', 'results', 'exhibition') if a.check_main_menu_notices == 'all' else (a.check_main_menu_notices,)
    source_dir = a.originals / 'One-Nil96'
    assert sha((source_dir / 'SAVE1.1-0').read_bytes()) == fixture['input_sha256']
    results = {}
    try:
        for case in cases:
            work = tmp / case
            work.mkdir()
            for name in ('ENGL-95.DAT', 'SAVE1.1-0'):
                shutil.copyfile(source_dir / name, work / name)
            session = Session(work)
            frames = {}
            results[case] = dict(frames=frames)
            expected = fixture['cases'][case]
            row = expected['row']

            def capture(label):
                frame = drawn_frame(session)
                frames[label] = sha(frame.tobytes())
                frame.save(a.shots / f'{case}-{label}.png')
                return frame

            try:
                set_watch(session, False)
                session.key('Home')
                session.wait(lambda s: s['menus'][0] == 0, 'the Play next game row')
                for i in range(row):
                    session.key('Down')
                    session.wait(lambda s: s['menus'][0] == i + 1, 'main menu row')
                before = capture('before')
                if case == 'exhibition':
                    session.key('e')
                    after = capture('after_e')
                    assert session.state()['screen'] == 'Main' and after.tobytes() == before.tobytes(), \
                        'E left the loaded game menu'
                else:
                    session.key('Return')
                    if case == 'history':
                        session.wait(lambda s: s['screen'] == 'Season', 'the seasonal history notice')
                    else:
                        session.wait(lambda s: 'No league results to see' in s['message'], 'the empty league results notice')
                    notice = capture('notice')
                    top = (0, 0, 1440, 768)
                    assert notice.crop(top).tobytes() == before.crop(top).tobytes(), (
                        f'{case}: the notice moved the menu highlight'
                    )
                    assert notice.tobytes() != before.tobytes(), 'the notice did not appear'
                    session.key('Down')
                    session.wait(lambda s: s['screen'] == 'Main' and not s['message'], 'the notice to dismiss')
                    after = capture('dismissed')
                    assert after.tobytes() == before.tobytes() and session.state()['menus'][0] == row, \
                        'the notice dismissal also moved the menu highlight'
                    session.key('Down')
                    session.wait(lambda s: s['menus'][0] == row + 1, 'the second Down to move the menu highlight')
                    assert capture('navigated').tobytes() != before.tobytes(), 'the second Down did not redraw the menu'
                    footer = notice.crop((0, 768, 1440, 800))
                    background = Image.new('RGB', footer.size, footer.getpixel((0, 0)))
                    bounds = ImageChops.difference(footer, background).getbbox()
                    first, end = expected['notice_columns']
                    assert bounds and first * 18 <= bounds[0] < (first + 1) * 18, f'{case}: original notice start'
                    assert (end - 1) * 18 < bounds[2] <= end * 18, f'{case}: original notice end'
                session.key('F7')
                session.wait(lambda s: s['message'] == 'Game saved.', 'the completed save')
                results[case]['save_sha256'] = sha(session.game.read_bytes())
                assert results[case]['save_sha256'] == fixture['save_sha256'], f'{case}: completed save differs from One-Nil 96'
                assert frames == expected['raster_sha256'], f'{case}: painted frames differ'
            finally:
                session.close()
    finally:
        with a.record.open('x') as out:
            json.dump(results, out, indent=2)
            out.write('\n')


if a.check_main_menu_notices:
    with tempfile.TemporaryDirectory(prefix='onenil-main-menu-notices-') as scratch:
        check_main_menu_notices(Path(scratch))
    raise SystemExit


def check_release_player(tmp):
    fixture = json.loads((ROOT / 'records/T274/release-player-r0001.json').read_text())
    cases = ('cancel', 'cost', 'exchange') if a.check_release_player == 'all' else (a.check_release_player,)
    source_dir = a.originals / 'One-Nil96'
    assert sha((source_dir / 'SAVE1.1-0').read_bytes()) == fixture['input_sha256']
    results = {}
    try:
        for case in cases:
            expected = fixture['cases'][case]
            work = tmp / case
            work.mkdir()
            for name in ('ENGL-95.DAT', 'SAVE1.1-0'):
                shutil.copyfile(source_dir / name, work / name)
            session = Session(work)
            frames = {}
            results[case] = dict(frames=frames)

            def key(name, mode):
                before = session.state()['squad_screen']
                session.key(name)
                state = session.wait(lambda s: s['screen'] == 'Squad' and s['squad_screen'] != before, name)
                assert state['squad_screen'].split()[2].split('(')[0] == mode, (name, state['squad_screen'])

            def capture(label):
                frame = drawn_frame(session)
                frames[label] = sha(frame.tobytes())
                frame.save(a.shots / f'{case}-{label}.png')
                return frame

            try:
                set_watch(session, False)
                session.key('Down')
                session.wait(lambda s: s['menus'][0] == 1, 'the Players row')
                session.key('Return')
                session.wait(lambda s: s['screen'] == 'Squad', 'the squad list')
                key('End', 'List')
                for _ in range(20 - fixture['row']):
                    key('Up', 'List')
                if case == 'exchange':
                    key('Return', 'Picked')
                    capture('picked')
                key('space', 'Player')
                above_question = (0, 0, 1440, 768)
                player = capture('player').crop(above_question).tobytes()
                key('f', 'Release')
                release = capture('release').crop(above_question).tobytes()
                if case != 'exchange':
                    assert release == player, 'Get rid of the player redrew the squad beneath the question'
                if case != 'cancel':
                    key('y', 'PayOff')
                    payoff = capture('payoff').crop(above_question).tobytes()
                    if case == 'cost':
                        assert payoff == player, 'the pay-off question redrew the squad beneath it'
                if case == 'exchange':
                    key('y', 'Picked')
                    capture('released')
                    key('Home', 'Picked')
                    capture('target')
                    key('Return', 'List')
                    capture('exchanged')
                else:
                    key('n', 'List')
                    capture('cancelled')
                session.key('Escape')
                session.wait(lambda s: s['screen'] == 'Main', 'the main menu')
                session.key('F7')
                session.wait(lambda s: s['message'] == 'Game saved.', 'the completed save')
                results[case]['save_sha256'] = sha(session.game.read_bytes())
                assert results[case]['save_sha256'] == expected['save_sha256'], f'{case}: completed save differs from One-Nil 96'
                if case == 'exchange':
                    assert release == payoff == player, 'the picked player menu changed beneath the release questions'
                assert frames == expected['raster_sha256'], f'{case}: painted frames differ'
            finally:
                session.close()
    finally:
        with a.record.open('x') as out:
            json.dump(results, out, indent=2)
            out.write('\n')


if a.check_release_player:
    with tempfile.TemporaryDirectory(prefix='onenil-release-player-') as scratch:
        check_release_player(Path(scratch))
    raise SystemExit


def check_contract_bid_display(tmp):
    from PIL import ImageChops

    oracle = json.loads((ROOT / 'records/T273/contract-bid-display-r0001.json').read_text())
    source_dir = a.originals / 'One-Nil96'
    assert sha((source_dir / 'SAVE1.1-0').read_bytes()) == oracle['input_sha256']
    cases = ('contract', 'bid', 'rejection') if a.check_contract_bid_display == 'all' else (a.check_contract_bid_display,)
    results = {}
    try:
        for case in cases:
            work = tmp / case
            work.mkdir()
            for name in ('ENGL-95.DAT', 'SAVE1.1-0'):
                shutil.copyfile(source_dir / name, work / name)
            session = Session(work)
            frames = {}
            results[case] = dict(frames=frames)

            def capture(label):
                image = drawn_frame(session)
                frames[label] = sha(image.tobytes())
                image.save(a.shots / f'{case}-{label}.png')
                return image

            def menu(row):
                for i in range(row):
                    session.key('Down')
                    session.wait(lambda s: s['menus'][0] == i + 1, 'main menu row')
                session.key('Return')

            def key(name, field):
                before = session.state()[field]
                session.key(name)
                session.wait(lambda s: s[field] != before, name)

            try:
                set_watch(session, False)
                if case == 'contract':
                    menu(1)
                    session.wait(lambda s: s['screen'] == 'Squad', 'the Players screen')
                    for name in ('Down', 'r', 'r', 'r', 'r', 'n'):
                        key(name, 'squad_screen')
                    assert 'Contract' in session.state()['squad_screen']
                    image = capture('contract')
                    field = image.crop((58 * 18, 3 * 32, 75 * 18, 4 * 32))
                    palette = (source_dir / '1-0.PAL').read_bytes()
                    index = oracle['contract_name_colour'] + 1
                    expected = tuple((v << 2) | (v >> 4) for v in palette[3 * index:3 * (index + 1)])
                    inks = sorted(field.getcolors(field.width * field.height), reverse=True)[:2]
                    assert len(inks) == 2 and inks[1][1] == expected, 'contract name used the wrong position colour'
                    key('Escape', 'squad_screen')
                elif case == 'bid':
                    menu(3)
                    session.wait(lambda s: s['screen'] == 'Market', 'transfer market')
                    key('Return', 'market_screen')
                    for _ in range(4):
                        key('End', 'market_screen')
                    note = (0, 768, 990, 800)
                    before = capture('low').crop(note).tobytes()
                    key('Return', 'market_screen')
                    refused = capture('refused').crop(note).tobytes()
                    assert refused != before, 'the low bid did not show a refusal'
                    key('Insert', 'market_screen')
                    assert capture('after_insert').crop(note).tobytes() == refused, 'Insert changed the refusal row'
                    key('Right', 'market_screen')
                    assert capture('after_price').crop(note).tobytes() == before, 'the price key left BID REFUSED visible'
                    key('Escape', 'market_screen')
                else:
                    menu(0)
                    session.wait(team_ready, 'the pre-match team screen')
                    for name in ('space', 'Down', 'n', 'Return', 'Home', 'Return', 'Return', 'End', 'Return', 'Return'):
                        pressed(session, name)
                    image = capture('rejection').crop((0, 768, 1440, 800))
                    cells = bytes(session.state()['team'][-160:])
                    assert sha(cells) == oracle['rejection_row_sha256'], 'the pre-match rejection row differs from One-Nil 96'
                    bg = max(image.getcolors(image.width * image.height))[1]
                    bounds = ImageChops.difference(image, Image.new('RGB', image.size, bg)).getbbox()
                    first, end = oracle['rejection_columns']
                    assert bounds and first * 18 <= bounds[0] < (first + 1) * 18
                    assert (end - 1) * 18 < bounds[2] <= end * 18
                if case in oracle['saved']:
                    session.key('Escape')
                    session.wait(lambda s: s['screen'] == 'Main', 'the main menu')
                    session.key('F7')
                    session.wait(lambda s: s['message'] == 'Game saved.', 'the completed save')
                    results[case]['save_sha256'] = sha(session.game.read_bytes())
                    assert results[case]['save_sha256'] == oracle['saved'][case], f'{case}: completed save differs'
                assert frames == oracle['frames'][case], f'{case}: painted frames differ'
            finally:
                session.close()
    finally:
        with a.record.open('x') as out:
            json.dump(results, out, indent=2)
            out.write('\n')


if a.check_contract_bid_display:
    with tempfile.TemporaryDirectory(prefix='onenil-contract-bid-display-') as scratch:
        check_contract_bid_display(Path(scratch))
    raise SystemExit


def check_own_tactics(tmp):
    oracle = json.loads((ROOT / 'records/T272/own-tactics-r0001.json').read_text())
    source_dir = a.originals / 'One-Nil96'
    assert sha((source_dir / 'SAVE1.1-0').read_bytes()) == oracle['input_sha256']
    results = {}
    try:
        for caller in ('List', 'Player'):
            work = tmp / caller
            work.mkdir()
            for name in ('ENGL-95.DAT', 'SAVE1.1-0'):
                shutil.copyfile(source_dir / name, work / name)
            session = Session(work)
            frames = {}
            results[caller] = dict(frames=frames)

            def key(name, mode):
                before = session.state()['squad_screen']
                session.key(name)
                state = session.wait(lambda s: s['screen'] == 'Squad' and s['squad_screen'] != before, name)
                parts = state['squad_screen'].split()
                assert parts[2] == mode, f'{caller}: {name} left {parts[2]} open, expected {mode}'
                assert parts[1] == '2', f'{caller}: {name} moved the selected player'

            def heading(label):
                frame = drawn_frame(session)
                frames[label] = sha(frame.tobytes())
                frame.save(a.shots / f'{caller}-{label}.png')
                return frame.crop((0, 0, 990, 32)).tobytes()

            try:
                set_watch(session, False)
                session.key('Down')
                session.wait(lambda s: s['menus'][0] == 1, 'the Players row')
                session.key('Return')
                session.wait(lambda s: s['screen'] == 'Squad', 'the squad list')
                key('Down', 'List')
                skills = heading('skills')
                if caller == 'Player':
                    key('space', 'Player')
                    heading('player')
                key('t', 'OwnTactics')
                details = heading('own_tactics')
                assert details != skills
                key('Insert', caller)
                assert heading('after_insert') == skills, f'{caller}: Insert did not show Skills'
                key('t', 'OwnTactics')
                key('Escape', caller)
                assert heading('after_escape') == details, f'{caller}: Escape did not show Details'
                if caller == 'Player':
                    key('Escape', 'List')
                session.key('Escape')
                session.wait(lambda s: s['screen'] == 'Main', 'the main menu')
                session.key('F7')
                session.wait(lambda s: s['message'] == 'Game saved.', 'the completed save')
                results[caller]['save_sha256'] = sha(session.game.read_bytes())
                assert results[caller]['save_sha256'] == oracle['save_sha256'], f'{caller}: completed save differs'
                assert frames == oracle['frames'][caller], f'{caller}: painted pages differ'
            finally:
                session.close()
    finally:
        with a.record.open('x') as out:
            json.dump(results, out, indent=2)
            out.write('\n')


if a.check_own_tactics:
    with tempfile.TemporaryDirectory(prefix='onenil-own-tactics-') as scratch:
        check_own_tactics(Path(scratch))
    raise SystemExit


def check_offer_panel(tmp):
    oracle = json.loads((ROOT / 'records/T271/offer-panel-r0001.json').read_text())
    start = a.check_offer_panel.read_bytes()
    assert sha(start) == oracle['input_sha256'], 'wrong week-five save'
    # [measured] With the contract counter zero, the same bidder pays the tribunal's fee.
    unsigned = bytearray(start)
    contract = 31_371 + 15 * 2590 + 0xC  # F03 R27, Sutton's remaining weeks
    unsigned[contract] = 0
    assert sha(unsigned) == oracle['unsigned_input_sha256']
    source_dir = a.originals / 'One-Nil96'
    cases = (
        ('bid_skills', start, False, False),
        ('bid_details', start, True, False),
        ('tribunal_skills', unsigned, False, False),
        ('tribunal_details', unsigned, True, False),
        ('bid_after_team_screen', start, False, True),
    )
    results = {}

    def open_list(session):
        session.key('Home')
        session.wait(lambda s: s['menus'][0] == 0, 'the first menu row')
        session.key('Down')
        session.wait(lambda s: s['menus'][0] == 1, 'the Players row')
        session.key('Return')
        session.wait(lambda s: s['screen'] == 'Squad', 'the squad list')

    try:
        for name, initial, details, at_match in cases:
            work = tmp / name
            work.mkdir()
            (work / 'SAVE1.1-0').write_bytes(initial)
            shutil.copyfile(source_dir / 'ENGL-95.DAT', work / 'ENGL-95.DAT')
            session = Session(work)
            frames = {}
            results[name] = dict(frames=frames)

            def heading(label):
                image = drawn_frame(session)
                frames[label] = sha(image.tobytes())
                image.save(a.shots / f'{name}-{label}.png')
                return image.crop((0, 0, 990, 32)).tobytes()  # first 55 cells of the player's panel

            def turn_panel(screen):
                before = session.state()['raster_sha256']
                session.key('Insert')
                session.wait(lambda s: s['screen'] == screen and s['raster_sha256'] != before, 'Insert changes the panel')

            def inspect(state):
                if state['asked'] != 'Offer' or 'opening' in frames:
                    return
                assert heading('opening') == expected, f'{name}: offer forgot the previous panel'
                turn_panel('Asked')
                assert session.state()['asked'] == 'Offer', 'Insert answered the offer'
                assert heading('turned') == other, f'{name}: Insert did not turn the offer panel'

            try:
                set_watch(session, False)
                open_list(session)
                skills = heading('skills')
                turn_panel('Squad')
                details_heading = heading('details')
                assert skills != details_heading
                if not details:
                    turn_panel('Squad')
                expected, other = (details_heading, skills) if details else (skills, details_heading)
                session.key('Escape')
                session.wait(lambda s: s['screen'] == 'Main', 'the menu after choosing a panel')
                session.key('Home')
                session.wait(lambda s: s['menus'][0] == 0, 'the play row')
                if at_match:
                    session.key('Return')
                    session.wait(team_ready, 'the team screen before kick-off')
                    pressed(session, 'space')
                    pressed(session, 'Insert')
                    pressed(session, 'Escape')
                    expected, other = other, expected
                    continue_week(session, 6, inspect)
                else:
                    play_week(session, 6, inspect)
                assert 'turned' in frames, f'{name}: did not reach the offer'
                session.key('F7')
                session.wait(lambda s: s['message'] == 'Game saved.', 'the completed save')
                results[name]['save_sha256'] = sha(session.game.read_bytes())
                assert results[name]['save_sha256'] == oracle['cases'][name]['save_sha256'], (
                    f'{name}: completed save differs from One-Nil 96')
                open_list(session)
                assert heading('reopened') == other, f'{name}: the panel choice was lost after the offer'
                assert frames == oracle['cases'][name]['frames'], f'{name}: drawn frames differ'
            finally:
                session.close()
    finally:
        with a.record.open('x') as out:
            json.dump(results, out, indent=2)
            out.write('\n')


if a.check_offer_panel:
    with tempfile.TemporaryDirectory(prefix='onenil-offer-panel-') as scratch:
        check_offer_panel(Path(scratch))
    raise SystemExit


def check_week_backdrops(tmp):
    oracle = json.loads((ROOT / 'records/T270/week-backdrops-r0001.json').read_text())
    source_dir = a.originals / 'One-Nil96'
    cases = dict(zip(('award_news', 'award_accounts', 'job'), a.check_week_backdrops, strict=True))
    cases['purchase'] = source_dir / 'SAVE1.1-0'
    results = {}
    try:
        for name, fixture in cases.items():
            expected = oracle['cases'][name]
            assert sha(fixture.read_bytes()) == expected['input_sha256'], f'{name}: wrong input save'
            work = tmp / name
            work.mkdir()
            shutil.copyfile(fixture, work / 'SAVE1.1-0')
            shutil.copyfile(source_dir / 'ENGL-95.DAT', work / 'ENGL-95.DAT')
            session = Session(work)
            before, frames = {}, {}
            results[name] = dict(frames=frames)

            def capture(label):
                image = drawn_frame(session)
                frames[label] = sha(image.tobytes())
                image.save(a.shots / f'{name}-{label}.png')
                return image

            def inspect(state):
                screen, question = state['screen'], state['asked']
                if screen == 'WeekNews':
                    before[screen] = capture(screen)
                elif question == 'Statement':
                    before[question] = capture(question)
                if question and question == expected.get('question'):
                    image = capture(question)
                    prior = before[expected['under']]
                    # [confirmed: F221, F625] Check the actual untouched part of the window.
                    edge = 768 if question == 'Job' else 512
                    top = (0, 0, 1440, edge)
                    assert image.crop(top).tobytes() == prior.crop(top).tobytes(), (
                        f'{name}: {question} erased {expected["under"]}')
                if name != 'purchase' or question != 'Statement' or 'purchase' in frames:
                    return
                image = before[question]
                top = (0, 0, 1440, 768)
                for key, label in (('Insert', 'offer'), ('Return', 'purchase')):
                    previous = session.state()['raster_sha256']
                    session.key(key)
                    session.wait(lambda s: s['asked'] == question and s['raster_sha256'] != previous, label)
                    changed = capture(label)
                    assert changed.crop(top).tobytes() == image.crop(top).tobytes(), (
                        f'{name}: {key} changed the figures above the notice')

            try:
                set_watch(session, False)
                play_week(session, expected['week'], inspect)
                session.key('F7')
                session.wait(lambda s: s['message'] == 'Game saved.', 'the completed save')
                results[name]['save_sha256'] = sha(session.game.read_bytes())
                assert results[name]['save_sha256'] == expected['save_sha256'], f'{name}: completed save differs'
                if name == 'purchase':
                    session.key('End')
                    session.wait(lambda s: s['menus'][0] == 16, 'the Cashflow menu row')
                    session.key('Return')
                    session.wait(lambda s: s['screen'] == 'WeekStatement', 'the Cashflow from the menu')
                    image = capture('menu_cashflow')
                    assert image.crop((0, 0, 1440, 768)).tobytes() != before['Statement'].crop((0, 0, 1440, 768)).tobytes(), (
                        'menu Cashflow still shows the weekly snapshot')
                assert frames == expected['frames'], f'{name}: the drawn pages differ: {frames}'
            finally:
                session.close()
    finally:
        with a.record.open('x') as out:
            json.dump(results, out, indent=2)
            out.write('\n')


if a.check_week_backdrops:
    with tempfile.TemporaryDirectory(prefix='onenil-week-backdrops-') as scratch:
        check_week_backdrops(Path(scratch))
    raise SystemExit


def check_menu_keys(tmp):
    oracle = json.loads((ROOT / 'records/T269/menu-keys-r0001.json').read_text())
    assert sha(a.check_menu_keys.read_bytes()) == oracle['mature_sha256'], 'wrong league save'
    results = {}
    source_dir = a.originals / 'One-Nil96'

    def main_row(session, target):
        while (before := session.state()['menus'][0]) != target:
            forward = (target - before) % 17
            session.key('Down' if forward <= 8 else 'Up')
            session.wait(lambda s: s['menus'][0] != before, 'a main menu arrow')

    def raster(session):
        return sha(drawn_frame(session).tobytes())

    def divisions(session, screen, row, expected):
        pages = {}
        session.key('Return')
        session.wait(lambda s: s['screen'] == screen, screen)
        for offset in range(5):
            if offset:
                session.key('Down')
                session.wait(lambda s: s['raster_sha256'] != before, 'a division arrow')
            before = session.state()['raster_sha256']
            division = (expected['opening'] - 1 + offset) % 5 + 1
            pages[division] = raster(session)
        assert len(set(pages.values())) == 5, f'{screen}: fixture must draw five pages'
        tested = {}
        for key, division in expected['keys'].items():
            session.key('Escape')
            session.wait(lambda s: s['screen'] == 'Main' and s['menus'][0] == row, 'back to the menu')
            session.key('Return')
            session.wait(lambda s: s['screen'] == screen, screen)
            before = session.state()['raster_sha256']
            session.key('Down')
            session.wait(lambda s: s['raster_sha256'] != before, 'a middle division')
            session.key(key)
            tested[key] = raster(session)
            assert tested[key] == pages[division], f'{screen}: {key} did not draw division {division}'
        session.key('Escape')
        session.wait(lambda s: s['screen'] == 'Main', 'back to the menu')
        return tested

    try:
        for folder, source in (('menu', a.check_menu_keys), ('team', source_dir / 'SAVE1.1-0')):
            work = tmp / folder
            work.mkdir()
            shutil.copyfile(source, work / 'SAVE1.1-0')
            shutil.copyfile(source_dir / 'ENGL-95.DAT', work / 'ENGL-95.DAT')
            session = Session(work)
            try:
                if folder == 'menu':
                    results['main'] = {}
                    reference = {}
                    for row in sorted(set(oracle['main'].values())):
                        main_row(session, row)
                        reference[row] = raster(session)
                    assert len(set(reference.values())) == len(reference), 'menu choices must draw different bars'
                    for key, row in oracle['main'].items():
                        main_row(session, 3)
                        session.key(key)
                        screen = session.wait(lambda s: s['menus'][0] == row or s['message'],
                                              f'the main menu response to {key}')
                        assert screen['menus'][0] == row and not screen['message'], (
                            f'main menu: {key} left row {screen["menus"][0]} and said {screen["message"]}')
                        results['main'][key] = raster(session)
                        assert results['main'][key] == reference[row], f'{key}: the main menu bar was not drawn'
                    main_row(session, 7)
                    results['results'] = divisions(session, 'WeekResults', 7, oracle['results'])
                    main_row(session, 11)
                    results['statistics'] = divisions(session, 'Statistics', 11, oracle['statistics'])
                else:
                    set_watch(session, False)
                    session.key('Return')
                    session.wait(team_ready, 'the pre-match team menu')
                    pressed(session, 'Home')
                    first = raster(session)
                    pressed(session, 'Up')
                    last = raster(session)
                    assert first != last, 'the team menu begins and ends on different rows'
                    results['team'] = {}
                    for key, target in oracle['team'].items():
                        pressed(session, 'Home')
                        pressed(session, 'Down')
                        pressed(session, key)
                        results['team'][key] = raster(session)
                        assert results['team'][key] == (first if target == 'first' else last), (
                            f'team menu: {key} did not draw the {target} row')
                    for key in ('Home', 'Down', 'Down'):
                        pressed(session, key)
                    continue_week(session, 1)
                    session.key('F7')
                    session.wait(lambda s: s['message'] == 'Game saved.', 'the completed week')
                    results['team']['completed_sha256'] = sha(session.game.read_bytes())
                    assert results['team']['completed_sha256'] == ORACLE[1], 'cursor keys changed the played week'
            finally:
                session.close()
    finally:
        with a.record.open('x') as out:
            json.dump(results, out, indent=2)
            out.write('\n')


if a.check_menu_keys:
    with tempfile.TemporaryDirectory(prefix='onenil-menu-keys-') as scratch:
        check_menu_keys(Path(scratch))
    raise SystemExit


if a.check_honours:
    with tempfile.TemporaryDirectory(prefix='onenil-honours-') as scratch:
        check_honours(Path(scratch))
    raise SystemExit


if a.check_week_order:
    with tempfile.TemporaryDirectory(prefix='onenil-week-order-') as scratch:
        check_week_order(Path(scratch))
    raise SystemExit


if a.check_watch_off_extra_time:
    with tempfile.TemporaryDirectory(prefix='onenil-watch-off-extra-') as scratch:
        check_watch_off_extra_time(Path(scratch))
    raise SystemExit


if a.check_redraw:
    with tempfile.TemporaryDirectory(prefix='onenil-redraw-') as scratch:
        check_redraw(Path(scratch))
    raise SystemExit


if a.check_space:
    with tempfile.TemporaryDirectory(prefix='onenil-space-') as scratch:
        check_space(Path(scratch))
    raise SystemExit


if a.check_watched_events:
    with tempfile.TemporaryDirectory(prefix='onenil-watched-events-') as scratch:
        check_watched_events(Path(scratch))
    raise SystemExit


if a.check_stop_watching:
    with tempfile.TemporaryDirectory(prefix='onenil-stop-watching-') as scratch:
        check_stop_watching(Path(scratch))
    raise SystemExit


if a.check_quit_watched:
    with tempfile.TemporaryDirectory(prefix='onenil-quit-watched-') as scratch:
        check_quit_watched(Path(scratch))
    raise SystemExit


if a.check_team_match_statistics:
    with tempfile.TemporaryDirectory(prefix='onenil-team-statistics-') as scratch:
        check_team_match_statistics(Path(scratch))
    raise SystemExit


if a.check_chairman_overrules:
    with tempfile.TemporaryDirectory(prefix='onenil-chairman-') as scratch:
        check_chairman_overrules(Path(scratch))
    raise SystemExit


if a.check_substitution_timeout:
    with tempfile.TemporaryDirectory(prefix='onenil-substitution-timeout-') as scratch:
        check_substitution_timeout(Path(scratch))
    raise SystemExit


if a.check_substitution_banner:
    with tempfile.TemporaryDirectory(prefix='onenil-substitution-banner-') as scratch:
        check_substitution_banner(Path(scratch))
    raise SystemExit


if a.check_week_prompts:
    with tempfile.TemporaryDirectory(prefix='onenil-week-prompts-') as scratch:
        check_week_prompts(Path(scratch))
    raise SystemExit


with tempfile.TemporaryDirectory(prefix='onenil-t204-') as scratch:
    tmp = a.work or Path(scratch)
    tmp.mkdir(parents=True, exist_ok=True)
    progress = tmp / 'progress.jsonl'
    producer = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip()
    run = dict(producer=producer, watch=a.watch, new_game=a.new_game, reload_at=a.reload_at)
    if OWN:
        run.update(clocks=a.clocks, club=a.club)
    done = []
    if a.resume:
        head, *done = [json.loads(line) for line in progress.read_text().splitlines()]
        assert head['run'] == run, f'the run in {tmp} is {head["run"]}, not {run}'
        source_sha = head['source_save_sha256']
    else:
        assert not progress.exists(), f'{progress} holds a run: pass --resume or another --work'
        for name in ('SAVE1.1-0', 'ENGL-95.DAT'):
            shutil.copyfile(a.originals / 'One-Nil96' / name, tmp / name)
        source_sha = sha((tmp / 'SAVE1.1-0').read_bytes())
        progress.write_text(json.dumps(dict(run=run, source_save_sha256=source_sha)) + '\n')
    weeks.extend(done)
    # where the next week's keys and exchanges begin
    marks = [0, 0]
    differing = [w['week'] for w in weeks if w['expected_sha256'] not in (None, w['sha256'])]

    def saved(session, game):
        session.key('F7')
        session.wait(lambda s: s['message'] == 'Game saved.', 'saved')
        return sha((tmp / game).read_bytes())

    def note(week, digest, seen, started=None):
        want = ORACLE.get(week)
        if week == 1 and not a.new_game:
            # the first image set beside both settings' rows: the other setting's means the run is not what was asked
            rows = {'off': json.loads((ROOT / 'records/T182/weeks-r0001.json').read_text())['weeks'][0]['oracle_image_sha256'],
                    'on': json.loads((ROOT / 'records/T210/career-r0004.jsonl').read_text().splitlines()[0])['image_sha256']}
            print('week 1 image', digest[:8], '; Watch off row', rows['off'][:8], '; Watch on row', rows['on'][:8])
            assert digest != rows['off' if a.watch else 'on'], 'week 1 is the other Watch setting\'s image'
        weeks.append(dict(week=week, screens=seen, sha256=digest, expected_sha256=want, expected_from=SOURCE.get(week),
                          seconds=started and round(time.monotonic() - started, 1),
                          keys=keys[marks[0]:], exchanges=exchanges[marks[1]:]))
        marks[:] = len(keys), len(exchanges)
        with progress.open('a') as out:
            out.write(json.dumps(weeks[-1]) + '\n')
        print('week', week, digest[:8], 'expected', (want or '-')[:8], flush=True)
        if want not in (None, digest):
            differing.append(week)

    game = 'Gatef.1-0' if a.new_game else 'SAVE1.1-0'
    first = 1
    if done:
        first = done[-1]['week'] + 1
        # the game on disk is the one that week saved
        assert sha((tmp / game).read_bytes()) == done[-1]['sha256'], 'the saved game is not the last week written'
        session = Session(tmp, game)
        steps.append(dict(name='resumed', after_week=first - 1))
    elif a.new_game:
        (tmp / 'SAVE1.1-0').unlink()
        session = Session(tmp, load=False)
    else:
        session = Session(tmp)
    try:
        if a.new_game and not done:
            game = start_new_game(session)
            session.game = tmp / game
            note(0, saved(session, game), [])
        set_watch(session, a.watch)
        for week in range(first, a.weeks + 1):
            started = time.monotonic()
            s, seen = play_week(session, week)
            note(week, saved(session, game), seen, started)
            if week == a.reload_at:
                session.close()
                session = Session(tmp, game)
                set_watch(session, a.watch)
                steps.append(dict(name='reloaded', after_week=week))
    finally:
        session.close()
        compared = {source: dict(rows=len(rows), equal=sum(w['sha256'] == w['expected_sha256'] for w in rows))
                    for source in ('original', 'native')
                    for rows in [[w for w in weeks if w['expected_from'] == source]]}
        a.record.write_text(json.dumps(dict(
            task='T204', compared=compared, producer=producer,
            display='Xvfb, XTest keys', watch=a.watch, new_game=a.new_game, reload_at=a.reload_at,
            clocks=a.clocks, club=a.club,
            source_save_sha256=None if a.new_game else source_sha, differing=differing, weeks=weeks, steps=steps,
            keys=sum(len(w.get('keys', ())) for w in weeks)), indent=1) + '\n')
    print('differing', differing, 'compared', compared)
