#!/bin/bash
set -euo pipefail
toolchain="__TOOLCHAIN__"
export DEBIAN_FRONTEND=noninteractive

apt-get update -q
apt-get install -y -q --no-install-recommends \
    build-essential pkg-config cmake curl ca-certificates git jq \
    libasound2-dev libxkbcommon-dev libxkbcommon-x11-dev libxcb1-dev libxcb-xkb-dev \
    libfontconfig-dev libfreetype-dev libwayland-dev libvulkan-dev libdbus-1-dev \
    libssl-dev clang

if [[ ! -x /root/.cargo/bin/rustup ]]; then
    curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal \
        --default-toolchain "$toolchain" -c clippy -c rustfmt
else
    /root/.cargo/bin/rustup toolchain install "$toolchain" --profile minimal -c clippy -c rustfmt
    /root/.cargo/bin/rustup default "$toolchain"
fi
mkdir -p /work/readwyn
echo "setup: done"
