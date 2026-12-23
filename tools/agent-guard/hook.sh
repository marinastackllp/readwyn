#!/usr/bin/env bash
# Its own target folder keeps it out of the lock of a build that runs.
set -uo pipefail
REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
exec cargo run --quiet --release --manifest-path "$REPO/Cargo.toml" \
    --target-dir "$REPO/target/agent-guard" -p ryn-agent-guard
