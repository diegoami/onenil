#!/usr/bin/env python3
"""[designed: T204] Gate F: a season played in the real window, with XTest keys (Xvfb).

    xvfb-run -a -s '-screen 0 1280x900x24' python3 desktop/faithful/season_window_check.py \
        --binary desktop/faithful/target/release/onenil-desktop --record records/T204/season-off-r0001.json --shots DIR \
        [--watch] [--weeks 58] [--reload-at 30]

From the shipped save the window plays a week at a time, past the rollover with `--weeks` above 58, Watch match off or on
(`--watch`); with `--reload-at N` it saves after week N, closes the window and goes on from the saved file in a new one.
With `--new-game` it starts instead at the opening question, answers N, types a game's name, takes the choices of
archaeology's set A (ENGLAND 1994/95, Arsenal, the default manager, ENGLAND) under its declared clocks, and plays on.
Each box of a week is answered with the headless week's reply (owner O10-O13). After every week the game is saved with F7
and the file's digest is set beside the expected image of that week where there is one: the original's (`records/T182` and
`records/T193`, Watch off; `records/T212`, the new game) or the native career's (`records/T210/career-r0003.jsonl`, Watch
on, of which the original witnessed weeks 1 to 9). A week that differs is listed, and the run goes on. The record holds
keys, weeks, screens and digests only; screenshots go to `--shots`, outside git (rule 14).
"""
import argparse, ctypes as C, hashlib, json, os, shutil, subprocess, tempfile, time
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
p = argparse.ArgumentParser()
p.add_argument('--binary', type=Path, required=True)
p.add_argument('--record', type=Path, required=True)
p.add_argument('--shots', type=Path, required=True)
p.add_argument('--originals', type=Path, default=Path(os.environ.get('ONENIL_ORIGINALS') or ROOT / '.cache'))
p.add_argument('--font', type=Path, default=ROOT / '.cache/T51-font/PxPlus_IBM_VGA_8x16.ttf')
p.add_argument('--watch', action='store_true', help='play with Watch match on')
p.add_argument('--weeks', type=int, default=58)
p.add_argument('--reload-at', type=int, help='save, close and load again after this week')
p.add_argument('--new-game', action='store_true', help='start from the opening question instead of the shipped save')
a = p.parse_args()
assert not a.record.exists(), 'a record is never overwritten'
assert not subprocess.check_output(['git', 'status', '--porcelain', '--', 'desktop/faithful', 'season', 'campaign', 'engine'], cwd=ROOT), 'commit the producer first'

# the expected image of each week
ORACLE = {}
if a.new_game:
    assert not a.watch, 'the new game has rows for Watch off only'
    for row in json.loads((ROOT / 'records/T212/weeks-r0001.json').read_text())['rows']:
        if row['set'] == 'A':
            ORACLE[row['week']] = row['original_image_sha256']
elif a.watch:
    for line in (ROOT / 'records/T210/career-r0003.jsonl').read_text().splitlines():
        row = json.loads(line)
        ORACLE[row['week']] = row['image_sha256']
else:
    for row in json.loads((ROOT / 'records/T182/weeks-r0001.json').read_text())['weeks']:
        ORACLE[row['week']] = row['oracle_image_sha256']
    for line in (ROOT / 'records/T193/weeks-r0001.jsonl').read_text().splitlines():
        row = json.loads(line)
        ORACLE[row['week']] = row['original_image_sha256']

x = C.CDLL('libX11.so.6'); xt = C.CDLL('libXtst.so.6'); P = C.c_void_p; U = C.c_ulong; I = C.c_int
for lib, name, res, args in [
        (x, 'XOpenDisplay', P, [C.c_char_p]), (x, 'XDefaultRootWindow', U, [P]), (x, 'XFetchName', I, [P, U, C.POINTER(C.c_char_p)]),
        (x, 'XQueryTree', I, [P, U, C.POINTER(U), C.POINTER(U), C.POINTER(C.POINTER(U)), C.POINTER(C.c_uint)]), (x, 'XFree', I, [P]),
        (x, 'XStringToKeysym', U, [C.c_char_p]), (x, 'XKeysymToKeycode', C.c_ubyte, [P, U]), (x, 'XFlush', I, [P]),
        (x, 'XSetInputFocus', I, [P, U, I, U]), (x, 'XGetImage', P, [P, U, I, I, C.c_uint, C.c_uint, U, I]),
        (x, 'XGetGeometry', I, [P, U, C.POINTER(U), C.POINTER(I), C.POINTER(I), C.POINTER(C.c_uint), C.POINTER(C.c_uint), C.POINTER(C.c_uint), C.POINTER(C.c_uint)]),
        (xt, 'XTestFakeKeyEvent', I, [P, C.c_uint, I, U])]:
    f = getattr(lib, name); f.restype = res; f.argtypes = args


class XImage(C.Structure):
    _fields_ = [('width', I), ('height', I), ('xoffset', I), ('format', I), ('data', P), ('byte_order', I), ('bitmap_unit', I),
                ('bitmap_bit_order', I), ('bitmap_pad', I), ('depth', I), ('bytes_per_line', I), ('bits_per_pixel', I)]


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


a.shots.mkdir(parents=True, exist_ok=True)
a.record.parent.mkdir(parents=True, exist_ok=True)
steps, keys, weeks = [], [], []


class Session:
    def __init__(self, tmp, save='SAVE1.1-0', load=True):
        self.tmp = tmp
        self.statepath = tmp / 'state.json'
        self.statepath.unlink(missing_ok=True)
        self.stderr = tmp / 'stderr.txt'
        # the executable and the league files beside it
        env = {**os.environ, 'ONENIL_EXE': str((a.originals / 'One-Nil96' / '1-0.EXE').resolve()),
               'ONENIL_NEW_GAME_CLOCKS': '12:29,10:00'}
        with self.stderr.open('a') as err:
            self.process = subprocess.Popen(
                [str(a.binary.resolve()), '--root', str(ROOT), '--font', str(a.font.resolve()), '--save', str(tmp / save),
                 '--league', str(tmp / 'ENGL-95.DAT'), *(['--load'] if load else []), '--observe', str(self.statepath)],
                stderr=err, stdout=subprocess.DEVNULL, env=env)
        self.window = None
        end = time.monotonic() + 20
        while self.window is None and time.monotonic() < end:
            self.window = next((w for w in windows() if b'One-Nil' in title(w)), None)
            time.sleep(.05)
        assert self.window, 'no window: ' + self.stderr.read_text()
        self.wait(lambda s: s.get('screen') == ('Main' if load else 'Startup'), 'the first screen')
        time.sleep(.5)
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
ANSWERS = {'Contract': 'Return', 'Offer': 'n', 'Job': 'n', 'TenWeeks': 'n', 'KeepYouth': 'n', 'SaveSeason': 'n',
           'Trial': 'Escape', 'Debt': 'Escape', 'Retiring': 'Escape', 'Retired': 'Escape', 'Dismissed': 'Escape',
           'AssistantLeaves': 'Escape', 'MonthAward': 'Escape'}


def play_week(session, week):
    """Return on the play row, then every screen and box the week shows until the main menu."""
    session.key('Return')
    seen = []
    deadline = time.monotonic() + 1800
    while time.monotonic() < deadline:
        s = session.wait(lambda s: s['message'] != 'Playing the week ...' or s['screen'] != 'Main', 'the week', 900)
        screen = s['screen']
        if screen == 'Main':
            if s['message'].startswith('Week played'):
                break
            assert not s['message'], f'week {week} was refused: {s["message"]}'
            time.sleep(.1)
            continue
        label = f"{screen}:{s['asked']}" if s.get('asked') else screen
        if label not in seen:
            seen.append(label)
        if screen == 'Asked':
            session.key(ANSWERS[s['asked']])
        elif screen == 'Season':
            # week 58 asks before it is played: N (the seasonal game is not kept)
            session.key('n')
        else:
            # a watched match: a key jumps to the result, the next ones pass its statistics
            session.key('Return')
        time.sleep(.2)
    else:
        raise AssertionError(f'week {week} never reached the menu')
    return s, seen


def start_new_game(session):
    """The prompts with a typed game name and set A's choices."""
    stage = lambda name: session.wait(lambda s: (s.get('new_game') or '').startswith(name), name)
    session.key('n')
    stage('GameName')
    for letter in 'gatef':
        session.key(letter)
    session.key('Return')
    stage('Seasons')
    session.key('Down')
    session.key('Return')
    stage('Players')
    session.key('Return')
    # the browser opens on the page of the league's first sixteen; Arsenal is its twelfth
    stage('Club')
    for _ in range(11):
        session.key('Down')
    session.key('Return')
    stage('ManagerName')
    session.key('Return')
    stage('Nationality')
    session.key('Return')
    s = session.wait(lambda s: s['screen'] == 'Main', 'the new game')
    assert 'Gatef.1-0' in s['message'], s['message']
    return 'Gatef.1-0'


with tempfile.TemporaryDirectory(prefix='onenil-t204-') as tmp:
    tmp = Path(tmp)
    for name in ('SAVE1.1-0', 'ENGL-95.DAT'):
        shutil.copyfile(a.originals / 'One-Nil96' / name, tmp / name)
    source_sha = sha((tmp / 'SAVE1.1-0').read_bytes())
    differing = []

    def saved(session, game):
        session.key('F7')
        session.wait(lambda s: s['message'] == 'Game saved.', 'saved')
        return sha((tmp / game).read_bytes())

    def note(week, digest, seen):
        want = ORACLE.get(week)
        weeks.append(dict(week=week, screens=seen, sha256=digest, expected_sha256=want))
        print('week', week, digest[:8], 'expected', (want or '-')[:8], flush=True)
        if want not in (None, digest):
            differing.append(week)

    game = 'SAVE1.1-0'
    if a.new_game:
        (tmp / game).unlink()
        session = Session(tmp, load=False)
    else:
        session = Session(tmp)
    try:
        if a.new_game:
            game = start_new_game(session)
            note(0, saved(session, game), [])
        set_watch(session, a.watch)
        for week in range(1, a.weeks + 1):
            s, seen = play_week(session, week)
            note(week, saved(session, game), seen)
            if week == a.reload_at:
                session.close()
                session = Session(tmp, game)
                set_watch(session, a.watch)
                steps.append(dict(name='reloaded', after_week=week))
    finally:
        session.close()
        a.record.write_text(json.dumps(dict(
            task='T204', producer=subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip(),
            display='Xvfb, XTest keys', watch=a.watch, new_game=a.new_game, reload_at=a.reload_at,
            source_save_sha256=None if a.new_game else source_sha, differing=differing, weeks=weeks, steps=steps,
            keys=len(keys)), indent=1) + '\n')
    print('differing', differing)
