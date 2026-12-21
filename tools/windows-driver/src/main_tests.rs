use super::*;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_owned).collect()
}

#[test]
fn the_builds_use_only_the_container() {
    for command in ["build", "clippy", "fmt", "cargo", "linux"] {
        assert!(!uses_vm(command, &[]), "{command}");
    }
    assert!(!uses_vm("test", &words("-p ryn-core --no-run")));
    assert!(uses_vm("test", &words("-p ryn-core")));
    // A `--no-run` for the test binaries is no `--no-run` of cargo.
    assert!(uses_vm("test", &words("-p ryn-core -- --no-run")));
    for command in [
        "run",
        "shot",
        "push-test",
        "capture",
        "package",
        "fresh",
        "kobo",
    ] {
        assert!(uses_vm(command, &[]), "{command}");
    }
}

#[test]
fn a_test_run_splits_the_arguments_of_cargo_from_those_of_the_binaries() {
    let (cargo, test, no_run) = split_test_args(&words("-p ryn-core --lib -- crash:: --exact"));
    assert_eq!(cargo, ["-p", "ryn-core", "--lib"]);
    assert_eq!(test, ["crash::", "--exact"]);
    assert!(!no_run);
    let (cargo, test, no_run) = split_test_args(&words("--no-run"));
    assert_eq!(cargo, linux::windows_test_args());
    assert!(test.is_empty());
    assert!(no_run);
}

#[test]
fn a_file_of_push_test_is_in_the_windows_target_folder_of_the_container() {
    assert_eq!(
        container_file(r"debug\deps\window-9f.exe"),
        "/var/target-windows/x86_64-pc-windows-msvc/debug/deps/window-9f.exe"
    );
    assert_eq!(
        container_file("/var/target-windows-static/x86_64-pc-windows-msvc/debug/a.exe"),
        "/var/target-windows-static/x86_64-pc-windows-msvc/debug/a.exe"
    );
}

#[test]
fn the_tree_of_the_vm_is_the_tree_of_the_container_on_c() {
    assert_eq!(xwin::vm_path(linux::TREE), TREE);
}

#[test]
fn a_command_leases_the_container_around_the_vm_and_only_what_it_does_not_hold() {
    let none = |_: &str| false;
    assert_eq!(missing_pools("build", &[], none), [BUILD_POOL]);
    assert_eq!(missing_pools("shot", &[], none), [lease::POOL]);
    assert_eq!(missing_pools("test", &[], none), [BUILD_POOL, lease::POOL]);
    assert_eq!(
        missing_pools("test", &words("--no-run"), none),
        [BUILD_POOL]
    );
    let linux_held = |name: &str| name == "DC_LEASE_READWYN_LINUX";
    assert_eq!(missing_pools("capture", &[], linux_held), [lease::POOL]);
    let both = |_: &str| true;
    assert!(missing_pools("package", &[], both).is_empty());
    assert_eq!(lease::POOL, "readwyn-windows");
}

/// A seat of a stranger makes the package, so it builds and runs; its actions and its free
/// only run.
#[test]
fn a_seat_of_a_stranger_leases_the_container_and_the_vm_and_an_action_only_the_vm() {
    let none = |_: &str| false;
    assert_eq!(
        missing_pools("strangers", &words("seat w-1 /tmp/out"), none),
        [BUILD_POOL, lease::POOL]
    );
    assert_eq!(
        missing_pools(
            "strangers",
            &words("act readwyn-win-1 /tmp/s.png move 1 2"),
            none
        ),
        [lease::POOL]
    );
    assert_eq!(
        missing_pools("strangers", &words("free w-1"), none),
        [lease::POOL]
    );
}

/// `shaders` builds GPUI in the container and runs fxc.exe in the VM.
#[test]
fn the_shaders_lease_the_container_and_the_vm() {
    let none = |_: &str| false;
    assert_eq!(
        missing_pools("shaders", &[], none),
        [BUILD_POOL, lease::POOL]
    );
    assert!(uses_container("shaders"));
    assert!(uses_vm("shaders", &[]));
}

#[test]
fn the_usage_names_no_package_of_not_for_windows() {
    // The list has one home, `crate::xwin::NOT_FOR_WINDOWS`, and one checked copy in
    // `docs/platforms/windows.md`: the usage names only the constant.
    assert!(USAGE.contains("NOT_FOR_WINDOWS"));
    for name in crate::xwin::NOT_FOR_WINDOWS {
        assert!(!USAGE.contains(name), "{name}");
    }
}

#[test]
fn arguments_that_select_no_package_go_after_the_default_arguments() {
    let default = crate::xwin::workspace_args(&["--all-targets"]);
    assert_eq!(args_or_default(&[], &default), default);
    for after in ["-- -D warnings", "--keep-going -- -D warnings", "--release"] {
        let mut expected = default.clone();
        expected.extend(words(after));
        assert_eq!(
            args_or_default(&words(after), &default),
            expected,
            "{after}"
        );
    }
    // Arguments that select the packages replace the default.
    for own in [
        "-p ryn-core",
        "-pryn-core",
        "--package=ryn-core -- -D warnings",
        "--workspace --exclude ryn-core -- -D warnings",
        "--keep-going --manifest-path crates/ryn-core/Cargo.toml",
    ] {
        assert_eq!(args_or_default(&words(own), &default), words(own), "{own}");
    }
    // After `--`, the arguments go to clippy, not to cargo.
    let lints = words("-- -p");
    let mut expected = default.clone();
    expected.extend(lints.clone());
    assert_eq!(args_or_default(&lints, &default), expected);
}
