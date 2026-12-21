//! Compiles the Metal shaders of `shaders/` into one metallib at build time, so that no
//! shader compiles while the app runs.

use std::{env, path::PathBuf, process::Command};

fn main() {
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("shaders");
    println!("cargo:rerun-if-changed={}", dir.display());

    let mut sources: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    sources.sort();
    let mut airs = Vec::new();
    for source in &sources {
        println!("cargo:rerun-if-changed={}", source.display());
        if source.extension().and_then(|e| e.to_str()) != Some("metal") {
            continue;
        }
        let air = out.join(source.file_stem().unwrap()).with_extension("air");
        // No debug line tables: the code of the shaders is the same without them, and the app
        // embeds the metallib.
        run(Command::new("xcrun")
            .args(["-sdk", "macosx", "metal", "-mmacosx-version-min=11.0"])
            .arg("-c")
            .arg(source)
            .arg("-I")
            .arg(&dir)
            .arg("-o")
            .arg(&air));
        airs.push(air);
    }
    run(Command::new("xcrun")
        .args(["-sdk", "macosx", "metallib"])
        .args(&airs)
        .arg("-o")
        .arg(out.join("render3d.metallib")));
}

fn run(command: &mut Command) {
    let output = command.output().expect("xcrun runs");
    if !output.status.success() {
        println!(
            "cargo::error=Metal shader build failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
        std::process::exit(1);
    }
}
