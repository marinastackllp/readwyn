set -euo pipefail
export DEBIAN_FRONTEND=noninteractive

cloud-init status --wait >/dev/null 2>&1 || true

# Java runs epubcheck in the conversion tests. 7-Zip makes the CB7 files of the tests of
# `ryn-formats`.
need=()
for package in build-essential clang lld cmake nasm pkg-config git curl jq rsync zstd \
    locales ca-certificates libasound2-dev libdbus-1-dev libfontconfig-dev \
    libfreetype-dev libssl-dev libvulkan-dev libwayland-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxcb1-dev libxkbcommon-dev libxkbcommon-x11-dev libzstd-dev default-jre-headless \
    7zip; do
    dpkg -s "$package" >/dev/null 2>&1 || need+=("$package")
done
if ((${#need[@]})); then
    apt-get update -qq
    apt-get install -y -qq "${need[@]}" >/dev/null
fi
command -v 7zz >/dev/null || ln -sf "$(command -v 7z)" /usr/local/bin/7zz

if [[ ! -x /root/.cargo/bin/rustup ]]; then
    curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain none >/dev/null
fi
/root/.cargo/bin/rustup toolchain list | grep -q "^__TOOLCHAIN__-" ||
    /root/.cargo/bin/rustup toolchain install __TOOLCHAIN__ --profile minimal -c rustfmt -c clippy >/dev/null
/root/.cargo/bin/rustup default __TOOLCHAIN__ >/dev/null
mkdir -p /src
echo "setup of the build container: done"
