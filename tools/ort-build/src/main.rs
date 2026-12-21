//! Builds ONNX Runtime with only the operators of the voices (`docs/build-and-test.md`, "ONNX
//! Runtime"). Run it from the root of the repository.
//!
//! - `ort-build ops PACKS OUT [SAVED]`: loads each model (`*.onnx`) under PACKS (the
//!   downloaded packs of the voices, for example `.tools/tts/packs`) as listening does, and
//!   writes the operators of the models, before and after ONNX Runtime optimized them, and
//!   the element types of their values into OUT. If SAVED names a folder, the models as ONNX
//!   Runtime read them (`N-false.onnx`) and optimized them (`N-true.onnx`) stay there.
//! - `ort-build build OPS [TOOLS]`: fetches the source of ONNX Runtime (pinned by SHA-256)
//!   into `TOOLS/onnxruntime/` (TOOLS is `.tools` by default), and builds its static
//!   libraries (the profile Release) with the operators and the types of OPS
//!   (`ort_build::BUILD_OPTIONS`), without CoreML, for macOS 11 and later, into a folder
//!   named by the hash of OPS and the options; a folder that has them is not built again. The build of
//!   Microsoft runs CMake and Python 3, with the module `flatbuffers` in a virtual environment
//!   of the build (`TOOLS/onnxruntime/venv`). Prints the folder for `ORT_LIB_LOCATION`.
//!
//! The list names the operators of each model before and after the optimizer of ONNX
//! Runtime: ONNX Runtime needs a kernel for each node as it loads a model, before it fuses
//! nodes (`Relu`, `Pow`), and for the fused nodes after (`FusedConv`,
//! `DynamicQuantizeMatMul`). A list of only one of them fails: "Could not find an
//! implementation for Relu(14)". A model that needs another type fails at the load in the
//! same way. For a new voice or a new model, run `ops` again, commit
//! `tools/ort-build/ops.config`, and run `RYN_TTS_PACKS=.tools/tts/packs
//! ORT_LIB_LOCATION=<folder> cargo test --release -p ryn-tts --lib engine --
//! --include-ignored`: the tests that need the packs are `#[ignore]` without them, and
//! `every_downloaded_pack_speaks_its_sample` speaks the sample of every pack in that folder.
//!
//! The build uses the profile Release: MinSizeRel and `-Os` speak more slowly. To build
//! again in the same folder, run with `CARGO_BUILD_RUSTC_WRAPPER=""`.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

/// The version of the Python module `flatbuffers`: the version of the flatbuffers of ONNX
/// Runtime (`cmake/deps.txt`).
const FLATBUFFERS: &str = "23.5.26";

/// Runs `command` with its output on the standard error: the standard output of this
/// program is only the folder of the build, which `tools/make-app` reads.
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

/// The SHA-256 of the archive of [`ort_build::SOURCE_URL`].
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

fn ops(packs: &Path, out: &Path, keep: Option<&Path>) -> Result<PathBuf, String> {
    let mut paths = Vec::new();
    models(packs, &mut paths)?;
    if paths.is_empty() {
        return Err(format!("no model under {}", packs.display()));
    }
    let work = keep.map_or_else(
        || std::env::temp_dir().join(format!("ort-build-{}", std::process::id())),
        Path::to_path_buf,
    );
    std::fs::create_dir_all(&work).map_err(|e| e.to_string())?;
    let mut optimized = Vec::new();
    for (index, path) in paths.iter().enumerate() {
        // ONNX Runtime needs a kernel for each node of the model as it loads it, before the
        // optimizer fuses nodes, and for each fused node after: both lists go in. The model as
        // ONNX Runtime read it gives the type of each value, which the file can leave out.
        optimized.push(std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?);
        for optimize in [false, true] {
            let saved = work.join(format!("{index}-{optimize}.onnx"));
            ryn_tts::engine::save_model(path, &saved, optimize)
                .map_err(|e| format!("{}: {e}", path.display()))?;
            optimized.push(std::fs::read(&saved).map_err(|e| format!("{}: {e}", saved.display()))?);
        }
        // The hash of the optimized model: two builds of ONNX Runtime that give the same
        // hashes run the same graphs.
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

fn fetch(download: &Path) -> Result<PathBuf, String> {
    use std::io::Read;
    std::fs::create_dir_all(download).map_err(|e| e.to_string())?;
    let archive = download.join(format!("onnxruntime-{}.tar.gz", ort_build::VERSION));
    if !archive.is_file() {
        let mut body = Vec::new();
        ureq::get(ort_build::SOURCE_URL)
            .call()
            .map_err(|e| format!("{}: {e}", ort_build::SOURCE_URL))?
            .into_body()
            .into_reader()
            .read_to_end(&mut body)
            .map_err(|e| e.to_string())?;
        std::fs::write(&archive, &body).map_err(|e| e.to_string())?;
    }
    let bytes = std::fs::read(&archive).map_err(|e| e.to_string())?;
    let hash = ryn_hash::sha256_hex(&bytes);
    if SOURCE_SHA256.is_empty() {
        return Err(format!("pin the source: SOURCE_SHA256 = \"{hash}\""));
    }
    if hash != SOURCE_SHA256 {
        return Err(format!(
            "{}: SHA-256 {hash}, not {SOURCE_SHA256}",
            archive.display()
        ));
    }
    Ok(archive)
}

/// The sources of the dependencies of an earlier build of [`ort_build::VERSION`] in `base`,
/// as CMake defines (`ort_build::dependency_sources`): a build with a new list or new options
/// downloads no dependency again.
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
    let archive = fetch(&base.join("download"))?;
    let src = base.join(format!("src-{}", ort_build::VERSION));
    if !src.join("tools/ci_build/build.py").is_file() {
        std::fs::create_dir_all(&src).map_err(|e| e.to_string())?;
        let file = std::fs::File::open(&archive).map_err(|e| e.to_string())?;
        let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(file));
        for entry in tar.entries().map_err(|e| e.to_string())? {
            let mut entry = entry.map_err(|e| e.to_string())?;
            let path = entry.path().map_err(|e| e.to_string())?.into_owned();
            // The archive has one top folder: drop it.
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
                .unpack(src.join(&inner))
                .map_err(|e| format!("{}: {e}", inner.display()))?;
        }
    }
    // The reduction of the operators reads the configuration with the Python module
    // `flatbuffers`: a virtual environment of the build holds it, not the Python of the system.
    let venv = base.join("venv");
    let python = venv.join("bin/python3");
    if !python.is_file() {
        run(Command::new("python3").args(["-m", "venv"]).arg(&venv))?;
    }
    run(Command::new(&python).args([
        "-m",
        "pip",
        "install",
        "--quiet",
        &format!("flatbuffers=={FLATBUFFERS}"),
    ]))?;
    // The folder names the list and the options: a new list or new options build into a new
    // folder. The cache of rustc
    // (kache) keys `ort-sys` by its arguments, not by the libraries that it bundles, so a
    // library that changed in the same folder would link the old one.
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
            // Listening sends nothing: no telemetry in the library either.
            "onnxruntime_USE_TELEMETRY=OFF",
            // The dependencies come from the pinned list of ONNX Runtime (`cmake/deps.txt`),
            // never from the packages of Homebrew: CMake 4 found the abseil of Homebrew,
            // which did not build.
            "FETCHCONTENT_TRY_FIND_PACKAGE_MODE=NEVER",
            "CMAKE_IGNORE_PREFIX_PATH=/opt/homebrew;/usr/local",
        ])
        .args(earlier_dependencies(&base, &out))
        // The output of CMake goes to the standard error: on 2026-12-18 the first build of a
        // checkout printed it on the standard output, and `tools/make-app` took it for the
        // folder of the build (`ORT_LIB_LOCATION`).
        .stdout(std::io::stderr())
        .status()
        .map_err(|e| format!("python3: {e}"))?;
    if !status.success() {
        return Err(format!("the build of ONNX Runtime failed: {status}"));
    }
    // `ort-sys` 2.0.0-rc.15 links `re2` in every static build, and ONNX Runtime 1.31 has no
    // re2 any more: an empty archive takes its place.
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
    // `ort-sys` finds the libraries and `_deps/` of the profile in this folder.
    Ok(lib)
}
