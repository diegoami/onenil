#!/usr/bin/env python3
"""[designed: T250, Done-when 2] A real X11 session of the native window: the shipped game plays four watched weeks.

    xvfb-run -a -s '-screen 0 1280x900x24' python3 desktop/faithful/watched_window_check.py \
        --binary desktop/faithful/target/release/onenil-desktop --record records/T250/window-r0001.json --shots DIR

Keys are sent with XTest to the window; the application's read-only diagnostics say what it shows. The player's files are
copied to a temporary folder first. The record holds keys, weeks, funds, messages and digests only; the screenshots hold the
game's own names, so they go to `--shots`, outside git (rule 14).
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
p.add_argument('--start', type=Path, help='a save to start from instead of the shipped one')
p.add_argument('--weeks', type=int, default=4)
p.add_argument('--first-week', type=int, default=0, help='the week the start save stands at')
p.add_argument('--expect', default='7cc8b1ba')
a = p.parse_args()
assert not a.record.exists(), 'a record is never overwritten'
assert not subprocess.check_output(['git', 'status', '--porcelain', '--', 'desktop/faithful', 'season', 'campaign', 'engine'], cwd=ROOT), 'commit the producer first'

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
with tempfile.TemporaryDirectory(prefix='onenil-t250-') as tmp:
    tmp = Path(tmp)
    for name in ('SAVE1.1-0', 'ENGL-95.DAT'):
        shutil.copyfile(a.originals / 'One-Nil96' / name, tmp / name)
    if a.start:
        shutil.copyfile(a.start, tmp / 'SAVE1.1-0')
    source_sha = sha((tmp / 'SAVE1.1-0').read_bytes())
    statepath = tmp / 'state.json'; stderr = tmp / 'stderr.txt'
    env = {**os.environ, 'ONENIL_EXE': str((a.originals / 'One-Nil96' / '1-0.EXE').resolve())}
    with stderr.open('w') as err:
        process = subprocess.Popen([str(a.binary.resolve()), '--root', str(ROOT), '--font', str(a.font.resolve()), '--save', str(tmp / 'SAVE1.1-0'),
                                    '--league', str(tmp / 'ENGL-95.DAT'), '--load', '--observe', str(statepath)], stderr=err, stdout=subprocess.DEVNULL, env=env)
    steps, shots, keys = [], [], []

    def state():
        try:
            return json.loads(statepath.read_text())
        except (FileNotFoundError, json.JSONDecodeError):
            return {}

    def wait(check, what, timeout=60):
        end = time.monotonic() + timeout
        while time.monotonic() < end:
            s = state()
            if s and check(s):
                return s
            assert process.poll() is None, 'the window closed: ' + stderr.read_text()
            time.sleep(.02)
        raise AssertionError(f'{what}: {state().get("screen")} {state().get("message")}')

    def step(name, check):
        s = wait(check, name)
        steps.append(dict(name=name, screen=s['screen'], menu=s['menus'][0], watch_match=s['watch_match'], message=s['message'],
                          week_index=s['campaign']['week_index'], cash=s['campaign']['cash']))
        return s

    def key(name):
        code = x.XKeysymToKeycode(display, x.XStringToKeysym(name.encode())); assert code
        for press in (1, 0):
            assert xt.XTestFakeKeyEvent(display, code, press, 0); x.XFlush(display); time.sleep(.08)
        keys.append(name)

    window = None
    end = time.monotonic() + 20
    while window is None and time.monotonic() < end:
        window = next((w for w in windows() if b'One-Nil' in title(w)), None); time.sleep(.05)
    assert window, 'no window: ' + stderr.read_text()
    wait(lambda s: s.get('screen') == 'Main', 'the main screen')
    time.sleep(.5); x.XSetInputFocus(display, window, 1, 0); x.XFlush(display); time.sleep(.3)

    def shot(name):
        time.sleep(.4)
        r = U(); xx = I(); yy = I(); w = C.c_uint(); h = C.c_uint(); border = C.c_uint(); depth = C.c_uint()
        assert x.XGetGeometry(display, window, C.byref(r), C.byref(xx), C.byref(yy), C.byref(w), C.byref(h), C.byref(border), C.byref(depth))
        image = x.XGetImage(display, window, 0, 0, w, h, U(-1), 2); assert image
        meta = C.cast(image, C.POINTER(XImage)).contents; assert meta.bits_per_pixel == 32
        out = a.shots / f'{name}.png'
        Image.frombytes('RGB', (w.value, h.value), C.string_at(meta.data, meta.bytes_per_line * h.value), 'raw', 'BGRX', meta.bytes_per_line, 1).save(out)
        shots.append(dict(name=name, size=[w.value, h.value], sha256=sha(out.read_bytes())))

    try:
        step('loaded', lambda s: s['screen'] == 'Main' and s['watch_match'])
        for _ in range(3):
            key('Right')
        matches = []
        first_week = a.first_week
        for week in range(first_week + 1, first_week + a.weeks + 1):
            key('Return')
            first = step(f'week-{week}-kick-off', lambda s: s['screen'] == 'Watched')
            shown = lambda s, what: s['screen'] == 'Watched' and s['watched']['shown'].startswith(what)
            if week == first_week + 1:
                shot('1-kick-off')
            step(f'week-{week}-half-time', lambda s: shown(s, 'Statistics') and s['watched']['at'] < s['watched']['steps'] - 1)
            if week == first_week + 1:
                shot(f'5-week-{week}-half-time')
            key('Return')
            wait(lambda s: shown(s, 'Play') or shown(s, 'Result'), 'the second half')
            if first['watched']['shootout'] is not None:
                begins, total = first['watched']['shootout'], first['watched']['steps']
                for k in (1, 2, 3):
                    wait(lambda s: s['watched'] and s['watched']['at'] >= begins + (total - begins) * k // 4, 'the shoot-out', 600)
                    shot(f'4-shoot-out-{k}')
            elif week == first_week + 1:
                wait(lambda s: s['watched'] and s['watched']['at'] > s['watched']['steps'] // 3, 'a third in')
                shot('2-first-half')
            end = wait(lambda s: shown(s, 'Result'), 'full time', 600)
            step(f'week-{week}-full-time', lambda s: shown(s, 'Result'))
            shot(f'3-week-{week}-full-time')
            matches.append(dict(week=week, steps=end['watched']['steps'], score=end['watched']['score'], clock=end['watched']['clock'],
                                lines=end['watched']['lines']))
            key('Return')
            step(f'week-{week}-statistics', lambda s: shown(s, 'Statistics'))
            shot(f'6-week-{week}-statistics')
            key('Return')
            # the week's transfer news follows the match
            after = wait(lambda s: s['screen'] in ('Main', 'WeekNews'), 'after the match')
            if after['screen'] == 'WeekNews':
                step(f'week-{week}-news', lambda s: s['screen'] == 'WeekNews')
                key('Return')
            step(f'week-{week}-menu', lambda s: s['screen'] == 'Main' and f'now week {week}.' in s['message'])
        key('F7'); step('saved', lambda s: s['message'] == 'Game saved.')
        saved_sha = sha((tmp / 'SAVE1.1-0').read_bytes())
    finally:
        process.terminate(); process.wait(10)

a.record.parent.mkdir(parents=True, exist_ok=True)
a.record.write_text(json.dumps(dict(
    task='T250', producer=subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip(),
    display='Xvfb, XTest keys', source_save_sha256=source_sha, saved_after_week_4_sha256=saved_sha, matches=matches,
    keys=keys, steps=steps, screenshots_outside_git=shots), indent=1) + '\n')
print('saved', saved_sha, matches)
assert saved_sha.startswith(a.expect), "not the original's watched image"
