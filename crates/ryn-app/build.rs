//! The resources of the Windows program (`windows/app/readwyn.rc`): its icon and its
//! manifest, also in the test binaries, which open windows and so need the manifest
//! (`crates/ryn-ui/build.rs`). The build script tests the target, not the system that
//! builds: `#[cfg(windows)]` here would leave the resources out of a build for Windows on
//! Linux, and Windows would not start that program (`crates/ryn-app/tests/windows_resources.rs`).
//! Other targets have no build step.
//!
//! GPUI has a manifest of its own (its default feature `windows-manifest`): the workspace
//! turns that feature off, because two manifests in one program do not link (`CVT1100:
//! duplicate resource`).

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
            // A program without its icon and its manifest must not build.
            panic!("windows/app/readwyn.rc: {error}");
        }
        // The resources hold the manifest: the linker writes no manifest file of its own
        // beside the program.
        println!("cargo:rustc-link-arg=/MANIFEST:NO");
    }
}
