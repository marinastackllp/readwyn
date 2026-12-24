use std::path::{Path, PathBuf};

use ryn_fetch_linux_sysroot::{
    PACKAGES, arch_name, download, fetch_with, indexes, renew_onnxruntime,
};
use ryn_http::UreqClient;

fn main() {
    let mut root = ryn_test_rules::tree::tool_root().join(".tools/linux-sysroot");
    let mut arches = Vec::new();
    let mut only_onnxruntime = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--root" {
            let Some(dir) = args.next() else {
                eprintln!(
                    "usage: ryn-fetch-linux-sysroot [--root DIR] [--onnxruntime] [x86_64|aarch64 ...]"
                );
                std::process::exit(2);
            };
            root = PathBuf::from(dir);
        } else if arg == "--onnxruntime" {
            only_onnxruntime = true;
        } else {
            arches.push(arg);
        }
    }
    if arches.is_empty() {
        arches = vec!["x86_64".into(), "aarch64".into()];
    }
    for arch in &arches {
        let arch = arch_name(arch);
        let target = root.join(arch);
        // Without a sysroot, all of it comes: `tools/readwyn-linux` takes a folder of this name for
        // a whole sysroot.
        let fetched = if only_onnxruntime && target.is_dir() {
            fetch_onnxruntime(arch, &target).map(|()| target)
        } else {
            fetch(arch, &root)
        };
        match fetched {
            Ok(target) => println!("{}", target.display()),
            Err(error) => {
                eprintln!("fetch-linux-sysroot: {error}");
                std::process::exit(1);
            }
        }
    }
}

fn fetch(arch: &str, root: &Path) -> Result<PathBuf, String> {
    let indexes = indexes(arch).ok_or_else(|| format!("unknown architecture {arch}"))?;
    fetch_with(
        arch,
        indexes,
        root,
        &PACKAGES,
        |url| download(UreqClient::default(), url),
        |target| fetch_onnxruntime(arch, target),
    )
}

fn fetch_onnxruntime(arch: &str, target: &Path) -> Result<(), String> {
    renew_onnxruntime(arch, target, |url| download(UreqClient::default(), url))
}
