//! The builds for Windows in a Linux work container (docs/platforms/vm-windows.md, "Builds on
//! Linux"). `cargo-xwin` gives cargo the C runtime and the SDK of Microsoft, `clang-cl`
//! compiles the C code, and `lld-link` links. The Windows VM only runs what the container
//! built.
//!
//! A path of the container is the same path on `C:` in the Windows VM ([`vm_path`]): the
//! paths that a test binary takes at compile time (`CARGO_MANIFEST_DIR`, `CARGO_BIN_EXE_*`)
//! then hold in the VM.

use crate::linux::bash_line;

/// The target of the Windows builds.
pub const TARGET: &str = "x86_64-pc-windows-msvc";

/// The target folder of the Windows builds in the container. It is apart from `target` of
/// the tree, so a Linux build and a Windows build of one container do not wait for the lock
/// of one folder. Its path must not start with an option of `clang-cl`: the `cc` crate runs
/// `clang-cl -E <OUT_DIR>/…` without `--`, and `clang-cl` reads `/work/…` as the option `/w`
/// and `/opt/…` as an option too ("Compiler family detection failed").
pub const TARGET_DIR: &str = "/var/target-windows";

/// The target folder of the programs with the C runtime inside (`+crt-static`): the helper
/// of the session and the packager. They run in a VM without the Visual C++ runtime.
pub const STATIC_TARGET_DIR: &str = "/var/target-windows-static";

/// The downloads of the package step, kept between the builds of the container.
pub const CACHE: &str = "/var/cache/readwyn-windows";

/// The packages that the Windows builds leave out of the workspace, because no part of them
/// runs on Windows. `docs/platforms/windows.md`, "Builds", names the same list.
/// - `ryn-site`: the tools of the website (`tools/site-tools`) run only on the Mac and on
///   Linux, and their dependency `woofwoof` gives the C++ compiler the GCC flag `-include
///   cstdint`, which `clang-cl` takes for a second source file ("cannot specify '-Fo…' when
///   compiling multiple source files").
/// - `ryn-journeys`: the journeys run on Linux and macOS only (`run_options` of
///   `tools/journeys/src/host.rs` takes `linux` and `macos`), and the guest runs in the
///   Linux desktop VM or the macOS VM. The planted faults use Unix only (`mount`, signals).
/// - `ryn-repair`: the repair run runs only on the T3 server (`.claude/skills/repair/SKILL.md`),
///   and it stops its children with the signals of Unix (`ryn_land::signals`).
pub const NOT_FOR_WINDOWS: [&str; 3] = ["ryn-site", "ryn-journeys", "ryn-repair"];

/// `--workspace` without [`NOT_FOR_WINDOWS`], then `extra`.
pub fn workspace_args(extra: &[&str]) -> Vec<String> {
    let mut out = vec!["--workspace".to_owned()];
    for name in NOT_FOR_WINDOWS {
        out.extend(["--exclude".to_owned(), name.to_owned()]);
    }
    out.extend(extra.iter().map(|s| s.to_string()));
    out
}

/// The pinned version of `cargo-xwin` and the SHA-256 of its release archive for Linux.
const CARGO_XWIN_VERSION: &str = "0.24.2";
const CARGO_XWIN_SHA256: &str = "b17075336a26dbbb11e6ad02c91b198da175f2fab7e252ca60cce532ab61337d";

/// The cargo subcommands that take `--target`.
const TARGETED: [&str; 9] = [
    "build", "check", "clippy", "test", "bench", "doc", "rustc", "run", "fix",
];

/// The path of `path` of the container in the Windows VM: `/var/x/y` is `C:\var\x\y`.
pub fn vm_path(path: &str) -> String {
    format!(r"C:{}", path.replace('/', "\\"))
}

/// The bash script that installs what the Windows builds need in the container, once: the
/// LLVM tools under the names that `cargo-xwin` calls, `clang-cl`, the target of Rust, and
/// `cargo-xwin` itself, pinned by SHA-256. A second run installs nothing again.
pub fn setup_script() -> String {
    format!(
        r#"set -euo pipefail
export DEBIAN_FRONTEND=noninteractive
if [[ ! -x /usr/lib/llvm-18/bin/llvm-rc ]] || ! command -v lld-link >/dev/null || ! command -v unzip >/dev/null; then
    apt-get update -q
    apt-get install -y -q --no-install-recommends llvm-18 lld clang unzip
fi
for tool in llvm-ar llvm-lib llvm-rc llvm-dlltool llvm-mt llvm-ranlib llvm-objdump llvm-readobj; do
    ln -sf /usr/lib/llvm-18/bin/$tool /usr/local/bin/$tool
done
ln -sf "$(command -v clang)" /usr/local/bin/clang-cl
rustup target list --installed | grep -qx {TARGET} || rustup target add {TARGET}
if [[ "$(cargo-xwin --version 2>/dev/null || true)" != "cargo-xwin {CARGO_XWIN_VERSION}" ]]; then
    archive=$(mktemp)
    curl -fsSL -o "$archive" https://github.com/rust-cross/cargo-xwin/releases/download/v{CARGO_XWIN_VERSION}/cargo-xwin-v{CARGO_XWIN_VERSION}.x86_64-unknown-linux-musl.tar.gz
    echo "{CARGO_XWIN_SHA256}  $archive" | sha256sum -c --quiet
    tar -xzf "$archive" -C /usr/local/bin cargo-xwin
    rm -f "$archive"
fi
mkdir -p {TARGET_DIR} {STATIC_TARGET_DIR} {CACHE}"#
    )
}

/// The bash lines that give the commands after them the environment of a Windows build:
/// the variables of `cargo xwin env` (the compilers, the linker, and the folders of the C
/// runtime and the SDK), `CL` for a `clang-cl` that a program calls itself (`espeak-build`),
/// and the target folder. `static_crt` puts the C runtime into each program. The static C
/// runtime of `cargo-xwin` comes without its `.pdb`, so `lld-link` would warn LNK4099 ("Cannot
/// use debug info for 'libcmt.lib(…)'") for each of its objects: the static builds ignore
/// that warning.
///
/// `XWIN_ACCEPT_LICENSE` accepts the licence of the C runtime and the SDK of Microsoft,
/// which `cargo-xwin` downloads once into `~/.cache/cargo-xwin`.
pub fn env_script(static_crt: bool) -> String {
    let (dir, flags) = if static_crt {
        (
            STATIC_TARGET_DIR,
            "\nexport CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS=\"$CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS -C target-feature=+crt-static -C link-arg=/ignore:4099\"",
        )
    } else {
        (TARGET_DIR, "")
    };
    format!(
        r#"export XWIN_ACCEPT_LICENSE=1 CARGO_TERM_COLOR=never CARGO_TARGET_DIR={dir}
xwin_env=$(cargo xwin env --target {TARGET})
eval "$xwin_env"
export CL="$CL_FLAGS"{flags}"#
    )
}

/// The cargo arguments of `cargo SUB ARGS` for Windows: `--target` after a subcommand that
/// builds, unless ARGS name a target.
pub fn cargo_args(sub: &str, args: &[String]) -> Vec<String> {
    let mut out = vec![sub.to_owned()];
    if TARGETED.contains(&sub)
        && !args
            .iter()
            .any(|a| a == "--target" || a.starts_with("--target="))
    {
        out.extend(["--target".to_owned(), TARGET.to_owned()]);
    }
    out.extend(args.iter().cloned());
    out
}

/// The bash command of a job that runs `cargo SUB ARGS` for Windows in the tree.
pub fn cargo_command(sub: &str, args: &[String], static_crt: bool) -> String {
    format!(
        "cd {tree} && {env}\n{cargo}",
        tree = crate::linux::TREE,
        env = env_script(static_crt),
        cargo = bash_line("cargo", &cargo_args(sub, args)),
    )
}

/// One program of a test build: its path in the container, the folder of its package,
/// whether it is a test binary (or a program of the package, which a test can start), and
/// the name of its cargo target (`window` for `crates/ryn-ui/tests/window.rs`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Artifact {
    pub executable: String,
    pub package_dir: String,
    pub test: bool,
    pub target: String,
}

/// The `jq` filter that lists the programs of the JSON messages of cargo: the path, the
/// folder of the package, `test` or `bin`, and the name of the target, separated by tabs.
pub const ARTIFACTS_JQ: &str = r#"select(.reason == "compiler-artifact" and .executable != null) | [.executable, (.manifest_path | sub("/Cargo.toml$"; "")), (if .profile.test then "test" else "bin" end), .target.name] | @tsv"#;

/// The artifacts of the lines of [`ARTIFACTS_JQ`], each program once.
pub fn parse_artifacts(text: &str) -> Vec<Artifact> {
    let mut out: Vec<Artifact> = Vec::new();
    for line in text.lines() {
        let mut fields = line.split('\t');
        let (Some(executable), Some(package_dir), Some(kind)) =
            (fields.next(), fields.next(), fields.next())
        else {
            continue;
        };
        if out.iter().any(|a| a.executable == executable) {
            continue;
        }
        out.push(Artifact {
            executable: executable.to_owned(),
            package_dir: package_dir.to_owned(),
            test: kind == "test",
            target: fields.next().unwrap_or_default().to_owned(),
        });
    }
    out
}

/// The bash command of a job that builds the test binaries of `cargo test ARGS` without
/// running them, and writes their list to `list` ([`ARTIFACTS_JQ`]). The diagnostics go to
/// the output of the job; the JSON messages go to `list.json`.
pub fn test_build_command(args: &[String], list: &str) -> String {
    let mut all: Vec<String> = args.to_vec();
    all.extend([
        "--no-run".to_owned(),
        "--message-format=json-render-diagnostics".to_owned(),
    ]);
    format!(
        "{build} > {list}.json\nstatus=$?\njq -r {filter} < {list}.json > {list}\nexit $status",
        build = cargo_command("test", &all, false),
        filter = bash_line("", &[ARTIFACTS_JQ.to_owned()]).trim_start(),
    )
}

#[cfg(test)]
#[path = "xwin_tests.rs"]
mod tests;
