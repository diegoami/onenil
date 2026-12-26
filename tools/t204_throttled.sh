#!/bin/sh
# [designed: T204] A season run with only the window starved: the window is pinned to one core it shares with N busy
# loops; Xvfb and the runner keep the other cores. From the repo root:
#
#     tools/t204_throttled.sh CORE N BINARY RUNNER_ARGS... (without --binary)
core=$1 loops=$2 binary=$(realpath "$3")
shift 3
dir=$(mktemp -d)
printf '#!/bin/sh\nexec taskset -c %s "%s" "$@"\n' "$core" "$binary" > "$dir/window"
chmod +x "$dir/window"
pids=
i=0
while [ "$i" -lt "$loops" ]; do
    taskset -c "$core" sh -c 'while :; do :; done' &
    pids="$pids $!"
    i=$((i + 1))
done
trap 'kill $pids 2>/dev/null; rm -rf "$dir"' EXIT
others=$(seq 0 $(($(nproc) - 1)) | grep -vx "$core" | paste -sd,)
taskset -c "$others" xvfb-run -a -s '-screen 0 1280x900x24' python3 -B desktop/faithful/season_window_check.py --binary "$dir/window" "$@"
