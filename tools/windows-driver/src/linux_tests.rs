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
    let (_, args) = default_command("test");
    assert!(args.contains(&"ryn-ui".to_owned()));
    assert!(args.contains(&"ryn-library3d".to_owned()));
    let clippy = ["--workspace", "--all-targets"].map(str::to_owned);
    assert_eq!(default_command("clippy"), ("clippy", clippy.to_vec()));
}

#[test]
fn each_argument_of_bash_is_a_literal() {
    assert_eq!(
        bash_line("cargo", &["test".to_owned(), "it's".to_owned()]),
        r"cargo 'test' 'it'\''s'"
    );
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

#[test]
fn the_sums_of_the_container_come_from_its_files() {
    let script = real_sums_script();
    assert!(script.contains(&format!("cd {TREE}")), "{script}");
    assert!(script.contains("sha256sum"), "{script}");
    assert!(script.contains(SUMS_FILE), "{script}");
}

#[cfg(target_os = "linux")]
fn real_sums(tree: &std::path::Path, sums: &std::path::Path) -> crate::sync::Sums {
    let script = real_sums_script()
        .replace(SUMS_FILE, sums.to_str().unwrap())
        .replace(TREE, tree.to_str().unwrap());
    let status = std::process::Command::new("bash")
        .arg("-c")
        .arg(&script)
        .status()
        .unwrap();
    assert!(status.success());
    crate::sync::parse_sums(&std::fs::read_to_string(sums).unwrap_or_default())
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
    let real = real_sums(&tree, &sums);
    assert_eq!(real.get("kept.rs"), Some(&kept));
    assert_eq!(
        real.get("a b/changed.rs"),
        Some(&crate::sync::file_sum(&tree.join("a b/changed.rs")).unwrap())
    );
    assert!(!real.contains_key("gone.rs"));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[cfg(target_os = "linux")]
#[test]
fn a_file_that_another_tool_put_into_the_tree_goes_and_an_ignored_file_stays() {
    let dir = tempfile::tempdir().unwrap();
    let tree = dir.path().join("tree");
    let sums = dir.path().join("tree.sums");
    for (path, text) in [
        (".gitignore", "/target\n/.tools\n/vendor/gpui/target/\n"),
        ("kept.rs", "kept"),
        ("a b/stale.rs", "stale"),
        (".tools/espeak", "tool"),
        ("target/debug/build", "build"),
        ("target/ryn-convert-cache/writer-1", "cache"),
        ("vendor/gpui/target/build", "build"),
    ] {
        let file = tree.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }
    let sent: crate::sync::Sums = [".gitignore", "kept.rs", "target/ryn-convert-cache/writer-1"]
        .map(|path| {
            let sum = crate::sync::file_sum(&tree.join(path)).unwrap();
            (path.to_owned(), sum)
        })
        .into();
    let stale = crate::sync::Plan {
        send: Vec::new(),
        remove: vec!["a b/stale.rs".to_owned()],
    };
    std::fs::write(&sums, crate::sync::render_sums(&sent)).unwrap();
    assert_eq!(crate::sync::plan(&real_sums(&tree, &sums), &sent), stale);
    std::fs::remove_file(&sums).unwrap();
    let remove = crate::sync::plan(&real_sums(&tree, &sums), &sent).remove;
    assert_eq!(remove, stale.remove);
}

#[cfg(target_os = "linux")]
#[test]
fn a_sync_leaves_no_folder_of_a_crate_that_the_checkout_does_not_have() {
    let dir = tempfile::tempdir().unwrap();
    let work = dir.path().to_str().unwrap();
    let tree = dir.path().join("readwyn");
    for path in ["crates/a/Cargo.toml", "crates/gone/src/lib.rs"] {
        let file = tree.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, "x").unwrap();
    }
    std::fs::create_dir_all(tree.join("target/empty")).unwrap();
    let tar = std::fs::File::create(dir.path().join("sync.tar")).unwrap();
    tar::Builder::new(tar).into_inner().unwrap();
    let remove = removal_lines(&["crates/gone/src/lib.rs".to_owned()]);
    std::fs::write(
        dir.path().join("sync-remove.txt"),
        remove.replace(TREE, tree.to_str().unwrap()),
    )
    .unwrap();
    let status = std::process::Command::new("bash")
        .arg("-c")
        .arg(unpack_script().replace("/work", work))
        .status()
        .unwrap();
    assert!(status.success());
    assert!(!tree.join("crates/gone").exists());
    assert!(tree.join("crates/a/Cargo.toml").exists());
    assert!(tree.join("target/empty").is_dir());
}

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

#[test]
fn a_cargo_command_of_the_container_gets_the_folder_of_the_private_files() {
    for (sub, program) in [("build", "cargo 'build'"), ("test", "env ")] {
        let script = cargo_script(&[sub.to_owned()], "/work/readwyn-private/0123");
        assert!(script.starts_with("cd /work/readwyn && "), "{script}");
        let set = format!(" READWYN_PRIVATE=/work/readwyn-private/0123 {program}");
        assert!(script.contains(&set), "{script}");
    }
}

#[cfg(target_os = "linux")]
#[test]
fn a_job_lives_until_the_end_of_its_command() {
    let dir = tempfile::tempdir().unwrap();
    let id = format!("ryn-job-lives-{}", std::process::id());
    let state = || {
        let out = std::process::Command::new("bash")
            .args(["-c", &job_lives_script(&id)])
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let path = |end: &str| dir.path().join(format!("{id}.{end}")).display().to_string();
    let mut job = std::process::Command::new("bash")
        .args(["-c", &job_body("read -r _", &path("log"), &path("done"))])
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    assert_eq!(state(), "lives\n");
    drop(job.stdin.take());
    job.wait().unwrap();
    assert_eq!(state(), "gone\n");
}

#[cfg(target_os = "linux")]
#[test]
fn a_run_of_tests_in_the_container_requires_every_test() {
    let dir = tempfile::tempdir().unwrap();
    let cargo = dir.path().join("cargo");
    ryn_test_rules::script::write(
        &cargo,
        "#!/bin/sh\necho \"require=${RYN_REQUIRE_ALL:-no} $*\"\n",
    );
    let path = std::env::var("PATH").unwrap();
    let ran = |(sub, args): (&str, Vec<String>)| {
        let words: Vec<String> = [sub.to_owned()].into_iter().chain(args).collect();
        let script = cargo_script(&words, "/private").replace(TREE, dir.path().to_str().unwrap());
        let out = std::process::Command::new("bash")
            .args(["-c", &script])
            .env("PATH", format!("{}:{path}", dir.path().display()))
            .env_remove(ryn_test_rules::REQUIRE_ALL)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        String::from_utf8_lossy(&out.stdout).trim().to_owned()
    };
    let args = |words: &[&str]| words.iter().map(|w| (*w).to_owned()).collect();
    assert_eq!(
        ran(("test", args(&["-p", "ryn-server"]))),
        "require=1 test -p ryn-server"
    );
    let nextest = ran(("nextest", args(&["run", "-p", "ryn-server"])));
    assert!(nextest.starts_with("require=1 nextest run "), "{nextest}");
    assert!(nextest.contains("--profile container"), "{nextest}");
    let default = ran(default_command("test"));
    assert!(default.starts_with("require=1 nextest run "), "{default}");
    assert!(default.contains("--profile container"), "{default}");
    assert_eq!(
        ran(("build", args(&["-p", "ryn-app"]))),
        "require=no build -p ryn-app"
    );
}
