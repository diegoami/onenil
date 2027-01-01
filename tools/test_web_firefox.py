#!/usr/bin/env python3
"""[designed: T309] Play the exact Linux browser candidate using Firefox and GeckoDriver."""

import argparse
import json
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory
from urllib.request import urlopen

from selenium import webdriver
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from selenium.webdriver.firefox.options import Options
from selenium.webdriver.firefox.service import Service
from selenium.webdriver.support import expected_conditions as conditions
from selenium.webdriver.support.ui import Select, WebDriverWait

from package_web_preview import extract


def verify(driver, url, args, downloads):
    wait = WebDriverWait(driver, 90, poll_frequency=0.1)

    def shown(id):
        return wait.until(conditions.visibility_of_element_located((By.ID, id)))

    def click(id):
        wait.until(conditions.element_to_be_clickable((By.ID, id))).click()

    def choose(id, value):
        Select(shown(id)).select_by_value(str(value))

    def text(id, value):
        wait.until(conditions.text_to_be_present_in_element((By.ID, id), value))

    def files():
        shown('league-file').send_keys(str(args.originals / 'ENGL-95.DAT'))
        shown('exe-file').send_keys(str(args.originals / '1-0.EXE'))
        choose('rules', 'original')

    def open_game(path):
        driver.get(url)
        files()
        shown('save-file').send_keys(str(path))
        previous = state()['revision']
        click('open')
        wait.until(lambda _: state()['revision'] != previous)
        shown('career')

    def save():
        with urlopen(f'{url}/api/save', timeout=30) as response:
            return response.read()

    def state():
        with urlopen(f'{url}/api/state', timeout=30) as response:
            return json.load(response)

    def answer(value):
        locator = (By.CSS_SELECTOR, f'#interaction-actions button[data-choice="{value}"]')
        wait.until(conditions.element_to_be_clickable(locator)).click()

    driver.get(url)
    files()
    click('new-career')
    shown('setup')
    choose('setup-club', 130)
    Select(shown('setup-country')).select_by_visible_text('FRANCE')
    shown('setup-manager').send_keys('B Test')
    click('create')
    text('week-number', '0')
    assert save() == (args.new_reference / 'week-0.1-0').read_bytes()
    click('play')
    text('week-number', '1')
    assert save() == (args.new_reference / 'week-1.1-0').read_bytes()
    print('PASS: Firefox created and played a new career with exact native saves', flush=True)

    source = args.originals / 'SAVE1.1-0'
    open_game(source)
    click('watch')
    shown('pitch')
    frame = driver.execute_script('return document.querySelector("#pitch").toDataURL()')
    wait.until(lambda browser: browser.execute_script(
        'return document.querySelector("#pitch").toDataURL()') != frame)
    text('interaction-heading', 'Interval')
    assert save() == source.read_bytes()
    answer('team')
    text('interaction-rows', 'Remaining subs')
    for key in (Keys.ARROW_DOWN, Keys.ARROW_UP):
        revision = state()['revision']
        shown('interaction').send_keys(key)
        wait.until(lambda _: state()['revision'] != revision)
    shown('interaction').send_keys(Keys.ENTER)
    text('interaction-heading', 'Full time')
    answer('continue')
    text('week-number', '1')
    expected = args.watched_reference.read_bytes()
    assert save() == expected
    shown('career').find_element(By.CSS_SELECTOR, 'a[href="/api/save"]').click()
    exported = downloads / 'One-Nil-career.1-0'
    wait.until(lambda _: exported.exists() and exported.stat().st_size == len(expected))
    assert exported.read_bytes() == expected
    open_game(exported)
    text('week-number', '1')
    assert save() == expected
    print('PASS: Firefox watched match, halftime keyboard focus, download and reopen', flush=True)

    contract = args.quick_reference / 'week-4.1-0'
    open_game(contract)
    original = contract.read_bytes()
    club = original[144_577]
    at = 90_186 + 62 * (club - 1)
    player = 2596
    slot = next(i + 1 for i in range(20)
                if int.from_bytes(original[at + 2 * i:at + 2 * i + 2], 'little') == player)
    choose('tactical-player', slot)
    shown('personal-tactics').find_element(By.XPATH, './/button[.="Renew contract"]').click()
    text('interaction-heading', 'Squad contract')
    for _ in range(5):
        answer('enter')
    text('interaction-rows', 'CONTRACT ACCEPTED')
    answer('continue')
    answer('continue')
    wait.until(conditions.invisibility_of_element_located((By.ID, 'interaction')))
    expiry = 31_371 + 15 * player + 12
    assert save()[expiry] > original[expiry]
    before = save()
    shown('personal-tactics').find_element(By.XPATH, './/button[.="Release from squad"]').click()
    text('interaction-heading', 'Squad release')
    answer('yes')
    text('interaction-rows', 'It will cost you')
    answer('no')
    wait.until(conditions.invisibility_of_element_located((By.ID, 'interaction')))
    assert save() == before
    print('PASS: Firefox renewed a contract and declined a release pay-off', flush=True)

    # F240 permits a week-57 season file. Chromium separately creates and downloads
    # a real archive during rollover and reopens that download in a fresh host.
    files()
    shown('open-career').find_element(By.TAG_NAME, 'summary').click()
    shown('season-file').send_keys(str(args.quick_reference / 'week-57.1-0'))
    click('view-archive')
    shown('past-season')
    choose('archive-view', 'cups')
    choose('archive-cup', 4)
    assert len(shown('archive-cup-rows').find_elements(By.TAG_NAME, 'tr')) > 20
    choose('archive-view', 'squad')
    assert shown('archive-squad-rows').find_elements(By.TAG_NAME, 'tr')
    click('close-history')
    shown('career')
    assert save() == before
    print('PASS: Firefox past-season results and squads, with the live save preserved', flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--archive', required=True, type=Path)
    parser.add_argument('--originals', required=True, type=Path)
    parser.add_argument('--new-reference', required=True, type=Path)
    parser.add_argument('--quick-reference', required=True, type=Path)
    parser.add_argument('--watched-reference', required=True, type=Path)
    parser.add_argument('--firefox', required=True, type=Path)
    parser.add_argument('--geckodriver', required=True, type=Path)
    args = parser.parse_args()
    args.originals = args.originals.resolve()
    with TemporaryDirectory(prefix='verify-onenil-firefox-') as scratch:
        directory = Path(scratch)
        root, manifest = extract(args.archive.resolve(), directory)
        downloads = directory / 'downloads'
        downloads.mkdir()
        options = Options()
        options.binary_location = str(args.firefox.resolve(strict=True))
        options.add_argument('-headless')
        options.set_preference('browser.download.folderList', 2)
        options.set_preference('browser.download.dir', str(downloads))
        options.set_preference('browser.helperApps.neverAsk.saveToDisk', 'application/octet-stream')
        service = Service(str(args.geckodriver.resolve(strict=True)))
        with subprocess.Popen([root / 'start-web', '--port', '0'], cwd=directory,
                              stdout=subprocess.PIPE, text=True,
                              env=dict(os.environ, ONENIL_NEW_GAME_CLOCKS='12:29,10:00')) as host:
            try:
                url = host.stdout.readline().strip().split()[-1]
                with webdriver.Firefox(service=service, options=options) as driver:
                    print(f"Firefox {driver.capabilities['browserVersion']}, source {manifest['source_commit']}", flush=True)
                    verify(driver, url, args, downloads)
            finally:
                host.terminate()


if __name__ == '__main__':
    main()
