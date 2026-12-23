//! `#[cfg(windows)]` would test the host: a build for Windows on Linux would lose the resources,
//! and Windows does not start that program.
//! The feature `windows-manifest` of GPUI stays off: two manifests do not link (`CVT1100: duplicate
//! resource`).

fn main() {
    println!("cargo:rerun-if-changed=../../windows/app/readwyn.rc");
    println!("cargo:rerun-if-changed=../../windows/app/readwyn.manifest");
    println!("cargo:rerun-if-changed=../../design/brand/windows/readwyn.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        if let Err(error) = embed_resource::compile_for_everything(
            "../../windows/app/readwyn.rc",
            embed_resource::NONE,
        )
        .manifest_required()
        {
            panic!("windows/app/readwyn.rc: {error}");
        }
        println!("cargo:rustc-link-arg=/MANIFEST:NO");
    }
}
