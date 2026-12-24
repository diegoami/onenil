#!/usr/bin/env python3
"""[designed: T204] Gate F: a season played in the real window, with XTest keys (Xvfb).

    xvfb-run -a -s '-screen 0 1280x900x24' python3 desktop/faithful/season_window_check.py \
        --binary desktop/faithful/target/release/onenil-desktop --record records/T204/season-off-r0001.json --shots DIR \
        [--watch] [--weeks 58] [--reload-at 30]

From the shipped save the window plays a week at a time to the rollover, Watch match off or on (`--watch`); with
`--reload-at N` it saves after week N, closes the window and goes on from the saved file in a new one. After every week the
game is saved with F7 and the file's digest is set beside the original's image of that week where a record has one
(`records/T182` and `records/T193`, Watch off): a week that differs ends the run. The record holds keys, weeks, messages and
digests only; screenshots hold the game's names and go to `--shots`, outside git (rule 14).
The new game to week 4 is not here: it needs T209 and declared clocks.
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
a = p.parse_args()
assert not a.record.exists(), 'a record is never overwritten'
assert not subprocess.check_output(['git', 'status', '--porcelain', '--', 'desktop/faithful', 'season', 'campaign', 'engine'], cwd=ROOT), 'commit the producer first'

# the original's image of each week, Watch off
ORACLE = {}
if not a.watch:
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
    def __init__(self, tmp):
        self.tmp = tmp
        self.statepath = tmp / 'state.json'
        self.statepath.unlink(missing_ok=True)
        self.stderr = tmp / 'stderr.txt'
        env = {**os.environ, 'ONENIL_EXE': str((a.originals / 'One-Nil96' / '1-0.EXE').resolve())}
        with self.stderr.open('a') as err:
            self.process = subprocess.Popen(
                [str(a.binary.resolve()), '--root', str(ROOT), '--font', str(a.font.resolve()), '--save', str(tmp / 'SAVE1.1-0'),
                 '--league', str(tmp / 'ENGL-95.DAT'), '--load', '--observe', str(self.statepath)],
                stderr=err, stdout=subprocess.DEVNULL, env=env)
        self.window = None
        end = time.monotonic() + 20
        while self.window is None and time.monotonic() < end:
            self.window = next((w for w in windows() if b'One-Nil' in title(w)), None)
            time.sleep(.05)
        assert self.window, 'no window: ' + self.stderr.read_text()
        self.wait(lambda s: s.get('screen') == 'Main', 'the main screen')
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


def play_week(session, week):
    """Return on the play row, then every screen the week shows until the main menu."""
    session.key('Return')
    seen = []
    deadline = time.monotonic() + 1800
    while time.monotonic() < deadline:
        s = session.wait(lambda s: s['message'] != 'Playing the week ...', 'the week', 600)
        screen = s['screen']
        if screen == 'Main':
            if s['message'].startswith('Week played'):
                break
            assert not s['message'], f'week {week} was refused: {s["message"]}'
            time.sleep(.1)
            continue
        if screen not in seen:
            seen.append(screen)
        if screen == 'Season':
            # week 58 asks before it is played: N (the seasonal game is not kept)
            session.key('n')
        elif screen == 'Watched':
            last = s['watched']['steps'] - 1
            session.wait(lambda s: s['screen'] != 'Watched' or s['watched']['at'] >= last or s['watched']['shootout'] is not None,
                         'full time', 900)
            session.key('Return')
        else:
            session.key('Return')
        time.sleep(.3)
    else:
        raise AssertionError(f'week {week} never reached the menu')
    return s, seen


with tempfile.TemporaryDirectory(prefix='onenil-t204-') as tmp:
    tmp = Path(tmp)
    for name in ('SAVE1.1-0', 'ENGL-95.DAT'):
        shutil.copyfile(a.originals / 'One-Nil96' / name, tmp / name)
    source_sha = sha((tmp / 'SAVE1.1-0').read_bytes())
    session = Session(tmp)
    try:
        set_watch(session, a.watch)
        if a.watch:
            for _ in range(24):
                session.key('Right')
        for week in range(1, a.weeks + 1):
            s, seen = play_week(session, week)
            session.key('F7')
            session.wait(lambda s: s['message'] == 'Game saved.', 'saved')
            digest = sha((tmp / 'SAVE1.1-0').read_bytes())
            want = ORACLE.get(week)
            weeks.append(dict(week=week, screens=seen, sha256=digest, original_sha256=want))
            print('week', week, digest[:8], 'original', (want or '-')[:8], flush=True)
            assert want in (None, digest), f'week {week} differs from the original'
            if week == a.reload_at:
                session.close()
                session = Session(tmp)
                set_watch(session, a.watch)
                steps.append(dict(name='reloaded', after_week=week))
    finally:
        session.close()
        a.record.write_text(json.dumps(dict(
            task='T204', producer=subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip(),
            display='Xvfb, XTest keys', watch=a.watch, reload_at=a.reload_at, source_save_sha256=source_sha,
            weeks=weeks, steps=steps, keys=len(keys)), indent=1) + '\n')
