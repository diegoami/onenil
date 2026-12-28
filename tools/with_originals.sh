#!/usr/bin/env bash
# [designed: T261] Every test of the four crates with the player's own originals, the tests CI skips included.
#
#   tools/with_originals.sh
#
# Builds the four crates in release (the desktop with --features raster), then runs their test programs side by side
# and the documentation tests after them. It ends with how many tests ran, were skipped and failed, and fails when any
# failed or was skipped. Its output is under .cache/with-originals/ (ONENIL_TEST_LOGS).
#
# Needed, with their defaults:
#   ONENIL_ORIGINALS      .cache                                 One-Nil96/ and saves/ (tools/artifacts.py pull)
#   ONENIL_RESEARCH       .cache/research                        a checkout of onenil-archaeology
#   ONENIL_DESKTOP_FONT   $ONENIL_ORIGINALS/T51-font/PxPlus_IBM_VGA_8x16.ttf
# The four #[ignore]d tests take a private save each from $ONENIL_ORIGINALS/oracle/T704 (on the owner's Drive).
# JOBS (the number of processors) is how many test programs run at once, RUST_TEST_THREADS (2) the threads of each,
# LIMIT (900) the seconds one program may take.
set -u
cd "$(dirname "$0")/.." || exit 2
root=$PWD
export ONENIL_ORIGINALS=${ONENIL_ORIGINALS:-$root/.cache}
export ONENIL_RESEARCH=${ONENIL_RESEARCH:-$root/.cache/research}
export ONENIL_DESKTOP_FONT=${ONENIL_DESKTOP_FONT:-$ONENIL_ORIGINALS/T51-font/PxPlus_IBM_VGA_8x16.ttf}
export ONENIL_EXE=${ONENIL_EXE:-$ONENIL_ORIGINALS/One-Nil96/1-0.EXE}
t704=$ONENIL_ORIGINALS/oracle/T704
for pair in ONENIL_STADIUM_OPENING_SAVE:run2/week-37.1-0 ONENIL_STADIUM_PURCHASE_SAVE:run2/week-09.1-0 \
    ONENIL_YOUTH_HIRE_SAVE:run2/week-08.1-0 ONENIL_YOUTH_TRIAL_SAVE:after-action-12.1-0; do
    name=${pair%%:*}
    [ -n "${!name:-}" ] || export "$name=$t704/${pair#*:}"
done
for need in "$ONENIL_EXE" "$ONENIL_DESKTOP_FONT" "$ONENIL_RESEARCH" "$ONENIL_STADIUM_OPENING_SAVE" \
    "$ONENIL_STADIUM_PURCHASE_SAVE" "$ONENIL_YOUTH_HIRE_SAVE" "$ONENIL_YOUTH_TRIAL_SAVE"; do
    [ -e "$need" ] || { echo "with_originals: missing $need" >&2; exit 2; }
done
export ONENIL_TEST_LOGS=${ONENIL_TEST_LOGS:-$root/.cache/with-originals}
mkdir -p "$ONENIL_TEST_LOGS" && rm -f "$ONENIL_TEST_LOGS"/*.log
exec python3 -B - <<'PY'
import json, os, re, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

logs = Path(os.environ['ONENIL_TEST_LOGS'])
jobs = int(os.environ.get('JOBS') or os.cpu_count())
limit = int(os.environ.get('LIMIT') or 900)
crates = {'engine': [], 'campaign': [], 'season': [], 'desktop/faithful': ['--features', 'raster']}
started = time.monotonic()
programs = []
for crate, features in crates.items():
    print(f'building {crate}', flush=True)
    build = subprocess.run(['cargo', 'test', '--release', '--locked', '--no-run', '--message-format=json', *features],
                           cwd=crate, stdout=subprocess.PIPE, text=True)
    if build.returncode:
        sys.exit(f'with_originals: {crate} does not build')
    for line in build.stdout.splitlines():
        message = json.loads(line)
        if message.get('reason') == 'compiler-artifact' and message['profile']['test'] and message.get('executable'):
            programs.append((crate, message['target']['name'], message['target']['kind'][0], message['executable']))
built = time.monotonic()


def run(label, command, crate):
    log = logs / f'{label}.log'
    env = dict(os.environ, CARGO_MANIFEST_DIR=str(Path(crate).resolve()))
    env.setdefault('RUST_TEST_THREADS', '2')
    begun = time.monotonic()
    with log.open('wb') as out:
        try:
            status = subprocess.run(command, cwd=crate, env=env, stdout=out, stderr=subprocess.STDOUT,
                                    timeout=limit).returncode
        except subprocess.TimeoutExpired:
            status = f'still running after {limit} s'
    text = log.read_text(errors='replace')
    totals = [0, 0, 0]
    for counts in re.findall(r'^test result: \S+ (\d+) passed; (\d+) failed; (\d+) ignored', text, re.M):
        totals = [a + int(b) for a, b in zip(totals, counts)]
    skips = re.findall(r'^skipped\b.*', text, re.M)
    failed = re.findall(r'^test (\S+) \.\.\. FAILED', text, re.M)
    return label, status, totals, skips, failed, time.monotonic() - begun


work = [(f'{crate.split("/")[0]}-{kind}-{name}', [path, '--include-ignored', '--show-output'], crate)
        for crate, name, kind, path in programs]
print(f'running {len(work)} test programs, {jobs} at once', flush=True)
with ThreadPoolExecutor(jobs) as pool:
    results = list(pool.map(lambda item: run(*item), work))
for crate, features in crates.items():
    if (Path(crate) / 'src/lib.rs').exists():
        results.append(run(f'{crate.split("/")[0]}-doc',
                           ['cargo', 'test', '--release', '--locked', '--doc', *features], crate))

ran = skipped = failed = 0
broken = []
for label, status, (passed, failures, ignored), skips, names, seconds in results:
    ran += passed + failures - len(skips)
    skipped += len(skips) + ignored
    failed += failures
    for name in names:
        print(f'FAILED {label}: {name}')
    for line in skips:
        print(f'SKIPPED {label}: {line}')
    if ignored:
        print(f'SKIPPED {label}: {ignored} ignored')
    if status != 0 and not failures:
        broken.append(label)
        print(f'BROKEN {label}: {status}')
print('slowest: ' + ', '.join(f'{r[0]} {r[5]:.0f}s' for r in sorted(results, key=lambda r: -r[5])[:5]))
print(f'{ran} ran, {skipped} skipped, {failed} failed, {len(broken)} programs broken; '
      f'build {built - started:.0f}s, tests {time.monotonic() - built:.0f}s; logs in {logs}')
sys.exit(1 if failed or skipped or broken else 0)
PY
