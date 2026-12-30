#!/usr/bin/env python3
"""[designed: T293] Install, play, save, reload and uninstall on a Windows desktop."""

import argparse
from contextlib import contextmanager
import ctypes as C
from ctypes import wintypes as W
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time


class WindowInput:
    def __init__(self):
        self.api = C.WinDLL('user32', use_last_error=True)
        self.visit = C.WINFUNCTYPE(W.BOOL, W.HWND, W.LPARAM)
        self.api.EnumWindows.argtypes = [self.visit, W.LPARAM]
        self.api.IsWindowVisible.argtypes = [W.HWND]
        self.api.GetWindowThreadProcessId.argtypes = [W.HWND, C.POINTER(W.DWORD)]
        self.api.PostMessageW.argtypes = [W.HWND, W.UINT, W.WPARAM, W.LPARAM]
        self.api.MapVirtualKeyW.argtypes = [W.UINT, W.UINT]

    def find(self, process):
        hits = []

        @self.visit
        def window(handle, _):
            owner = W.DWORD()
            self.api.GetWindowThreadProcessId(handle, C.byref(owner))
            if owner.value == process.pid and self.api.IsWindowVisible(handle):
                hits.append(handle)
            return True

        self.api.EnumWindows(window, 0)
        assert len(hits) == 1, f'Expected one game window, found {len(hits)}'
        return hits[0]

    def press(self, handle, key, repeat=1, *, closing=False):
        scan = self.api.MapVirtualKeyW(key, 0)
        assert scan, f'Unmapped Windows virtual key {key}'
        flags = 1 | (scan << 16)
        if 0x25 <= key <= 0x28:
            flags |= 1 << 24  # The arrow keys are extended, unlike their keypad equivalents.
        # A key that exits the app may destroy the receiving window before key-up.
        events = ((0x100, flags),) if closing else ((0x100, flags), (0x101, flags | (3 << 30)))
        for _ in range(repeat):
            for message, data in events:
                if not self.api.PostMessageW(handle, message, key, data):
                    raise C.WinError(C.get_last_error())
                time.sleep(0.06)


class Observation:
    """Share deletion so read-only observation cannot block the game's atomic rename."""

    def __init__(self, path):
        self.path = path
        self.api = C.WinDLL('kernel32', use_last_error=True)
        self.api.CreateFileW.argtypes = [W.LPCWSTR, W.DWORD, W.DWORD, W.LPVOID, W.DWORD, W.DWORD, W.HANDLE]
        self.api.CreateFileW.restype = W.HANDLE

    def read(self):
        import msvcrt

        # GENERIC_READ, share reading/writing/deletion, OPEN_EXISTING, normal file.
        handle = self.api.CreateFileW(str(self.path), 0x80000000, 7, None, 3, 0x80, None)
        if handle == C.c_void_p(-1).value:
            raise C.WinError(C.get_last_error())
        with os.fdopen(msvcrt.open_osfhandle(handle, os.O_RDONLY | os.O_BINARY), 'rb') as stream:
            return json.load(stream)

    def wait(self, game, screen, *, saved=False, timeout=30):
        end = time.monotonic() + timeout
        last = {}
        while time.monotonic() < end:
            if game.poll() is not None:
                details = self.path.with_suffix('.log').read_text(errors='replace').strip()
                raise RuntimeError(f'Game exited with {game.returncode} before {screen}: {details}')
            try:
                last = self.read()
            except (OSError, ValueError):
                pass
            if last.get('screen') == screen and (not saved or 'saved' in last.get('message', '')):
                return last
            time.sleep(0.05)
        raise RuntimeError(f'Waiting for {screen}, saw {last.get("screen")} {last.get("message")}')


@contextmanager
def launch(exe, work, observer, env):
    observer.path.unlink(missing_ok=True)
    with observer.path.with_suffix('.log').open('wb') as log:
        game = subprocess.Popen([exe, '--observe', observer.path], cwd=work, env=env,
                                stdout=log, stderr=subprocess.STDOUT)
        try:
            yield game
        finally:
            if game.poll() is None:
                game.kill()
            game.wait(timeout=15)


def play_and_reload(exe, work, data_home):
    env = dict(os.environ, LOCALAPPDATA=str(data_home))
    env.pop('ONENIL_EXPANDED_SUBSTITUTIONS', None)
    save = data_home / 'One-Nil' / 'SAVE1.json'
    keys = WindowInput()
    observer = Observation(work / 'window.json')

    def quit_game(game, window):
        keys.press(window, 0x79)  # F10
        observer.wait(game, 'Quit')
        keys.press(window, ord('Y'))
        observer.wait(game, 'QuitSave')
        keys.press(window, ord('N'), closing=True)
        assert game.wait(timeout=15) == 0

    with launch(exe, work, observer, env) as game:
        assert observer.wait(game, 'Startup')['substitution_rules'] == 'Expanded'
        window = keys.find(game)
        keys.press(window, ord('Y'))
        main = observer.wait(game, 'Main')
        assert Path(main['save_path']) == save
        assert main['campaign']['next_fixture']['opponent'] == 17

        enter = 0x0D
        keys.press(window, enter)
        observer.wait(game, 'Preparation')
        keys.press(window, enter)
        observer.wait(game, 'Pitch', timeout=180)
        keys.press(window, 0x27, repeat=24)
        observer.wait(game, 'HalfTime', timeout=180)
        keys.press(window, enter)
        observer.wait(game, 'Bench')
        keys.press(window, enter)
        observer.wait(game, 'Pitch', timeout=180)
        observer.wait(game, 'FullTime', timeout=180)
        keys.press(window, enter)
        observer.wait(game, 'CashFlow')
        keys.press(window, 0x20)
        observer.wait(game, 'TransferNews')
        keys.press(window, 0x20)
        advanced = observer.wait(game, 'Main')['campaign']
        assert advanced['week_index'] == 1
        assert advanced['next_fixture']['opponent_name'] == 'Sevilla'
        keys.press(window, 0x76)  # F7
        observer.wait(game, 'Main', saved=True)
        saved = save.read_bytes()
        assert json.loads(saved) == advanced
        quit_game(game, window)

    original_env = dict(env, ONENIL_EXPANDED_SUBSTITUTIONS='0')
    with launch(exe, work, observer, original_env) as game:
        assert observer.wait(game, 'Startup')['substitution_rules'] == 'Original'
        window = keys.find(game)
        keys.press(window, ord('Y'))
        assert observer.wait(game, 'Main')['campaign'] == advanced
        assert save.read_bytes() == saved
        keys.press(window, 0x76)
        observer.wait(game, 'Main', saved=True)
        assert save.read_bytes() == saved
        quit_game(game, window)
    return save, saved


def check(installer, work):
    installation = work / 'Install with spaces' / 'One-Nil'
    data_home = work / 'Player data'
    shortcut = Path(os.environ['APPDATA']) / 'Microsoft/Windows/Start Menu/Programs/One-Nil.lnk'
    # NSIS requires the /D switch last with its path unquoted, even for spaces.
    command = subprocess.list2cmdline([str(installer), '/S']) + f' /D={installation}'
    subprocess.run(command, executable=installer, check=True, timeout=90)
    exe = installation / 'onenil-desktop.exe'
    uninstall = installation / 'uninstall.exe'
    try:
        assert shortcut.is_file(), 'Start menu shortcut is missing'
        assert {file.relative_to(installation).as_posix() for file in installation.rglob('*') if file.is_file()} == {
            'onenil-desktop.exe', 'uninstall.exe', 'README.md', 'demo/metadata.json',
            'share/FONT-LICENSE.TXT', 'share/PxPlus_IBM_VGA_8x16.ttf',
            'engine/tests/fixtures/prepared_match/admission.json',
        }
        save, original = play_and_reload(exe, work, data_home)
    finally:
        if uninstall.is_file():
            subprocess.run([uninstall, '/S'], check=True, timeout=60)
    end = time.monotonic() + 30
    while (exe.exists() or shortcut.exists()) and time.monotonic() < end:
        time.sleep(0.1)
    assert not exe.exists() and not shortcut.exists(), 'Uninstall left the game or its shortcut'
    assert save.read_bytes() == original
    print('PASS Windows install, Start menu shortcut, PSG through Sevilla, save, reload and uninstall')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('installer', type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix='onenil windows ') as directory:
        check(args.installer.resolve(strict=True), Path(directory))
