use super::*;

fn artifact(executable: &str, package_dir: &str, test: bool) -> Artifact {
    Artifact {
        executable: executable.to_owned(),
        package_dir: package_dir.to_owned(),
        test,
        target: label(executable)
            .split('-')
            .next()
            .unwrap_or_default()
            .to_owned(),
    }
}

#[test]
fn the_plan_runs_each_test_binary_in_the_folder_of_its_package() {
    let plan = plan(&[
        artifact(
            "/var/target-windows/x86_64-pc-windows-msvc/debug/deps/ryn_core-1a.exe",
            "/work/readwyn/crates/ryn-core",
            true,
        ),
        artifact(
            "/var/target-windows/x86_64-pc-windows-msvc/debug/readwyn.exe",
            "/work/readwyn/crates/ryn-app",
            false,
        ),
    ]);
    assert_eq!(
        plan,
        "C:\\var\\target-windows\\x86_64-pc-windows-msvc\\debug\\deps\\ryn_core-1a.exe\tC:\\work\\readwyn\\crates\\ryn-core\tryn_core-1a\r\n"
    );
}

#[test]
fn an_argument_with_a_space_goes_in_quotes() {
    assert_eq!(argument("--ignored"), "--ignored");
    assert_eq!(argument("a b"), "\"a b\"");
    assert_eq!(argument(""), "\"\"");
}

#[test]
fn the_runner_goes_on_after_a_restart_and_reports_what_did_not_pass() {
    let script = runner_script(
        &["--skip".to_owned(), "slow test".to_owned()],
        "4",
        r"C:\work\readwyn-private\0123",
    );
    assert!(script.contains("HANG"), "{script}");
    assert!(script.contains("$env:RUST_TEST_THREADS = '4'"), "{script}");
    assert!(
        script.contains("$env:CARGO_MANIFEST_DIR = $package"),
        "{script}"
    );
    assert!(script.contains("WorkingDirectory = $package"), "{script}");
    assert!(
        script.contains(r"$env:READWYN_PRIVATE = 'C:\work\readwyn-private\0123'"),
        "{script}"
    );
    assert!(script.contains("'\"slow test\"'"), "{script}");
    assert!(
        script.contains(&format!("WaitForExit({})", LIMIT_MINUTES * 60 * 1000)),
        "{script}"
    );
    let add = script
        .find("Add-Content -Path $results -Value \"$label`t$status\"")
        .unwrap_or(usize::MAX);
    let report = script.find("$bad = @()").unwrap_or(0);
    assert!(add < report, "{script}");
    assert!(script.trim_end().ends_with("exit 0"), "{script}");
}

#[test]
fn a_run_without_arguments_gives_start_process_none() {
    let script = runner_script(&[], "4", "");
    assert!(script.contains("$testArgs = @()"), "{script}");
    assert!(script.contains("if ($testArgs.Count -gt 0)"), "{script}");
}

#[test]
fn the_label_is_the_file_name_without_exe() {
    assert_eq!(
        label("/var/target-windows/x86_64-pc-windows-msvc/debug/deps/window-9f.exe"),
        "window-9f"
    );
}

#[test]
fn the_plan_leaves_out_the_window_tests_of_ryn_ui() {
    let ui = "/work/readwyn/crates/ryn-ui";
    let deps = "/var/target-windows/x86_64-pc-windows-msvc/debug/deps";
    let plan = plan(&[
        artifact(&format!("{deps}/window-9f.exe"), ui, true),
        artifact(&format!("{deps}/capture-1a.exe"), ui, true),
        artifact(&format!("{deps}/boundary-2b.exe"), ui, true),
        artifact(
            &format!("{deps}/window-3c.exe"),
            "/work/readwyn/crates/ryn-core",
            true,
        ),
    ]);
    let labels: Vec<&str> = plan.lines().filter_map(|l| l.split('\t').nth(2)).collect();
    assert_eq!(labels, ["boundary-2b", "window-3c"]);
}

#[test]
fn a_run_sets_require_all_and_writes_a_block_for_each_binary() {
    let script = runner_script(&[], "4", "");
    assert!(script.contains("$env:RYN_REQUIRE_ALL = \"1\""), "{script}");
    assert!(script.contains("$status = \"$($p.ExitCode)\""), "{script}");
    assert!(script.contains(&format!("\"{BLOCK}$label\"")), "{script}");
    assert!(script.contains("\"EXIT:$status\""), "{script}");
    assert!(script.contains("skipped: "), "{script}");
    assert!(script.contains(VERDICT), "{script}");
    assert!(script.contains("tests: $passed passed"), "{script}");
}

#[test]
fn the_blocks_of_the_verdict_file_give_the_log_of_each_binary() {
    let text = "\u{feff}stray line\r\n==== ryn_core-1a\r\nEXIT:0\r\ntest result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s\r\n==== window-9f\r\nEXIT:0\r\nwindow: skipped: this test opens windows\r\n==== empty-2b\r\n";
    let blocks = blocks(text);
    assert_eq!(blocks.len(), 3);
    assert_eq!(blocks[0].0, "ryn_core-1a");
    assert_eq!(
        blocks[0].1,
        "EXIT:0\ntest result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s\n"
    );
    assert_eq!(blocks[1].0, "window-9f");
    assert!(blocks[1].1.contains("window: skipped:"));
    assert_eq!(blocks[2], ("empty-2b".to_owned(), String::new()));
    assert!(super::blocks("").is_empty());
}

const OK3: &str =
    "test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s";
const OK0: &str =
    "test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s";

#[test]
fn a_run_passes_if_each_binary_passes_and_a_test_passed() {
    let text = format!("==== a-1\nEXIT:0\n{OK3}\n==== b-2\nEXIT:0\n{OK0}\n");
    let (status, line) = verdict(0, &text);
    assert_eq!(status, 0, "{line}");
    assert!(line.contains("3 tests passed"), "{line}");
}

#[test]
fn a_run_fails_on_each_binary_that_did_not_pass() {
    for (block, why) in [
        (format!("EXIT:101\n{OK3}"), "exited with 101"),
        (format!("EXIT:TIMEOUT\n{OK3}"), "TIMEOUT"),
        ("EXIT:HANG".to_owned(), "HANG"),
        ("EXIT:0".to_owned(), "no test ran"),
        (format!("EXIT:0\n{OK3}\nskipped: no 7zz"), "skipped"),
    ] {
        let text = format!("==== a-1\nEXIT:0\n{OK3}\n==== b-2\n{block}\n");
        let (status, line) = verdict(0, &text);
        assert_eq!(status, 1, "{block}: {line}");
        assert!(line.contains("b-2"), "{block}: {line}");
        assert!(line.contains(why), "{block}: {line}");
    }
}

#[test]
fn a_run_that_ran_nothing_fails() {
    assert_eq!(verdict(0, "").0, 1);
    let (status, line) = verdict(0, &format!("==== a-1\nEXIT:0\n{OK0}\n"));
    assert_eq!(status, 1, "{line}");
}

#[test]
fn a_run_fails_if_the_job_failed() {
    let (status, line) = verdict(1, &format!("==== a-1\nEXIT:0\n{OK3}\n"));
    assert_eq!(status, 1, "{line}");
}

#[test]
fn a_run_leaves_out_the_tests_that_need_cargo() {
    let args = test_args(&["crash::".to_owned()]);
    assert_eq!(args[0], "crash::");
    for name in NEEDS_CARGO {
        let at = args.iter().position(|a| a == name).unwrap_or(0);
        assert!(at > 0 && args[at - 1] == "--skip", "{args:?}");
    }
}

#[test]
fn a_new_run_stops_the_test_job_of_an_earlier_run_before_it_removes_its_results() {
    let script = reset_script();
    let at = |text: &str| {
        script
            .find(text)
            .unwrap_or_else(|| panic!("no {text}: {script}"))
    };
    let remove = at("Remove-Item");
    assert!(at("ryn-job-test-*") < remove, "{script}");
    assert!(at("taskkill.exe /T /F /PID") < remove, "{script}");
    assert!(at("Stop-ScheduledTask") < remove, "{script}");
}
