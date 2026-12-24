#!/usr/bin/env python3
"""[designed: T253] Done when 2: acting in a match in the real window, with XTest keys (Xvfb).

    python3 records/T253/window_check.py --start week7=<save> --start week40=<save> --shots DIR <record>

Each start is a save made with Watch match off (`season/examples/week.rs --watch 0 --image-out`). The window turns Watch
match on, plays one week and presses the keys of T252's script for it: a tactic after a goal and a substitution (week 8),
a tactic at half time and a chosen kick order (week 41, its refused eleven put right at the screen before the match).
The record holds keys, screens and digests; screenshots go to `--shots`, outside git (rule 14).
"""
import argparse, ctypes as C, hashlib, json, os, shutil, subprocess, tempfile, time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
p = argparse.ArgumentParser()
p.add_argument('record', type=Path)
p.add_argument('--binary', type=Path, default=ROOT / 'desktop/faithful/target/release/onenil-desktop')
p.add_argument('--originals', type=Path, default=Path(os.environ.get('ONENIL_ORIGINALS') or ROOT / '.cache'))
p.add_argument('--start', action='append', required=True, help='week7=<save> or week40=<save>')
p.add_argument('--shots', type=Path, required=True)
a = p.parse_args()
assert not a.record.exists(), 'a record is never overwritten'
assert not subprocess.check_output(['git', 'status', '--porcelain', '--', 'desktop/faithful', 'season', 'campaign', 'engine'], cwd=ROOT), 'commit the producer first'
starts = dict(s.split('=', 1) for s in a.start)

# each week: its script, the keys at the screen before the match, and what the run is to show
WEEKS = {
    'week7': ('after-goal-sub-view-script.json', ['Return']),
    'week40': ('order-and-own-tactic-script.json',
               ['space'] + ['Down'] * 10 + ['Return', 'Down', 'Return', 'Escape', 'Return']),
}
NAMES = {'Esc': 'Escape', 'Return': 'Return', 'Up': 'Up', 'Down': 'Down', 'Home': 'Home', 'space': 'space', 't': 't'}

x = C.CDLL('libX11.so.6'); xt = C.CDLL('libXtst.so.6'); P = C.c_void_p; U = C.c_ulong; I = C.c_int
for lib, name, res, args in [
        (x, 'XOpenDisplay', P, [C.c_char_p]), (x, 'XDefaultRootWindow', U, [P]), (x, 'XFetchName', I, [P, U, C.POINTER(C.c_char_p)]),
        (x, 'XQueryTree', I, [P, U, C.POINTER(U), C.POINTER(U), C.POINTER(C.POINTER(U)), C.POINTER(C.c_uint)]), (x, 'XFree', I, [P]),
        (x, 'XStringToKeysym', U, [C.c_char_p]), (x, 'XKeysymToKeycode', C.c_ubyte, [P, U]), (x, 'XFlush', I, [P]),
        (x, 'XSetInputFocus', I, [P, U, I, U]), (xt, 'XTestFakeKeyEvent', I, [P, C.c_uint, I, U])]:
    f = getattr(lib, name); f.restype = res; f.argtypes = args
display = x.XOpenDisplay(None); assert display, 'no X11 display'
root = x.XDefaultRootWindow(display)
sha = lambda b: hashlib.sha256(b).hexdigest()


def window():
    r = U(); parent = U(); children = C.POINTER(U)(); count = C.c_uint()
    x.XQueryTree(display, root, C.byref(r), C.byref(parent), C.byref(children), C.byref(count))
    for i in range(count.value):
        name = C.c_char_p(); x.XFetchName(display, children[i], C.byref(name))
        if b'One-Nil' in (name.value or b''):
            return children[i]


class Session:
    def __init__(self, tmp):
        self.state_path = tmp / 'state.json'
        self.stderr = tmp / 'stderr.txt'
        env = {**os.environ, 'ONENIL_EXE': str((a.originals / 'One-Nil96/1-0.EXE').resolve())}
        with self.stderr.open('w') as err:
            self.process = subprocess.Popen(
                [str(a.binary.resolve()), '--root', str(ROOT), '--font', str(a.originals.resolve() / 'T51-font/PxPlus_IBM_VGA_8x16.ttf'),
                 '--save', str(tmp / 'SAVE1.1-0'), '--league', str(tmp / 'ENGL-95.DAT'), '--load', '--observe', str(self.state_path)],
                stderr=err, stdout=subprocess.DEVNULL, env=env)
        end = time.monotonic() + 20
        while not (found := window()) and time.monotonic() < end:
            time.sleep(.05)
        assert found, 'no window: ' + self.stderr.read_text()
        self.wait(lambda s: s['screen'] == 'Main', 'the first screen')
        time.sleep(.5)
        x.XSetInputFocus(display, found, 1, 0); x.XFlush(display)
        time.sleep(.3)
        self.keys = []

    def state(self):
        try:
            return json.loads(self.state_path.read_text())
        except (FileNotFoundError, json.JSONDecodeError):
            return {}

    def wait(self, check, what, timeout=120):
        end = time.monotonic() + timeout
        while time.monotonic() < end:
            s = self.state()
            if s and check(s):
                return s
            assert self.process.poll() is None, 'the window closed: ' + self.stderr.read_text()
            time.sleep(.01)
        s = self.state()
        raise AssertionError(f'{what}: {s.get("screen")} {s.get("wait")} {s.get("watched") and s["watched"].get("shown")} {s.get("message")}')

    def key(self, name):
        code = x.XKeysymToKeycode(display, x.XStringToKeysym(name.encode())); assert code
        for press in (1, 0):
            assert xt.XTestFakeKeyEvent(display, code, press, 0)
            x.XFlush(display)
            time.sleep(.08)
        self.keys.append(name)


def turn_watch_on(session):
    """The configuration box's first row, as the T199 check reaches it."""
    if session.state()['watch_match']:
        return
    session.key('Up'); session.key('Up')
    session.wait(lambda s: s['menus'][0] == 15, 'the menu row')
    session.key('Return')
    session.wait(lambda s: s['screen'] == 'Configuration', 'the configuration')
    session.key('Return')
    session.wait(lambda s: s['watch_match'], 'the setting')
    session.key('Escape')
    session.wait(lambda s: s['screen'] == 'Main', 'back')
    session.key('Down'); session.key('Down')
    session.wait(lambda s: s['menus'][0] == 0, 'the play row')


def play(week, save, tmp):
    script_name, before = WEEKS[week]
    script = json.loads((ROOT / 'records/T252' / script_name).read_text())
    left = [(e['at'], e['key']) for e in script]
    shutil.copyfile(save, tmp / 'SAVE1.1-0')
    shutil.copyfile(a.originals / 'One-Nil96/ENGL-95.DAT', tmp / 'ENGL-95.DAT')
    session = Session(tmp)
    turn_watch_on(session)
    before = list(before)
    seen, events, shots = None, [], []
    counts = {'team': 0, 'order': 0, 'notice': 0}
    half, opening = False, None

    def take(due):
        for i, (at, key) in enumerate(left):
            if due(at):
                del left[i]
                return key

    def shot(label):
        path = a.shots / f'{week}-{len(shots) + 1:02}-{label}.png'
        subprocess.run(['import', '-window', 'root', str(path)], check=True)
        shots.append({'name': path.name, 'raster_sha256': session.state().get('raster_sha256')})

    def press(name, why):
        s = session.state(); w = s.get('watched') or {}
        events.append({'key': name, 'at': why, 'screen': s['screen'], 'shown': w.get('shown'), 'clock': w.get('clock'), 'score': w.get('score')})
        session.key(name)

    session.key('Return')
    session.wait(lambda s: s['screen'] != 'Main', 'the week starts')
    deadline = time.monotonic() + 1200
    ended = False
    while True:
        assert time.monotonic() < deadline, f'{week}: the week does not end; left {left[:3]}'
        assert session.process.poll() is None, session.stderr.read_text()
        s = session.state()
        if not s:
            continue
        screen, w, wait = s['screen'], s.get('watched') or {}, s.get('wait')
        if screen == 'Main' and ended:
            break
        if screen == 'TeamScreen' and wait and wait != seen:
            seen = wait
            press(before.pop(0) if before else 'Return', 'before the match')
        elif screen == 'Asked':
            press('Escape', 'a box of the week'); time.sleep(.3)
        elif screen == 'Watched' and wait and wait != seen:
            seen = wait
            kind = wait.split()[0]
            if kind == 'Result':
                shot('result'); press('Escape', 'the result screen'); continue
            if kind == 'Play':
                continue
            if opening is not None:
                key, opening = opening[0], None
            elif kind == 'Order':
                counts['order'] += 1
                key = take(lambda at: at.get('screen') == 'order' and at['n'] == counts['order'])
                if counts['order'] in (1, len([1 for e in script if e['at'].get('screen') == 'order'])):
                    shot('kick-order')
            elif kind == 'Notice':
                counts['notice'] += 1
                key = take(lambda at: at.get('notice') == counts['notice'])
                shot('notice')
            else:
                counts['team'] += 1
                if counts['team'] in (1, 4, 10, 22, 24):
                    shot(f'team-{counts["team"]}')
                key = take(lambda at: at.get('screen') == 'team' and at['n'] == counts['team'])
            press(NAMES[key] if key else ('Escape' if kind == 'Notice' else 'Return'), wait)
        elif screen == 'Watched':
            shown = w.get('shown', '')
            if shown == 'Statistics(0)' and not half:
                half = True
                counts['team'] += 1
                opening = (take(lambda at: at.get('screen') == 'team' and at['n'] == counts['team']),)
                shot('half-time'); press('Return', 'half time statistics')
                session.wait(lambda s: (s.get('watched') or {}).get('shown') != shown or s['screen'] != 'Watched', 'past half time')
            elif shown.startswith('Statistics'):
                press('Return', 'statistics'); time.sleep(.3)
            elif shown == 'Play' and w.get('score') is not None:
                goals, minute = sum(w['score']), 90 - w['clock']
                key = take(lambda at: ('after_goal' in at and goals >= at['after_goal'])
                           or ('minute' in at and w['clock'] > 0 and minute >= at['minute']))
                if key:
                    shot('play'); press(NAMES[key], 'in play')
            elif shown == 'Result':
                time.sleep(.05)
        else:
            ended = True
            press('Return', 'after the match'); time.sleep(.3)
    message = session.state()['message']
    session.key('F7')
    session.wait(lambda s: s['message'] == 'Game saved.', 'saved')
    session.process.terminate(); session.process.wait(10)
    return {'week': week, 'script': script_name, 'start_sha256': sha(Path(save).read_bytes()),
            'saved_sha256': sha((tmp / 'SAVE1.1-0').read_bytes()), 'message': message,
            'entries_never_reached': left, 'events': events, 'screenshots_outside_git': shots}


a.shots.mkdir(parents=True, exist_ok=True)
runs = []
for week, save in starts.items():
    with tempfile.TemporaryDirectory() as tmp:
        runs.append(play(week, save, Path(tmp)))
    print(week, runs[-1]['saved_sha256'][:8], 'left', len(runs[-1]['entries_never_reached']), runs[-1]['message'])
record = {'task': 'T253', 'producer': subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip(),
          'display': 'Xvfb, XTest keys', 'runs': runs}
a.record.write_text(json.dumps(record, indent=1) + '\n')
