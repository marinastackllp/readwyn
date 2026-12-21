use super::*;

#[test]
fn the_files_to_remove_are_paths_of_the_tree() {
    assert_eq!(
        removal_lines(&["a/b.rs".to_owned(), "c.txt".to_owned()]),
        "/work/readwyn/a/b.rs\n/work/readwyn/c.txt\n"
    );
}

#[test]
fn the_tests_leave_out_the_crates_of_the_desktop() {
    let args = default_args("test");
    assert!(args.contains(&"ryn-ui".to_owned()));
    assert!(args.contains(&"ryn-library3d".to_owned()));
    assert_eq!(default_args("clippy"), ["--workspace", "--all-targets"]);
}

#[test]
fn each_argument_of_bash_is_a_literal() {
    assert_eq!(
        bash_line("cargo", &["test".to_owned(), "it's".to_owned()]),
        r"cargo 'test' 'it'\''s'"
    );
}

#[test]
fn the_tests_skip_what_needs_a_desktop_session_or_a_user_other_than_root() {
    let args = default_args("test");
    let skips: Vec<&String> = args.iter().skip_while(|a| *a != "--").collect();
    assert_eq!(skips[0], "--");
    for name in SKIPPED_IN_THE_CONTAINER {
        assert!(args.iter().any(|a| a == name), "{name}");
    }
}

#[test]
fn a_job_of_the_container_runs_apart_from_the_exec_and_writes_its_status_last() {
    let start = job_start("ryn-job-7", "cd /work/readwyn && cargo 'test'");
    assert!(start.starts_with("mkdir -p /work/jobs && rm -f /work/jobs/ryn-job-7.done"));
    assert!(start.contains("setsid nohup bash -c"));
    assert!(start.contains("> /work/jobs/ryn-job-7.log 2>&1"));
    assert!(start.contains("echo $? > /work/jobs/ryn-job-7.done"));
    assert!(start.ends_with("< /dev/null > /dev/null 2>&1 &"));
}

/// The tests of the build VM of Windows leave out the 3D crates: they draw with WARP and
/// take hours. `test -p ryn-render3d` runs them when they are named.
#[test]
fn the_windows_tests_leave_out_the_crates_that_draw_on_the_gpu() {
    let args = windows_test_args();
    assert_eq!(args[0], "--workspace");
    for name in GPU_CRATES {
        let at = args.iter().position(|a| a == name).expect(name);
        assert_eq!(args[at - 1], "--exclude");
    }
    assert!(!args.contains(&"ryn-ui".to_owned()));
}

/// `tools/readwyn-linux box` writes the same tree with rsync. Before each sync, the list of
/// sums in the container is made again from the files there, so a file that `box` changed
/// is sent again and not taken as unchanged (`docs/platforms/vm-windows.md`, "The Linux check
/// container").
#[test]
fn the_sums_of_the_container_come_from_its_files() {
    let script = real_sums_script();
    assert!(script.contains(&format!("cd {TREE}")), "{script}");
    assert!(script.contains("sha256sum"), "{script}");
    assert!(script.contains(SUMS_FILE), "{script}");
}

#[cfg(target_os = "linux")]
#[test]
fn a_file_changed_behind_the_sync_gets_its_new_sum_and_a_missing_file_leaves_the_list() {
    let dir = std::env::temp_dir().join(format!("ryn-real-sums-{}", std::process::id()));
    let tree = dir.join("tree");
    std::fs::create_dir_all(tree.join("a b")).unwrap();
    std::fs::write(tree.join("kept.rs"), "kept").unwrap();
    std::fs::write(tree.join("a b/changed.rs"), "new").unwrap();
    let sums = dir.join("tree.sums");
    let zero = "0".repeat(64);
    let kept = crate::sync::file_sum(&tree.join("kept.rs")).unwrap();
    std::fs::write(
        &sums,
        format!("{kept} kept.rs\n{zero} a b/changed.rs\n{zero} gone.rs\n"),
    )
    .unwrap();
    let script = real_sums_script()
        .replace(TREE, tree.to_str().unwrap())
        .replace(SUMS_FILE, sums.to_str().unwrap());
    let status = std::process::Command::new("bash")
        .arg("-c")
        .arg(&script)
        .status()
        .unwrap();
    assert!(status.success());
    let real = crate::sync::parse_sums(&std::fs::read_to_string(&sums).unwrap());
    assert_eq!(real.get("kept.rs"), Some(&kept));
    assert_eq!(
        real.get("a b/changed.rs"),
        Some(&crate::sync::file_sum(&tree.join("a b/changed.rs")).unwrap())
    );
    assert!(!real.contains_key("gone.rs"));
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A command of a job can end with `exit` and span lines: its whole output goes to the log,
/// and its status still reaches the status file. Without a subshell, `exit` ended the shell
/// of the job before it wrote the status, and the driver waited for ever. It runs bash, so it
/// runs where the driver runs: on a Mac or on Linux.
#[cfg(unix)]
#[test]
fn a_job_writes_the_status_of_a_command_that_exits_and_the_output_of_each_line() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("job.log");
    let done = dir.path().join("job.done");
    let body = job_body(
        "echo first\necho second\nexit 3",
        log.to_str().unwrap(),
        done.to_str().unwrap(),
    );
    let status = std::process::Command::new("bash")
        .args(["-c", &body])
        .status()
        .unwrap();
    assert!(status.success() || status.code() == Some(3));
    assert_eq!(std::fs::read_to_string(&done).unwrap().trim(), "3");
    assert_eq!(std::fs::read_to_string(&log).unwrap(), "first\nsecond\n");
}

/// A cargo command of the container finds the private files of the tree (the test books) by
/// the variable `READWYN_PRIVATE`.
#[test]
fn a_cargo_command_of_the_container_gets_the_folder_of_the_private_files() {
    let script = cargo_script(&["test".to_owned()], "/work/readwyn-private/0123");
    assert!(script.starts_with("cd /work/readwyn && "), "{script}");
    assert!(
        script.ends_with(" READWYN_PRIVATE=/work/readwyn-private/0123 cargo 'test'"),
        "{script}"
    );
}
