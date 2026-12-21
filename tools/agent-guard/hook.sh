#!/usr/bin/env bash
# The PreToolUse hook of .claude/settings.json: starts ryn-agent-guard with the call of the
# tool on stdin (tools/agent-guard/src/lib.rs). Its own target folder keeps it out of the
# lock of a build that runs. If the guard cannot start, the call passes.
set -uo pipefail
REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
exec cargo run --quiet --release --manifest-path "$REPO/Cargo.toml" \
    --target-dir "$REPO/target/agent-guard" -p ryn-agent-guard
