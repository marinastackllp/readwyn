#!/bin/bash
# The setup of the Linux check container readwyn-linux-check (docs/platforms/vm-windows.md, "The
# Linux check container"). `ryn-windows linux setup` pushes this file into the container
# and runs it as root. A second run installs nothing again.
#
# The driver writes the version of Rust of the Mac below, so the lints of the two systems
# are the same.
set -euo pipefail
toolchain="__TOOLCHAIN__"
export DEBIAN_FRONTEND=noninteractive

# The build tools, and the libraries of the Linux desktop that the app links against: the
# packages of the sysroot of the cross builds (tools/linux-sysroot), as -dev packages.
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
