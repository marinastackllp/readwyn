use super::*;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_owned).collect()
}

#[test]
fn the_options_of_run_take_their_values_in_any_place() {
    let options = run_options(&words("linux read-continue --repeat 20 --fault K")).unwrap();
    assert_eq!(
        options,
        RunOptions {
            system: "linux".into(),
            ids: vec!["read-continue".into()],
            fault: Some("K".into()),
            repeat: 20,
            language: None,
            screen: None,
            slot_wait: None,
            save_home: None,
            homes: None,
        }
    );
    let options = run_options(&words("macos")).unwrap();
    assert_eq!(
        (options.ids.len(), options.repeat, options.fault),
        (0, 1, None)
    );
}

#[test]
fn a_wrong_system_count_or_option_is_an_error() {
    assert!(run_options(&words("windows")).is_err());
    assert!(run_options(&words("linux --repeat 0")).is_err());
    assert!(run_options(&words("linux --repeat")).is_err());
    assert!(run_options(&words("linux --fast")).is_err());
    assert!(run_options(&[]).is_err());
    assert!(run_options(&words("linux --language xx")).is_err());
    assert!(run_options(&words("linux --screen 1024")).is_err());
    assert!(run_options(&words("linux --screen 0x768")).is_err());
    assert!(run_options(&words("macos --screen 1024x768")).is_err());
    assert_eq!(
        run_options(&words("macos --language de")).unwrap().language,
        Some("de".into())
    );
}

#[test]
fn the_launchd_job_runs_the_guest_with_the_fault() {
    let options = run_options(&words("macos --fault K --language de")).unwrap();
    let args = guest_args("/x/read-continue.json", "/tmp/r", &options);
    let script = mac_job_script("read-continue-K-de-1", &args, "/tmp/r");
    assert!(
        script.contains("<string>--fault</string><string>K</string><string>--language</string><string>de</string>"),
        "{script}"
    );
    assert!(
        script.contains("launchctl bootstrap gui/501 /tmp/journeys-read-continue-K-de-1.plist"),
        "{script}"
    );
}

#[test]
fn the_linux_install_has_each_file_of_the_deb_at_its_path() {
    let cargo_toml = std::fs::read_to_string(repo().join("crates/ryn-app/Cargo.toml")).unwrap();
    let assets = deb_assets(&cargo_toml).unwrap();
    let targets: Vec<&str> = assets.iter().map(|(_, t, _)| t.as_str()).collect();
    for wanted in [
        "usr/bin/",
        "usr/lib/readwyn/",
        "usr/share/applications/",
        "usr/share/mime/packages/",
        "usr/lib/udev/rules.d/",
        "usr/share/icons/hicolor/scalable/apps/com.readwyn.Readwyn.svg",
    ] {
        assert!(targets.contains(&wanted), "{wanted} in {targets:?}");
    }
    let script = stage_script(&assets);
    for line in [
        "install -D -m 755 target/release/readwyn $root/usr/bin/readwyn",
        "install -D -m 755 target/release/readwyn-cli $root/usr/bin/readwyn-cli",
        "install -D -m 644 target/linux-packages/onnxruntime/libonnxruntime.so $root/usr/lib/readwyn/libonnxruntime.so",
        "install -D -m 755 target/linux-packages/espeak-ng/espeak-ng $root/usr/lib/readwyn/espeak-ng",
        "install -D -m 644 target/linux-packages/app/com.readwyn.Readwyn.desktop $root/usr/share/applications/com.readwyn.Readwyn.desktop",
        "install -D -m 644 linux/app/com.readwyn.Readwyn.xml $root/usr/share/mime/packages/com.readwyn.Readwyn.xml",
        "install -D -m 644 linux/app/60-readwyn-mtp.rules $root/usr/lib/udev/rules.d/60-readwyn-mtp.rules",
    ] {
        assert!(script.contains(line), "{line} in {script}");
    }
}

#[cfg(target_os = "linux")]
#[test]
fn the_stage_installs_the_onnx_runtime_and_the_espeak_of_this_tree_and_not_the_ones_of_before() {
    let dir = tempfile::tempdir().unwrap();
    let work = dir.path().display().to_string();
    let write = |path: &str, text: &str| {
        let file = dir.path().join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    };
    let runtime = ".tools/linux-sysroot/x86_64/onnxruntime";
    let espeak = ".tools/espeak/out";
    for file in [
        format!("{runtime}/libonnxruntime.so"),
        format!("{runtime}/LICENSE"),
        format!("{runtime}/ThirdPartyNotices.txt"),
        format!("{espeak}/container/espeak-ng"),
        format!("{espeak}/COPYING"),
        format!("{espeak}/SOURCE.txt"),
    ] {
        write(&file, "old");
    }
    ryn_test_rules::script::write(
        &dir.path().join(format!("{espeak}/container/espeak-ng")),
        "old",
    );
    std::fs::create_dir(dir.path().join("bin")).unwrap();
    ryn_test_rules::script::write(
        &dir.path().join("bin/cargo"),
        &format!(
            "#!/bin/sh\ncase \"$*\" in\n\
             *ryn-fetch-linux-sysroot*) printf new > '{work}/{runtime}/libonnxruntime.so' ;;\n\
             *espeak-build*) printf new > '{work}/{espeak}/container/espeak-ng' ;;\n\
             esac\n"
        ),
    );
    let assets = ["onnxruntime/libonnxruntime.so", "espeak-ng/espeak-ng"].map(|file| {
        (
            format!("../../target/linux-packages/{file}"),
            "usr/lib/readwyn/".to_owned(),
            "755".to_owned(),
        )
    });
    let script = stage_script(&assets)
        .replace(WORK_TREE, &work)
        .replace("/root/.cargo/bin", &format!("{work}/bin"));
    let mut stage = Command::new("bash");
    stage.args(["-c", &script]);
    call(&mut stage, None, CALL_LIMIT, "the stage").unwrap();
    for file in ["libonnxruntime.so", "espeak-ng"] {
        let staged = dir
            .path()
            .join("target/journeys-root/usr/lib/readwyn")
            .join(file);
        assert_eq!(std::fs::read_to_string(staged).unwrap(), "new", "{file}");
    }
}

#[test]
fn a_tally_with_a_failure_fails_and_one_without_a_run_does_not_run() {
    let folder = Path::new("/tmp/r");
    let mut tally = Tally::default();
    tally.add("a-1", Verdict::Pass, "PASS a", folder);
    assert_eq!(tally.finish(folder), Verdict::Pass);
    tally.add("a-2", Verdict::NotRun, "NOT RUN a", folder);
    assert_eq!(tally.finish(folder), Verdict::NotRun);
    tally.add("a-3", Verdict::Fail, "FAIL a", folder);
    assert_eq!(tally.finish(folder), Verdict::Fail);
}

/// The tree of a work container has no `.git`, so the test makes its own repository.
fn ignoring_repo() -> tempfile::TempDir {
    let repo = tempfile::tempdir().unwrap();
    let mut git = Command::new("git");
    git.arg("-C").arg(repo.path()).args(["init", "-q"]);
    call(&mut git, None, CALL_LIMIT, "git init").unwrap();
    std::fs::write(
        repo.path().join(".gitignore"),
        "/target\n/.tools\n/site/public/\n/vendor/gpui/target/\n",
    )
    .unwrap();
    repo
}

const TREE: &str = "journeys-tree-a";

fn vm_home(files: &[&str]) -> tempfile::TempDir {
    let home = tempfile::tempdir().unwrap();
    for file in files {
        let path = home.path().join(TREE).join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "x").unwrap();
    }
    home
}

fn in_vm(home: &Path, script: &str, input: Option<&[u8]>) -> Vec<u8> {
    let mut shell = Command::new("sh");
    shell.args(["-c", script]).env("HOME", home);
    call(&mut shell, input, CALL_LIMIT, "a script of the VM").unwrap()
}

fn prune(home: &Path, repo: &Path, tree: &[&str]) -> Vec<String> {
    let listed = in_vm(home, &mac_files_script(TREE), None);
    let sums: Vec<(String, String)> = tree.iter().map(|p| ("0".into(), (*p).into())).collect();
    let stale = stale_files(repo, &listed, &sums).unwrap();
    let list: Vec<u8> = stale.iter().flat_map(|p| p.bytes().chain([0])).collect();
    in_vm(home, &mac_remove_script(TREE), Some(&list));
    stale
}

#[test]
fn the_macos_sync_removes_each_file_that_the_tree_does_not_have() {
    let repo = ignoring_repo();
    let home = vm_home(&[
        "crates/a/lib.rs",
        "crates/old.rs",
        "crates/a/target/debug/x",
        "target/release/ryn-journeys",
        ".tools/zola",
        "site/public/index.html",
        "vendor/gpui/target/debug/y",
    ]);
    let mut stale = prune(home.path(), repo.path(), &["crates/a/lib.rs"]);
    stale.sort();
    assert_eq!(stale, ["crates/a/target/debug/x", "crates/old.rs"]);
    let tree = home.path().join(TREE);
    assert!(!tree.join("crates/old.rs").exists());
    assert!(tree.join("crates/a/lib.rs").exists());
    for kept in [
        "target/release/ryn-journeys",
        ".tools/zola",
        "site/public/index.html",
        "vendor/gpui/target/debug/y",
    ] {
        assert!(
            tree.join(kept).exists(),
            "{kept}: git ignores it, so it stays"
        );
    }
}

#[test]
fn the_macos_sync_removes_a_file_with_a_space_or_a_new_line_in_its_name() {
    let repo = ignoring_repo();
    let home = vm_home(&["crates/a b.rs", "crates/c\nd.rs", "crates/kept.rs"]);
    let mut stale = prune(home.path(), repo.path(), &["crates/kept.rs"]);
    stale.sort();
    assert_eq!(stale, ["crates/a b.rs", "crates/c\nd.rs"]);
    let tree = home.path().join(TREE);
    assert!(!tree.join("crates/a b.rs").exists());
    assert!(!tree.join("crates/c\nd.rs").exists());
    assert!(tree.join("crates/kept.rs").exists());
}

#[test]
fn the_macos_sync_leaves_no_folder_of_a_crate_that_the_tree_does_not_have() {
    let repo = ignoring_repo();
    let home = vm_home(&[
        "crates/a/Cargo.toml",
        "crates/gone/Cargo.toml",
        "crates/gone/src/a b/lib.rs",
        "target/release/x",
    ]);
    let tree = home.path().join(TREE);
    std::fs::create_dir_all(tree.join("target/release/empty")).unwrap();
    prune(home.path(), repo.path(), &["crates/a/Cargo.toml"]);
    assert!(!tree.join("crates/gone").exists());
    assert!(tree.join("crates/a/Cargo.toml").exists());
    assert!(tree.join("target/release/empty").is_dir());

    std::fs::create_dir_all(tree.join("crates/empty/src")).unwrap();
    assert!(prune(home.path(), repo.path(), &["crates/a/Cargo.toml"]).is_empty());
    assert!(!tree.join("crates/empty").exists());
}

#[test]
fn the_macos_sync_removes_nothing_from_a_tree_that_equals_the_commit() {
    let repo = ignoring_repo();
    let home = vm_home(&["crates/a.rs", "target/x"]);
    assert!(prune(home.path(), repo.path(), &["crates/a.rs"]).is_empty());
    let empty = tempfile::tempdir().unwrap();
    assert!(prune(empty.path(), repo.path(), &["crates/a.rs"]).is_empty());
}

#[test]
fn a_linux_run_can_set_the_screen_and_its_records_name_it() {
    let options = run_options(&words("linux navigate --screen 1024x768 --fault K")).unwrap();
    assert_eq!(options.screen.as_deref(), Some("1024x768"));
    let journey: Journey =
        serde_json::from_str(r#"{"id": "navigate", "about": "", "steps": [], "faults": {}}"#)
            .unwrap();
    assert_eq!(label(&journey, &options, 3), "navigate-K-1024x768-3");
    let script = screen_script("1024x768");
    assert!(script.contains("xrandr -s 1024x768\n"), "{script}");
    assert!(script.contains("= 1024x768 ]"), "{script}");
}

#[test]
fn the_programs_of_the_other_computer_go_beside_the_guest() {
    let programs: Vec<&str> = GUEST_PROGRAMS.iter().map(|(_, p)| *p).collect();
    assert_eq!(programs, ["ryn-journeys", "ryn-server", "ryn-check"]);
    assert_eq!(
        mac_guest_builds(&GUEST_PROGRAMS),
        "cargo build --release -p ryn-journeys --bin ryn-journeys >&2; \
         cargo build --release -p ryn-headless --bin ryn-server >&2; \
         cargo build --release -p ryn-client --bin ryn-check >&2"
    );
    let install = mac_install_script(&GUEST_PROGRAMS);
    assert!(install.contains("for program in ryn-journeys ryn-server ryn-check; do"));
    assert!(install.contains("cp target/release/$program"));
}

#[test]
fn only_a_journey_with_a_book_source_gets_the_check_build_and_the_publishing_tool() {
    let journey = |section: &str| {
        let text = format!(r#"{{"id": "x", "about": "", {section} "steps": []}}"#);
        let journey: Journey = serde_json::from_str(&text).unwrap();
        (journey, PathBuf::new())
    };
    let ships = journey("");
    let check = journey(r#""book_source": {"books": 3},"#);
    assert_eq!(
        AppBuild::each_of(std::slice::from_ref(&ships)),
        [AppBuild::Ships]
    );
    assert_eq!(guest_programs(std::slice::from_ref(&ships)), GUEST_PROGRAMS);
    let both = [check.clone(), ships, check];
    assert_eq!(AppBuild::each_of(&both), [AppBuild::Ships, AppBuild::Check]);
    let publish = ("ryn-publish-books", "ryn-publish-books");
    assert_eq!(guest_programs(&both).last(), Some(&publish));

    assert_eq!(AppBuild::Ships.cargo_args(), [""; 0]);
    assert_eq!(AppBuild::Check.cargo_args(), ["--features", "knobs"]);
    assert_ne!(AppBuild::Ships.linux_root(), AppBuild::Check.linux_root());
    let linux = linux_app_script(AppBuild::Check);
    assert!(linux.contains("tar -xzf /tmp/journeys-root-check.tgz -C /"));
    assert!(linux.contains("rm -f /tmp/journeys-root-check.tgz\n"));
    let mac = mac_app_script(AppBuild::Check);
    assert!(mac.contains("ditto target/dist-knobs/Readwyn.app /Applications/Readwyn.app"));
}

#[test]
fn a_run_that_left_state_is_not_run() {
    let line = "PASS fault-disk with fault D in 7.0 s".to_owned();
    assert_eq!(
        after_leftovers(Verdict::Pass, line.clone(), "x", Ok("clean\n".into())),
        (Verdict::Pass, line.clone())
    );
    let (verdict, removed) = after_leftovers(
        Verdict::Pass,
        line.clone(),
        "x",
        Ok("removed: the image\n".into()),
    );
    assert_eq!(verdict, Verdict::Pass);
    assert!(removed.contains("removed: the image"), "{removed}");
    let (verdict, left) = after_leftovers(
        Verdict::Pass,
        line.clone(),
        "x",
        Ok("left: the alias 127.0.0.2 of lo0\n".into()),
    );
    assert_eq!(verdict, Verdict::NotRun);
    assert!(
        left.starts_with("NOT RUN x (the run left in the VM: the alias"),
        "{left}"
    );
    let (verdict, failed) = after_leftovers(Verdict::Fail, line, "x", Err("ssh".into()));
    assert_eq!(verdict, Verdict::NotRun);
    assert!(
        failed.contains("the check of the leftovers failed: ssh"),
        "{failed}"
    );
}

#[test]
fn the_vm_hashes_its_own_files_like_the_tree() {
    let home = tempfile::tempdir().unwrap();
    let tree = home.path().join("journeys-tree-a");
    std::fs::create_dir_all(tree.join("crates/a b")).unwrap();
    std::fs::write(tree.join("crates/a b/lib.rs"), "pub fn a() {}\r\n").unwrap();
    std::fs::write(tree.join(".journeys-sums"), "old").unwrap();
    let mut shell = Command::new("sh");
    shell
        .args(["-c", &mac_sums_script("journeys-tree-a")])
        .env("HOME", home.path());
    let out = call(
        &mut shell,
        Some(b"crates/a b/lib.rs\ncrates/gone.rs\n"),
        CALL_LIMIT,
        "the sums of the VM",
    )
    .unwrap();
    let mut hash = Command::new("git");
    hash.args(["hash-object", "--no-filters"])
        .arg(tree.join("crates/a b/lib.rs"));
    let hash = call(&mut hash, None, CALL_LIMIT, "git hash-object").unwrap();
    let hash = String::from_utf8_lossy(&hash).trim().to_owned();
    assert_eq!(
        String::from_utf8_lossy(&out),
        format!("{hash} crates/a b/lib.rs\n")
    );
    assert!(!tree.join(".journeys-sums").exists());
}

#[test]
fn each_checkout_has_its_own_tree_with_the_shared_build() {
    assert_eq!(
        mac_tree_of(Path::new(
            "/home/u/.t3/worktrees/readwyn/sid-e0ac9647-01c9c32fa65c6696"
        )),
        "journeys-tree-sid-e0ac9647-01c9c32fa65c6696"
    );
    assert_eq!(
        mac_tree_of(Path::new("/Users/u/my tree")),
        "journeys-tree-my_tree"
    );
    let home = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(home.path().join("journeys/target/dist")).unwrap();
    std::fs::write(home.path().join("journeys/target/dist/a"), "built").unwrap();
    let script =
        mac_tree_script("journeys-tree-b", Path::new("/c/b"), "t3").replace("cp -c -R", "cp -R");
    for _ in 0..2 {
        let mut shell = Command::new("sh");
        shell.args(["-c", &script]).env("HOME", home.path());
        call(&mut shell, None, CALL_LIMIT, "the tree script").unwrap();
    }
    let tree = home.path().join("journeys-tree-b");
    assert_eq!(
        std::fs::read_link(tree.join(".tools")).unwrap(),
        home.path().join("journeys/.tools")
    );
    assert!(!tree.join("target").is_symlink());
    assert_eq!(
        std::fs::read_to_string(tree.join("target/dist/a")).unwrap(),
        "built"
    );
    assert!(!tree.join("target/target").exists());
    assert!(!tree.join("target.part").exists());
}

#[test]
fn each_send_marks_the_tree_with_its_checkout_for_the_cleanup() {
    use ryn_land::macos::space::{
        STAND_IN_MARKER, TREE_USE, Where, parse_probe, probe_script, stale_trees,
    };
    let home = tempfile::tempdir().unwrap();
    std::fs::write(home.path().join(STAND_IN_MARKER), "").unwrap();
    let checkout = tempfile::tempdir().unwrap();
    let path = checkout.path().join("my tree");
    std::fs::create_dir_all(&path).unwrap();
    let script = mac_tree_script("journeys-tree-b", &path, "t3").replace("cp -c -R", "cp -R");
    let mut shell = Command::new("sh");
    shell.args(["-c", &script]).env("HOME", home.path());
    call(&mut shell, None, CALL_LIMIT, "the tree script").unwrap();
    let mark = std::fs::read_to_string(home.path().join("journeys-tree-b").join(TREE_USE)).unwrap();
    assert!(
        mark.ends_with(&format!(" t3 {}\n", path.display())),
        "{mark:?}"
    );
    let place = Where::StandIn(home.path().to_path_buf());
    let mut shell = Command::new("sh");
    shell.args(["-c", &probe_script(&place)]);
    let out = call(&mut shell, None, CALL_LIMIT, "the probe").unwrap();
    let mut probe =
        parse_probe(&String::from_utf8_lossy(&out).replace("ryn-disk: free ", "ryn-disk: free 0"))
            .unwrap();
    assert_eq!(probe.trees.len(), 1);
    let used = probe.trees[0].1.clone().unwrap();
    assert_eq!(used.checkout, path.display().to_string());
    assert!(stale_trees(&probe, "t3", &|p| p.exists(), &[]).is_empty());
    std::fs::remove_dir(&path).unwrap();
    assert_eq!(
        stale_trees(&probe, "t3", &|p| p.exists(), &[]),
        ["journeys-tree-b"]
    );
    assert!(stale_trees(&probe, "t3", &|p| p.exists(), &["journeys-tree-b".into()]).is_empty());
    probe.trees[0].1.as_mut().unwrap().host = "mac".into();
    assert!(stale_trees(&probe, "t3", &|p| p.exists(), &[]).is_empty());
}

#[test]
fn a_new_tree_starts_as_a_clone_of_the_tree_of_another_checkout() {
    let home = tempfile::tempdir().unwrap();
    let other = home.path().join("journeys-tree-a");
    std::fs::create_dir_all(other.join("crates/x/src")).unwrap();
    std::fs::create_dir_all(other.join("target/release")).unwrap();
    std::fs::write(other.join("Cargo.toml"), "[workspace]").unwrap();
    std::fs::write(other.join(".gitignore"), "target").unwrap();
    std::fs::write(other.join("crates/x/src/lib.rs"), "pub fn x() {}").unwrap();
    std::fs::write(other.join("target/release/app"), "other build").unwrap();
    let script =
        mac_tree_script("journeys-tree-b", Path::new("/c/b"), "t3").replace("cp -c -R", "cp -R");
    let mut shell = Command::new("sh");
    shell.args(["-c", &script]).env("HOME", home.path());
    call(&mut shell, None, CALL_LIMIT, "the tree script").unwrap();
    let tree = home.path().join("journeys-tree-b");
    assert_eq!(
        std::fs::read_to_string(tree.join("crates/x/src/lib.rs")).unwrap(),
        "pub fn x() {}"
    );
    assert!(tree.join(".gitignore").exists());
    assert!(!tree.join("target/release/app").exists());
    assert!(tree.join("target/.journeys-seeded").exists());
    std::fs::remove_file(tree.join("crates/x/src/lib.rs")).unwrap();
    let mut shell = Command::new("sh");
    shell.args(["-c", &script]).env("HOME", home.path());
    call(&mut shell, None, CALL_LIMIT, "the tree script").unwrap();
    assert!(!tree.join("crates/x/src/lib.rs").exists());
}

#[test]
fn one_hold_of_the_macos_vm_for_a_run_lasts_20_minutes_at_most() {
    assert!(RUN_WORK_LIMIT + 4 * CLEANUP_LIMIT < Duration::from_secs(20 * 60));
    assert!(JOURNEY_LIMIT + GUEST_MARGIN + Duration::from_secs(60) <= RUN_WORK_LIMIT);
}

#[test]
fn the_files_sent_to_the_mac_get_the_time_of_the_unpack() {
    let script = mac_untar_script("journeys-tree-a");
    assert!(script.contains("tar xzmf - "), "{script}");
}

#[test]
fn the_macos_sync_removes_the_files_that_this_tree_has_not() {
    let old = [
        "h1 Cargo.toml",
        "h2 crates/new/Cargo.toml",
        "h3 docs/a b.md",
    ]
    .map(str::to_owned)
    .into_iter()
    .collect();
    let sums = vec![("h9".to_owned(), "Cargo.toml".to_owned())];
    assert_eq!(
        gone_paths(&old, &sums),
        ["crates/new/Cargo.toml", "docs/a b.md"]
    );
}

fn gone_of(line: &str) -> Vec<String> {
    let old = [line.to_owned()].into_iter().collect();
    gone_paths(&old, &[("h9".to_owned(), "Cargo.toml".to_owned())])
}

#[test]
fn the_macos_sync_never_removes_an_empty_path() {
    assert!(gone_of("h1 ").is_empty());
}

#[test]
fn the_macos_sync_never_removes_a_path_from_the_root() {
    assert!(gone_of("h1 /Users/admin/journeys-images/kobo-libra-colour.img").is_empty());
}

#[test]
fn the_macos_sync_never_removes_a_path_with_a_parent_part() {
    assert!(gone_of("h1 crates/../../journeys-images/kindle-classic.img").is_empty());
    assert!(gone_of("h1 ..").is_empty());
    assert_eq!(gone_of("h1 tools/..notes.txt"), ["tools/..notes.txt"]);
}

#[test]
fn a_run_that_did_not_run_shows_the_line_that_the_repair_tool_reads() {
    let why = "incus: exit 1\nno such instance";
    let line = crate::batch::not_run_summary("first-books", why);
    assert_eq!(
        Tally::shown("first-books-2", &line),
        "first-books-2: NOT RUN first-books (incus: exit 1; no such instance)"
    );
    assert_eq!(
        Tally::shown("first-books-2", &line),
        crate::batch::not_run_line("first-books-2", "first-books", why)
    );
}

#[test]
fn a_run_whose_record_did_not_come_keeps_its_verdict_and_its_reason_in_its_line() {
    let options = run_options(&words("linux")).unwrap();
    let line = "FAIL gate at step \"quit\" in 3.0 s: no page".to_owned();
    let pulled = Err("incus file pull -r: exit status: 1\nError: connection reset\n".to_owned());
    let (_, line) = after_pull(&options, Verdict::Fail, Path::new("/tmp/r"), line, pulled);
    let shown = Tally::shown("gate-1", &line);
    assert_eq!(
        shown,
        "gate-1: FAIL gate at step \"quit\" in 3.0 s: no page \
         (no record: incus file pull -r: exit status: 1; Error: connection reset)"
    );
    let lines = ryn_land::journey::journey_lines(&shown);
    assert_eq!(lines.len(), 1, "{shown}");
    assert_eq!(lines[0].id, "gate");
    assert_eq!(lines[0].verdict, ryn_land::journey::Verdict::Fail);
}

#[test]
fn a_reason_of_more_than_one_line_stays_in_the_line_of_the_run() {
    assert_eq!(
        Tally::shown("gate-1", "FAIL gate: the page is\n\n  not there\n"),
        "gate-1: FAIL gate: the page is; not there"
    );
    assert_eq!(
        Tally::shown("gate-1", "\n"),
        "gate-1: no answer of the guest"
    );
}

#[cfg(unix)]
fn sixty_nine(dir: &Path, closed: bool) -> String {
    let line = if closed {
        "  closed since 2026-12-19 08:00:00 UTC (1 min) by user@machine: a test"
    } else {
        "  box-1  free"
    };
    let program = dir.join("dc-lease");
    ryn_test_rules::script::write(
        &program,
        &format!(
            "#!/bin/sh\necho \"$1 $2\" >> '{calls}'\n\
             [ \"$1\" = status ] && {{ echo \"$2:\"; echo '{line}'; exit 0; }}\n\
             echo 'the message of dc-lease' >&2\nexit 69\n",
            calls = dir.join("calls").display()
        ),
    );
    program.display().to_string()
}

#[cfg(unix)]
fn calls_of(dir: &Path) -> Vec<String> {
    std::fs::read_to_string(dir.join("calls"))
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

#[cfg(unix)]
#[test]
fn a_command_under_a_closed_pool_gives_the_note_of_the_owner_and_other_statuses_do_not() {
    let ends = |code: i32| {
        let mut command = Command::new("sh");
        command.args([
            "-c",
            &format!("echo the message of dc-lease >&2; exit {code}"),
        ]);
        command
    };
    let limit = Duration::from_secs(10);
    let closed = tempfile::tempdir().unwrap();
    let program = sixty_nine(closed.path(), true);
    let error = call_under(
        Some((&program, "readwyn-linux")),
        &mut ends(ryn_land::lease::CLOSED),
        None,
        limit,
        "the build of readwyn",
        None,
    )
    .unwrap_err()
    .text();
    assert_eq!(
        error,
        "the build of readwyn: the owner closed the pool readwyn-linux: no claim again \
         (dc-lease status readwyn-linux)"
    );
    assert_eq!(calls_of(closed.path()), ["status readwyn-linux"]);
    let open = tempfile::tempdir().unwrap();
    let open_program = sixty_nine(open.path(), false);
    for (lease, code) in [
        (Some((program.as_str(), "readwyn-linux")), 1),
        (None, ryn_land::lease::CLOSED),
        (
            Some((open_program.as_str(), "readwyn-linux")),
            ryn_land::lease::CLOSED,
        ),
    ] {
        let error = call_under(lease, &mut ends(code), None, limit, "x", None)
            .unwrap_err()
            .text();
        assert!(error.contains("the message of dc-lease"), "{error}");
        assert!(!error.contains("the owner closed"), "{error}");
    }
}

#[cfg(unix)]
#[test]
fn a_run_under_a_closed_pool_of_the_desktop_vm_gives_the_note_of_the_owner_after_one_claim() {
    let dir = tempfile::tempdir().unwrap();
    let program = sixty_nine(dir.path(), true);
    let run = dir.path().join("run");
    std::fs::create_dir_all(&run).unwrap();
    let error = under_lease(&program, LINUX_DESKTOP_POOL, &[], &run, None).unwrap_err();
    assert_eq!(error, closed_note(LINUX_DESKTOP_POOL));
    assert!(error.starts_with("the owner closed the pool "), "{error}");
    assert_eq!(
        calls_of(dir.path()),
        [
            format!("run {LINUX_DESKTOP_POOL}"),
            format!("status {LINUX_DESKTOP_POOL}")
        ]
    );
    let open = tempfile::tempdir().unwrap();
    let program = sixty_nine(open.path(), false);
    let error = under_lease(&program, LINUX_DESKTOP_POOL, &[], &run, None).unwrap_err();
    assert!(error.contains("wrote no verdict"), "{error}");
}

#[test]
fn a_failed_step_of_the_build_keeps_its_whole_error_in_the_run_folder() {
    let run = tempfile::tempdir().unwrap();
    let keep = run.path().join(BUILD_ERROR);
    let mut stage = Command::new("sh");
    stage.args([
        "-c",
        "echo the cause of the failure >&2; for i in $(seq 1 30); do echo line $i >&2; done; \
         exit 1",
    ]);
    let error = call_under(
        None,
        &mut stage,
        None,
        Duration::from_secs(10),
        "the stage of the deb content",
        Some(&keep),
    )
    .unwrap_err()
    .text();
    assert!(
        error.starts_with("the stage of the deb content: exit status: 1\n"),
        "{error}"
    );
    assert!(!error.contains("the cause of the failure"), "{error}");
    assert!(error.ends_with("line 30"), "{error}");
    let kept = std::fs::read_to_string(&keep).unwrap();
    assert!(
        kept.starts_with("the stage of the deb content: exit status: 1\n"),
        "{kept}"
    );
    assert!(
        kept.contains("the cause of the failure\nline 1\n"),
        "{kept}"
    );
    assert!(kept.ends_with("line 30\n"), "{kept}");
    let mut pass = Command::new("sh");
    pass.args(["-c", "echo no error >&2"]);
    let other = run.path().join("other.log");
    call_under(
        None,
        &mut pass,
        None,
        Duration::from_secs(10),
        "a build",
        Some(&other),
    )
    .unwrap();
    assert!(!other.exists());
}

#[test]
fn without_another_tree_a_new_tree_starts_as_a_clone_of_the_tree_of_the_check() {
    let home = tempfile::tempdir().unwrap();
    let check = home.path().join("readwyn-check/tree");
    std::fs::create_dir_all(check.join("crates/x/src")).unwrap();
    std::fs::write(check.join("Cargo.toml"), "[workspace]").unwrap();
    std::fs::write(check.join("crates/x/src/lib.rs"), "pub fn x() {}").unwrap();
    let script =
        mac_tree_script("journeys-tree-b", Path::new("/c/b"), "t3").replace("cp -c -R", "cp -R");
    let mut shell = Command::new("sh");
    shell.args(["-c", &script]).env("HOME", home.path());
    call(&mut shell, None, CALL_LIMIT, "the tree script").unwrap();
    let tree = home.path().join("journeys-tree-b");
    assert!(tree.join("crates/x/src/lib.rs").exists());
    assert!(tree.join("Cargo.toml").exists());
    assert!(tree.join("target/.journeys-seeded").exists());
}

#[cfg(unix)]
fn busy_pool(dir: &Path) -> String {
    let program = dir.join("dc-lease");
    ryn_test_rules::script::write(
        &program,
        &format!(
            "#!/bin/sh\necho \"$1 $2\" >> '{calls}'\n\
             [ \"$1\" = claim ] && exec sleep 60\nexit 1\n",
            calls = dir.join("calls").display()
        ),
    );
    program.display().to_string()
}

#[cfg(unix)]
#[test]
fn a_run_with_a_slot_wait_ends_as_not_run_when_no_slot_comes_in_time() {
    let dir = tempfile::tempdir().unwrap();
    let program = busy_pool(dir.path());
    let run = dir.path().join("run");
    std::fs::create_dir_all(&run).unwrap();
    let start = Instant::now();
    let error = under_lease(
        &program,
        LINUX_DESKTOP_POOL,
        &[],
        &run,
        Some(Duration::from_secs(1)),
    )
    .unwrap_err();
    assert!(
        start.elapsed() < Duration::from_secs(30),
        "{:?}",
        start.elapsed()
    );
    assert_eq!(
        error,
        format!(
            "no free slot of {LINUX_DESKTOP_POOL} within 1 s (dc-lease status \
             {LINUX_DESKTOP_POOL})"
        )
    );
    assert_eq!(
        calls_of(dir.path()),
        [format!("claim {LINUX_DESKTOP_POOL}")]
    );
    let closed = tempfile::tempdir().unwrap();
    let program = sixty_nine(closed.path(), true);
    let error = under_lease(
        &program,
        LINUX_DESKTOP_POOL,
        &[],
        &run,
        Some(Duration::from_secs(10)),
    )
    .unwrap_err();
    assert_eq!(error, closed_note(LINUX_DESKTOP_POOL));
    assert_eq!(
        calls_of(closed.path()),
        [
            format!("claim {LINUX_DESKTOP_POOL}"),
            format!("status {LINUX_DESKTOP_POOL}")
        ]
    );
}

#[cfg(unix)]
fn build_end(program: &str, slot_wait: Duration, limit: Duration) -> Result<Verdict> {
    let run = tempfile::tempdir().unwrap();
    built_under(program, slot_wait, &["gate"], run.path(), || {
        call_under(
            Some((program, LINUX_BUILD_POOL)),
            Command::new(program).args(["run", LINUX_BUILD_POOL]),
            None,
            limit,
            "the build of readwyn",
            None,
        )
        .map(|_| ())
    })
}

#[cfg(unix)]
fn build_pool(dir: &Path, status: &str, claim: &str, run: &str) -> String {
    let program = dir.join("dc-lease");
    ryn_test_rules::script::write(
        &program,
        &format!(
            "#!/bin/sh\ncase \"$1\" in\nstatus) echo '{status}' ;;\nclaim) {claim} ;;\n\
             run) {run} ;;\nesac\n"
        ),
    );
    program.display().to_string()
}

#[cfg(unix)]
#[test]
fn a_build_that_the_machine_stopped_is_not_run_and_a_failed_build_is_a_fail() {
    let closed = "  closed since 2026-12-19 08:00:00 UTC (1 min) by user@machine: a test";
    let open = "  box-1  free";
    let long = Duration::from_secs(60);
    let short = Duration::from_millis(200);
    let ends = |status, claim, run, slot_wait, limit| {
        let dir = tempfile::tempdir().unwrap();
        let program = build_pool(dir.path(), status, claim, run);
        build_end(&program, slot_wait, limit)
    };
    let of_the_machine = |error: &str| {
        ryn_land::journey::MACHINE_REASONS
            .iter()
            .any(|reason| error.contains(reason))
    };

    let error = ends(closed, "exit 0", "exit 69", long, long).unwrap_err();
    assert!(
        error.contains("the owner closed the pool readwyn-linux"),
        "{error}"
    );
    assert!(of_the_machine(&error), "{error}");

    let error = ends(open, "exec sleep 60", "exec sleep 60", short, short).unwrap_err();
    assert!(error.contains("no free slot of readwyn-linux"), "{error}");
    assert!(of_the_machine(&error), "{error}");

    assert_eq!(
        ends(open, "exit 0", "exit 101", long, long),
        Ok(Verdict::Fail)
    );
    assert_eq!(
        ends(open, "exit 0", "exec sleep 60", long, short),
        Ok(Verdict::Fail)
    );
    assert_eq!(
        ends(open, "exit 0", "exit 0", long, long),
        Ok(Verdict::Pass)
    );
}

#[test]
fn the_slot_wait_is_a_number_of_seconds_for_linux() {
    assert_eq!(
        run_options(&words("linux gate --slot-wait 600"))
            .unwrap()
            .slot_wait,
        Some(Duration::from_secs(600))
    );
    assert!(run_options(&words("linux --slot-wait 0")).is_err());
    assert!(run_options(&words("linux --slot-wait ten")).is_err());
    assert!(run_options(&words("macos --slot-wait 600")).is_err());
}

#[test]
fn a_failed_release_build_is_a_fail_line_that_names_the_build() {
    let run = Path::new("/tree/target/journeys/1-2/linux");
    let line = build_failure(
        &["gate"],
        "tools/readwyn-linux box cargo build: exit status: 101\nerror[E0425]: x",
        run,
    );
    let lines = ryn_land::journey::journey_lines(&line);
    assert_eq!(lines.len(), 1, "{line}");
    assert_eq!(lines[0].verdict, ryn_land::journey::Verdict::Fail);
    assert_eq!(lines[0].id, "gate");
    assert!(
        lines[0]
            .line
            .contains("at step \"the release build and the package\""),
        "{line}"
    );
    assert!(line.contains("\n  error[E0425]: x"), "{line}");
    assert_eq!(lines[0].error, ["error[E0425]: x"], "{line}");
    assert_eq!(
        lines[0].record.as_deref(),
        Some("/tree/target/journeys/1-2/linux")
    );
}

#[test]
fn the_reasons_of_the_machine_of_the_runner_are_in_the_closed_list_of_tools_land() {
    assert!(ryn_land::journey::MACHINE_REASONS.contains(&ryn_land::journey::NO_SLOT));
    assert!(ryn_land::journey::MACHINE_REASONS.contains(&ryn_land::journey::VM_START));
}

#[test]
fn a_journey_on_saved_homes_runs_once_for_each_home_and_passes_with_an_empty_list() {
    let root = tempfile::tempdir().unwrap();
    let on_home = Journey::parse(
        r#"{"id": "old-data", "about": "A test.", "home": {"values": []}, "steps": [{"name": "start", "start": {}}]}"#,
    )
    .unwrap();
    let other = Journey::parse(
        r#"{"id": "gate", "about": "A test.", "steps": [{"name": "start", "start": {}}]}"#,
    )
    .unwrap();
    let journeys = vec![
        (on_home.clone(), PathBuf::from("old-data.json")),
        (other, PathBuf::from("gate.json")),
    ];
    let mut options = run_options(&words("linux")).unwrap();
    options.homes = Some(root.path().to_owned());
    std::fs::create_dir(root.path().join("linux")).unwrap();
    let (runs, empty) = expand(journeys.clone(), &options).unwrap();
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].0.id, "gate");
    let [(name, line)] = empty.as_slice() else {
        panic!("{empty:?}")
    };
    assert_eq!(name, "old-data-1");
    assert!(
        line.starts_with("PASS old-data in 0.0 s: no saved home: the list gets its first home at the beta release"),
        "{line}"
    );
    assert_eq!(Verdict::of_summary(line), Some(Verdict::Pass));

    for build in ["0.9.0", "1.0.0"] {
        std::fs::create_dir_all(root.path().join("linux").join(build)).unwrap();
    }
    let (runs, empty) = expand(journeys, &options).unwrap();
    assert!(empty.is_empty());
    let labels: Vec<String> = runs.iter().map(|(j, _)| label(j, &options, 1)).collect();
    assert_eq!(labels, ["old-data-0.9.0-1", "old-data-1.0.0-1", "gate-1"]);
    let at = runs[1].0.saved_home().unwrap();
    assert_eq!(at.folder, root.path().join("linux/1.0.0"));
    assert_eq!(
        home_args(
            &runs[1].0,
            Some("/tmp/journeys-home/1.0.0"),
            "/tmp/r",
            &options
        ),
        ["--home", "/tmp/journeys-home/1.0.0"]
    );
    options.save_home = Some(root.path().to_owned());
    assert_eq!(
        home_args(&runs[2].0, None, "/tmp/r", &options),
        ["--save-home", "/tmp/r/home"]
    );
    assert!(run_options(&words("macos --homes /tmp/h")).is_err());
}

#[test]
fn a_named_list_of_homes_that_is_not_there_is_an_error() {
    let root = tempfile::tempdir().unwrap();
    let on_home = Journey::parse(
        r#"{"id": "old-data", "about": "A test.", "home": {"values": []}, "steps": [{"name": "start", "start": {}}]}"#,
    )
    .unwrap();
    std::fs::create_dir_all(root.path().join("homes/linux/0.9.0")).unwrap();
    let mut options = run_options(&words("linux")).unwrap();
    for wrong in ["hoems", "homes/linux"] {
        let named = root.path().join(wrong);
        options.homes = Some(named.clone());
        let journeys = vec![(on_home.clone(), PathBuf::from("old-data.json"))];
        let error = expand(journeys, &options).unwrap_err();
        assert!(error.contains(&named.display().to_string()), "{error}");
    }
}

#[test]
fn a_run_whose_record_did_not_come_whole_keeps_no_home_and_fails() {
    let root = tempfile::tempdir().unwrap();
    let app = root.path().join("share/readwyn");
    std::fs::create_dir_all(&app).unwrap();
    let saved = crate::home::Saved {
        build: "0.9.0".into(),
        system: "linux".into(),
        date: "2026-12-19".into(),
        values: std::collections::BTreeMap::new(),
        facts: std::collections::BTreeMap::new(),
    };
    let local = root.path().join("record");
    crate::home::save(&app, &saved, &local.join("home")).unwrap();
    let list = root.path().join("list");
    let mut options = run_options(&words("linux")).unwrap();
    options.save_home = Some(list.clone());
    let broken = || Err("incus file pull: connection lost".to_owned());
    let line = || "PASS home-seed in 9.0 s".to_owned();
    let (verdict, shown) = after_pull(&options, Verdict::Pass, &local, line(), broken());
    assert_eq!(verdict, Verdict::Fail, "{shown}");
    assert!(shown.contains("connection lost"), "{shown}");
    assert!(shown.contains("the saved home was not kept"), "{shown}");
    assert!(!list.exists());

    let (verdict, shown) = after_pull(&options, Verdict::Pass, &local, line(), Ok(Vec::new()));
    assert_eq!(verdict, Verdict::Pass, "{shown}");
    assert!(list.join("linux/0.9.0").is_dir());

    options.save_home = None;
    let (verdict, shown) = after_pull(&options, Verdict::Pass, &local, line(), broken());
    assert_eq!(verdict, Verdict::Pass, "{shown}");
}

#[cfg(unix)]
#[test]
fn a_lost_connection_to_the_guest_is_not_run_and_a_fail_line_of_the_guest_stays_a_fail() {
    let ended = |script: &str| {
        let done = run_child(
            Command::new("sh").args(["-c", script]),
            None,
            Duration::from_secs(60),
        )
        .unwrap();
        guest_result("gate", &done)
    };
    let (verdict, line) = ended("echo 'Error: Lost connection to the event listener' >&2; exit 1");
    assert_eq!(verdict, Verdict::NotRun, "{line}");
    let shown = Tally::shown("gate-1", &line);
    let lines = ryn_land::journey::journey_lines(&shown);
    assert_eq!(lines.len(), 1, "{shown}");
    assert_eq!(lines[0].id, "gate");
    assert_eq!(lines[0].verdict, ryn_land::journey::Verdict::NotRun);
    assert!(
        line.contains("exit status: 1: Error: Lost connection to the event listener"),
        "{line}"
    );
    let fail = "FAIL gate at step \"quit\" in 1.0 s: the app still runs";
    assert_eq!(
        ended(&format!("echo '{fail}'; exit 1")),
        (Verdict::Fail, fail.to_owned())
    );
}

#[test]
fn a_hold_whose_run_has_no_journey_in_the_worktree_is_not_run() {
    let run = tempfile::tempdir().unwrap();
    let gate = Journey::parse(
        r#"{"id": "gate", "about": "A test.", "steps": [{"name": "start", "start": {}}]}"#,
    )
    .unwrap();
    let journeys = [(gate, PathBuf::from("gate.json"))];
    let options = run_options(&words("macos")).unwrap();
    for part in ["1:renamed", "2:gate"] {
        let part = crate::batch::Part::parse(part).unwrap();
        let mut why = String::new();
        let verdict = crate::batch::inside(run.path(), |run| {
            let answer = mac_run(
                "no-vm".to_owned(),
                &options,
                &journeys,
                run,
                &part,
                crate::batch::Deadline::NONE,
            );
            why = answer.as_ref().err().cloned().unwrap_or_default();
            answer
        });
        assert_eq!(verdict, Ok(Verdict::NotRun), "{part:?}");
        assert!(why.contains(&part.word()), "{part:?}: {why:?}");
        let answer = std::fs::read_to_string(run.path().join("answer.txt")).unwrap();
        assert_ne!(answer.trim(), "PASS", "{part:?}");
    }
}

#[cfg(unix)]
#[test]
fn a_step_of_the_build_in_another_container_than_the_build_is_not_run() {
    let dir = tempfile::tempdir().unwrap();
    let slot = dir.path().join("slot");
    let is_in = |name: &str| {
        std::fs::create_dir_all(dir.path().join(name)).unwrap();
        std::fs::write(&slot, name).unwrap();
    };
    ryn_test_rules::script::write(
        &dir.path().join("incus"),
        &format!(
            "#!/bin/sh\ncd '{}'/\"${{2#*:}}\" || exit 1\n\
             [ \"$4\" = touch ] && exec touch \"${{5##*/}}\"\nexec test -f \"${{6##*/}}\"\n",
            dir.path().display()
        ),
    );
    let program = dir.path().join("dc-lease");
    ryn_test_rules::script::write(
        &program,
        &format!(
            "#!/bin/sh\n[ \"$1\" = run ] || exit 0\nshift 5\n\
             PATH='{}':$PATH READWYN_INCUS_REMOTE=r READWYN_LINUX_BUILD=$(cat '{}') exec \"$@\"\n",
            dir.path().display(),
            slot.display()
        ),
    );
    let program = program.display().to_string();
    let run = dir.path().join("1-2/linux");
    std::fs::create_dir_all(&run).unwrap();
    let staged = dir.path().join("staged");
    let build = |stage_slot: &str, stage: &str| {
        let _ = std::fs::remove_file(&staged);
        is_in("box-1");
        built_under(&program, Duration::from_secs(60), &["gate"], &run, || {
            mark_linux_build(&program, &run)?;
            is_in(stage_slot);
            in_linux_build(&program, &run, stage, "the stage")
        })
    };
    let stage = format!("touch '{}'", staged.display());

    let error = build("box-2", &stage).unwrap_err();
    assert!(
        error.contains("does not hold the build of this run"),
        "{error}"
    );
    assert!(
        !staged.exists(),
        "a stage of the programs of another container"
    );
    assert_eq!(build("box-1", &stage), Ok(Verdict::Pass));
    assert!(staged.exists());
    assert_eq!(build("box-1", "exit 1"), Ok(Verdict::Fail));
}
