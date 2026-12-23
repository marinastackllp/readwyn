use super::*;
use crate::documents::{is_markdown_document, only_documents};
use crate::record::{Check, Outcome, Verdict, trailers, verdict};

fn args(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_owned).collect()
}

#[test]
fn the_arguments_name_the_command_and_its_options() {
    assert_eq!(parse(&[]), Ok(Command::Land(Options::default())));
    assert_eq!(
        parse(&args("--dry-run --remote spare --branch trunk")),
        Ok(Command::Land(Options {
            dry_run: true,
            remote: "spare".to_owned(),
            branch: "trunk".to_owned(),
            worktree_roots: None,
        }))
    );
    assert_eq!(
        parse(&args("--worktree-roots /t/a/w:/t/a/x")),
        Ok(Command::Land(Options {
            worktree_roots: Some(vec!["/t/a/w".into(), "/t/a/x".into()]),
            ..Options::default()
        }))
    );
    // A root must be absolute and deep: an empty value never means a root of the host.
    for roots in ["", ":/t/a/x", "/:/t/a/x", "w:x", "/t/../x:/t/a/x"] {
        assert!(
            parse(&["--worktree-roots".to_owned(), roots.to_owned()]).is_err(),
            "{roots}"
        );
    }
    assert_eq!(
        parse(&args("check HEAD~5..HEAD")),
        Ok(Command::Check {
            range: Some("HEAD~5..HEAD".to_owned()),
            options: Options::default(),
        })
    );
    assert_eq!(parse(&args("install")), Ok(Command::Install));
    assert_eq!(
        parse(&args("macos-space")),
        Ok(Command::MacosSpace { limit_gib: 30 })
    );
    assert_eq!(
        parse(&args("macos-space --limit 45")),
        Ok(Command::MacosSpace { limit_gib: 45 })
    );
    assert!(parse(&args("macos-space --limit many")).is_err());
    assert!(parse(&args("check --limit 45")).is_err());
    assert_eq!(parse(&args("--help")), Ok(Command::Help));
    let review = |text: &str| match parse(&args(text)) {
        Ok(Command::DocsReview { action, .. }) => Some(action),
        _ => None,
    };
    assert_eq!(review("docs-review"), Some(docs_review::Action::Task));
    assert_eq!(
        review("docs-review reject 0123 --text Shorter"),
        Some(docs_review::Action::Record {
            verdict: docs_review::Verdict::Rejected,
            id: "0123".to_owned(),
            text: "Shorter".to_owned(),
        })
    );
    assert!(review("docs-review approve 0123").is_some());
    // A rejection gives its reason, and the owner their words.
    for wrong in ["reject 0123", "owner 0123", "approve", "pass 0123"] {
        assert_eq!(review(&format!("docs-review {wrong}")), None, "{wrong}");
    }
    assert!(parse(&args("--text words")).is_err());
    assert!(parse(&args("--force")).is_err());
    assert!(parse(&args("--remote")).is_err());
    assert!(parse(&args("push")).is_err());
}

fn check(name: &str, outcome: Outcome, seconds: Option<u64>, note: Option<&str>) -> Check {
    Check {
        name: name.to_owned(),
        outcome,
        seconds,
        note: note.map(str::to_owned),
    }
}

#[test]
fn the_record_hides_addresses_private_hosts_users_and_home_folders() {
    for (note, shown) in [
        (
            "Error: Unable to connect to: 192.0.2.1:8443 (context cancelled)",
            "Error: Unable to connect to: <address> (context cancelled)",
        ),
        (
            "Post \"https://build-box:8443/1.0/exec\": EOF",
            "Post \"https://<address>/1.0/exec\": EOF",
        ),
        (
            "Get https://build-box/1.0, https://build-box.example.ts.net/1.0",
            "Get https://<address>/1.0, https://<address>/1.0",
        ),
        (
            "read tcp [2001:db8::1]:5->[2001:db8::2]:8443: i/o timeout",
            "read tcp [<address>]:5->[<address>]:8443: i/o timeout",
        ),
        (
            "ssh: connect to host 2001:db8::7 port 22: refused",
            "ssh: connect to host <address> port 22: refused",
        ),
        (
            "ssh: connect to host build-box port 22: refused",
            "ssh: connect to host <host> port 22: refused",
        ),
        (
            "dial tcp: lookup build-box on 192.0.2.53:53: no such host",
            "dial tcp: lookup <host> on <address>: no such host",
        ),
        (
            "curl: (6) Could not resolve host: build-box.local",
            "curl: (6) Could not resolve host: <host>",
        ),
        ("dial build-box:8443: EOF", "dial <address>: EOF"),
        (
            "ann@build-box: Permission denied (publickey)",
            "<user>: Permission denied (publickey)",
        ),
        (
            "ann@192.0.2.7: Permission denied (publickey)",
            "<user>: Permission denied (publickey)",
        ),
        (
            "https://ann:word@example.com/a.git: not found",
            "https://example.com/a.git: not found",
        ),
        (
            "/home/ann/tree/x, file:///Users/ann/y, C:\\Users\\ann\\z",
            "~/tree/x, file://~/y, ~\\z",
        ),
        (
            "error: -I/home/ann/x -L/Users/ann/lib",
            "error: -I~/x -L~/lib",
        ),
        (
            "incus list build-box:readwyn-a --format: exit status: 1",
            "incus list: exit status: 1",
        ),
        (
            "no answer (incus exec build-box:c1 --user 7 -- /home/ann/bin/tool ended with 1)",
            "no answer (incus exec ended with 1)",
        ),
        (
            "incus file pull build-box:c1/work/a.tgz /tmp/ failed: exit status: 1",
            "incus file pull failed: exit status: 1",
        ),
        (
            "the VM build-box:readwyn-a stopped",
            "the VM readwyn-a stopped",
        ),
        (
            "Error: The remote \"build-box\" doesn't exist",
            "Error: The remote \"<host>\" doesn't exist",
        ),
        // A long line of the error is cut anywhere, also in an address.
        ("read tcp 192.0.2… | EOF", "read tcp … | EOF"),
    ] {
        let line = trailers("x", &[check("journey", Outcome::Pass, Some(1), Some(note))]);
        assert_eq!(
            line.lines().last(),
            Some(format!("Land-check: journey pass 1 s ({shown})").as_str())
        );
    }
    // The cause of a failure stays in the record.
    for kept in [
        "curl: (6) Could not resolve host: archive.ubuntu.com",
        "http://archive.ubuntu.com/ubuntu/dists/jammy/Packages.xz: io: Peer disconnected",
        "error[E0425]: std::fade::bad at crates/ryn-ui/src/home/mod.rs:12:5",
        "NOT RUN: incus file push: No such file or directory",
        "incus exec: exit status: 1",
        "the remote state ended with 1",
        "ryn-app@0.1.0: the build of the host program ended at 12:30:45",
        "the cleanup of the macOS VM removed ~/journeys-tree-a: 56 GiB free",
    ] {
        let line = trailers("x", &[check("journey", Outcome::Pass, Some(1), Some(kept))]);
        assert!(line.ends_with(&format!("({kept})")), "{line}");
    }
}

#[test]
fn a_record_reads_back_as_it_was_written() {
    let checks = [
        check("fmt", Outcome::Pass, Some(2), None),
        check("repo-rules", Outcome::Pass, Some(9), None),
        check("gate", Outcome::Skipped, None, Some("documents only")),
        check("journey", Outcome::Skipped, None, Some("documents only")),
        check("macos", Outcome::Skipped, None, Some("documents only")),
    ];
    let text = trailers("0123abcde of origin/main", &checks);
    assert_eq!(
        text,
        "Landed-by: tools/land\nLand-tool: 0123abcde of origin/main\n\
         Land-check: fmt pass 2 s\n\
         Land-check: repo-rules pass 9 s\n\
         Land-check: gate skipped (documents only)\n\
         Land-check: journey skipped (documents only)\n\
         Land-check: macos skipped (documents only)"
    );
    let message = format!("Land x: y\n\n{text}\n");
    assert_eq!(
        verdict(&message),
        Verdict::Landed {
            macos_checked: true,
            journey: Some(true),
            documents_only: true,
            tool_of_checkout: false,
        }
    );
    let full = full_checks(Outcome::NotChecked);
    assert_eq!(
        verdict(&trailers("x", &full)),
        Verdict::Landed {
            macos_checked: false,
            journey: Some(true),
            documents_only: false,
            tool_of_checkout: false,
        }
    );
}

/// The checks of a landing of code: each passed, and macOS with `macos`.
fn full_checks(macos: Outcome) -> Vec<Check> {
    [
        "fmt",
        "repo-rules",
        "sync",
        "clippy",
        "build",
        "nextest",
        "journey",
    ]
    .iter()
    .map(|name| check(name, Outcome::Pass, Some(1), None))
    .chain([check("macos", macos, Some(1), None)])
    .collect()
}

#[test]
fn a_record_of_a_journey_that_did_not_run_or_of_a_landing_before_the_journey_reads() {
    let mut checks = full_checks(Outcome::Pass);
    checks[6].outcome = Outcome::NotChecked;
    checks[6].note = Some("no free slot of readwyn-linux-desktop within 600 s".to_owned());
    assert_eq!(
        verdict(&trailers("x", &checks)),
        Verdict::Landed {
            macos_checked: true,
            journey: Some(false),
            documents_only: false,
            tool_of_checkout: false,
        }
    );
    // A journey that passed at its second run is a pass with a note.
    checks[6].outcome = Outcome::Pass;
    checks[6].note = Some("passed at the second run; the first run: gate-1: FAIL".to_owned());
    assert!(matches!(
        verdict(&trailers("x", &checks)),
        Verdict::Landed {
            journey: Some(true),
            ..
        }
    ));
    // A failed journey is a wrong record.
    checks[6].outcome = Outcome::Fail;
    assert!(matches!(
        verdict(&trailers("x", &checks)),
        Verdict::Wrong(_)
    ));
    // A record of a landing before the journey step.
    checks.remove(6);
    assert_eq!(
        verdict(&trailers("x", &checks)),
        Verdict::Landed {
            macos_checked: true,
            journey: None,
            documents_only: false,
            tool_of_checkout: false,
        }
    );
    // The journey after the macOS check is no record of tools/land.
    checks.push(check("journey", Outcome::Pass, Some(1), None));
    assert!(matches!(
        verdict(&trailers("x", &checks)),
        Verdict::Wrong(_)
    ));
}

#[test]
fn a_record_names_each_check_of_a_landing() {
    assert!(matches!(
        verdict(&trailers("x", &full_checks(Outcome::Pass))),
        Verdict::Landed { .. }
    ));
    // A check that is missing, an unknown check, a second copy, or a skip outside the
    // documents-only record is wrong.
    for (index, change) in [
        "missing",
        "unknown",
        "twice",
        "gate skipped",
        "nextest not-checked",
    ]
    .iter()
    .enumerate()
    {
        let mut checks = full_checks(Outcome::Pass);
        match index {
            0 => drop(checks.remove(3)),
            1 => checks.push(check("lint", Outcome::Pass, Some(1), None)),
            2 => checks.push(check("fmt", Outcome::Pass, Some(1), None)),
            3 => checks[2].outcome = Outcome::Skipped,
            _ => checks[5].outcome = Outcome::NotChecked,
        }
        assert!(
            matches!(verdict(&trailers("x", &checks)), Verdict::Wrong(_)),
            "{change}"
        );
    }
    let only_quick = [
        check("fmt", Outcome::Pass, Some(2), None),
        check("repo-rules", Outcome::Pass, Some(9), None),
    ];
    assert!(matches!(
        verdict(&trailers("x", &only_quick)),
        Verdict::Wrong(_)
    ));
}

#[test]
fn a_record_without_its_checks_or_with_a_failure_is_wrong() {
    assert_eq!(verdict("Fix a thing\n\nMore words.\n"), Verdict::NoRecord);
    assert!(matches!(
        verdict("Land x: y\n\nLanded-by: tools/land\n"),
        Verdict::Wrong(_)
    ));
    let failed = trailers("x", &[check("clippy", Outcome::Fail, Some(9), None)]);
    assert!(matches!(verdict(&failed), Verdict::Wrong(_)));
    let injected = trailers(
        "x",
        &[check(
            "gate",
            Outcome::Pass,
            Some(0),
            Some("injected: true"),
        )],
    );
    assert!(matches!(verdict(&injected), Verdict::Wrong(w) if w.contains("injected")));
    let garbled = "Landed-by: tools/land\nLand-check: fmt passed quickly\n";
    assert!(matches!(verdict(garbled), Verdict::Wrong(_)));
}

#[test]
fn a_document_is_markdown_of_docs_or_the_root_that_no_code_names() {
    assert!(is_markdown_document("docs/information/process.md"));
    assert!(is_markdown_document("north-star.md"));
    assert!(!is_markdown_document("site/content/help/command-line.md"));
    assert!(!is_markdown_document("docs/ui/board.png"));
    assert!(!is_markdown_document("locales/en/app.ftl"));
    let changed = |paths: &[&str]| paths.iter().map(|p| (*p).to_owned()).collect::<Vec<_>>();
    let nothing_named = |_: &str| false;
    assert!(only_documents(
        &changed(&["docs/information/process.md", "AGENTS.md"]),
        nothing_named
    ));
    assert!(!only_documents(
        &changed(&["docs/information/process.md", "crates/ryn-core/src/lib.rs"]),
        nothing_named
    ));
    assert!(!only_documents(&changed(&[]), nothing_named));
    assert!(!only_documents(
        &changed(&["docs/information/server.md"]),
        |p: &str| p == "docs/information/server.md"
    ));
}

#[test]
fn a_source_names_a_document_in_a_string_or_after_a_folder() {
    let [quoted, after_folder] = documents::spellings("docs/information/server.md");
    assert!("root.join(\"docs/information/server.md\")".contains(&quoted));
    assert!("\"/../../docs/information/server.md\"".contains(&after_folder));
    // A mention in a sentence of a comment is no read.
    let comment = "// (docs/information/server.md, \"Commands\")";
    assert!(!comment.contains(&quoted) && !comment.contains(&after_folder));
}

#[test]
fn the_hook_refuses_only_a_push_to_main() {
    assert!(hook::HOOK.contains(hook::MARK));
    assert!(hook::HOOK.contains("refs/heads/main"));
    assert!(hook::HOOK.contains(PUSH_VARIABLE));
    assert!(hook::HOOK.contains("tools/land"));
}

#[test]
fn a_failure_report_names_the_failed_lines_before_the_end_of_the_output() {
    let log = "   Compiling a\n        FAIL [   0.012s] ryn-kobo::checks space\n    thread 'space' \
               panicked at crates/a.rs:23:5:\n      left: 1\nerror[E0308]: mismatched types\n\
               ────────────\n  stdout ───\n\nerror: test run failed\n";
    let report = crate::step::report(log);
    let (failed, end) = report.split_once("The end of its output").unwrap();
    assert!(
        failed.contains("FAIL [   0.012s] ryn-kobo::checks space"),
        "{report}"
    );
    assert!(failed.contains("panicked at crates/a.rs:23:5"), "{report}");
    assert!(failed.contains("error[E0308]"), "{report}");
    assert!(!failed.contains("Compiling"), "{report}");
    assert!(end.contains("error: test run failed"), "{report}");
}

#[test]
fn a_search_that_fails_counts_the_path_as_code() {
    assert!(!documents::named_by_status(Some(1)));
    assert!(documents::named_by_status(Some(0)));
    assert!(documents::named_by_status(Some(128)));
    assert!(documents::named_by_status(None));
}

#[test]
fn only_the_status_that_the_vm_prints_fails_the_macos_check() {
    use crate::macos::result_of_build;
    use crate::step::End;
    // `orchard ssh` exits with 1 for any failure of the remote command, and for a lost
    // connection: the status line of the VM tells them apart.
    let starts = "ryn-land: the build starts\n";
    let failed = format!("{starts}error[E0425]: x\nryn-land: the build ended with status 101\n");
    assert_eq!(
        result_of_build(End::Exit(Some(1)), &failed, false).0,
        Outcome::Fail
    );
    let passed = format!("{starts}ryn-land: the build ended with status 0\n");
    assert_eq!(
        result_of_build(End::Exit(Some(0)), &passed, false).0,
        Outcome::Pass
    );
    let (outcome, note) = result_of_build(End::Exit(Some(1)), starts, false);
    assert_eq!(outcome, Outcome::NotChecked);
    assert!(note.unwrap().contains("connection"));
    let (outcome, note) = result_of_build(End::Exit(Some(255)), "", false);
    assert_eq!(outcome, Outcome::NotChecked);
    assert!(note.unwrap().contains("copy"));
    let (outcome, note) = result_of_build(End::TimedOut, starts, false);
    assert_eq!(outcome, Outcome::NotChecked);
    assert!(
        note.unwrap()
            .contains("build in the macOS VM passed its time limit")
    );
    assert_eq!(
        result_of_build(End::Stopped, &passed, false).0,
        Outcome::Fail
    );
}

#[test]
fn the_macos_check_runs_clippy_of_the_workspace_with_denied_warnings_in_the_folder_of_the_checks() {
    let script = crate::macos::build_script("0123abcd");
    // The workspace: a fault of any crate on macOS fails the check, not only of `ryn-app`.
    assert!(
        script.contains("clippy --workspace --all-targets -- -D warnings"),
        "{script}"
    );
    assert!(script.contains("cargo +1.97.0 "), "{script}");
    // One folder for the builds through `orchard ssh`: the tree is new at each check, and
    // each file is newer than the target folder, so cargo checks it again.
    assert!(
        script.contains("CARGO_TARGET_DIR=$HOME/readwyn-check/target"),
        "{script}"
    );
    assert!(
        // `set -e` stops at each failed command of a list with `;`, also at `rm`.
        script.contains(
            "set -e; rm -rf $HOME/readwyn-check/tree; mkdir -p $HOME/readwyn-check/tree; \
             cd $HOME/readwyn-check/tree; tar -xmzf -;"
        ),
        "{script}"
    );
    assert!(script.contains("tar -xmzf -"), "{script}");
    assert!(!script.contains("readwyn-land"), "{script}");
}

/// The build script of the macOS check with a stand-in `zsh`, `tar`, and `cargo`: the status
/// of the script and the subcommands of cargo, for the status `clippy` of clippy and `build`
/// of the build of the app.
fn run_build_script(clippy: u8, build: u8) -> (Option<i32>, String, Vec<String>) {
    let dir = tempfile::tempdir().unwrap();
    let bin = dir.path().join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let calls = dir.path().join("cargo-calls");
    ryn_test_rules::script::write(&bin.join("zsh"), "#!/bin/sh\nexec sh -c \"$2\"\n");
    ryn_test_rules::script::write(&bin.join("tar"), "#!/bin/sh\ncat >/dev/null\n");
    ryn_test_rules::script::write(
        &bin.join("cargo"),
        &format!(
            "#!/bin/sh\necho \"$2 $3 $4\" >> '{}'\n\
             case \"$2\" in clippy) exit {clippy};; build) exit {build};; esac\nexit 9\n",
            calls.display()
        ),
    );
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    let out = std::process::Command::new("sh")
        .arg("-c")
        .arg(crate::macos::build_script("0123abcd"))
        .env("PATH", path)
        .env("HOME", dir.path())
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    let calls = std::fs::read_to_string(&calls).unwrap_or_default();
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        calls.lines().map(str::to_owned).collect(),
    )
}

/// "The gate builds the app for macOS": the macOS check links `readwyn` of `ryn-app` after
/// clippy, and a failed build fails the check as a failed clippy does.
#[test]
fn the_macos_check_builds_the_app_after_clippy_and_a_failed_build_fails_it() {
    let (code, out, calls) = run_build_script(0, 0);
    assert_eq!(code, Some(0), "{out}");
    assert_eq!(
        calls,
        ["clippy --workspace --all-targets", "build -p ryn-app"]
    );
    assert!(
        out.ends_with("ryn-land: the build ended with status 0\n"),
        "{out}"
    );
    let (code, out, calls) = run_build_script(0, 101);
    assert_eq!(code, Some(101), "{out}");
    assert_eq!(calls.len(), 2, "{calls:?}");
    assert!(
        out.ends_with("ryn-land: the build ended with status 101\n"),
        "{out}"
    );
    let (code, out, calls) = run_build_script(101, 0);
    assert_eq!(code, Some(101), "{out}");
    assert_eq!(
        calls,
        ["clippy --workspace --all-targets"],
        "no build after a failed clippy"
    );
    assert!(
        out.ends_with("ryn-land: the build ended with status 101\n"),
        "{out}"
    );
    assert!(crate::macos::build_script("0123abcd").contains(
        "CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=$HOME/readwyn-check/target cargo +1.97.0 build \
             -p ryn-app --bin readwyn"
    ));
}

/// A stand-in VM for the macOS check and `tools/land macos-space`: `dc-lease` logs each
/// call to `calls` and runs the command of `run` (from the run `close_at` on, it ends with
/// 69 and the status says closed), `orchard ssh` runs each script with a stand-in `df` that
/// gives `free_gib`, and 31 GiB once the folder `freed_by` of the stand-in folder `home` is
/// gone, and a stand-in `ps` that prints `busy`. The build script prints its two lines and
/// passes. The stand-in folder gets its marker.
struct StandIn {
    dir: tempfile::TempDir,
    vm: crate::macos::Vm,
}

impl StandIn {
    fn new(
        home: &std::path::Path,
        free_gib: u64,
        freed_by: &str,
        busy: &str,
        close_at: u32,
    ) -> StandIn {
        let dir = tempfile::tempdir().unwrap();
        let bin = dir.path().join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::write(home.join(crate::macos::space::STAND_IN_MARKER), "").unwrap();
        let gib = 1024 * 1024;
        ryn_test_rules::script::write(
            &bin.join("df"),
            &format!(
                "#!/bin/sh\nfree={}\n[ -e '{}/{freed_by}' ] || free={}\n\
                 echo 'Filesystem 1024-blocks Used Available Capacity Mounted on'\n\
                 echo \"/dev/disk3s5 189557616 1 $free 80% /System/Volumes/Data\"\n",
                free_gib * gib,
                home.display(),
                31 * gib
            ),
        );
        ryn_test_rules::script::write(
            &bin.join("ps"),
            &format!("#!/bin/sh\nprintf '%s' '{busy}'\n"),
        );
        ryn_test_rules::script::write(
            &bin.join("orchard"),
            &format!(
                "#!/bin/sh\ncase \"$4\" in *'the build starts'*)\n\
                 cat >/dev/null; echo 'ryn-land: the build starts'; \
                 echo 'ryn-land: the build ended with status 0'; exit 0;; esac\n\
                 PATH='{}':\"$PATH\" exec sh -c \"$4\"\n",
                bin.display()
            ),
        );
        let calls = dir.path().join("calls");
        let program = dir.path().join("dc-lease");
        ryn_test_rules::script::write(
            &program,
            &format!(
                "#!/bin/sh\necho \"$1\" >> '{calls}'\n\
                 [ \"$1\" = status ] && {{ echo '  closed since 2026-12-19 08:00:00 UTC (1 min) by \
                 user@machine: test'; exit 0; }}\n\
                 [ \"$1\" = run ] || exit 0\n\
                 [ \"$(grep -c '^run$' '{calls}')\" -ge {close_at} ] && exit 69\n\
                 while [ \"$1\" != -- ]; do shift; done\n\
                 shift\nREADWYN_VM=readwyn-vm PATH='{bin}':\"$PATH\" exec \"$@\"\n",
                calls = calls.display(),
                bin = bin.display()
            ),
        );
        let vm = crate::macos::Vm {
            program: program.display().to_string(),
            wait: std::time::Duration::from_secs(60),
            waits: 10,
            command_limit: std::time::Duration::from_secs(60),
            place: crate::macos::space::Where::StandIn(home.to_path_buf()),
        };
        StandIn { dir, vm }
    }

    fn check(&self) -> Check {
        let tree = crate::git::Git {
            dir: self.dir.path().to_owned(),
        };
        let logs = crate::step::Logs {
            dir: self.dir.path().join("logs"),
        };
        let stop = std::sync::atomic::AtomicBool::new(false);
        crate::macos::check_in(&self.vm, &tree, "0123abcd", &logs, &stop, &mut |_| {}).unwrap()
    }

    fn calls(&self) -> Vec<String> {
        calls_of(self.dir.path())
    }
}

/// A macOS check against the stand-in VM of [`StandIn`], with no build in the VM and an open
/// pool.
fn check_with_disk(home: &std::path::Path, free_gib: u64, freed_by: &str) -> Check {
    StandIn::new(home, free_gib, freed_by, "", 99).check()
}

/// A home of the VM with a journeys tree whose checkout on this computer is gone.
fn home_with_a_stale_tree() -> tempfile::TempDir {
    use crate::macos::space::{TREE_USE, host_name};
    let home = tempfile::tempdir().unwrap();
    let mark = home.path().join("journeys-tree-gone").join(TREE_USE);
    std::fs::create_dir_all(mark.parent().unwrap()).unwrap();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    std::fs::write(&mark, format!("{now} {} /no/such/checkout\n", host_name())).unwrap();
    std::fs::create_dir_all(home.path().join("readwyn-check/target/debug/deps")).unwrap();
    home
}

#[test]
fn a_full_disk_runs_the_cleanup_and_the_record_names_what_it_removed() {
    let home = home_with_a_stale_tree();
    let check = check_with_disk(home.path(), 12, "journeys-tree-gone");
    assert_eq!(check.outcome, Outcome::Pass, "{:?}", check.note);
    let note = check.note.unwrap();
    assert_eq!(
        note,
        "the cleanup of the macOS VM removed ~/journeys-tree-gone: 31 GiB free; the VM came \
         in wait 1 of 10"
    );
    assert!(!home.path().join("journeys-tree-gone").exists());
    assert!(home.path().join("readwyn-check/target/debug/deps").exists());
}

#[test]
fn a_disk_that_the_cleanup_cannot_free_gives_not_checked_with_the_largest_folders() {
    use crate::macos::space::{TREE_USE, host_name};
    // The one tree is live, so the ladder removes the target folder and stays under 30 GiB.
    let home = tempfile::tempdir().unwrap();
    let mark = home.path().join("journeys-tree-live").join(TREE_USE);
    std::fs::create_dir_all(mark.parent().unwrap()).unwrap();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let checkout = home.path().display();
    std::fs::write(&mark, format!("{now} {} {checkout}\n", host_name())).unwrap();
    std::fs::create_dir_all(home.path().join("readwyn-check/target/debug/deps")).unwrap();
    std::fs::create_dir_all(home.path().join("readwyn-check/tree")).unwrap();
    let check = check_with_disk(home.path(), 12, "journeys-tree-live");
    assert_eq!(check.outcome, Outcome::NotChecked);
    let note = check.note.unwrap();
    assert!(
        note.starts_with(
            "the macOS VM has 12 GiB free after the cleanup; a build needs 30 GiB: no build ran"
        ),
        "{note}"
    );
    assert!(
        note.contains("the cleanup removed ~/readwyn-check/target"),
        "{note}"
    );
    assert!(note.contains("the largest folders: "), "{note}");
    assert!(note.contains("journeys-tree-live"), "{note}");
    // The note stands in parentheses in the record.
    assert!(!note.contains(['(', ')']), "{note}");
    assert!(home.path().join("journeys-tree-live").exists());
    assert!(home.path().join("readwyn-check/tree").exists());
}

#[test]
fn a_disk_with_space_builds_and_the_note_names_only_the_wait() {
    let home = home_with_a_stale_tree();
    let check = check_with_disk(home.path(), 40, "journeys-tree-gone");
    assert_eq!(check.outcome, Outcome::Pass);
    assert_eq!(check.note.as_deref(), Some("the VM came in wait 1 of 10"));
    // Nothing removed: the disk had the space.
    assert!(home.path().join("journeys-tree-gone").exists());
}

/// A stand-in folder with only warm folders: the target folder and its incremental data.
fn home_with_warm_folders() -> tempfile::TempDir {
    let home = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(home.path().join("readwyn-check/target/debug/incremental")).unwrap();
    std::fs::create_dir_all(home.path().join("readwyn-check/target/debug/deps")).unwrap();
    std::fs::create_dir_all(home.path().join("readwyn-check/tree")).unwrap();
    home
}

#[test]
fn a_full_disk_that_the_second_rung_frees_builds_and_the_record_names_the_rung() {
    let home = home_with_warm_folders();
    let check = check_with_disk(home.path(), 12, "readwyn-check/target/debug/incremental");
    assert_eq!(check.outcome, Outcome::Pass, "{:?}", check.note);
    assert_eq!(
        check.note.as_deref(),
        Some(
            "the cleanup of the macOS VM removed ~/readwyn-check/target/debug/incremental: 31 \
             GiB free; the VM came in wait 1 of 10"
        )
    );
    assert!(home.path().join("readwyn-check/target/debug/deps").exists());
}

#[test]
fn a_full_disk_that_the_third_rung_frees_builds_and_the_record_names_the_rung() {
    let home = home_with_warm_folders();
    let check = check_with_disk(home.path(), 12, "readwyn-check/target");
    assert_eq!(check.outcome, Outcome::Pass, "{:?}", check.note);
    assert_eq!(
        check.note.as_deref(),
        Some(
            "the cleanup of the macOS VM removed ~/readwyn-check/target/debug/incremental, \
             ~/readwyn-check/target: 31 GiB free; the VM came in wait 1 of 10"
        )
    );
    assert!(!home.path().join("readwyn-check/target").exists());
    assert!(home.path().join("readwyn-check/tree").exists());
}

#[test]
fn a_build_in_the_vm_outside_the_lease_gives_not_checked_and_removes_nothing() {
    let home = home_with_warm_folders();
    let stand_in = StandIn::new(home.path(), 12, "readwyn-check/target", "4242 cargo\n", 99);
    let check = stand_in.check();
    assert_eq!(check.outcome, Outcome::NotChecked);
    assert_eq!(
        check.note.as_deref(),
        Some(
            "the macOS VM has 12 GiB free; a build needs 30 GiB, and a build outside the lease \
             runs in the VM, process 4242 cargo: no cleanup and no build ran; the VM came in \
             wait 1 of 10"
        )
    );
    assert!(
        home.path()
            .join("readwyn-check/target/debug/incremental")
            .exists()
    );
    assert_eq!(stand_in.calls(), ["status", "claim", "run", "release"]);
}

#[test]
fn a_pool_that_the_owner_closes_during_the_cleanup_gives_not_checked_with_the_note_of_the_owner() {
    let home = home_with_warm_folders();
    // The probe gets the VM; the ladder, the second run, ends with 69.
    let stand_in = StandIn::new(home.path(), 12, "readwyn-check/target", "", 2);
    let check = stand_in.check();
    assert_eq!(check.outcome, Outcome::NotChecked);
    assert_eq!(check.note.as_deref(), Some(crate::lease::OWNER_CLOSED));
    assert!(
        home.path()
            .join("readwyn-check/target/debug/incremental")
            .exists()
    );
    assert_eq!(
        stand_in.calls(),
        ["status", "claim", "run", "run", "status", "release"]
    );
}

#[test]
fn a_cleanup_that_its_guard_refuses_gives_not_checked_with_the_reason() {
    let home = home_with_warm_folders();
    let stand_in = StandIn::new(home.path(), 12, "readwyn-check/target", "", 99);
    std::fs::remove_file(home.path().join(crate::macos::space::STAND_IN_MARKER)).unwrap();
    let check = stand_in.check();
    assert_eq!(check.outcome, Outcome::NotChecked);
    let note = check.note.unwrap();
    assert!(
        note.starts_with("the cleanup of the macOS VM refused to run: "),
        "{note}"
    );
    assert!(
        note.ends_with("has no .ryn-disk-stand-in: no build ran; the VM came in wait 1 of 10"),
        "{note}"
    );
    assert!(
        home.path()
            .join("readwyn-check/target/debug/incremental")
            .exists()
    );
    assert_eq!(stand_in.calls(), ["status", "claim", "run", "release"]);
}

#[test]
fn macos_space_waits_for_the_vm_outside_the_limit_of_its_commands() {
    use std::time::Duration;
    let home = home_with_warm_folders();
    let mut stand_in = StandIn::new(home.path(), 12, "readwyn-check/target", "", 99);
    // The claim waits 3 s for the VM; each command of the cleanup has 2 s.
    let program = stand_in.dir.path().join("dc-lease");
    let text = std::fs::read_to_string(&program).unwrap();
    ryn_test_rules::script::write(
        &program,
        &text.replacen(
            "[ \"$1\" = run ] || exit 0",
            "[ \"$1\" = claim ] && { sleep 3; exit 0; }\n[ \"$1\" = run ] || exit 0",
            1,
        ),
    );
    stand_in.vm.command_limit = Duration::from_secs(2);
    let holder = crate::git::Git {
        dir: stand_in.dir.path().to_owned(),
    };
    let logs = crate::step::Logs {
        dir: stand_in.dir.path().join("logs"),
    };
    let code = crate::macos::space_command_in(&stand_in.vm, &holder, &logs, 30).unwrap();
    assert_eq!(code, 0);
    assert!(!home.path().join("readwyn-check/target").exists());
    assert_eq!(stand_in.calls(), ["claim", "run", "run", "release"]);
    // A claim that the owner's close ends gives 69, and no command of the VM.
    let closed = StandIn::new(home.path(), 12, "readwyn-check/target", "", 99);
    let program = closed.dir.path().join("dc-lease");
    let text = std::fs::read_to_string(&program).unwrap();
    ryn_test_rules::script::write(
        &program,
        &text.replacen(
            "[ \"$1\" = run ] || exit 0",
            "[ \"$1\" = claim ] && exit 69\n[ \"$1\" = run ] || exit 0",
            1,
        ),
    );
    let holder = crate::git::Git {
        dir: closed.dir.path().to_owned(),
    };
    let code = crate::macos::space_command_in(&closed.vm, &holder, &logs, 30).unwrap();
    assert_eq!(code, crate::lease::CLOSED as u8);
    assert_eq!(closed.calls(), ["claim", "status", "release"]);
}

/// A [`StandIn`] whose claim runs `claim` (a shell text), with waits of `wait`.
fn stand_in_with_claim(home: &std::path::Path, claim: &str, wait: std::time::Duration) -> StandIn {
    let mut stand_in = StandIn::new(home, 40, "journeys-tree-gone", "", 99);
    let program = stand_in.dir.path().join("dc-lease");
    let text = std::fs::read_to_string(&program).unwrap();
    ryn_test_rules::script::write(
        &program,
        &text.replacen(
            "[ \"$1\" = run ] || exit 0",
            &format!("[ \"$1\" = claim ] && {{ {claim}; }}\n[ \"$1\" = run ] || exit 0"),
            1,
        ),
    );
    stand_in.vm.wait = wait;
    stand_in
}

#[test]
fn the_record_of_the_macos_check_names_the_wait_in_which_the_vm_came() {
    use std::time::Duration;
    let home = home_with_a_stale_tree();
    // Wait 4 is from 1.8 s to 2.4 s. The claim ends 2.1 s after its start at the earliest.
    // The wait of a claim is the wait of the last pass of the poll (every 100 ms) that saw it
    // run: a pass between 1.8 s and 2.0 s sees it run (0.2 s of margin for the poll), and a
    // slow machine can delay its end by 0.3 s before it counts in wait 5.
    let stand_in = stand_in_with_claim(home.path(), "sleep 2.1", Duration::from_millis(600));
    let check = stand_in.check();
    assert_eq!(check.outcome, Outcome::Pass, "{:?}", check.note);
    let seconds = check.seconds.unwrap();
    assert_eq!(
        check.line(),
        format!("Land-check: macos pass {seconds} s (the VM came in wait 4 of 10)")
    );
    assert_eq!(stand_in.calls()[..2], ["status", "claim"]);
    // A claim that gets the VM before the border of wait 1, which the poll sees after it:
    // the record says wait 1 (`macos_tests.rs`, `SHORTER_THAN_THE_POLL`).
    let stand_in = stand_in_with_claim(home.path(), "sleep 0.02", Duration::from_millis(40));
    let check = stand_in.check();
    assert!(
        check.line().ends_with("(the VM came in wait 1 of 10)"),
        "{}",
        check.line()
    );
    // The VM never comes: 10 waits, then the rule after the last wait.
    let wait = Duration::from_millis(150);
    let stand_in = stand_in_with_claim(home.path(), "exec sleep 30", wait);
    let check = stand_in.check();
    assert_eq!(check.outcome, crate::macos::AFTER_THE_LAST_WAIT);
    assert_eq!(check.note, Some(crate::macos::waits_note(10, wait)));
    assert!(
        check
            .line()
            .ends_with("(the macOS VM did not answer in 10 waits of 150 ms)"),
        "{}",
        check.line()
    );
    // One claim for the 10 waits, no command in the VM, and the release.
    let calls = stand_in.calls();
    assert_eq!(
        calls.iter().filter(|c| *c == "claim").count(),
        1,
        "{calls:?}"
    );
    assert!(!calls.contains(&"run".to_owned()), "{calls:?}");
    assert_eq!(calls.last().map(String::as_str), Some("release"));
}

#[test]
fn a_probe_that_passes_its_limit_gives_not_checked_and_releases_the_lease() {
    use std::time::{Duration, Instant};
    let dir = tempfile::tempdir().unwrap();
    let calls = dir.path().join("calls");
    let program = dir.path().join("dc-lease");
    ryn_test_rules::script::write(
        &program,
        &format!(
            "#!/bin/sh\necho \"$1\" >> '{}'\n[ \"$1\" = run ] && exec sleep 30\nexit 0\n",
            calls.display()
        ),
    );
    let vm = crate::macos::Vm {
        program: program.display().to_string(),
        wait: Duration::from_secs(1),
        waits: 10,
        command_limit: Duration::from_secs(1),
        place: crate::macos::space::Where::StandIn(dir.path().to_owned()),
    };
    let tree = crate::git::Git {
        dir: dir.path().to_owned(),
    };
    let logs = crate::step::Logs {
        dir: dir.path().join("logs"),
    };
    let start = Instant::now();
    let stop = std::sync::atomic::AtomicBool::new(false);
    let check = crate::macos::check_in(&vm, &tree, "0123abcd", &logs, &stop, &mut |_| {}).unwrap();
    assert!(
        start.elapsed() < Duration::from_secs(15),
        "{:?}",
        start.elapsed()
    );
    assert_eq!(check.outcome, Outcome::NotChecked);
    assert_eq!(
        check.note.as_deref(),
        Some("the macOS VM did not answer: it passed its time limit; the VM came in wait 1 of 10")
    );
    let calls = std::fs::read_to_string(&calls).unwrap();
    assert_eq!(
        calls.lines().collect::<Vec<_>>(),
        ["status", "claim", "run", "release"]
    );
}

#[test]
fn a_closed_pool_gives_not_checked_with_the_note_of_the_owner_at_once_and_no_second_claim() {
    use std::time::{Duration, Instant};
    let dir = tempfile::tempdir().unwrap();
    let calls = dir.path().join("calls");
    let program = dir.path().join("dc-lease");
    // `dc-lease` of a closed pool: each claim ends at once with 69 and its message.
    ryn_test_rules::script::write(
        &program,
        &format!(
            "#!/bin/sh\necho \"$1\" >> '{}'\n\
             [ \"$1\" = status ] && {{ echo '  closed since 2026-12-19 08:00:00 UTC (1 min) by \
             user@machine: test'; exit 0; }}\n\
             case \"$1\" in claim|run) ;; *) exit 0;; esac\n\
             echo 'readwyn-macos is closed by the owner: test. Do not retry.' >&2\nexit 69\n",
            calls.display()
        ),
    );
    // A wait for the VM of 10 minutes, as in a landing: the 69 must not wait for it.
    let vm = crate::macos::Vm {
        program: program.display().to_string(),
        wait: Duration::from_secs(600),
        waits: 10,
        command_limit: Duration::from_secs(600),
        place: crate::macos::space::Where::StandIn(dir.path().to_owned()),
    };
    let tree = crate::git::Git {
        dir: dir.path().to_owned(),
    };
    let logs = crate::step::Logs {
        dir: dir.path().join("logs"),
    };
    let start = Instant::now();
    let stop = std::sync::atomic::AtomicBool::new(false);
    let check = crate::macos::check_in(&vm, &tree, "0123abcd", &logs, &stop, &mut |_| {}).unwrap();
    assert!(
        start.elapsed() < Duration::from_secs(5),
        "{:?}",
        start.elapsed()
    );
    assert_eq!(check.outcome, Outcome::NotChecked);
    assert_eq!(check.note.as_deref(), Some(crate::lease::OWNER_CLOSED));
    // The status of the line of the first wait, one claim, the status that confirms the
    // close, no probe, no build, and the release of the lease that the tree can still hold.
    let calls = std::fs::read_to_string(&calls).unwrap();
    assert_eq!(
        calls.lines().collect::<Vec<_>>(),
        ["status", "claim", "status", "release"]
    );
}

#[test]
fn a_close_now_during_the_build_gives_not_checked_with_the_note_of_the_owner() {
    use crate::macos::result_of_build;
    use crate::step::End;
    let log = "ryn-land: the build starts\n   Compiling ryn-core\n\
               readwyn-macos is closed by the owner: test. Do not retry.\n";
    let (outcome, note) = result_of_build(End::Exit(Some(crate::lease::CLOSED)), log, true);
    assert_eq!(outcome, Outcome::NotChecked);
    assert_eq!(note.as_deref(), Some(crate::lease::OWNER_CLOSED));
    // A 69 that the status does not confirm, and another status of `dc-lease` during the
    // build, stay a lost connection.
    for end in [End::Exit(Some(crate::lease::CLOSED)), End::Exit(Some(1))] {
        let (outcome, note) = result_of_build(end, log, false);
        assert_eq!(outcome, Outcome::NotChecked);
        assert!(
            note.is_some_and(|n| n.starts_with("the connection to the macOS VM ended")),
            "{outcome:?}"
        );
    }
}

#[test]
fn a_close_after_the_failed_status_of_the_build_gives_fail() {
    use crate::macos::result_of_build;
    use crate::step::End;
    let log = "ryn-land: the build starts\nerror[E0425]: x\n\
               ryn-land: the build ended with status 101\n";
    let (outcome, note) = result_of_build(End::Exit(Some(crate::lease::CLOSED)), log, true);
    assert_eq!((outcome, note), (Outcome::Fail, None));
}

/// A stand-in `dc-lease` in `dir` that logs its arguments to `dir/calls` and gives no VM.
fn logging_dc_lease(dir: &std::path::Path) -> String {
    let program = dir.join("dc-lease");
    ryn_test_rules::script::write(
        &program,
        &format!(
            "#!/bin/sh\necho \"$*\" >> '{}'\nexit 1\n",
            dir.join("calls").display()
        ),
    );
    program.display().to_string()
}

fn calls_of(dir: &std::path::Path) -> Vec<String> {
    std::fs::read_to_string(dir.join("calls"))
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

#[test]
fn a_panic_in_the_check_releases_the_lease() {
    let dir = tempfile::tempdir().unwrap();
    let program = logging_dc_lease(dir.path());
    let root = dir.path().to_owned();
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let vm = crate::macos::Vm {
            program,
            wait: std::time::Duration::from_secs(1),
            waits: 10,
            command_limit: std::time::Duration::from_secs(1),
            place: crate::macos::space::Where::StandIn(std::path::PathBuf::from("/no/such/folder")),
        };
        let tree = crate::git::Git { dir: root };
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            crate::macos::check_with(&vm, &tree, |_| panic!("a fault of the check"))
        }));
        let _ = sender.send(result.is_err());
    });
    let panicked = receiver.recv_timeout(std::time::Duration::from_secs(10));
    assert_eq!(panicked, Ok(true), "the check did not end after its panic");
    let calls = calls_of(dir.path());
    assert!(
        calls
            .last()
            .is_some_and(|c| c.starts_with("release readwyn-macos")),
        "{calls:?}"
    );
}

#[test]
fn a_step_after_a_stop_does_not_start() {
    let dir = tempfile::tempdir().unwrap();
    let log = std::fs::File::create(dir.path().join("log")).unwrap();
    let stop = std::sync::atomic::AtomicBool::new(true);
    // A spawn of a program that does not exist gives `NoStart`: no spawn gives `Stopped`.
    let mut command = std::process::Command::new(dir.path().join("no-such-program"));
    let end = crate::step::run(
        &mut command,
        &log,
        None,
        std::time::Duration::from_secs(10),
        &stop,
    );
    assert_eq!(end, crate::step::End::Stopped);
    let text = std::fs::read_to_string(dir.path().join("log")).unwrap();
    assert!(!text.contains("did not start"), "{text}");
}

#[test]
fn the_free_space_reads_the_last_line_of_df() {
    let df = "Filesystem 1024-blocks Used Available Capacity Mounted on\n/dev/x 189792256 10 41943040 80% /\n";
    assert_eq!(crate::macos::free_gib(df), Some(40));
    assert_eq!(crate::macos::free_gib("df: no such file\n"), None);
}

#[test]
fn the_usage_names_each_mark_of_a_landing_of_check() {
    // `check.rs` prints these marks after `landed`; `tools/repair` reads them.
    for mark in ["(documents only)", "(macOS not checked)"] {
        assert!(usage().contains(&format!("\"{mark}\"")), "{mark}");
        assert!(
            include_str!("check.rs").contains(&format!("\" {mark}\"")),
            "{mark}"
        );
    }
}

#[test]
fn a_time_limit_of_a_step_in_a_group_ends_the_children_of_its_command() {
    let dir = tempfile::tempdir().unwrap();
    let log = std::fs::File::create(dir.path().join("log")).unwrap();
    let stop = std::sync::atomic::AtomicBool::new(false);
    let pid_file = dir.path().join("child");
    // The command starts a child (as the runner starts a build or a claim), and waits.
    let mut command = crate::step::shell(&format!(
        "sleep 300 & echo $! > '{}'; wait",
        pid_file.display()
    ));
    let end = crate::step::run_group(&mut command, &log, std::time::Duration::from_secs(1), &stop);
    assert_eq!(end, crate::step::End::TimedOut);
    let pid: i32 = std::fs::read_to_string(&pid_file)
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    let start = std::time::Instant::now();
    // SAFETY: kill(2) with the signal 0 sends nothing: it asks whether `pid` lives.
    while unsafe { libc::kill(pid, 0) } == 0 {
        assert!(
            start.elapsed() < std::time::Duration::from_secs(10),
            "the child {pid} of the step still runs"
        );
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

/// The top doc of `lib.rs` names each module and function that has no `#[cfg(unix)]`, and
/// the constants if one has none: these items build on each system, Windows too.
#[test]
fn the_top_doc_names_each_item_that_builds_on_each_system() {
    let source = include_str!("lib.rs");
    let doc = source
        .lines()
        .map_while(|line| line.strip_prefix("//!"))
        .collect::<Vec<_>>()
        .join(" ");
    let mut unix_only = false;
    let mut missing = Vec::new();
    for line in source.lines() {
        if line.starts_with("#[cfg(") {
            unix_only = line.contains("unix");
            continue;
        }
        if line.starts_with("#[") || line.starts_with("///") {
            continue;
        }
        let item = ["pub mod ", "mod ", "pub fn ", "pub const "]
            .into_iter()
            .find_map(|start| Some((start, line.strip_prefix(start)?)));
        if let (Some((start, rest)), false) = (item, unix_only) {
            let name: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            let words = if start == "pub const " {
                "the constants".to_owned()
            } else {
                format!("`{name}`")
            };
            if !doc.contains(&words) && !missing.contains(&words) {
                missing.push(words);
            }
        }
        unix_only = false;
    }
    assert!(
        missing.is_empty(),
        "the top doc of tools/land-tool/src/lib.rs does not name these items that build on \
         each system: {missing:?}"
    );
}
