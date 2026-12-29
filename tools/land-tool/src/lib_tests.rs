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
    for roots in [
        "",
        ":/t/a/x",
        "/:/t/a/x",
        "/home:/t/a/x",
        "w:x",
        "/t/../x:/t/a/x",
    ] {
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
    assert_eq!(
        parse(&args("check --macos")),
        Ok(Command::CheckMacos(Options::default()))
    );
    for wrong in ["check --macos HEAD", "check HEAD --macos"] {
        assert!(parse(&args(wrong)).is_err(), "{wrong}");
    }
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
        ("read tcp 192.0.2… | EOF", "read tcp … | EOF"),
    ] {
        let line = trailers("x", &[check("journey", Outcome::Pass, Some(1), Some(note))]);
        assert_eq!(
            line.lines().last(),
            Some(format!("Land-check: journey pass 1 s ({shown})").as_str())
        );
    }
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
    checks[6].outcome = Outcome::Pass;
    checks[6].note = Some("passed at the second run; the first run: gate-1: FAIL".to_owned());
    assert!(matches!(
        verdict(&trailers("x", &checks)),
        Verdict::Landed {
            journey: Some(true),
            ..
        }
    ));
    checks[6].outcome = Outcome::Fail;
    assert!(matches!(
        verdict(&trailers("x", &checks)),
        Verdict::Wrong(_)
    ));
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
    let comment = "// (docs/information/server.md, \"Commands\")";
    assert!(!comment.contains(&quoted) && !comment.contains(&after_folder));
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
fn a_failure_report_names_each_failed_test_of_nextest() {
    let mut log = String::new();
    for (n, word) in ["FAIL + LEAK", "TIMEOUT", "SIGSEGV"].iter().enumerate() {
        log.push_str(&format!("{word:>12} [   0.231s] ( 5/10) ryn-a t{n}\n"));
    }
    log.push_str(&"    a line of the output\n".repeat(40));
    let report = crate::step::report(&log);
    for n in 0..3 {
        assert!(report.contains(&format!("ryn-a t{n}")), "{report}");
    }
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
    let starts = "ryn-land: the build starts\n";
    let failed = format!("{starts}error[E0425]: x\nryn-land: the build ended with status 101\n");
    let passed = format!("{starts}ryn-land: the build ended with status 0\n");
    let closed = format!("{starts}readwyn-macos is closed by the owner: test. Do not retry.\n");
    let exit = |code| End::Exit(Some(code));
    for (end, log, pool_closed, outcome, note) in [
        (exit(1), &*failed, false, Outcome::Fail, None),
        (exit(0), &passed, false, Outcome::Pass, None),
        (End::Stopped, &passed, false, Outcome::Fail, Some("stopped")),
        (
            exit(1),
            starts,
            false,
            Outcome::NotChecked,
            Some("the connection to the macOS VM ended during the build: exit status 1"),
        ),
        (
            exit(255),
            "",
            false,
            Outcome::NotChecked,
            Some("the copy to the macOS VM failed: exit status 255"),
        ),
        (
            End::TimedOut,
            starts,
            false,
            Outcome::NotChecked,
            Some("the build in the macOS VM passed its time limit of 45 min"),
        ),
        (
            End::TimedOut,
            "",
            false,
            Outcome::NotChecked,
            Some("the copy to the macOS VM passed its time limit of 45 min"),
        ),
        (
            exit(69),
            &closed,
            true,
            Outcome::NotChecked,
            Some("the owner closed the macOS VM"),
        ),
        (
            exit(69),
            &closed,
            false,
            Outcome::NotChecked,
            Some("the connection to the macOS VM ended during the build: exit status 69"),
        ),
        (exit(69), &failed, true, Outcome::Fail, None),
    ] {
        assert_eq!(
            result_of_build(end, log, pool_closed),
            (outcome, note.map(str::to_owned)),
            "{end:?}, closed: {pool_closed}, {log:?}"
        );
    }
}

struct BuildInVm {
    code: Option<i32>,
    out: String,
    cargo: Vec<String>,
    old_file_is_gone: bool,
}

fn run_build_script(tar: u8, clippy: u8, build: u8) -> BuildInVm {
    let dir = tempfile::tempdir().unwrap();
    let bin = dir.path().join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let old_file = dir.path().join("readwyn-check/tree/src/old.rs");
    std::fs::create_dir_all(old_file.parent().unwrap()).unwrap();
    std::fs::write(&old_file, "").unwrap();
    let calls = dir.path().join("cargo-calls");
    ryn_test_rules::script::write(&bin.join("zsh"), "#!/bin/sh\nexec sh -c \"$2\"\n");
    ryn_test_rules::script::write(
        &bin.join("tar"),
        &format!("#!/bin/sh\ncat >/dev/null\nexit {tar}\n"),
    );
    ryn_test_rules::script::write(
        &bin.join("cargo"),
        &format!(
            "#!/bin/sh\n\
             echo \"${{PWD#\"$HOME\"}} ${{CARGO_TARGET_DIR#\"$HOME\"}} $CARGO_INCREMENTAL $*\" >> '{}'\n\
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
    BuildInVm {
        code: out.status.code(),
        out: String::from_utf8_lossy(&out.stdout).into_owned(),
        cargo: calls.lines().map(str::to_owned).collect(),
        old_file_is_gone: !old_file.exists(),
    }
}

#[test]
fn the_macos_check_builds_the_app_after_clippy_and_a_failed_build_fails_it() {
    let clippy = "/readwyn-check/tree /readwyn-check/target 0 +1.97.0 clippy --workspace \
                  --all-targets -- -D warnings";
    let app = "/readwyn-check/tree /readwyn-check/target 0 +1.97.0 build -p ryn-app --bin readwyn";
    for (clippy_ends, build_ends, status, cargo) in [
        (0, 0, 0, &[clippy, app][..]),
        (0, 101, 101, &[clippy, app]),
        (101, 0, 101, &[clippy]),
    ] {
        let run = run_build_script(0, clippy_ends, build_ends);
        assert_eq!(run.code, Some(status), "{}", run.out);
        assert_eq!(run.cargo, cargo);
        assert!(run.old_file_is_gone);
        assert_eq!(
            run.out,
            format!("ryn-land: the build starts\nryn-land: the build ended with status {status}\n")
        );
    }
    let no_copy = run_build_script(1, 0, 0);
    assert_eq!(no_copy.code, Some(1));
    assert_eq!(no_copy.out, "", "a failed copy is no failed build");
    assert_eq!(no_copy.cargo, [""; 0]);
}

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

    fn with_claim(mut self, claim: &str, wait: std::time::Duration) -> StandIn {
        let text = std::fs::read_to_string(&self.vm.program).unwrap();
        let run = "[ \"$1\" = run ] || exit 0";
        assert!(text.contains(run), "{text}");
        ryn_test_rules::script::write(
            std::path::Path::new(&self.vm.program),
            &text.replacen(
                run,
                &format!("[ \"$1\" = claim ] && {{ {claim}; }}\n{run}"),
                1,
            ),
        );
        self.vm.wait = wait;
        self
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

fn check_with_disk(home: &std::path::Path, free_gib: u64, freed_by: &str) -> Check {
    StandIn::new(home, free_gib, freed_by, "", 99).check()
}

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
    assert!(home.path().join("journeys-tree-gone").exists());
}

fn home_with_warm_folders() -> tempfile::TempDir {
    let home = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(home.path().join("readwyn-check/target/debug/incremental")).unwrap();
    std::fs::create_dir_all(home.path().join("readwyn-check/target/debug/deps")).unwrap();
    std::fs::create_dir_all(home.path().join("readwyn-check/tree")).unwrap();
    home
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
fn a_pool_that_the_owner_closes_after_the_probe_gives_not_checked_with_the_note_of_the_owner() {
    for (second_run, free) in [("the cleanup", 12), ("the build", 40)] {
        let home = home_with_warm_folders();
        let stand_in = StandIn::new(home.path(), free, "readwyn-check/target", "", 2);
        let check = stand_in.check();
        assert_eq!(check.outcome, Outcome::NotChecked, "{second_run}");
        assert_eq!(
            check.note.as_deref(),
            Some("the owner closed the macOS VM"),
            "{second_run}"
        );
        assert!(
            home.path()
                .join("readwyn-check/target/debug/incremental")
                .exists(),
            "{second_run}"
        );
        assert_eq!(
            stand_in.calls(),
            ["status", "claim", "run", "run", "status", "release"],
            "{second_run}"
        );
    }
}

#[test]
fn macos_space_waits_for_the_vm_outside_the_limit_of_its_commands() {
    use std::time::Duration;
    let home = home_with_warm_folders();
    let space = |stand_in: &StandIn| {
        let holder = crate::git::Git {
            dir: stand_in.dir.path().to_owned(),
        };
        let logs = crate::step::Logs {
            dir: stand_in.dir.path().join("logs"),
        };
        crate::macos::space_command_in(&stand_in.vm, &holder, &logs, 30).unwrap()
    };
    let full = || StandIn::new(home.path(), 12, "readwyn-check/target", "", 99);
    // The limit of the commands is 60 s, so only the wait can end this claim.
    let no_vm = full().with_claim("exec sleep 60", Duration::from_millis(200));
    assert_eq!(space(&no_vm), 1);
    assert_eq!(no_vm.calls(), ["claim", "release"]);
    assert!(home.path().join("readwyn-check/target").exists());
    let closed = full().with_claim("exit 69", Duration::from_secs(60));
    assert_eq!(space(&closed), crate::lease::CLOSED as u8);
    assert_eq!(closed.calls(), ["claim", "status", "release"]);
    let cleaned = full();
    assert_eq!(space(&cleaned), 0);
    assert!(!home.path().join("readwyn-check/target").exists());
    assert_eq!(cleaned.calls(), ["claim", "run", "run", "release"]);
}

/// Makes the claim of a stand-in `dc-lease` get the VM in wait `n` (2 or more): the call for the
/// holder of that wait opens the pipe that the claim reads.
pub(crate) fn come_in_wait(program: &str, n: u32) {
    let pipe = format!("{program}.pipe");
    let made = std::process::Command::new("mkfifo")
        .arg(&pipe)
        .status()
        .unwrap();
    assert!(made.success());
    let status = "\n[ \"$1\" = status ] && {";
    let text = std::fs::read_to_string(program).unwrap();
    assert!(text.contains(status), "{text}");
    let text = text.replacen(
        status,
        &format!(
            "\n[ \"$1\" = claim ] && {{ read -r come < '{pipe}'; exit 0; }}{status} \
             [ \"$(grep -c '^status$' \"${{0%/*}}/calls\")\" != {n} ] || echo > '{pipe}';"
        ),
        1,
    );
    ryn_test_rules::script::write(std::path::Path::new(program), &text);
}

#[test]
fn the_record_of_the_macos_check_names_the_wait_in_which_the_vm_came() {
    use std::time::Duration;
    let home = home_with_a_stale_tree();
    let mut stand_in = StandIn::new(home.path(), 40, "journeys-tree-gone", "", 99);
    stand_in.vm.wait = Duration::from_millis(600);
    come_in_wait(&stand_in.vm.program, 2);
    let check = stand_in.check();
    assert_eq!(check.outcome, Outcome::Pass, "{:?}", check.note);
    let seconds = check.seconds.unwrap();
    assert_eq!(
        check.line(),
        format!("Land-check: macos pass {seconds} s (the VM came in wait 2 of 10)")
    );
    let mut stand_in = StandIn::new(home.path(), 40, "journeys-tree-gone", "", 99)
        .with_claim("exec sleep 60", Duration::from_millis(150));
    stand_in.vm.waits = 2;
    let check = stand_in.check();
    assert_eq!(check.outcome, Outcome::NotChecked);
    assert!(
        check
            .line()
            .ends_with("(the macOS VM did not answer in 2 waits of 150 ms)"),
        "{}",
        check.line()
    );
    assert_eq!(
        stand_in.calls(),
        ["status", "claim", "status", "release"],
        "no command runs in the VM"
    );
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
            "#!/bin/sh\necho \"$1\" >> '{}'\n[ \"$1\" = run ] && exec sleep 60\nexit 0\n",
            calls.display()
        ),
    );
    let vm = crate::macos::Vm {
        program: program.display().to_string(),
        wait: Duration::from_secs(60),
        waits: 10,
        command_limit: Duration::from_millis(200),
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
        start.elapsed() < Duration::from_secs(25),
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
        start.elapsed() < Duration::from_secs(60),
        "{:?}",
        start.elapsed()
    );
    assert_eq!(check.outcome, Outcome::NotChecked);
    assert_eq!(check.note.as_deref(), Some(crate::lease::OWNER_CLOSED));
    let calls = std::fs::read_to_string(&calls).unwrap();
    assert_eq!(
        calls.lines().collect::<Vec<_>>(),
        ["status", "claim", "status", "release"]
    );
}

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
    let usage = usage().split_whitespace().collect::<Vec<_>>().join(" ");
    for mark in [
        "(documents only)",
        "(macOS not checked)",
        "(journey not checked)",
    ] {
        assert!(usage.contains(&format!("\"{mark}\"")), "{mark}");
    }
}

#[test]
fn a_time_limit_of_a_step_in_a_group_ends_the_children_of_its_command() {
    let dir = tempfile::tempdir().unwrap();
    let log = std::fs::File::create(dir.path().join("log")).unwrap();
    let stop = std::sync::atomic::AtomicBool::new(false);
    let pid_file = dir.path().join("child");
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
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}
