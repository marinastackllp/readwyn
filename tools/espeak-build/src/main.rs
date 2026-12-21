//! Builds espeak-ng from the pinned source (`docs/reading/listening.md`, "Text to sounds"). TOOLS
//! is `.tools` by default; the build is in `TOOLS/espeak/out`. Every build sets
//! `N_PATH_HOME=1024` (`espeak_build::defines`). The compiler of espeak-ng does not give the
//! same bytes twice, so the app reads the published data of readwyn.com, not a local build.
//!
//! - `espeak-build [TOOLS]`: the program of the macOS app (`out/espeak-ng`), and the data
//!   (`out/espeak-ng-data`, `out/COPYING`, `out/SOURCE.txt`). `tools/make-app` copies the
//!   program into the app.
//! - `espeak-build linux ARCH [TOOLS]`: the program of the Linux packages of ARCH
//!   (`x86_64`, `aarch64`) in `out/linux-ARCH/espeak-ng`, with `zig cc`.
//!   `tools/make-linux-packages` stages it.
//! - `espeak-build windows [TOOLS]`: in a Linux work container with the environment of
//!   `cargo xwin env` and `CL` (`tools/readwyn-windows package`), the program of the Windows
//!   package in `out/windows-x86_64/espeak-ng.exe`, with `clang-cl`, and `out/COPYING` and
//!   `out/SOURCE.txt`. `tools/make-windows-packages` stages them.
//! - `espeak-build container [TOOLS]`: in a Linux work container, the program of the tests
//!   in `out/container/espeak-ng`, with the `cc` of the container, and the data, as the first
//!   form. `tools/readwyn-linux box setup build` runs it (`docs/platforms/vm-linux.md`, "The tools of
//!   the work container").
//! - `espeak-build site [TOOLS]`: after the first form, copies the data that the
//!   downloads of voices take into `site/static/voices/espeak-ng/<version>/` and writes
//!   `crates/ryn-tts/src/espeak_data.rs`. It also copies the pronunciation data into
//!   `site/static/voices/pronunciation/` and writes
//!   `crates/ryn-tts/src/pronunciation_data.rs`. Run it from the root of the repository.
//!   The espeak data is the phonemes, English, the licence, and the language and dictionary
//!   of each language of Readwyn, about 3 MB. The pronunciation data is the lexicons and the
//!   tagger of misaki-rs, the English dictionary of piper-plus-g2p, and their licences, about
//!   22 MB. The app pins each file by its size and SHA-256, so a published file must never
//!   change: a new version of espeak-ng gets a new folder, and other pronunciation data a new
//!   folder `<n>`. `site/static/_headers` caches `/voices/` for a year and marks it
//!   `noindex`.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use espeak_build::Target;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // Absolute: the data step runs the program from another folder.
    let tools = |at: usize| {
        let path = args
            .get(at)
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(".tools"));
        std::path::absolute(&path).unwrap_or(path)
    };
    let result = match args.first().map(String::as_str) {
        Some("linux") => match args.get(1).map(String::as_str) {
            Some(arch @ ("x86_64" | "aarch64")) => {
                let arch: &'static str = if arch == "x86_64" {
                    "x86_64"
                } else {
                    "aarch64"
                };
                program(&tools(2), Target::Linux(arch))
            }
            _ => Err("usage: espeak-build linux x86_64|aarch64 [TOOLS]".to_owned()),
        },
        Some("windows") => program(&tools(1), Target::Windows).and_then(|program| {
            let base = tools(1).join("espeak");
            let root = espeak_build::unpack(
                &base.join("download").join(archive_name()),
                &base.join("src"),
            )?;
            espeak_build::licence(&root, &base.join("out"))?;
            Ok(program)
        }),
        Some("container") => {
            program(&tools(1), Target::Container).and_then(|program| with_data(&tools(1), program))
        }
        Some("site") => site(&tools(1)).and_then(|_| pronunciation()),
        _ => program(&tools(0), Target::Mac).and_then(|program| with_data(&tools(0), program)),
    };
    match result {
        Ok(path) => {
            println!("{}", path.display());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("espeak-build: {e}");
            ExitCode::FAILURE
        }
    }
}

fn archive_name() -> String {
    format!("espeak-ng-{}.tar.gz", espeak_build::VERSION)
}

/// Compiles the data into `TOOLS/espeak/out` with `program`, which runs on this machine.
fn with_data(tools: &Path, program: PathBuf) -> Result<PathBuf, String> {
    let base = tools.join("espeak");
    let root = espeak_build::unpack(
        &base.join("download").join(archive_name()),
        &base.join("src"),
    )?;
    espeak_build::data(&root, &program, &base.join("out"))?;
    Ok(program)
}

/// Fetches and unpacks the source, and compiles the program of `target`.
fn program(tools: &Path, target: Target) -> Result<PathBuf, String> {
    let base = tools.join("espeak");
    let archive = espeak_build::fetch(&base.join("download"))?;
    let root = espeak_build::unpack(&archive, &base.join("src"))?;
    let out = base.join("out");
    std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    espeak_build::compile(&root, &out, target)
}

/// Publishes the data into the site and writes the table of `ryn-tts`.
fn site(tools: &Path) -> Result<PathBuf, String> {
    let out = tools.join("espeak").join("out");
    if !out.join("espeak-ng-data").join("phondata").is_file() {
        return Err(format!(
            "no data in {}: run espeak-build first",
            out.display()
        ));
    }
    let entries = espeak_build::publish(&out, Path::new("site/static"))?;
    let table = PathBuf::from("crates/ryn-tts/src/espeak_data.rs");
    std::fs::write(&table, espeak_build::catalog_source(&entries))
        .map_err(|e| format!("{}: {e}", table.display()))?;
    rustfmt(&table)?;
    Ok(table)
}

/// Publishes the pronunciation data and its notices (`espeak_build::pronunciation`) and
/// writes `crates/ryn-tts/src/pronunciation_data.rs`.
fn pronunciation() -> Result<PathBuf, String> {
    use espeak_build::pronunciation as p;
    let plus = p::registry_crate("piper-plus-g2p", PLUS_VERSION)?;
    let sources = p::sources(Path::new("vendor/misaki-rs"), &plus);
    let entries = p::publish(&sources, Path::new("site/static"))?;
    p::publish(
        &p::notices(Path::new("vendor/misaki-rs")),
        Path::new("site/static"),
    )?;
    let table = PathBuf::from("crates/ryn-tts/src/pronunciation_data.rs");
    std::fs::write(&table, p::catalog_source(&entries))
        .map_err(|e| format!("{}: {e}", table.display()))?;
    rustfmt(&table)?;
    Ok(table)
}

/// The version of piper-plus-g2p that `crates/ryn-tts/Cargo.toml` pins.
const PLUS_VERSION: &str = "0.5.4";

fn rustfmt(file: &Path) -> Result<(), String> {
    // The workspace is formatted (`cargo fmt --all --check`).
    let status = std::process::Command::new("rustfmt")
        .args(["--edition", "2024"])
        .arg(file)
        .status()
        .map_err(|e| format!("rustfmt: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("rustfmt: {status}"))
    }
}
