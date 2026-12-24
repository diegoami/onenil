#!/usr/bin/env python3
"""[designed: T260] Done when 4: the manager's actions in the real window, with XTest keys (Xvfb).

    python3 records/T260/window_check.py --shots DIR records/T260/window-r0001.json

The window loads the shipped save, turns Watch match off in the configuration box, exchanges two players, buys one on the
market, hires a scout or one of his colleagues, lists six players for sale, and plays two weeks, saying yes to the offer
of the second. The record holds keys, screens, player and staff numbers and digests; screenshots go to `--shots`, outside
git (rule 14).
"""
import argparse, ctypes as C, hashlib, json, os, shutil, struct, subprocess, tempfile, time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
p = argparse.ArgumentParser()
p.add_argument('record', type=Path)
p.add_argument('--binary', type=Path, default=ROOT / 'desktop/faithful/target/release/onenil-desktop')
p.add_argument('--originals', type=Path, default=Path(os.environ.get('ONENIL_ORIGINALS') or ROOT / '.cache'))
p.add_argument('--shots', type=Path, required=True)
a = p.parse_args()
assert not a.record.exists(), 'a record is never overwritten'
assert not subprocess.check_output(['git', 'status', '--porcelain', '--', 'desktop/faithful/src', 'season', 'campaign', 'engine'], cwd=ROOT), 'commit the producer first'

# the save's regions (campaign::guest)
# the week counter is the first byte of the week-state region
STATE, CLUBS62, HUMANS = 144042, 90186, 144577

x = C.CDLL('libX11.so.6'); xt = C.CDLL('libXtst.so.6'); P = C.c_void_p; U = C.c_ulong; I = C.c_int
for lib, name, res, args in [
        (x, 'XOpenDisplay', P, [C.c_char_p]), (x, 'XDefaultRootWindow', U, [P]), (x, 'XFetchName', I, [P, U, C.POINTER(C.c_char_p)]),
        (x, 'XQueryTree', I, [P, U, C.POINTER(U), C.POINTER(U), C.POINTER(C.POINTER(U)), C.POINTER(C.c_uint)]),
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
        self.tmp, self.state_path, self.stderr = tmp, tmp / 'state.json', tmp / 'stderr.txt'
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
        self.keys, self.steps = [], []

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
        raise AssertionError(f'{what}: {s.get("screen")} {s.get("message")} {self.keys[-12:]}')

    def key(self, name):
        code = x.XKeysymToKeycode(display, x.XStringToKeysym(name.encode())); assert code, name
        for press in (1, 0):
            assert xt.XTestFakeKeyEvent(display, code, press, 0)
            x.XFlush(display)
            time.sleep(.1)
        time.sleep(.15)
        self.keys.append(name)

    def row(self, row):
        """The main menu's bar on `row`, the window's own count from 0."""
        for _ in range(20):
            at = self.state()['menus'][0]
            if at == row:
                return
            self.key('Down' if at < row else 'Up')
        raise AssertionError(f'the menu row {row}')

    def saved(self):
        """The game as F7 writes it."""
        path = self.tmp / 'SAVE1.1-0'
        before = path.stat().st_mtime_ns
        self.key('F7')
        self.wait(lambda s: path.stat().st_mtime_ns != before, 'the save')
        time.sleep(.2)
        return path.read_bytes()

    def note(self, what, screenshot=True):
        game = self.saved()
        club = game[HUMANS]
        record = game[CLUBS62 + 62 * (club - 1):][:62]
        words = struct.unpack('<24H', record[:48])
        s = self.state()
        self.steps.append({'after': what, 'screen': s['screen'], 'message': s['message'], 'week': game[STATE],
                           'club': club, 'squad': list(words[:20]), 'staff': list(words[20:24]), 'game': sha(game)})
        if screenshot:
            shot = a.shots / f'{len(self.steps):02d}-{what.replace(" ", "-")}.png'
            subprocess.run(['import', '-window', 'root', str(shot)], check=False)


def turn_watch_off(session):
    session.row(15)
    session.key('Return')
    session.wait(lambda s: s['screen'] == 'Configuration', 'the configuration')
    if session.state()['watch_match']:
        session.key('Return')
    session.wait(lambda s: not s['watch_match'], 'the setting')
    session.key('Escape')
    session.wait(lambda s: s['screen'] == 'Main', 'back')


def week(session, answer):
    """PLAY NEXT GAME: the team screen is left with Return, a question answered with `answer`."""
    session.row(0)
    session.key('Return')
    asked = 0
    end = time.monotonic() + 180
    while time.monotonic() < end:
        s = session.state()
        if s.get('message', '').startswith('Week played'):
            break
        if s.get('screen') == 'TeamScreen':
            session.key('Return'); time.sleep(.5)
        elif s.get('screen') == 'Asked':
            assert answer, 'an unexpected question'
            asked += 1
            session.key(answer); time.sleep(.5)
        time.sleep(.05)
    session.wait(lambda s: s['message'].startswith('Week played'), 'the week')
    for _ in range(40):
        if session.state()['screen'] == 'Main':
            return asked
        session.key('Escape')
    raise AssertionError('the week is not left')


def main():
    a.shots.mkdir(parents=True, exist_ok=True)
    tmp = Path(tempfile.mkdtemp(prefix='onenil-t260-window-'))
    for name in ('SAVE1.1-0', 'ENGL-95.DAT'):
        shutil.copy(a.originals / 'One-Nil96' / name, tmp / name)
    start = (tmp / 'SAVE1.1-0').read_bytes()
    session = Session(tmp)
    try:
        turn_watch_off(session)
        session.note('watch off')
        # the second and the third player exchanged
        session.row(1)
        for name in ('space', 'Down', 'Return', 'Down', 'Return', 'Escape'):
            session.key(name)
        session.wait(lambda s: s['screen'] == 'Main', 'back')
        session.note('exchanged')
        # the market: the offer that is taken
        session.row(3)
        for name in ['Return'] * 4 + ['Down'] * 4 + ['Return'] * 4 + ['space', 'space', 'Escape', 'Escape']:
            session.key(name)
        session.wait(lambda s: s['screen'] == 'Main', 'back')
        session.note('bought')
        # the staff: the last of the list who will come
        session.row(5)
        session.key('Return')
        session.wait(lambda s: s['screen'] == 'Hiring', 'the staff')
        for name in ('End', 'Return', 'y', 'Escape'):
            session.key(name)
        session.wait(lambda s: s['screen'] == 'Main', 'back')
        session.note('hired')
        # six of the squad listed for sale
        session.row(1)
        session.key('Return')
        session.wait(lambda s: s['screen'] == 'Squad', 'the squad')
        for row in range(9, 15):
            while int(session.state()['squad_screen'].split()[1]) < row:
                session.key('Down')
            session.key('s')
            if session.state()['squad_screen'].split()[2].startswith('Sell'):
                session.key('y')
            if not session.state()['squad_screen'].endswith(' '):
                session.key('space')
        session.key('Escape')
        session.wait(lambda s: s['screen'] == 'Main', 'back')
        session.note('listed')
        assert week(session, None) == 0
        session.note('week 1')
        offers = week(session, 'y')
        assert offers >= 1, 'no offer'
        session.note('week 2')
        steps = {s['after']: s for s in session.steps}
        squad = lambda name: [p for p in steps[name]['squad'] if p]
        first = squad('watch off')
        swapped = squad('exchanged')
        assert swapped[1] == first[2] and swapped[2] == first[1], 'not exchanged'
        bought = sorted(set(squad('bought')) - set(swapped))
        hired = [s for s in steps['hired']['staff'] if s not in steps['bought']['staff']]
        sold = sorted(set(squad('week 1')) - set(squad('week 2')))
        assert len(bought) == 1 and len(hired) == 1 and len(sold) == 1, (bought, hired, sold)
        record = {'schema': 'onenil/t260-window/1',
                  'producer': subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip(),
                  'start': sha(start), 'exchanged': [first[1], first[2]], 'bought': bought[0], 'hired': hired[0],
                  'sold': sold[0], 'offers_accepted': offers, 'keys': session.keys, 'steps': session.steps}
        a.record.write_text(json.dumps(record, indent=1) + '\n')
        print('exchanged', record['exchanged'], 'bought', bought, 'hired', hired, 'sold', sold)
    finally:
        session.process.kill()
        session.process.wait()
        shutil.rmtree(tmp)



if __name__ == '__main__':
    main()
