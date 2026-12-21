use super::*;

/// The test that the child process of
/// [`a_rule_without_the_source_tree_never_passes`] runs.
const RULE: &str = "tests::the_rules_read_the_checkout_of_the_run";

/// Cargo and nextest start a test in the folder of its package. A binary from a `target/`
/// that a worktree cloned from another checkout reads this checkout too.
#[test]
fn the_rules_read_the_checkout_of_the_run() {
    let Some(root) = root() else { return };
    let run = std::env::current_dir().unwrap().join("../..");
    assert_eq!(
        root.canonicalize().unwrap(),
        run.canonicalize().unwrap(),
        "the rules read another tree than the checkout of the run"
    );
    assert!(tracked_files(&root).contains(&"tools/repo-rules/src/lib.rs".to_owned()));
}

/// A rule without the source tree skips with a skip line, and fails if `RYN_REQUIRE_ALL`
/// is set (`docs/build-and-test.md`, "Checks that ran nothing"). It never passes.
#[test]
fn a_rule_without_the_source_tree_never_passes() {
    // The binary of the child is a copy outside each tree, and its package does not exist.
    let place = std::env::temp_dir().join(format!("readwyn-no-tree-{}", std::process::id()));
    std::fs::create_dir_all(&place).unwrap();
    let exe = place.join("rules");
    ryn_test_rules::script::copy(&std::env::current_exe().unwrap(), &exe);
    let missing = place.join("tools/repo-rules");
    let run = |require_all: &str| {
        let output = Command::new(&exe)
            .args([RULE, "--exact", "--nocapture", "--test-threads=1"])
            .current_dir(&place)
            .env(ryn_test_rules::tree::PACKAGE_VARIABLE, &missing)
            .env(ryn_test_rules::REQUIRE_ALL, require_all)
            .output()
            .unwrap();
        let log = format!(
            "{}\n{}\nEXIT:{}\n",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
            output.status.code().unwrap_or(-1)
        );
        assert!(log.contains("no source tree above "), "{log}");
        log
    };

    let skipped = run("0");
    let verdict = ryn_test_rules::log::check_binary(&skipped);
    assert!(
        verdict.as_ref().is_err_and(|e| e.contains("skipped")),
        "a run without the tree must show a skip, not {verdict:?}:\n{skipped}"
    );

    let required = run("1");
    assert!(
        !required.contains("EXIT:0"),
        "a run with RYN_REQUIRE_ALL must fail:\n{required}"
    );
    std::fs::remove_dir_all(&place).unwrap();
}
