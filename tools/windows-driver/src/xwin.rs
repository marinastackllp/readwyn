//! A path of the container is the same path on `C:` in the Windows VM: the paths that a test binary
//! takes at compile time (`CARGO_MANIFEST_DIR`, `CARGO_BIN_EXE_*`) then hold in the VM.

use crate::linux::bash_line;

pub const TARGET: &str = "x86_64-pc-windows-msvc";

/// The path must not start with an option of `clang-cl`: the `cc` crate runs `clang-cl -E
/// <OUT_DIR>/…` without `--`, and `clang-cl` reads `/work/…` as the option `/w` and `/opt/…` as an
/// option too.
pub const TARGET_DIR: &str = "/var/target-windows";

/// The helper of the session and the packager run in a VM without the Visual C++ runtime.
pub const STATIC_TARGET_DIR: &str = "/var/target-windows-static";

pub const CACHE: &str = "/var/cache/readwyn-windows";

/// `ryn-site`: its dependency `woofwoof` gives the C++ compiler the GCC flag `-include cstdint`,
/// which `clang-cl` takes for a second source file.
/// `ryn-journeys` and `ryn-repair` use Unix only (`mount`, signals).
pub const NOT_FOR_WINDOWS: [&str; 3] = ["ryn-site", "ryn-journeys", "ryn-repair"];

pub fn workspace_args(extra: &[&str]) -> Vec<String> {
    let mut out = vec!["--workspace".to_owned()];
    for name in NOT_FOR_WINDOWS {
        out.extend(["--exclude".to_owned(), name.to_owned()]);
    }
    out.extend(extra.iter().map(|s| s.to_string()));
    out
}

const CARGO_XWIN_VERSION: &str = "0.24.2";
const CARGO_XWIN_SHA256: &str = "b17075336a26dbbb11e6ad02c91b198da175f2fab7e252ca60cce532ab61337d";

const TARGETED: [&str; 15] = [
    "build", "b", "check", "c", "clippy", "test", "t", "bench", "doc", "d", "rustc", "rustdoc",
    "run", "r", "fix",
];

const NEXTEST_TARGETED: [&str; 4] = ["run", "r", "list", "archive"];

pub fn vm_path(path: &str) -> String {
    format!(r"C:{}", path.replace('/', "\\"))
}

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

/// `CL` is for a `clang-cl` that a program calls itself (`espeak-build`).
/// The static C runtime of `cargo-xwin` comes without its `.pdb`, so `lld-link` would warn LNK4099
/// for each of its objects.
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

pub fn cargo_args(sub: &str, args: &[String]) -> Vec<String> {
    let mut out = vec![sub.to_owned()];
    out.extend(args.iter().cloned());
    let at = match args.first() {
        _ if TARGETED.contains(&sub) => 1,
        Some(first) if sub == "nextest" && NEXTEST_TARGETED.contains(&first.as_str()) => 2,
        _ => return out,
    };
    if !args
        .iter()
        .any(|a| a == "--target" || a.starts_with("--target="))
    {
        out.splice(at..at, ["--target".to_owned(), TARGET.to_owned()]);
    }
    out
}

pub fn cargo_command(sub: &str, args: &[String], static_crt: bool) -> String {
    format!(
        "cd {tree} && {env}\n{cargo}",
        tree = crate::linux::TREE,
        env = env_script(static_crt),
        cargo = bash_line("cargo", &cargo_args(sub, args)),
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Artifact {
    pub executable: String,
    pub package_dir: String,
    pub test: bool,
    pub target: String,
}

pub const ARTIFACTS_JQ: &str = r#"select(.reason == "compiler-artifact" and .executable != null) | [.executable, (.manifest_path | sub("/Cargo.toml$"; "")), (if .profile.test then "test" else "bin" end), .target.name] | @tsv"#;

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
