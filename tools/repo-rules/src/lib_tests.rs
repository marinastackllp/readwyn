use super::*;

const RULE: &str = "tests::the_rules_read_the_checkout_of_the_run";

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

#[test]
fn a_rule_without_the_source_tree_never_passes() {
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
