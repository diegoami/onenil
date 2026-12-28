#!/bin/sh
# [designed: T281] Build and pack the software desktop for the supported Linux host.
set -eu

if [ "$#" -ne 1 ]; then
    printf 'Usage: %s OUTPUT.tar.gz\n' "$0" >&2
    exit 2
fi

if [ "$(uname -s):$(uname -m)" != Linux:x86_64 ]; then
    printf 'Build the Linux x86-64 playtest on a Linux x86-64 host.\n' >&2
    exit 2
fi

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd -P)
desktop="$root/desktop/faithful"
target=x86_64-unknown-linux-gnu
target_dir=${CARGO_TARGET_DIR:-"$desktop/target"}
output=$(realpath -m -- "$1")

cargo build --manifest-path "$desktop/Cargo.toml" --locked --release \
    --features software --bin onenil-desktop --target "$target" --target-dir "$target_dir"

mkdir -p -- "$(dirname -- "$output")"
staging=$(mktemp -d -- "$(dirname -- "$output")/.onenil-playtest.XXXXXXXX")
trap 'rm -r -- "$staging"' EXIT

name=onenil-linux-x86_64
game="$staging/$name"
install -d -m 755 "$game" "$game/bin" "$game/share" "$game/demo" \
    "$game/engine/tests/fixtures/prepared_match"
install -m 755 "$desktop/playtest/onenil" "$game/onenil"
install -m 755 "$target_dir/$target/release/onenil-desktop" "$game/bin/onenil-desktop"
install -m 644 "$desktop/playtest/README.md" "$game/README.md"
install -m 644 "$root/docs/desktop-fidelity/mockups/FONT-LICENSE.TXT" "$game/share/"
python3 "$desktop/fetch_font.py" --path "$game/share/PxPlus_IBM_VGA_8x16.ttf"
chmod 644 "$game/share/PxPlus_IBM_VGA_8x16.ttf"
install -m 644 "$root/demo/metadata.json" "$game/demo/"
install -m 644 "$root/engine/tests/fixtures/prepared_match/admission.json" \
    "$game/engine/tests/fixtures/prepared_match/"

tar -C "$staging" -czf "$staging/archive.tar.gz" "$name"
mv -T -- "$staging/archive.tar.gz" "$output"
printf 'Wrote %s\n' "$output"
