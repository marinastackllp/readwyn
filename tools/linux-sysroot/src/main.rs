//! `ryn-fetch-linux-sysroot [--root DIR] [x86_64|aarch64 ...]`
//!
//! Fetches the sysroot of each architecture (default both) into `DIR/<arch>/` (default
//! `.tools/linux-sysroot/`), and prints the folder. `amd64` and `arm64` name the
//! architectures too. An old folder of an architecture moves to `<arch>.old`. The library
//! documentation tells what the sysroot holds, with the library of ONNX Runtime in
//! `<arch>/onnxruntime/`.

use std::path::{Path, PathBuf};

use ryn_fetch_linux_sysroot::{
    PACKAGES, arch_name, download, fetch_with, onnxruntime_files, onnxruntime_release,
};

fn main() {
    let mut root = ryn_test_rules::tree::tool_root().join(".tools/linux-sysroot");
    let mut arches = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--root" {
            let Some(dir) = args.next() else {
                eprintln!("usage: ryn-fetch-linux-sysroot [--root DIR] [x86_64|aarch64 ...]");
                std::process::exit(2);
            };
            root = PathBuf::from(dir);
        } else {
            arches.push(arg);
        }
    }
    if arches.is_empty() {
        arches = vec!["x86_64".into(), "aarch64".into()];
    }
    let agent = ureq::Agent::new_with_defaults();
    for arch in &arches {
        match fetch_with(arch_name(arch), &root, &PACKAGES, |url| {
            download(&agent, url)
        }) {
            Ok(target) => {
                if let Err(error) = fetch_onnxruntime(&agent, arch_name(arch), &target) {
                    eprintln!("fetch-linux-sysroot: {error}");
                    std::process::exit(1);
                }
                println!("{}", target.display())
            }
            Err(error) => {
                eprintln!("fetch-linux-sysroot: {error}");
                std::process::exit(1);
            }
        }
    }
}

/// Downloads the release of ONNX Runtime of `arch`, checks its SHA-256, and keeps its
/// library in `<target>/onnxruntime/`.
fn fetch_onnxruntime(agent: &ureq::Agent, arch: &str, target: &Path) -> Result<(), String> {
    let (url, sha256) =
        onnxruntime_release(arch).ok_or_else(|| format!("no ONNX Runtime for {arch}"))?;
    let bytes = download(agent, &url)?;
    let got = ryn_hash::sha256_hex(&bytes);
    if got != sha256 {
        return Err(format!("{url}: SHA-256 {got}, not {sha256}"));
    }
    onnxruntime_files(&bytes, target)
}
