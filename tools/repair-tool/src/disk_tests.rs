//! Each test works in a temporary folder of its own: its roots, its main checkout, its
//! `/proc`, its session folder, its clock, and a stand-in `git` that logs each call and
//! removes nothing. No test names the home folder, the worktrees of the host, or `/tmp` itself.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::*;
use crate::finding::{Attempt, Kind, State};

const GIB: u64 = KIB_IN_GIB;

fn finding(id: &str, state: State, branches: &[&str]) -> Finding {
    Finding {
        id: id.into(),
        detector: "owner".into(),
        kind: Kind::Fault,
        system: "any".into(),
        name: id.into(),
        main: "0123".into(),
        command: "true".into(),
        output: Vec::new(),
        cause: None,
        alone: Vec::new(),
        found: 1,
        first_found: "t".into(),
        last_found: "t".into(),
        last_passed: None,
        state,
        attempts: branches
            .iter()
            .map(|b| Attempt {
                started: "t".into(),
                branch: (*b).into(),
                result: None,
            })
            .collect(),
        landing: (state == State::Landed).then(|| "abc".to_owned()),
        question: None,
        options: Vec::new(),
        answer: None,
        notes: Vec::new(),
    }
}

#[test]
fn only_a_finding_that_ended_after_a_repair_on_its_branch_gives_its_worktrees() {
    let findings = [
        finding("landed", State::Landed, &["repair/landed"]),
        finding("confirmed", State::Confirmed, &["repair/confirmed"]),
        finding("escalated", State::Escalated, &["repair/escalated"]),
        finding("open", State::Open, &["repair/open"]),
        finding("in-repair", State::InRepair, &["repair/in-repair"]),
        finding("never-started", State::Escalated, &[]),
        // A record whose branch is no branch of its repair gives nothing.
        finding("other", State::Landed, &["sid/x"]),
    ];
    let made: Vec<(String, Ended)> = ended(&findings)
        .into_iter()
        .map(|m| (m.id, m.ended))
        .collect();
    assert_eq!(
        made,
        [
            ("landed".to_owned(), Ended::Landed),
            ("confirmed".to_owned(), Ended::Landed),
            ("escalated".to_owned(), Ended::Escalated),
        ]
    );
    assert_eq!(
        ended_why(&findings[0]).as_deref(),
        Some("the repair of landed landed as abc")
    );
}

#[test]
fn a_kept_finding_ended_and_gives_the_worktrees_of_its_repair() {
    let kept = finding("kept", State::Kept, &["repair/kept"]);
    assert_eq!(
        ended_why(&kept).as_deref(),
        Some("the owner kept kept as it is")
    );
    let made = made_for(&kept).expect("made");
    assert_eq!(made.ended, Ended::Landed);
}

#[test]
fn a_fix_that_the_owner_named_is_no_landing_of_a_repair() {
    let mut named = finding("named", State::Landed, &["repair/named"]);
    named.landing = Some("c0ffee1".into());
    named.attempts[0].result = Some("failed: no fix".into());
    named.answer = Some(crate::finding::Answer {
        at: "t".into(),
        decision: Decision::Landed("c0ffee1".into()),
        saw: Vec::new(),
        cause: None,
    });
    assert_eq!(
        ended_why(&named).as_deref(),
        Some("the fix c0ffee1 that the owner named for named landed")
    );
    named.state = State::Confirmed;
    assert_eq!(
        ended_why(&named).as_deref(),
        Some("the fix c0ffee1 that the owner named for named landed")
    );
    // A repair that landed after the answer of the owner is a landing of a repair.
    named.attempts[0].result = Some("landed c0ffee1".into());
    assert_eq!(
        ended_why(&named).as_deref(),
        Some("the repair of named landed as c0ffee1")
    );
}

struct Fixture {
    _dir: tempfile::TempDir,
    dir: PathBuf,
    roots: Vec<PathBuf>,
    main: PathBuf,
    proc_dir: PathBuf,
    sessions: PathBuf,
    git: String,
}

/// A worktree of a fixture: the index of its root, its name, its head, and its branch.
type Tree<'a> = (usize, &'a str, &'a str, &'a str);

impl Fixture {
    /// The worktrees of `worktrees`, each with a git folder and a profile folder
    /// `target/debug`; the commits of `in_base` (heads, and `refs/heads/<branch>`) are in
    /// `origin/main`.
    fn new(worktrees: &[Tree], in_base: &[&str]) -> Fixture {
        let temp = tempfile::tempdir().unwrap();
        let dir = std::fs::canonicalize(temp.path()).unwrap();
        let f = Fixture {
            _dir: temp,
            git: dir.join("git").to_string_lossy().into_owned(),
            roots: vec![dir.join("worktrees"), dir.join("t3-worktrees")],
            main: dir.join("main"),
            proc_dir: dir.join("proc"),
            sessions: dir.join("sessions"),
            dir,
        };
        for folder in f.roots.iter().chain([&f.main, &f.proc_dir, &f.sessions]) {
            std::fs::create_dir_all(folder).unwrap();
        }
        std::fs::create_dir_all(f.proc_dir.join("1")).unwrap();
        std::os::unix::fs::symlink(&f.main, f.proc_dir.join("1/cwd")).unwrap();
        std::fs::create_dir_all(f.sessions.join("session-a/tasks")).unwrap();
        let mut list = format!(
            "worktree {}\0HEAD m\0branch refs/heads/main\0\0",
            f.main.display()
        );
        let mut branches = String::new();
        for (root, name, head, branch) in worktrees {
            let path = f.roots[*root].join(name);
            let git = f.main.join(".git/worktrees").join(name);
            std::fs::create_dir_all(&git).unwrap();
            std::fs::write(git.join("HEAD"), "x").unwrap();
            std::fs::create_dir_all(path.join("target/debug/.fingerprint")).unwrap();
            std::fs::write(path.join("target/debug/file"), "x").unwrap();
            std::fs::write(path.join(".git"), format!("gitdir: {}\n", git.display())).unwrap();
            list.push_str(&format!(
                "worktree {}\0HEAD {head}\0branch refs/heads/{branch}\0\0",
                path.display()
            ));
            branches.push_str(&format!("{branch}\n"));
        }
        std::fs::write(f.dir.join("worktrees.z"), list).unwrap();
        std::fs::write(f.dir.join("branches"), branches).unwrap();
        std::fs::write(f.dir.join("in-base"), in_base.join("\n") + "\n").unwrap();
        std::fs::write(f.dir.join("calls"), "").unwrap();
        ryn_test_rules::script::write(
            Path::new(&f.git),
            &format!(
                "#!/bin/sh\nd={dir}\nshift 2\necho \"$*\" >> \"$d/calls\"\n\
                 case \"$1 $2\" in\n\
                 'worktree list') cat \"$d/worktrees.z\" ;;\n\
                 'merge-base --is-ancestor') grep -qx \"$3\" \"$d/in-base\" ;;\n\
                 'rev-parse --verify') b=${{4#refs/heads/}}; grep -qx \"$b\" \"$d/branches\" && echo \"head-of-$b\" ;;\n\
                 'cow remove'|'branch -d') ;;\n\
                 *) echo \"unknown call $*\" >&2; exit 2 ;;\n\
                 esac\n",
                dir = f.dir.display()
            ),
        );
        f
    }

    fn path(&self, root: usize, name: &str) -> PathBuf {
        self.roots[root].join(name)
    }

    fn calls(&self) -> Vec<String> {
        std::fs::read_to_string(self.dir.join("calls"))
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    fn removals(&self) -> Vec<String> {
        self.calls()
            .into_iter()
            .filter(|c| c.starts_with("cow ") || c.starts_with("branch "))
            .collect()
    }

    /// The host of the fixture, whose clock is 12 hours and one minute ahead: each change of
    /// the fixture is old.
    fn on_host<T>(
        &self,
        free: &dyn Fn() -> Result<u64, String>,
        run: impl FnOnce(&Host) -> T,
    ) -> T {
        let host = Host {
            git: &self.git,
            main: &self.main,
            roots: &self.roots,
            repair_root: &self.roots[0],
            proc_dir: &self.proc_dir,
            free_kib: free,
            now: SystemTime::now() + host_disk::QUIET + Duration::from_secs(60),
            stop: &|| false,
            holders: &|| Ok(Vec::new()),
        };
        run(&host)
    }

    /// [`clean`] with a disk whose measures give the GiB of `free` in turn, and the last one
    /// after them.
    fn clean(&self, findings: &[Finding], free: &[u64], dry_run: bool) -> Cleanup {
        let calls = Cell::new(0);
        let free = || {
            let n = calls.get();
            calls.set(n + 1);
            Ok(free[n.min(free.len() - 1)] * GIB)
        };
        // A stand-in `du`: the length of the path in GiB, so that the rows have an order.
        let du = |p: &Path| Some(p.as_os_str().len() as u64 * GIB);
        self.on_host(&free, |host| {
            clean(host, findings, LIMIT_KIB, &du, &self.sessions, dry_run)
        })
    }
}

#[test]
fn the_limit_of_the_cleanup_is_the_limit_of_the_host() {
    assert_eq!(LIMIT_KIB, host_disk::LIMIT_GIB * KIB_IN_GIB);
    assert!(crate::usage().contains(&format!("under {} GiB", host_disk::LIMIT_GIB)));
}

#[test]
fn a_landed_repair_worktree_goes_with_its_merged_branch_and_an_open_one_stays() {
    let f = Fixture::new(
        &[
            (0, "landed", "landed-head", "repair/landed"),
            (0, "landed-review", "review-head", "repair/landed-review"),
            (0, "open", "open-head", "repair/open"),
        ],
        &["landed-head", "open-head", "refs/heads/repair/landed"],
    );
    let findings = [
        finding("landed", State::Landed, &["repair/landed"]),
        finding("open", State::Open, &["repair/open"]),
    ];
    let cleanup = f.clean(&findings, &[100], false);
    assert_eq!(
        f.removals(),
        [
            format!("cow remove --warm {}", f.path(0, "landed").display()),
            "branch -d repair/landed".to_owned(),
            format!("cow remove --warm {}", f.path(0, "landed-review").display()),
        ],
        "{:?}",
        cleanup.lines
    );
    let text = cleanup.lines.join("\n");
    assert!(
        text.contains("its branch repair/landed-review at head-of-repair/landed-review stays: it is not in origin/main"),
        "{text}"
    );
    // Above the limit: no build folder goes, and the finding of the owner passes.
    assert!(f.path(0, "open/target/debug/file").exists());
    assert!(cleanup.found.is_empty());
    assert_eq!(cleanup.passed.len(), 1);
}

#[test]
fn a_record_of_another_branch_never_removes_a_worktree_of_the_owner() {
    let f = Fixture::new(
        &[(1, "x", "x-head", "sid/x"), (0, "x", "x-head", "sid/x")],
        &["x-head", "refs/heads/sid/x"],
    );
    // A record written before `tools/repair start` refused other branches.
    let findings = [finding("x", State::Landed, &["sid/x"])];
    let cleanup = f.clean(&findings, &[100], false);
    assert!(f.removals().is_empty(), "{:?}", cleanup.lines);
    assert!(f.path(1, "x/target/debug/file").exists());
}

#[test]
fn an_escalated_repair_loses_its_worktree_and_keeps_its_branch() {
    let f = Fixture::new(
        &[(0, "esc", "esc-head", "repair/esc")],
        &["esc-head", "refs/heads/repair/esc"],
    );
    let findings = [finding("esc", State::Escalated, &["repair/esc"])];
    let lines = f.on_host(&|| Ok(100 * GIB), |host| on_end(host, &findings[0]));
    assert_eq!(
        f.removals(),
        [format!("cow remove --warm {}", f.path(0, "esc").display())]
    );
    assert!(
        lines
            .iter()
            .any(|l| l.contains("its branch repair/esc at head-of-repair/esc stays for the owner")),
        "{lines:?}"
    );
}

#[test]
fn the_end_of_a_finding_removes_its_worktree_and_an_open_finding_keeps_it() {
    let f = Fixture::new(
        &[
            (0, "done", "done-head", "repair/done"),
            (0, "open", "open-head", "repair/open"),
        ],
        &["done-head", "open-head"],
    );
    let open = finding("open", State::Open, &["repair/open"]);
    assert!(
        f.on_host(&|| Ok(100 * GIB), |host| on_end(host, &open))
            .is_empty()
    );
    assert!(f.calls().is_empty());
    let done = finding("done", State::Landed, &["repair/done"]);
    let lines = f.on_host(&|| Ok(100 * GIB), |host| on_end(host, &done));
    assert_eq!(
        f.removals(),
        [format!("cow remove --warm {}", f.path(0, "done").display())],
        "{lines:?}"
    );
}

#[test]
fn under_the_limit_the_cargo_output_goes_and_the_owner_gets_a_finding_with_the_largest_folders() {
    let f = Fixture::new(
        &[
            (0, "landed", "landed-head", "sid/landed"),
            (0, "open", "open-head", "sid/open"),
            (1, "another-open-worktree", "o-head", "sid/o"),
        ],
        &["landed-head"],
    );
    let cleanup = f.clean(&[], &[30, 40], false);
    assert!(!f.path(0, "landed/target/debug").exists());
    assert!(f.path(0, "open/target/debug/file").exists());
    assert_eq!(cleanup.found.len(), 1, "{:?}", cleanup.lines);
    assert!(cleanup.passed.is_empty());
    let seen = &cleanup.found[0];
    assert_eq!(seen.id(), "host-disk-free-space-any");
    let text = seen.output.join("\n");
    assert!(text.contains("had 30 GiB free"), "{text}");
    assert!(text.contains("removed 1 folders: 40 GiB free"), "{text}");
    // The table is sorted by size: the longest path first.
    let long = f.path(1, "another-open-worktree/target");
    let short = f.path(0, "open/target");
    let at = |p: &Path| text.find(&format!(" GiB {}", p.display())).expect("row");
    assert!(at(&long) < at(&short), "{text}");
    // The session folders are named, and stay.
    let session = f.sessions.join("session-a");
    assert!(
        text.contains(&format!(" GiB {}", session.display())),
        "{text}"
    );
    assert!(session.join("tasks").exists());
}

#[test]
fn the_owner_gets_no_finding_if_the_cargo_output_freed_the_disk() {
    let f = Fixture::new(
        &[(0, "landed", "landed-head", "sid/landed")],
        &["landed-head"],
    );
    let limit = host_disk::LIMIT_GIB;
    // The first measure of the cleanup, the one at the start of rung 2, and the one after
    // the worktree.
    let cleanup = f.clean(&[], &[limit - 1, limit - 1, limit], false);
    assert!(!f.path(0, "landed/target/debug").exists());
    assert!(cleanup.found.is_empty(), "{:?}", cleanup.found);
    assert_eq!(cleanup.passed.len(), 1);
}

#[test]
fn a_dry_run_names_each_rung_and_records_nothing() {
    let f = Fixture::new(
        &[
            (0, "landed", "repair-head", "repair/landed"),
            (0, "sid-landed", "landed-head", "sid/landed"),
        ],
        &["landed-head"],
    );
    let findings = [finding("landed", State::Landed, &["repair/landed"])];
    let cleanup = f.clean(&findings, &[100], true);
    let text = cleanup.lines.join("\n");
    assert!(
        text.contains(&format!(
            "would remove the worktree {}",
            f.path(0, "landed").display()
        )),
        "{text}"
    );
    assert!(
        text.contains(&format!(
            "would remove {}",
            f.path(0, "sid-landed/target/debug").display()
        )),
        "{text}"
    );
    assert!(cleanup.found.is_empty() && cleanup.passed.is_empty());
    assert!(f.path(0, "sid-landed/target/debug/file").exists());
    assert!(f.removals().is_empty());
}
