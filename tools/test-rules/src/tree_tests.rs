use super::*;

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

#[test]
fn the_tree_of_the_binary_wins_over_the_variable() {
    let exe = this_checkout().join("target/release/ryn-linux-box");
    let other = Path::new("/a/checkout/that/was/removed/tools/linux-driver");
    assert_eq!(find(&exe, Some(other)).unwrap(), this_checkout());
}

#[test]
fn a_binary_outside_the_tree_takes_the_package_of_the_run() {
    let package = this_checkout().join("tools/repo-rules");
    let other = tempfile::tempdir().unwrap();
    std::fs::write(other.path().join("Cargo.toml"), "").unwrap();
    for exe in [
        Path::new("/an/archive/target/debug/deps/manifests-0123"),
        &other
            .path()
            .join("target/debug/a-tool-of-another-workspace"),
    ] {
        assert_eq!(find(exe, Some(&package)).unwrap(), this_checkout());
    }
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
