//! For a new voice or a new model, run `ops` again and commit `tools/ort-build/ops.config`: a model
//! with an operator or a type that is not in the list fails at the load.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::Duration;

use ryn_http::{Download, HttpClient, Request, UreqClient};

/// The version of the flatbuffers of ONNX Runtime (`cmake/deps.txt`).
const FLATBUFFERS: &str = "23.5.26";

/// The output goes to the standard error: `tools/make-app` reads the standard output as the folder
/// of the build.
fn run(command: &mut Command) -> Result<(), String> {
    let status = command
        .stdout(std::io::stderr())
        .status()
        .map_err(|e| format!("{:?}: {e}", command.get_program()))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{:?}: {status}", command.get_program()))
    }
}

const SOURCE_SHA256: &str = "a7e84230b5d509e48fbd6b73c2453a56345ccb22da34a46dac1f0cb4a2d6507b";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("ops") => match (args.get(1), args.get(2)) {
            (Some(packs), Some(out)) => {
                ops(Path::new(packs), Path::new(out), args.get(3).map(Path::new))
            }
            _ => Err("usage: ort-build ops PACKS OUT [SAVED]".to_owned()),
        },
        Some("build") => match args.get(1) {
            Some(config) => build(
                Path::new(config),
                &PathBuf::from(args.get(2).map_or(".tools", String::as_str)),
            ),
            None => Err("usage: ort-build build OPS [TOOLS]".to_owned()),
        },
        _ => Err("usage: ort-build ops PACKS OUT | build OPS [TOOLS]".to_owned()),
    };
    match result {
        Ok(path) => {
            println!("{}", path.display());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("ort-build: {e}");
            ExitCode::FAILURE
        }
    }
}

fn models(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .flatten()
        .map(|e| e.path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            models(&path, out)?;
        } else if path.extension().is_some_and(|e| e == "onnx") {
            out.push(path);
        }
    }
    Ok(())
}

fn pack_models(packs: &Path) -> Result<Vec<PathBuf>, String> {
    let mut paths = Vec::new();
    models(packs, &mut paths)?;
    if paths.is_empty() {
        return Err(format!("no model under {}", packs.display()));
    }
    let missing: Vec<String> = ryn_tts::catalog::packs()
        .iter()
        .flat_map(|pack| {
            pack.files
                .iter()
                .filter(|file| file.name.ends_with(".onnx"))
                .map(|file| format!("{}/{}", pack.id, file.name))
        })
        .filter(|model| !packs.join(model).is_file())
        .collect();
    if !missing.is_empty() {
        return Err(format!(
            "{} does not have each voice: run tts-check fetch without --packs. Missing: {}",
            packs.display(),
            missing.join(", ")
        ));
    }
    Ok(paths)
}

fn ops(packs: &Path, out: &Path, keep: Option<&Path>) -> Result<PathBuf, String> {
    let paths = pack_models(packs)?;
    let work = keep.map_or_else(
        || std::env::temp_dir().join(format!("ort-build-{}", std::process::id())),
        Path::to_path_buf,
    );
    std::fs::create_dir_all(&work).map_err(|e| e.to_string())?;
    let mut optimized = Vec::new();
    for (index, path) in paths.iter().enumerate() {
        // ONNX Runtime needs a kernel for each node before the optimizer fuses nodes, and for each
        // fused node after. The model as ONNX Runtime read it gives the type of each value, which
        // the file can leave out.
        optimized.push(std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?);
        for optimize in [false, true] {
            let saved = work.join(format!("{index}-{optimize}.onnx"));
            ryn_tts::engine::save_model(path, &saved, optimize)
                .map_err(|e| format!("{}: {e}", path.display()))?;
            optimized.push(std::fs::read(&saved).map_err(|e| format!("{}: {e}", saved.display()))?);
        }
        let hash = optimized.last().map(|model| ryn_hash::sha256_hex(model));
        eprintln!(
            "{index}: {} optimized {}",
            path.display(),
            hash.unwrap_or_default()
        );
    }
    if keep.is_none() {
        let _ = std::fs::remove_dir_all(&work);
    }
    let config = ort_build::ops_config(&optimized)?;
    std::fs::write(out, config).map_err(|e| format!("{}: {e}", out.display()))?;
    Ok(out.to_path_buf())
}

fn beside(path: &Path, extension: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(extension);
    name.into()
}

fn fetch(client: &dyn HttpClient, url: &str, sha256: &str, archive: &Path) -> Result<(), String> {
    if std::fs::read(archive).is_ok_and(|bytes| ryn_hash::sha256_hex(&bytes) == sha256) {
        return Ok(());
    }
    let body = client
        .download(&Request::get(url))
        .and_then(Download::whole_body)
        .map_err(|e| format!("{url}: {e}"))?;
    let hash = ryn_hash::sha256_hex(&body);
    if sha256.is_empty() {
        return Err(format!("pin the source: SOURCE_SHA256 = \"{hash}\""));
    }
    if hash != sha256 {
        return Err(format!("{url}: SHA-256 {hash}, not {sha256}"));
    }
    if let Some(download) = archive.parent() {
        std::fs::create_dir_all(download).map_err(|e| e.to_string())?;
    }
    let partial = beside(archive, ".partial");
    std::fs::write(&partial, &body).map_err(|e| format!("{}: {e}", partial.display()))?;
    std::fs::rename(&partial, archive).map_err(|e| format!("{}: {e}", archive.display()))
}

fn unpack(archive: &Path, src: &Path) -> Result<(), String> {
    if src.join("tools/ci_build/build.py").is_file() {
        return Ok(());
    }
    let new = beside(src, ".new");
    for old in [&new, src] {
        if old.exists() {
            std::fs::remove_dir_all(old).map_err(|e| format!("{}: {e}", old.display()))?;
        }
    }
    std::fs::create_dir_all(&new).map_err(|e| e.to_string())?;
    let file = std::fs::File::open(archive).map_err(|e| e.to_string())?;
    let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(file));
    for entry in tar.entries().map_err(|e| e.to_string())? {
        let mut entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path().map_err(|e| e.to_string())?.into_owned();
        let inner: PathBuf = path.components().skip(1).collect();
        if inner.as_os_str().is_empty() || inner.is_absolute() {
            continue;
        }
        if inner
            .components()
            .any(|c| c == std::path::Component::ParentDir)
        {
            return Err(format!("{}: a path out of the folder", path.display()));
        }
        entry
            .unpack(new.join(&inner))
            .map_err(|e| format!("{}: {e}", inner.display()))?;
    }
    std::fs::rename(&new, src).map_err(|e| format!("{}: {e}", src.display()))
}

const OLDEST_PYTHON: [&str; 2] = ["-c", "import sys; sys.exit(sys.version_info < (3, 10))"];

fn succeeds(python: &Path, args: &[&str]) -> bool {
    ryn_api::child::run(
        Command::new(python).args(args),
        None,
        Duration::from_secs(60),
    )
    .is_ok_and(|done| done.status.success())
}

fn environment(python3: &Path, venv: &Path) -> Result<PathBuf, String> {
    let python = venv.join("bin/python3");
    if succeeds(&python, &OLDEST_PYTHON) && succeeds(&python, &["-m", "pip", "--version"]) {
        return Ok(python);
    }
    if !succeeds(python3, &OLDEST_PYTHON) {
        return Err(format!(
            "{} does not run as Python 3.10 or later: put a newer Python first on the PATH",
            python3.display()
        ));
    }
    run(Command::new(python3)
        .args(["-m", "venv", "--clear"])
        .arg(venv))?;
    Ok(python)
}

fn earlier_dependencies(base: &Path, out: &Path) -> Vec<String> {
    let prefix = format!("build-{}", ort_build::VERSION);
    let Ok(entries) = std::fs::read_dir(base) else {
        return Vec::new();
    };
    let mut builds: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path != out
                && path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.starts_with(&prefix))
                && path.join("Release/_deps/onnx-src").is_dir()
        })
        .collect();
    builds.sort();
    builds
        .first()
        .map(|build| ort_build::dependency_sources(&build.join("Release/_deps")))
        .unwrap_or_default()
}

fn build(config: &Path, tools: &Path) -> Result<PathBuf, String> {
    let config = std::path::absolute(config).map_err(|e| e.to_string())?;
    let base = std::path::absolute(tools.join("onnxruntime")).map_err(|e| e.to_string())?;
    let archive = base.join(format!(
        "download/onnxruntime-{}.tar.gz",
        ort_build::VERSION
    ));
    fetch(
        &UreqClient::default(),
        ort_build::SOURCE_URL,
        SOURCE_SHA256,
        &archive,
    )?;
    let src = base.join(format!("src-{}", ort_build::VERSION));
    unpack(&archive, &src)?;
    // The reduction of the operators needs the Python module `flatbuffers`.
    let python = environment(Path::new("python3"), &base.join("venv"))?;
    run(Command::new(&python).args([
        "-m",
        "pip",
        "install",
        "--quiet",
        &format!("flatbuffers=={FLATBUFFERS}"),
    ]))?;
    // A new list or new options need a new folder: kache keys `ort-sys` by its arguments, not by
    // the libraries that it bundles.
    let bytes = std::fs::read(&config).map_err(|e| format!("{}: {e}", config.display()))?;
    let out = base.join(ort_build::build_folder(&bytes, ort_build::BUILD_OPTIONS));
    let lib = out.join("Release");
    if lib.join("libonnxruntime_common.a").is_file()
        && lib.join("_deps/re2-build/libre2.a").is_file()
    {
        return Ok(lib);
    }
    let status = Command::new(&python)
        .current_dir(&src)
        .args(["tools/ci_build/build.py", "--build_dir"])
        .arg(&out)
        .args([
            "--config",
            "Release",
            "--update",
            "--build",
            "--parallel",
            "--skip_tests",
            "--skip_submodule_sync",
            "--compile_no_warning_as_error",
            "--disable_ml_ops",
            "--osx_arch",
            "arm64",
            "--apple_deploy_target",
            "11.0",
            "--include_ops_by_config",
        ])
        .arg(&config)
        .args(ort_build::BUILD_OPTIONS)
        .args([
            "--cmake_extra_defines",
            "CMAKE_POLICY_VERSION_MINIMUM=3.5",
            "CMAKE_OSX_DEPLOYMENT_TARGET=11.0",
            "onnxruntime_BUILD_UNIT_TESTS=OFF",
            "onnxruntime_USE_TELEMETRY=OFF",
            // CMake 4 found the abseil of Homebrew, which did not build.
            "FETCHCONTENT_TRY_FIND_PACKAGE_MODE=NEVER",
            "CMAKE_IGNORE_PREFIX_PATH=/opt/homebrew;/usr/local",
        ])
        .args(earlier_dependencies(&base, &out))
        .stdout(std::io::stderr())
        .status()
        .map_err(|e| format!("python3: {e}"))?;
    if !status.success() {
        return Err(format!("the build of ONNX Runtime failed: {status}"));
    }
    // `ort-sys` 2.0.0-rc.15 links `re2` in every static build, and ONNX Runtime 1.31 has no re2: an
    // empty archive takes its place.
    let re2 = lib.join("_deps/re2-build");
    if !re2.join("libre2.a").is_file() {
        std::fs::create_dir_all(&re2).map_err(|e| e.to_string())?;
        let source = re2.join("empty.c");
        std::fs::write(&source, "").map_err(|e| e.to_string())?;
        run(Command::new("clang")
            .args(["-c", "-arch", "arm64", "-mmacosx-version-min=11.0", "-o"])
            .arg(re2.join("empty.o"))
            .arg(&source))?;
        run(Command::new("ar")
            .arg("rcs")
            .arg(re2.join("libre2.a"))
            .arg(re2.join("empty.o")))?;
    }
    Ok(lib)
}

#[cfg(test)]
#[path = "main_tests.rs"]
mod tests;
