//! The documentation of the crate builds without a warning: each link of a doc comment
//! names an item that rustdoc finds, and the documentation of a public item links to no
//! private item. The check runs rustdoc of this system, so on macOS it also reads the
//! comments of the Metal backend.

use std::process::Command;

#[test]
fn the_documentation_of_the_crate_has_no_warning() {
    // The check runs rustdoc with cargo, where the tests build. A VM runs the test
    // binaries without cargo.
    if !std::path::Path::new(env!("CARGO")).exists() {
        ryn_test_rules::skip(&format!(
            "no cargo at {}: the check runs on the build machine",
            env!("CARGO")
        ));
        return;
    }
    let Some(root) = ryn_test_rules::tree::source_tree() else {
        return;
    };
    let output = Command::new(env!("CARGO"))
        .current_dir(&root)
        .args(["doc", "-p", "ryn-render3d", "--no-deps", "--offline"])
        .env("RUSTDOCFLAGS", "-D warnings")
        .output()
        .expect("cargo doc runs");
    assert!(
        output.status.success(),
        "cargo doc -p ryn-render3d --no-deps gives a warning:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
