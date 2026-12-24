use super::*;

#[test]
fn a_path_of_the_container_is_the_same_path_on_c_in_the_vm() {
    assert_eq!(
        vm_path("/var/target-windows/x86_64-pc-windows-msvc/debug/readwyn.exe"),
        r"C:\var\target-windows\x86_64-pc-windows-msvc\debug\readwyn.exe"
    );
    assert_eq!(vm_path("/work/readwyn"), r"C:\work\readwyn");
}

#[test]
fn the_target_folders_start_with_no_option_of_clang_cl() {
    for dir in [TARGET_DIR, STATIC_TARGET_DIR] {
        assert!(dir.starts_with("/var/"), "{dir}");
        assert!(!dir.starts_with(crate::linux::TREE), "{dir}");
    }
}

#[test]
fn a_build_subcommand_gets_the_target_of_windows_once() {
    assert_eq!(
        cargo_args("build", &["-p".to_owned(), "ryn-app".to_owned()]),
        ["build", "--target", TARGET, "-p", "ryn-app"]
    );
    assert_eq!(
        cargo_args(
            "clippy",
            &["--target".to_owned(), "x86_64-pc-windows-gnu".to_owned()]
        ),
        ["clippy", "--target", "x86_64-pc-windows-gnu"]
    );
    assert_eq!(cargo_args("fmt", &["--all".to_owned()]), ["fmt", "--all"]);
    assert_eq!(cargo_args("metadata", &[]), ["metadata"]);
}

#[test]
fn a_build_by_a_short_name_or_by_nextest_gets_the_target_of_windows() {
    let args = |words: &[&str]| -> Vec<String> { words.iter().map(|w| (*w).to_owned()).collect() };
    for sub in ["b", "c", "t", "d", "r", "rustdoc"] {
        assert_eq!(
            cargo_args(sub, &args(&["-p", "ryn-app"])),
            [sub, "--target", TARGET, "-p", "ryn-app"]
        );
    }
    for sub in ["run", "r", "list", "archive"] {
        assert_eq!(
            cargo_args("nextest", &args(&[sub, "-p", "ryn-app"])),
            ["nextest", sub, "--target", TARGET, "-p", "ryn-app"]
        );
    }
    assert_eq!(
        cargo_args("nextest", &args(&["show-config", "version"])),
        ["nextest", "show-config", "version"]
    );
}

#[test]
fn the_environment_takes_the_variables_of_cargo_xwin_and_gives_clang_cl_its_flags() {
    let env = env_script(false);
    assert!(env.contains("XWIN_ACCEPT_LICENSE=1"), "{env}");
    assert!(
        env.contains(&format!("CARGO_TARGET_DIR={TARGET_DIR}")),
        "{env}"
    );
    assert!(
        env.contains(&format!("cargo xwin env --target {TARGET}")),
        "{env}"
    );
    assert!(env.contains(r#"export CL="$CL_FLAGS""#), "{env}");
    assert!(!env.contains("crt-static"), "{env}");
    let static_env = env_script(true);
    assert!(
        static_env.contains(&format!("CARGO_TARGET_DIR={STATIC_TARGET_DIR}")),
        "{static_env}"
    );
    assert!(static_env.contains("/ignore:4099"), "{static_env}");
    let eval = static_env.find("eval").unwrap_or(usize::MAX);
    let crt = static_env.find("+crt-static").unwrap_or(0);
    assert!(eval < crt, "{static_env}");
}

#[test]
fn the_setup_pins_cargo_xwin_by_its_sum() {
    let script = setup_script();
    assert!(script.contains(CARGO_XWIN_SHA256), "{script}");
    assert!(script.contains("sha256sum -c"), "{script}");
    assert!(
        script.contains(&format!("rustup target add {TARGET}")),
        "{script}"
    );
    assert!(script.contains("/usr/local/bin/clang-cl"), "{script}");
}

#[test]
fn the_artifacts_of_a_test_build_list_each_program_once() {
    let text = "/var/target-windows/x86_64-pc-windows-msvc/debug/deps/ryn_core-1.exe\t/work/readwyn/crates/ryn-core\ttest\tryn_core\n\
/var/target-windows/x86_64-pc-windows-msvc/debug/readwyn.exe\t/work/readwyn/crates/ryn-app\tbin\treadwyn\n\
/var/target-windows/x86_64-pc-windows-msvc/debug/readwyn.exe\t/work/readwyn/crates/ryn-app\tbin\treadwyn\n\
broken line\n";
    let artifacts = parse_artifacts(text);
    assert_eq!(artifacts.len(), 2);
    assert!(artifacts[0].test);
    assert_eq!(artifacts[0].package_dir, "/work/readwyn/crates/ryn-core");
    assert_eq!(artifacts[0].target, "ryn_core");
    assert!(!artifacts[1].test);
    assert_eq!(artifacts[1].target, "readwyn");
}

#[test]
fn the_list_of_the_artifacts_gives_the_name_of_each_target() {
    assert!(ARTIFACTS_JQ.contains(".target.name"), "{ARTIFACTS_JQ}");
    let artifacts = parse_artifacts(
        "/var/target-windows/x86_64-pc-windows-msvc/debug/deps/window-9f.exe\t/work/readwyn/crates/ryn-ui\ttest\twindow\n",
    );
    assert_eq!(artifacts[0].target, "window");
}

#[test]
fn a_test_build_builds_without_running_and_keeps_the_status_of_cargo() {
    let command = test_build_command(
        &["-p".to_owned(), "ryn-core".to_owned()],
        "/work/jobs/t.tsv",
    );
    assert!(command.contains("'--no-run'"), "{command}");
    assert!(
        command.contains("'--message-format=json-render-diagnostics'"),
        "{command}"
    );
    assert!(command.contains("> /work/jobs/t.tsv.json"), "{command}");
    assert!(command.ends_with("exit $status"), "{command}");
}

#[test]
fn the_windows_builds_leave_out_each_package_of_not_for_windows() {
    assert_eq!(
        workspace_args(&["--all-targets"]),
        [
            "--workspace",
            "--exclude",
            "ryn-site",
            "--exclude",
            "ryn-journeys",
            "--exclude",
            "ryn-repair",
            "--all-targets"
        ]
    );
    let test = crate::linux::windows_test_args();
    assert!(
        test.windows(2).any(|w| w == ["--exclude", "ryn-site"]),
        "{test:?}"
    );
    assert!(
        test.windows(2).any(|w| w == ["--exclude", "ryn-library3d"]),
        "{test:?}"
    );
}

/// Cargo only warns for an `--exclude` of no package.
fn not_packages(root: &std::path::Path, entries: &[&str]) -> Vec<String> {
    let names: Vec<String> = ryn_repo_rules::members(root)
        .iter()
        .filter_map(|member| {
            ryn_repo_rules::toml_of(root, &format!("{member}/Cargo.toml"))
                .get("package")
                .and_then(|p| p.get("name"))
                .and_then(|n| n.as_str())
                .map(str::to_owned)
        })
        .collect();
    entries
        .iter()
        .filter(|e| !names.iter().any(|n| n == *e))
        .map(|e| (*e).to_owned())
        .collect()
}

#[test]
fn each_entry_of_not_for_windows_is_a_package_of_the_workspace() {
    let Some(root) = ryn_test_rules::tree::source_tree() else {
        return;
    };
    assert_eq!(not_packages(&root, &NOT_FOR_WINDOWS), Vec::<String>::new());
    assert_eq!(not_packages(&root, &["ryn-site", "ryn-gone"]), ["ryn-gone"]);
}
