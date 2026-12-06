#!/usr/bin/env bash
# [designed: owner, 2026-12-06] The SessionStart hook of a cloud session (.claude/settings.json;
# docs/artifacts.md, "For a cloud session"). Locally it does nothing. In the cloud
# (CLAUDE_CODE_REMOTE=true) it restores the private cache from the Drive folder (the originals
# and archaeology's saves, which the tests that read the originals find in .cache when
# ONENIL_ORIGINALS is unset), only when missing. The cloud environment provides rclone (its setup
# script) and the RCLONE_CONFIG_ONENILDRIVE_* variables (the remote). It always exits 0, so a
# failure never stops the session from starting: read its messages.
set -u
[ "${CLAUDE_CODE_REMOTE:-}" = "true" ] || exit 0
cd "${CLAUDE_PROJECT_DIR:-$(dirname "$0")/..}" || exit 0
say() { echo "cloud-setup: $*"; }
if ! command -v rclone >/dev/null; then
    say "rclone is missing: the cloud environment's setup script installs it (docs/artifacts.md)"
    exit 0
fi
if [ -z "${RCLONE_CONFIG_ONENILDRIVE_TOKEN:-}" ]; then
    say "RCLONE_CONFIG_ONENILDRIVE_* are not set in the cloud environment (docs/artifacts.md)"
    exit 0
fi
if [ ! -f .cache/One-Nil96/1-0.EXE ] || [ ! -d .cache/saves ]; then
    python3 tools/artifacts.py pull || say "the pull from Drive failed"
fi
command -v cargo >/dev/null || say "cargo is missing: install Rust in the environment's setup script"
say ".cache holds $(find .cache -type f | wc -l) files"
exit 0
