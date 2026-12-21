//! Links the compiler runtime of clang on macOS: without it, the static ONNX Runtime does not
//! link with LTO. The CoreML part of the static ONNX Runtime calls `__isPlatformVersionAtLeast`.
//! The standard library of Rust defines it, but LTO removes that copy, because no Rust code
//! calls it, and rustc links with `-nodefaultlibs`. The archive gives the symbol only where
//! nothing else does.

fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }
    let Ok(out) = std::process::Command::new("clang")
        .arg("--print-runtime-dir")
        .output()
    else {
        println!("cargo:warning=clang --print-runtime-dir failed: the profile dist may not link");
        return;
    };
    let dir = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    if std::path::Path::new(&dir)
        .join("libclang_rt.osx.a")
        .is_file()
    {
        println!("cargo:rustc-link-search=native={dir}");
        println!("cargo:rustc-link-lib=static:-bundle=clang_rt.osx");
    } else {
        println!("cargo:warning=no libclang_rt.osx.a in {dir}: the profile dist may not link");
    }
}
