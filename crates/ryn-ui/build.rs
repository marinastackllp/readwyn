//! The resources of `readwyn.exe` (`windows/app/readwyn.rc`) in the test binaries of the
//! UI on Windows: `window` and `capture` open windows as the program does. The manifest
//! gives them the common controls of version 6, whose `TaskDialogIndirect` GPUI imports
//! for its prompts. A program that does not ask for them in its manifest gets the
//! `comctl32.dll` of `System32`, version 5, which has no `TaskDialogIndirect`: Windows does
//! not start such a binary, which ends at once with 0xC0000139 (an entry point not found),
//! with no output and no message. It also gives them the DPI mode
//! of the program. The build script tests the target, not the system that builds, as
//! `crates/ryn-app/build.rs` does. Other targets have no build step.

fn main() {
    println!("cargo:rerun-if-changed=../../windows/app/readwyn.rc");
    println!("cargo:rerun-if-changed=../../windows/app/readwyn.manifest");
    println!("cargo:rerun-if-changed=../../design/brand/windows/readwyn.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        if let Err(error) =
            embed_resource::compile_for_tests("../../windows/app/readwyn.rc", embed_resource::NONE)
                .manifest_required()
        {
            // A test binary without the manifest does not start.
            panic!("windows/app/readwyn.rc: {error}");
        }
        // The resources hold the manifest: the linker writes no manifest of its own.
        println!("cargo:rustc-link-arg-tests=/MANIFEST:NO");
    }
}
