# The setup of the build container (docs/platforms/vm-linux.md, "The VM on the build server"). The
# driver runs it as root with bash. Each part checks its result first, so a second run
# continues. __TOOLCHAIN__ is the version of Rust of this Mac.
set -euo pipefail
export DEBIAN_FRONTEND=noninteractive

cloud-init status --wait >/dev/null 2>&1 || true

# The compilers and the libraries of Linux that the desktop app links against, and Java
# for epubcheck of the conversion tests. 7-Zip makes the CB7 files of the tests of
# ryn-formats (docs/build-and-test.md, "Checks that ran nothing"). The tests of
# espeak-ng take the build of the pinned version that the driver makes after this script
# (docs/platforms/vm-linux.md, "The tools of the work container").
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
# Ubuntu names the program of 7-Zip `7z`. The tests call `7zz`.
command -v 7zz >/dev/null || ln -sf "$(command -v 7z)" /usr/local/bin/7zz

# Rust of the same version as this Mac, so that the lints of the two systems are the
# same, with rustfmt and clippy.
if [[ ! -x /root/.cargo/bin/rustup ]]; then
    curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain none >/dev/null
fi
/root/.cargo/bin/rustup toolchain list | grep -q "^__TOOLCHAIN__-" ||
    /root/.cargo/bin/rustup toolchain install __TOOLCHAIN__ --profile minimal -c rustfmt -c clippy >/dev/null
/root/.cargo/bin/rustup default __TOOLCHAIN__ >/dev/null
mkdir -p /src
echo "setup of the build container: done"
