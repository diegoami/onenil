#!/usr/bin/env python3
"""T122: the real-X11 watched league route — the watched match, the bench
refusal, the T121 commit and the watched tables.

    python3 desktop/faithful/watched_league_window_check.py --binary <release binary>
        --font <pxplus ttf> --record records/T122/window-r0001.json
"""
import argparse, ctypes as C, hashlib, json, os, shutil, subprocess, tempfile, time
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
SAVE_FIXTURE = ROOT / 'desktop/faithful/fixtures/league-week28.json'
SAVE_SHA = '8f97f0ad04f6e1943483f0f93b0e63fb28f4c2124d8f315645e6d6060db213e3'
PAGE_LINES = 18

p = argparse.ArgumentParser()
p.add_argument('--binary', type=Path, required=True)
p.add_argument('--font', type=Path, required=True)
p.add_argument('--record', type=Path, required=True)
args = p.parse_args()
assert not args.record.exists()

x = C.CDLL('libX11.so.6'); P = C.c_void_p; U = C.c_ulong; I = C.c_int
for name, restype, argtypes in [('XOpenDisplay', P, [C.c_char_p]),
    ('XDefaultRootWindow', U, [P]), ('XQueryTree', I, [P, U, C.POINTER(U), C.POINTER(U), C.POINTER(C.POINTER(U)), C.POINTER(C.c_uint)]),
    ('XFetchName', I, [P, U, C.POINTER(C.c_char_p)]), ('XFree', I, [P]),
    ('XStringToKeysym', U, [C.c_char_p]), ('XKeysymToKeycode', C.c_ubyte, [P, U]),
    ('XSendEvent', I, [P, U, I, C.c_long, P]), ('XFlush', I, [P]),
    ('XSetInputFocus', I, [P, U, I, U]), ('XGetGeometry', I, [P, U, C.POINTER(U), C.POINTER(I), C.POINTER(I), C.POINTER(C.c_uint), C.POINTER(C.c_uint), C.POINTER(C.c_uint), C.POINTER(C.c_uint)]),
    ('XGetImage', P, [P, U, I, I, C.c_uint, C.c_uint, U, I]), ('XDestroyImage', I, [P]),
    ('XInternAtom', U, [P, C.c_char_p, I])]:
    f = getattr(x, name); f.restype = restype; f.argtypes = argtypes
class Attributes(C.Structure):
    _fields_ = [('x', I), ('y', I), ('width', I), ('height', I), ('border', I), ('depth', I), ('visual', P), ('root', U), ('klass', I), ('bit_gravity', I), ('win_gravity', I), ('backing_store', I), ('backing_planes', U), ('backing_pixel', U), ('save_under', I), ('colormap', P), ('map_installed', I), ('map_state', I), ('all_events', C.c_long), ('your_events', C.c_long), ('dont_propagate', C.c_long), ('override_redirect', I), ('screen', P)]
x.XGetWindowAttributes.argtypes = [P, U, C.POINTER(Attributes)]; x.XGetWindowAttributes.restype = I
class Key(C.Structure):
    _fields_ = [('type', I), ('serial', U), ('send', I), ('display', P), ('window', U), ('root', U), ('subwindow', U), ('time', U), ('x', I), ('y', I), ('x_root', I), ('y_root', I), ('state', C.c_uint), ('keycode', C.c_uint), ('same_screen', I)]
class Client(C.Structure):
    _fields_ = [('type', I), ('serial', U), ('send', I), ('display', P), ('window', U), ('message_type', U), ('format', I), ('data', C.c_long * 5)]
class Event(C.Union):
    _fields_ = [('key', Key), ('client', Client), ('pad', C.c_long * 24)]
class XImage(C.Structure):
    _fields_ = [('width', I), ('height', I), ('xoffset', I), ('format', I), ('data', P), ('byte_order', I), ('bitmap_unit', I), ('bitmap_bit_order', I), ('bitmap_pad', I), ('depth', I), ('bytes_per_line', I), ('bits_per_pixel', I)]

xerrors = []
ERROR_HANDLER = C.CFUNCTYPE(I, P, P)
@ERROR_HANDLER
def xerror(display, event):
    xerrors.append('X11 request error')
    return 0
x.XSetErrorHandler.argtypes = [ERROR_HANDLER]
x.XSetErrorHandler(xerror)
display = x.XOpenDisplay(None); assert display, 'X11 display unavailable'
root = x.XDefaultRootWindow(display)
def windows():
    # [T122] Walk the whole tree: under a window manager (Weston here) the
    # native window is a child of the WM frame, not of the root.
    found = []
    def walk(w):
        r = U(); parent = U(); children = C.POINTER(U)(); count = C.c_uint()
        if not x.XQueryTree(display, w, C.byref(r), C.byref(parent), C.byref(children), C.byref(count)):
            return
        ids = [children[i] for i in range(count.value)]
        if count.value: x.XFree(children)
        for child in ids:
            found.append(child)
            walk(child)
    walk(root)
    return found
def title(w):
    name = C.c_char_p(); x.XFetchName(display, w, C.byref(name)); s = name.value or b''
    if name: x.XFree(name)
    return s

window = None; steps = []; shots = []; process = None; process_ids = []
with tempfile.TemporaryDirectory(prefix='onenil-t122-') as directory:
    directory = Path(directory)
    binary = directory / 'onenil-desktop'; shutil.copy2(args.binary, binary)
    statepath = directory / 'state.json'; save = directory / 'games' / 'league.1-0'; save.parent.mkdir()
    save.write_bytes(SAVE_FIXTURE.read_bytes()); stderr = directory / 'stderr.txt'
    def state():
        if statepath.exists(): return json.loads(statepath.read_text())
        return {}
    def wait(check, timeout=60):
        end = time.monotonic() + timeout
        while time.monotonic() < end:
            s = state()
            if check(s): return s
            if process.poll() is not None: raise AssertionError('app exited: ' + stderr.read_text())
            time.sleep(.02)
        raise AssertionError('condition timeout: ' + json.dumps(state())[:400])
    def key(name):
        code = x.XKeysymToKeycode(display, x.XStringToKeysym(name.encode())); assert code
        for typ, mask in [(2, 1), (3, 2)]:
            event = Event(); event.key = Key(typ, 0, 1, display, window, root, 0, 0, 1, 1, 1, 1, 0, code, 1)
            assert x.XSendEvent(display, window, 0, mask, C.byref(event)); x.XFlush(display); time.sleep(.08)
    def shot(name):
        time.sleep(.12)
        r = U(); xx = I(); yy = I(); w = C.c_uint(); h = C.c_uint(); border = C.c_uint(); depth = C.c_uint()
        assert x.XGetGeometry(display, window, C.byref(r), C.byref(xx), C.byref(yy), C.byref(w), C.byref(h), C.byref(border), C.byref(depth))
        image = x.XGetImage(display, window, 0, 0, w, h, U(-1), 2)
        assert image, f'XGetImage failed w={w.value} h={h.value} errors={xerrors}'
        meta = C.cast(image, C.POINTER(XImage)).contents
        assert meta.bits_per_pixel == 32, f'bits={meta.bits_per_pixel}'
        data = C.string_at(meta.data, meta.bytes_per_line * h.value)
        out = args.record.with_name(args.record.stem + '-' + name + '.png'); assert not out.exists()
        Image.frombytes('RGB', (w.value, h.value), data, 'raw', 'BGRX', meta.bytes_per_line, 1).save(out)
        x.XDestroyImage(image)
        shots.append(dict(name=name, path=out.name, size=[w.value, h.value], sha256=hashlib.sha256(out.read_bytes()).hexdigest()))
    def close_window():
        event = Event(); event.client = Client(33, 0, 1, display, window, x.XInternAtom(display, b'WM_PROTOCOLS', 0), 32, (C.c_long * 5)(x.XInternAtom(display, b'WM_DELETE_WINDOW', 0), 0, 0, 0, 0))
        x.XSendEvent(display, window, 0, 0, C.byref(event)); x.XFlush(display)
    def step(name, check, timeout=60):
        s = wait(check, timeout); steps.append(dict(name=name, state=s)); return s
    def campaign(s): return s.get('campaign', {})
    try:
        with stderr.open('a') as err:
            process = subprocess.Popen([str(binary), '--root', str(ROOT), '--font', str(args.font.resolve()),
                '--save', str(save), '--observe', str(statepath), '--load'], stderr=err, stdout=subprocess.DEVNULL)
        process_ids.append(process.pid)
        end = time.monotonic() + 20
        while window is None and time.monotonic() < end:
            window = next((w for w in windows() if b'One-Nil | saved club prototype' in title(w)), None)
            time.sleep(.05)
        assert window, 'native window missing'
        end = time.monotonic() + 20
        while time.monotonic() < end:
            attributes = Attributes()
            if x.XGetWindowAttributes(display, window, C.byref(attributes)) and attributes.map_state == 2:
                break
            if process.poll() is not None:
                raise AssertionError('app exited before visible: ' + stderr.read_text())
            time.sleep(.05)
        else:
            raise AssertionError('native window did not become viewable')
        x.XSetInputFocus(display, window, 1, 0); x.XFlush(display)
        # Watch on is the default configuration switch.
        step('league-main', lambda s: s.get('screen') == 'Main' and campaign(s).get('week_index') == 54 and s.get('watch_match') is True)
        shot('league-main')
        key('Up'); key('Up'); key('Return')
        step('configuration', lambda s: s.get('screen') == 'Configuration' and s.get('watch_match') is True)
        shot('configuration-watch-on')
        key('Escape')
        step('main-after-configuration', lambda s: s.get('screen') == 'Main')
        key('Down'); key('Down'); key('Return')
        step('preparation', lambda s: s.get('screen') == 'Preparation')
        shot('preparation')
        # PLAY GAME with Watch on: the live watched route prepares the session.
        key('Return')
        step('preparing', lambda s: s.get('screen') == 'Preparing' and s.get('live_worker') is True and s.get('resuming') is False)
        # The owned interval arrives; the pitch shows the watched first half.
        step('interval-kickoff', lambda s: s.get('screen') == 'Pitch' and s.get('score') == [0, 0] and s.get('clock') == 0 and s.get('players') == 22 and s.get('match_clubs') == ['Blackburn R', 'Newcastle Utd'])
        shot('interval-kickoff')
        # Slow the playback so the full-time whistle leaves a wide margin for
        # the history walk: one frame per tick.
        for _ in range(22):
            key('Left')
        step('half-time', lambda s: s.get('screen') == 'HalfTime' and s.get('score') == [0, 0] and campaign(s).get('league_played') is None, timeout=300)
        shot('half-time')
        # The league bench: the squad view opens read-only and the exchange
        # refuses — the original made no substitution in this match.
        key('Return')
        step('bench', lambda s: s.get('screen') == 'Bench')
        key('space')
        step('match-squad', lambda s: s.get('screen') == 'MatchSquad' and s.get('squad_open') is True)
        shot('match-squad')
        # Pick the first-team slot and offer the bench slot: the exchange is
        # refused before any engine contact — the original made no substitution.
        key('Return')
        for _ in range(10): key('Down')
        key('Return')
        step('exchange-refused', lambda s: s.get('screen') == 'MatchSquad' and 'no replacement' in s.get('message', '') and campaign(s).get('league_played') is None)
        shot('exchange-refused')
        key('Escape'); key('Escape')
        step('bench-after-refusal', lambda s: s.get('screen') == 'Bench' and s.get('squad_open') is False)
        # Continue: the second half plays to the witnessed full time.
        key('Return')
        step('resuming', lambda s: s.get('screen') == 'Preparing' and s.get('resuming') is True)
        step('second-half', lambda s: s.get('screen') == 'Pitch' and s.get('phase') == 'SecondHalf', timeout=120)
        # Open the history as soon as the referee ends the match: the whistle
        # is reached, the last event-less frames are still playing.
        step('full-whistle', lambda s: s.get('screen') == 'Pitch' and any('The referee ends the match.' == action.get('text') for action in s.get('recent_actions') or []), timeout=300)
        key('space')
        # Opening the match history scrolls to the newest action; walk every
        # page with the line keys so the record carries the whole reached
        # action list (PageUp/PageDown do not reach the controller here).
        step('history-open', lambda s: s.get('screen') == 'History', timeout=10)
        top = steps[-1]['state']['history_top']
        while True:
            steps.append(dict(name=f'history-page-{top}', state=state()))
            if top == 0: break
            target = max(0, top - PAGE_LINES)
            for _ in range(top - target): key('Up')
            top = wait(lambda s: s.get('screen') == 'History' and s.get('history_top') == target, timeout=30)['history_top']
        # The remaining frames play after the walk; full time is the witnessed 2-1.
        key('Escape')
        step('full-time', lambda s: s.get('screen') == 'FullTime' and s.get('score') == [1, 2] and campaign(s).get('league_played') is None, timeout=120)
        shot('full-time')
        # Full time commits the watched result through T121 exactly once.
        key('Return')
        step('cash-flow', lambda s: s.get('screen') == 'CashFlow' and campaign(s).get('cash') == 1_691_393, timeout=120)
        shot('cash-flow')
        assert campaign(steps[-1]['state'])['league_played']['score'] == [1, 2]
        key('space')
        step('transfer-news', lambda s: s.get('screen') == 'TransferNews')
        shot('transfer-news')
        key('space')
        step('management-after-week', lambda s: s.get('screen') == 'Main' and campaign(s).get('cash') == 1_691_393 and campaign(s)['league_played']['score'] == [1, 2] and campaign(s)['next_fixture']['opponent_name'] == 'Chelsea')
        shot('management-after-week')
        # The watched tables and results are the T121 model projection.
        for _ in range(6): key('Down')
        key('Return')
        step('watched-tables', lambda s: s.get('screen') == 'LeagueTables' and s.get('league_division') == 0)
        played = steps[-1]['state'].get('league_played')
        assert played and any(row['club'] == 'Newcastle Utd' and row['row']['goals_against'] == 31 for row in played['rows'])
        shot('watched-tables')
        key('Escape'); key('Down'); key('Return')
        step('watched-results', lambda s: s.get('screen') == 'LeagueResults')
        shot('watched-results')
        key('Escape')
        close_window()
        process.wait(timeout=10)
        status = 'passed' if not stderr.read_text() else 'stderr'
    except Exception as error:
        status = 'failed'; error_text = repr(error)
        try: close_window()
        except Exception: pass
        if process: process.kill()
    record = dict(schema='watched-league-window-check/1', runtime=dict(cargo_lock_sha256=hashlib.sha256((ROOT/'desktop/faithful/Cargo.lock').read_bytes()).hexdigest()), producer=subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip(),
        binary_sha256=hashlib.sha256(binary.read_bytes()).hexdigest(), font_sha256=hashlib.sha256(args.font.read_bytes()).hexdigest(),
        save_sha256=SAVE_SHA, display=os.environ.get('DISPLAY'), elapsed_seconds=round(time.monotonic(), 3),
        steps=steps, screenshots=shots, process_ids=process_ids, status=status,
        error=error_text if status == 'failed' else None, stderr=stderr.read_text()[:4000])
    args.record.parent.mkdir(parents=True, exist_ok=True)
    args.record.write_text(json.dumps(record, indent=1) + '\n')
    print(status, len(steps), 'steps', len(shots), 'screenshots')
    if status != 'passed': raise SystemExit(1)
