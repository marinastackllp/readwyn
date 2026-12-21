use super::*;

/// The root of the checkout of this test: cargo and nextest start a test in the folder of
/// its package.
fn this_checkout() -> PathBuf {
    std::env::current_dir()
        .unwrap()
        .join("../..")
        .canonicalize()
        .unwrap()
}

#[test]
fn the_root_of_the_run_is_the_checkout_of_the_run() {
    assert_eq!(root().unwrap(), this_checkout());
}

/// A binary of `<root>/target/` acts on that root, whatever `CARGO_MANIFEST_DIR` names: a
/// binary that a `target/` cloned from another checkout brought, or a tool that a `cargo
/// run` of another tree started.
#[test]
fn the_tree_of_the_binary_wins_over_the_variable() {
    let exe = this_checkout().join("target/release/ryn-linux-box");
    let other = Path::new("/a/checkout/that/was/removed/tools/linux-driver");
    assert_eq!(find(&exe, Some(other)).unwrap(), this_checkout());
}

/// A test binary that runs outside the tree (an archive of nextest) takes the folder of
/// the package of the run.
#[test]
fn a_binary_outside_the_tree_takes_the_package_of_the_run() {
    let exe = Path::new("/an/archive/target/debug/deps/manifests-0123");
    let package = this_checkout().join("tools/repo-rules");
    assert_eq!(find(exe, Some(&package)).unwrap(), this_checkout());
}

#[test]
fn without_a_tree_the_reason_names_each_place() {
    let exe = Path::new("/no-such-folder/target/release/tool");
    let reason = find(exe, Some(Path::new("/no-such-package/tools/x"))).unwrap_err();
    assert!(
        reason.starts_with("no source tree above /no-such-folder/target/release/tool")
            && reason.contains("/no-such-package/tools/x"),
        "{reason}"
    );
    assert!(find(exe, None).is_err());
}
