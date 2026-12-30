#![cfg(unix)]

use std::path::Path;
use std::process::Command;

use ryn_test_rules::{private, script, tree};

#[test]
fn the_script_names_the_private_files_of_its_own_checkout() {
    let Some(root) = tree::source_tree() else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let path = |name: &str| dir.path().join(name);
    let commit = "a".repeat(40);
    let files = path("data/readwyn-private").join(&commit);
    for folder in [
        path("home/.cargo/bin"),
        path("worktree/tools"),
        files.clone(),
    ] {
        std::fs::create_dir_all(folder).unwrap();
    }
    for file in ["worktree/Cargo.toml", "worktree/AGENTS.md"] {
        std::fs::write(path(file), "").unwrap();
    }
    std::fs::write(files.join("AGENTS.md"), "").unwrap();
    std::fs::write(path("worktree").join(private::COMMIT_FILE), &commit).unwrap();
    let script = path("worktree/tools/private-files");
    script::copy(&root.join("tools/private-files"), &script);
    script::write(
        &path("home/.cargo/bin/cargo"),
        &format!(
            "#!/bin/sh\nwhile [ \"$1\" != -- ]; do shift; done\nshift\nexec '{}' \"$@\"\n",
            env!("CARGO_BIN_EXE_ryn-private-files")
        ),
    );
    let output = Command::new(script)
        .arg("path")
        .env("HOME", path("home"))
        .env("XDG_DATA_HOME", path("data"))
        .env_remove(private::VARIABLE)
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        files.to_string_lossy(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn a_script_that_starts_a_tool_names_its_own_checkout() {
    let Some(root) = tree::source_tree() else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let path = |name: &str| dir.path().canonicalize().unwrap().join(name);
    for folder in ["home/.cargo/bin", "worktree/tools"] {
        std::fs::create_dir_all(path(folder)).unwrap();
    }
    script::write(
        &path("home/.cargo/bin/cargo"),
        &format!("#!/bin/sh\necho \"${}\"\n", tree::TOOL_VARIABLE),
    );
    let programs = format!(
        "{}:{}",
        path("home/.cargo/bin").display(),
        std::env::var("PATH").unwrap()
    );
    let mut faults = Vec::new();
    for name in [
        "fetch-linux-sysroot",
        "fuzz",
        "make-comics",
        "pdf-baseline",
        "private-files",
        "view-boards",
    ] {
        let script = path("worktree/tools").join(name);
        script::copy(&root.join("tools").join(name), &script);
        let output = Command::new(script)
            .env("HOME", path("home"))
            .env("PATH", &programs)
            .env_remove(tree::TOOL_VARIABLE)
            .output()
            .unwrap();
        let named = String::from_utf8_lossy(&output.stdout);
        if Path::new(named.trim()) != path("worktree") {
            faults.push(format!(
                "{name}: {named}{}",
                String::from_utf8_lossy(&output.stderr)
            ));
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}

#[cfg(target_os = "linux")]
fn measured(limit: Option<&str>, daily: &str, loops: u32, status: u32) -> (Option<i32>, String) {
    let lists = [("land-tool/src/daily.rs", daily)];
    measured_with(&lists, "0.00", limit, loops, status)
}

/// `lists`: the text of files below `tools/`.
#[cfg(target_os = "linux")]
fn measured_with(
    lists: &[(&str, &str)],
    load: &str,
    limit: Option<&str>,
    loops: u32,
    status: u32,
) -> (Option<i32>, String) {
    let root = tree::source_tree().expect("the tree of the tests");
    let dir = tempfile::tempdir().unwrap();
    script::copy(&root.join("tools/test-cpu"), &dir.path().join("test-cpu"));
    std::fs::create_dir_all(dir.path().join("land-tool/src")).unwrap();
    let empty = ["land-tool/src/daily.rs", "test-cpu.levels", "test-cpu.over"].map(|n| (n, ""));
    for (name, text) in empty.iter().chain(lists) {
        std::fs::write(dir.path().join(name), text).unwrap();
    }
    std::fs::write(dir.path().join("load"), format!("{load} 0.00 0.00 1/1 1\n")).unwrap();
    let work = format!("i=0; while [ $i -lt {loops} ]; do i=$((i+1)); done; exit {status}");
    let mut command = Command::new(dir.path().join("test-cpu"));
    command
        .args(["sh", "-c", &work])
        .env("RYN_TEST_CPU", dir.path())
        .env("RYN_TEST_LOAD", dir.path().join("load"))
        .env("NEXTEST_BINARY_ID", "ryn-core::checks")
        .env("NEXTEST_TEST_NAME", "one::test")
        .env("NEXTEST_TEST_GLOBAL_SLOT", "3")
        .env_remove("RYN_TEST_CPU_LIMIT");
    if let Some(limit) = limit {
        command.env("RYN_TEST_CPU_LIMIT", limit);
    }
    let out = command.output().unwrap();
    let line = std::fs::read_to_string(dir.path().join("tests-3")).unwrap();
    assert!(line.starts_with("ryn-core::checks\tone::test\t"), "{line}");
    let text = String::from_utf8_lossy(&out.stderr).into_owned();
    (out.status.code(), text)
}

/// About 10 ms of CPU.
#[cfg(target_os = "linux")]
const SOME_WORK: u32 = 6_000;

#[cfg(target_os = "linux")]
#[test]
fn a_test_over_the_cpu_limit_fails_with_its_time_and_the_limit() {
    let (status, text) = measured(Some("2"), "", SOME_WORK, 0);
    assert_eq!(status, Some(1), "{text}");
    assert!(text.contains("the limit is 2 ms"), "{text}");
}

#[cfg(target_os = "linux")]
#[test]
fn a_test_has_the_limit_of_its_level_until_it_is_in_the_list_of_the_tests_over_it() {
    let level = |names: &str| format!("# The levels\n2 {names}\n");
    let gate = |lists: &[(&str, &str)]| measured_with(lists, "0.00", Some("60000"), SOME_WORK, 0);
    let of_the_test = level("ryn-core::checks one::*");
    let (status, text) = gate(&[("test-cpu.levels", &of_the_test)]);
    assert_eq!(status, Some(1), "{text}");
    assert!(text.contains("the limit is 2 ms"), "{text}");
    let of_another = level("ryn-core::checks two::*");
    let (status, text) = gate(&[("test-cpu.levels", &of_another)]);
    assert_eq!(status, Some(0), "{text}");
    let over = ("test-cpu.over", "ryn-core::checks one::test\n");
    let (status, text) = gate(&[("test-cpu.levels", &of_the_test), over]);
    assert_eq!(status, Some(0), "{text}");
}

#[cfg(target_os = "linux")]
#[test]
fn a_loaded_server_raises_the_cpu_limit() {
    let (status, text) = measured_with(&[], "1000000.00", Some("2"), SOME_WORK, 0);
    assert_eq!(status, Some(0), "{text}");
}

#[cfg(target_os = "linux")]
#[test]
fn a_test_below_the_cpu_limit_or_of_the_daily_set_keeps_its_result() {
    assert_eq!(measured(Some("60000"), "", SOME_WORK, 0).0, Some(0));
    assert_eq!(measured(None, "", SOME_WORK, 0).0, Some(0));
    let entry = r#"" | (binary_id(ryn-core::checks) & test(=one::test))","#;
    assert_eq!(measured(Some("2"), entry, SOME_WORK, 0).0, Some(0));
    let other = entry.replace("one::test", "one::test_two");
    assert_eq!(measured(Some("2"), &other, SOME_WORK, 0).0, Some(1));
    assert_eq!(measured(Some("2"), "", SOME_WORK, 7).0, Some(7));
}
