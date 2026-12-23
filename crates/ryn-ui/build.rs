//! The test binaries need the manifest: GPUI imports `TaskDialogIndirect`, which only version 6 of
//! the common controls has. Without it, Windows ends a test binary at once with 0xC0000139 and no
//! message.

fn main() {
    println!("cargo:rerun-if-changed=../../windows/app/readwyn.rc");
    println!("cargo:rerun-if-changed=../../windows/app/readwyn.manifest");
    println!("cargo:rerun-if-changed=../../design/brand/windows/readwyn.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        if let Err(error) =
            embed_resource::compile_for_tests("../../windows/app/readwyn.rc", embed_resource::NONE)
                .manifest_required()
        {
            panic!("windows/app/readwyn.rc: {error}");
        }
        // The resources hold the manifest: the linker writes no manifest of its own.
        println!("cargo:rustc-link-arg-tests=/MANIFEST:NO");
    }
}
