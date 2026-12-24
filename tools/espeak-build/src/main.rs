//! The compiler of espeak-ng does not give the same bytes twice, so the app reads the published
//! data of readwyn.com, not a local build.
//! The app pins each file by its size and SHA-256, so a published file must never change: a new
//! version of espeak-ng gets a new folder.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use espeak_build::Target;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match output(&args, program) {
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

fn output(
    args: &[String],
    program: impl Fn(&Path, Target) -> Result<PathBuf, String>,
) -> Result<PathBuf, String> {
    // Absolute: the data step runs the program from another folder.
    let tools = |at: usize| {
        let path = args
            .get(at)
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(".tools"));
        std::path::absolute(&path).unwrap_or(path)
    };
    match args.first().map(String::as_str) {
        Some("linux") => match args.get(1).map(String::as_str) {
            Some(arch @ ("x86_64" | "aarch64")) => {
                let arch: &'static str = if arch == "x86_64" {
                    "x86_64"
                } else {
                    "aarch64"
                };
                program(&tools(2), Target::Linux(arch))
                    .and_then(|program| with_licence(&tools(2), program))
            }
            _ => Err("usage: espeak-build linux x86_64|aarch64 [TOOLS]".to_owned()),
        },
        Some("windows") => {
            program(&tools(1), Target::Windows).and_then(|program| with_licence(&tools(1), program))
        }
        Some("container") => program_and_data(&tools(1), Target::Container, program),
        Some("site") => site(&tools(1)).and_then(|_| pronunciation()),
        _ => program_and_data(&tools(0), Target::Mac, program),
    }
}

fn archive_name() -> String {
    format!("espeak-ng-{}.tar.gz", espeak_build::VERSION)
}

fn unpacked(tools: &Path) -> Result<PathBuf, String> {
    let base = tools.join("espeak");
    espeak_build::unpack(
        &base.join("download").join(archive_name()),
        &base.join("src"),
    )
}

fn with_licence(tools: &Path, program: PathBuf) -> Result<PathBuf, String> {
    espeak_build::licence(&unpacked(tools)?, &tools.join("espeak/out"))?;
    Ok(program)
}

fn program_and_data(
    tools: &Path,
    target: Target,
    program: impl Fn(&Path, Target) -> Result<PathBuf, String>,
) -> Result<PathBuf, String> {
    let out = tools.join("espeak/out");
    espeak_build::unless_built(&out, target, || {
        let program = program(tools, target)?;
        espeak_build::data(&unpacked(tools)?, &program, &out)?;
        Ok(program)
    })
}

fn program(tools: &Path, target: Target) -> Result<PathBuf, String> {
    let base = tools.join("espeak");
    let archive = espeak_build::fetch(&base.join("download"))?;
    let root = espeak_build::unpack(&archive, &base.join("src"))?;
    let out = base.join("out");
    std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    espeak_build::compile(&root, &out, target)
}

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

fn pronunciation() -> Result<PathBuf, String> {
    use espeak_build::pronunciation as p;
    let plus = p::registry_crate("piper-plus-g2p", PLUS_VERSION)?;
    let sources = p::sources(Path::new("vendor/misaki-rs"), &plus);
    let entries = p::publish(&sources, Path::new("site/static"))?;
    p::publish_notices(
        &p::notices(Path::new("vendor/misaki-rs")),
        Path::new("site/static"),
    )?;
    let table = PathBuf::from("crates/ryn-tts/src/pronunciation_data.rs");
    std::fs::write(&table, p::catalog_source(&entries))
        .map_err(|e| format!("{}: {e}", table.display()))?;
    rustfmt(&table)?;
    Ok(table)
}

/// The version that `crates/ryn-tts/Cargo.toml` pins.
const PLUS_VERSION: &str = "0.5.4";

fn rustfmt(file: &Path) -> Result<(), String> {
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

#[cfg(test)]
#[path = "main_tests.rs"]
mod tests;
