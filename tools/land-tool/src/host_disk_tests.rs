use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use super::*;

const GIB: u64 = KIB_IN_GIB;
const LIMIT: u64 = 47 * GIB;

struct Fixture {
    _dir: tempfile::TempDir,
    dir: PathBuf,
    roots: Vec<PathBuf>,
    main: PathBuf,
    proc_dir: PathBuf,
    git: String,
    holders: Box<dyn Fn() -> Result<Vec<String>, String>>,
}

impl Fixture {
    fn new() -> Fixture {
        let temp = tempfile::tempdir().unwrap();
        // On macOS the temporary folder is behind a link.
        let dir = std::fs::canonicalize(temp.path()).unwrap();
        let roots = vec![dir.join("worktrees"), dir.join("t3-worktrees")];
        for root in &roots {
            std::fs::create_dir_all(root).unwrap();
        }
        let main = dir.join("main");
        std::fs::create_dir_all(main.join(".git/worktrees")).unwrap();
        let proc_dir = dir.join("proc");
        std::fs::create_dir_all(&proc_dir).unwrap();
        let git = dir.join("git");
        ryn_test_rules::script::write(
            &git,
            &format!(
                "#!/bin/sh\nd={dir}\nshift 2\necho \"$*\" >> \"$d/calls\"\n\
                 case \"$1 $2\" in\n\
                 'worktree list') cat \"$d/worktrees.z\" ;;\n\
                 'merge-base --is-ancestor') grep -qx \"$3\" \"$d/in-base\" ;;\n\
                 'rev-parse --verify') b=${{4#refs/heads/}}; grep -qx \"$b\" \"$d/branches\" && echo \"head-of-$b\" ;;\n\
                 'cow remove') [ ! -e \"$d/cow-refuses\" ] || {{ echo 'uncommitted changes' >&2; exit 1; }}\n\
                 if [ -e \"$d/start-process\" ]; then read pid folder < \"$d/start-process\"; \
                 mkdir -p \"$d/proc/$pid\"; ln -s \"$folder\" \"$d/proc/$pid/cwd\"; fi ;;\n\
                 'branch -d') ;;\n\
                 *) echo \"unknown call $*\" >&2; exit 2 ;;\n\
                 esac\n",
                dir = dir.display()
            ),
        );
        for file in ["calls", "in-base", "branches"] {
            std::fs::write(dir.join(file), "").unwrap();
        }
        let holders_dir = dir.clone();
        let holders = Box::new(move || {
            if holders_dir.join("holders-fail").exists() {
                return Err("dc-lease status: exit status 1".to_owned());
            }
            Ok(std::fs::read_to_string(holders_dir.join("holders"))
                .unwrap_or_default()
                .lines()
                .map(str::to_owned)
                .collect())
        });
        let fixture = Fixture {
            _dir: temp,
            holders,
            git: git.to_string_lossy().into_owned(),
            dir,
            roots,
            main,
            proc_dir,
        };
        fixture.process(1, &fixture.main.clone());
        fixture
    }

    fn folder(&self, path: &Path, profiles: &[&str]) {
        std::fs::create_dir_all(path).unwrap();
        let git = self.git_folder(path);
        std::fs::create_dir_all(&git).unwrap();
        std::fs::write(git.join("HEAD"), "ref: refs/heads/x\n").unwrap();
        std::fs::write(git.join("index"), "x").unwrap();
        std::fs::write(path.join(".git"), format!("gitdir: {}\n", git.display())).unwrap();
        for name in profiles {
            self.profile(&path.join("target").join(name));
        }
    }

    fn profile(&self, path: &Path) {
        std::fs::create_dir_all(path.join(".fingerprint")).unwrap();
        std::fs::write(path.join("file"), "x").unwrap();
    }

    fn git_folder(&self, path: &Path) -> PathBuf {
        let name = path.file_name().unwrap();
        self.main.join(".git/worktrees").join(name)
    }

    fn list(&self, worktrees: &[(&Path, &str, Option<&str>)]) {
        let mut out = Vec::new();
        let main_entry = format!(
            "worktree {}\0HEAD main-head\0branch refs/heads/main\0\0",
            self.main.display()
        );
        out.extend_from_slice(main_entry.as_bytes());
        for (path, head, branch) in worktrees {
            out.extend_from_slice(format!("worktree {}\0HEAD {head}\0", path.display()).as_bytes());
            match branch {
                Some(branch) => {
                    out.extend_from_slice(format!("branch refs/heads/{branch}\0").as_bytes())
                }
                None => out.extend_from_slice(b"detached\0"),
            }
            out.push(0);
        }
        std::fs::write(self.dir.join("worktrees.z"), out).unwrap();
    }

    fn lock(&self, path: &Path) {
        let entry = format!("worktree {}\0", path.display());
        let listed = self.listed().replace(&entry, &format!("{entry}locked\0"));
        std::fs::write(self.dir.join("worktrees.z"), listed).unwrap();
    }

    fn listed(&self) -> String {
        std::fs::read_to_string(self.dir.join("worktrees.z")).unwrap()
    }

    fn in_base(&self, heads: &[&str]) {
        std::fs::write(self.dir.join("in-base"), heads.join("\n") + "\n").unwrap();
    }

    fn branches(&self, branches: &[&str]) {
        std::fs::write(self.dir.join("branches"), branches.join("\n") + "\n").unwrap();
    }

    fn process(&self, pid: u32, folder: &Path) {
        let entry = self.proc_dir.join(pid.to_string());
        std::fs::create_dir_all(&entry).unwrap();
        std::os::unix::fs::symlink(folder, entry.join("cwd")).unwrap();
    }

    fn program(&self, pid: u32, exe: &Path, args: &[&str]) {
        self.process(pid, &self.main.clone());
        let entry = self.proc_dir.join(pid.to_string());
        std::os::unix::fs::symlink(exe, entry.join("exe")).unwrap();
        let mut line = Vec::new();
        for arg in args {
            line.extend_from_slice(arg.as_bytes());
            line.push(0);
        }
        std::fs::write(entry.join("cmdline"), line).unwrap();
    }

    fn calls(&self) -> Vec<String> {
        std::fs::read_to_string(self.dir.join("calls"))
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    fn host<'a>(&'a self, free: &'a dyn Fn() -> Result<u64, String>) -> Host<'a> {
        self.host_at(free, SystemTime::now() + QUIET + Duration::from_secs(60))
    }

    fn host_at<'a>(
        &'a self,
        free: &'a dyn Fn() -> Result<u64, String>,
        now: SystemTime,
    ) -> Host<'a> {
        Host {
            git: &self.git,
            main: &self.main,
            roots: &self.roots,
            repair_root: &self.roots[0],
            proc_dir: &self.proc_dir,
            free_kib: free,
            pause: &|_| {},
            now,
            stop: &never,
            holders: &*self.holders,
        }
    }
}

fn never() -> bool {
    false
}

fn always() -> bool {
    true
}

fn measure(first: u64, then: u64) -> impl Fn() -> Result<u64, String> {
    let calls = Cell::new(0);
    move || {
        let n = calls.get();
        calls.set(n + 1);
        Ok(if n == 0 { first } else { then } * GIB)
    }
}

fn lines_of(run: impl FnOnce(&mut dyn FnMut(&str))) -> Vec<String> {
    let mut lines = Vec::new();
    run(&mut |line: &str| lines.push(line.to_owned()));
    lines
}

fn landed(id: &str) -> Made {
    Made::new(id, Ended::Landed, "the repair landed as abc").unwrap()
}

#[test]
fn the_list_of_the_worktrees_reads_paths_heads_branches_and_locks() {
    let out = b"worktree /a/main\0HEAD 1111\0branch refs/heads/main\0\0\
worktree /a/x y\0HEAD 2222\0detached\0locked reason\0\0worktree /a/bare\0bare\0\0";
    assert_eq!(
        parse_worktrees(out),
        [
            Worktree {
                path: "/a/main".into(),
                head: Some("1111".into()),
                branch: Some("main".into()),
                locked: false,
            },
            Worktree {
                path: "/a/x y".into(),
                head: Some("2222".into()),
                branch: None,
                locked: true,
            },
            Worktree {
                path: "/a/bare".into(),
                head: None,
                branch: None,
                locked: false,
            },
        ]
    );
}

#[test]
fn a_root_must_be_absolute_and_deep() {
    for bad in ["/", "/home", "relative/folder", "/home/../etc"] {
        assert!(check_roots(&[PathBuf::from(bad)]).is_err(), "{bad}");
    }
    assert!(check_roots(&[PathBuf::from("/home/u/.worktrees/readwyn")]).is_ok());
}

#[test]
fn only_a_real_folder_directly_under_a_root_can_go() {
    let f = Fixture::new();
    let inside = f.roots[0].join("a");
    let elsewhere = f.dir.join("elsewhere").join("a");
    let hidden = f.roots[0].join(".git-cow");
    let deep = f.roots[0].join(".git-cow").join("readwyn");
    let below = f.roots[0].join("a").join("b");
    for path in [&inside, &elsewhere, &hidden, &deep, &below] {
        std::fs::create_dir_all(path).unwrap();
    }
    let link = f.roots[1].join("link");
    std::os::unix::fs::symlink(&elsewhere, &link).unwrap();
    let linked_root = f.dir.join("linked-root");
    std::os::unix::fs::symlink(&f.roots[0], &linked_root).unwrap();
    let mut roots = f.roots.clone();
    roots.push(linked_root.clone());
    assert_eq!(allowed(&inside, &roots), Ok(()));
    let outside = "no folder of the roots";
    for (path, why) in [
        (elsewhere, outside),
        (deep, outside),
        (below, outside),
        (f.roots[0].clone(), outside),
        (hidden, "its name starts with ."),
        (link, "a link or a file"),
        (linked_root.join("a"), "its real path is"),
        (f.roots[0].join("..").join("elsewhere"), "has a . or .."),
        (PathBuf::from("relative/a"), "is not absolute"),
        (f.roots[0].join("missing"), "No such file"),
    ] {
        let refused = allowed(&path, &roots).expect_err(&path.display().to_string());
        assert!(refused.contains(why), "{}: {refused}", path.display());
    }
}

#[test]
fn only_the_id_of_a_finding_makes_the_worktrees_of_a_repair() {
    for bad in [
        "",
        "sid/x",
        "../x",
        "X",
        "-x",
        "a b",
        "a.b",
        &"x".repeat(101),
    ] {
        assert!(Made::new(bad, Ended::Landed, "").is_none(), "{bad}");
    }
    let made = landed("owner-x-any");
    for (branch, part) in [
        ("repair/owner-x-any", Some(Part::Repair)),
        ("repair/owner-x-any-review", Some(Part::Review)),
        ("repair/owner-x-any-review1", Some(Part::Review)),
        ("repair/owner-x-any-review12", Some(Part::Review)),
        ("repair/owner-x-any-reviewer", None),
        ("repair/owner-x-any-review1-copy", None),
        ("repair/owner-x-any1", None),
        ("repair/owner-x-an", None),
        ("repair/an-owner-x-any-review", None),
        ("owner-x-any-review1", None),
    ] {
        assert_eq!(made.part(branch), part, "{branch}");
    }
}

#[test]
fn each_numbered_review_of_a_landed_repair_goes_without_its_build() {
    let f = Fixture::new();
    let id = "owner-x-any";
    let reviews = [1, 2].map(|n| f.roots[0].join(format!("{id}-review{n}")));
    let elsewhere = f.roots[1].join(format!("{id}-review3"));
    for path in reviews.iter().chain([&elsewhere]) {
        f.folder(path, &["debug"]);
    }
    f.list(&[
        (&reviews[0], "head-1", Some("repair/owner-x-any-review1")),
        (&reviews[1], "head-2", Some("repair/owner-x-any-review2")),
        (&elsewhere, "head-3", Some("repair/owner-x-any-review3")),
    ]);
    f.branches(&["repair/owner-x-any-review1", "repair/owner-x-any-review2"]);
    let free = measure(20, 99);
    let host = f.host(&free);
    let mut rung = Rung::default();
    lines_of(|say| rung = remove_worktrees(&host, &[landed(id)], false, say));
    assert_eq!(rung.removed, reviews);
    let removals: Vec<String> = f
        .calls()
        .into_iter()
        .filter(|call| call.starts_with("cow "))
        .collect();
    let expected = reviews.map(|path| format!("cow remove {}", path.display()));
    assert_eq!(removals, expected);
}

#[test]
fn a_landed_repair_worktree_goes_and_its_merged_branch_goes_with_git_branch_d() {
    let f = Fixture::new();
    let worktree = f.roots[0].join("owner-x-any");
    let review = f.roots[0].join("owner-x-any-review");
    f.folder(&worktree, &["debug"]);
    f.folder(&review, &["debug"]);
    f.list(&[
        (&worktree, "repair-head", Some("repair/owner-x-any")),
        (&review, "review-head", Some("repair/owner-x-any-review")),
    ]);
    f.branches(&["repair/owner-x-any", "repair/owner-x-any-review"]);
    f.in_base(&[
        "refs/heads/repair/owner-x-any",
        "refs/heads/repair/owner-x-any-review",
    ]);
    let free = measure(20, 99);
    let host = f.host(&free);
    let mut rung = Rung::default();
    let lines =
        lines_of(|say| rung = remove_worktrees(&host, &[landed("owner-x-any")], false, say));
    assert_eq!(rung.removed, [worktree.clone(), review.clone()]);
    assert_eq!(rung.free_kib, Some(20 * GIB));
    let calls = f.calls();
    for removal in [
        format!("cow remove --warm {}", worktree.display()),
        format!("cow remove {}", review.display()),
    ] {
        assert!(calls.contains(&removal), "{removal}: {calls:?}");
    }
    assert!(
        calls.contains(&"branch -d repair/owner-x-any".to_owned()),
        "{calls:?}"
    );
    assert!(
        !calls.iter().any(|c| c.starts_with("branch -D")),
        "{calls:?}"
    );
    assert!(
        lines[0].contains("its branch repair/owner-x-any at head-of-repair/owner-x-any is deleted"),
        "{lines:?}"
    );
}

#[test]
fn the_branch_of_a_landed_repair_that_is_not_in_the_base_stays() {
    let f = Fixture::new();
    let worktree = f.roots[0].join("owner-x-any");
    f.folder(&worktree, &[]);
    f.list(&[(&worktree, "repair-head", Some("repair/owner-x-any"))]);
    f.branches(&["repair/owner-x-any"]);
    let free = measure(20, 20);
    let host = f.host(&free);
    let lines = lines_of(|say| {
        remove_worktrees(&host, &[landed("owner-x-any")], false, say);
    });
    assert!(
        lines[0].contains("its branch repair/owner-x-any at head-of-repair/owner-x-any stays: it is not in origin/main"),
        "{lines:?}"
    );
    assert!(!f.calls().iter().any(|c| c.starts_with("branch ")));
}

#[test]
fn the_branch_of_an_escalated_repair_stays_for_the_owner() {
    let f = Fixture::new();
    let worktree = f.roots[0].join("owner-x-any");
    f.folder(&worktree, &[]);
    f.list(&[(&worktree, "repair-head", Some("repair/owner-x-any"))]);
    f.branches(&["repair/owner-x-any"]);
    f.in_base(&["refs/heads/repair/owner-x-any"]);
    let free = measure(20, 20);
    let host = f.host(&free);
    let made = Made::new("owner-x-any", Ended::Escalated, "it went to the owner").unwrap();
    let mut rung = Rung::default();
    let lines = lines_of(|say| rung = remove_worktrees(&host, &[made], false, say));
    assert_eq!(rung.removed, [worktree]);
    assert!(lines[0].contains("stays for the owner"), "{lines:?}");
    let calls = f.calls();
    assert!(!calls.iter().any(|c| c.starts_with("branch ")), "{calls:?}");
    assert!(
        !calls.iter().any(|c| c.starts_with("merge-base")),
        "{calls:?}"
    );
}

#[test]
fn a_branch_of_a_repair_in_another_folder_stays_with_its_branch() {
    let f = Fixture::new();
    let t3 = f.roots[1].join("x");
    let other = f.roots[0].join("y-copy");
    f.folder(&t3, &["debug"]);
    f.folder(&other, &["debug"]);
    f.list(&[
        (&t3, "x-head", Some("repair/x")),
        (&other, "y-head", Some("repair/y")),
    ]);
    f.branches(&["repair/x", "repair/y"]);
    let free = measure(20, 20);
    let host = f.host(&free);
    let lines = lines_of(|say| {
        let rung = remove_worktrees(&host, &[landed("x"), landed("y")], false, say);
        assert!(rung.removed.is_empty());
    });
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines.iter().all(|l| l.contains("is not in")), "{lines:?}");
    let calls = f.calls();
    assert!(
        !calls
            .iter()
            .any(|c| c.starts_with("cow ") || c.starts_with("branch ")),
        "{calls:?}"
    );
}

#[test]
fn a_repair_root_that_is_no_root_removes_nothing() {
    let f = Fixture::new();
    let worktree = f.dir.join("x");
    f.folder(&worktree, &[]);
    f.list(&[(&worktree, "x-head", Some("repair/x"))]);
    let free = measure(20, 20);
    let mut host = f.host(&free);
    let elsewhere = f.dir.clone();
    host.repair_root = &elsewhere;
    let lines = lines_of(|say| {
        assert!(
            remove_worktrees(&host, &[landed("x")], false, say)
                .removed
                .is_empty()
        );
    });
    assert!(lines[0].contains("is no root"), "{lines:?}");
    assert!(f.calls().is_empty());
}

#[test]
fn a_worktree_that_the_caller_did_not_name_stays() {
    let f = Fixture::new();
    let open = f.roots[0].join("open");
    let ended = f.roots[0].join("ended");
    f.folder(&open, &["debug"]);
    f.folder(&ended, &["debug"]);
    f.list(&[
        (&open, "open-head", Some("repair/open")),
        (&ended, "ended-head", Some("repair/ended")),
    ]);
    let free = measure(10, 10);
    let host = f.host(&free);
    let made = Made::new("ended", Ended::Escalated, "escalated").unwrap();
    let rung = remove_worktrees(&host, &[made], false, &mut |_| {});
    assert_eq!(rung.removed, std::slice::from_ref(&ended));
    let calls = f.calls();
    assert!(!calls.iter().any(|c| c.contains("/open")), "{calls:?}");
}

#[test]
fn a_worktree_that_git_cow_refuses_stays_with_its_branch() {
    let f = Fixture::new();
    let worktree = f.roots[0].join("changed");
    f.folder(&worktree, &[]);
    f.list(&[(&worktree, "changed-head", Some("repair/changed"))]);
    f.branches(&["repair/changed"]);
    f.in_base(&["refs/heads/repair/changed"]);
    std::fs::write(f.dir.join("cow-refuses"), "").unwrap();
    let free = measure(10, 10);
    let host = f.host(&free);
    let lines = lines_of(|say| {
        assert!(
            remove_worktrees(&host, &[landed("changed")], false, say)
                .removed
                .is_empty()
        );
    });
    assert!(lines[0].contains("uncommitted changes"), "{lines:?}");
    assert!(!f.calls().iter().any(|c| c.starts_with("branch ")));
}

fn kept_in_both_rungs(why: &str, apply: impl Fn(&Fixture, &Path), now: impl Fn() -> SystemTime) {
    let (f, paths) = two_landed_worktrees();
    for path in &paths {
        apply(&f, path);
    }
    both_rungs_keep(&f, &paths, why, now());
}

fn two_landed_worktrees() -> (Fixture, [PathBuf; 2]) {
    let f = Fixture::new();
    let repair = f.roots[0].join("x");
    let other = f.roots[1].join("sid-landed");
    f.folder(&repair, &["debug"]);
    f.folder(&other, &["debug"]);
    f.list(&[
        (&repair, "x-head", Some("repair/x")),
        (&other, "landed-head", Some("sid/landed")),
    ]);
    f.branches(&["repair/x"]);
    f.in_base(&["landed-head", "refs/heads/repair/x"]);
    (f, [repair, other])
}

fn both_rungs_keep(f: &Fixture, paths: &[PathBuf; 2], why: &str, now: SystemTime) {
    let free = measure(10, 10);
    let host = f.host_at(&free, now);
    let lines = lines_of(|say| {
        assert!(
            remove_worktrees(&host, &[landed("x")], false, say)
                .removed
                .is_empty(),
            "{why}"
        );
        assert!(
            clean_targets(&host, "origin/main", LIMIT, false, say)
                .removed
                .is_empty(),
            "{why}"
        );
    });
    for path in paths {
        assert!(
            path.join("target/debug/file").exists(),
            "{why}: {}",
            path.display()
        );
        let kept = format!("kept {}: ", path.display());
        assert!(
            lines
                .iter()
                .any(|l| l.starts_with(&kept) && l.contains(why)),
            "{why}: {lines:?}"
        );
    }
    assert!(!f.calls().iter().any(|c| c.starts_with("cow ")), "{why}");
}

fn old() -> SystemTime {
    SystemTime::now() + QUIET + Duration::from_secs(60)
}

#[test]
fn a_worktree_with_a_process_stays_in_both_rungs() {
    type Start = fn(&Fixture, u32, &Path);
    let starts: [(&str, Start); 4] = [
        ("its folder", |f, pid, path| {
            f.process(pid, &path.join("crates"))
        }),
        ("its program", |f, pid, path| {
            f.program(pid, &path.join("target/debug/ryn-land"), &["ryn-land"])
        }),
        ("an argument", |f, pid, path| {
            let arg = path.join("Cargo.toml");
            let args = ["cargo", arg.to_str().unwrap()];
            f.program(pid, Path::new("/usr/bin/cargo"), &args);
        }),
        ("the value of an argument", |f, pid, path| {
            let arg = format!("--manifest-path={}", path.join("Cargo.toml").display());
            f.program(pid, Path::new("/usr/bin/cargo"), &["cargo", &arg]);
        }),
    ];
    let (f, paths) = two_landed_worktrees();
    for (name, start) in starts {
        eprintln!("the process names the worktree in {name}");
        for (pid, path) in (100..).zip(&paths) {
            start(&f, pid, path);
        }
        both_rungs_keep(&f, &paths, "a process works in it", old());
        for pid in 100..102 {
            std::fs::remove_dir_all(f.proc_dir.join(pid.to_string())).unwrap();
        }
    }
}

#[test]
fn a_worktree_with_a_lease_handle_stays_in_both_rungs() {
    kept_in_both_rungs(
        "dc-lease status names it",
        |f, path| {
            lease_handle(f, path);
            let name = path.file_name().unwrap().to_str().unwrap();
            let mut holders = std::fs::read_to_string(f.dir.join("holders")).unwrap_or_default();
            holders.push_str(&format!("{name}\n"));
            std::fs::write(f.dir.join("holders"), holders).unwrap();
        },
        old,
    );
}

#[test]
fn a_worktree_with_a_lease_handle_stays_while_dc_lease_status_fails() {
    kept_in_both_rungs(
        "dc-lease status failed",
        |f, path| {
            lease_handle(f, path);
            std::fs::write(f.dir.join("holders-fail"), "").unwrap();
        },
        old,
    );
}

fn lease_handle(f: &Fixture, path: &Path) {
    let leases = f.git_folder(path).join("dc-lease");
    std::fs::create_dir_all(&leases).unwrap();
    std::fs::write(leases.join("readwyn-linux.json"), "{}").unwrap();
}

#[test]
fn an_old_lease_handle_that_dc_lease_status_does_not_name_keeps_no_worktree() {
    let f = Fixture::new();
    let worktree = f.roots[1].join("sid-landed");
    f.folder(&worktree, &["debug"]);
    lease_handle(&f, &worktree);
    std::fs::write(f.dir.join("holders"), "another-checkout\n").unwrap();
    f.list(&[(&worktree, "landed-head", Some("sid/landed"))]);
    f.in_base(&["landed-head"]);
    let free = measure(10, 10);
    let host = f.host(&free);
    let rung = clean_targets(&host, "origin/main", LIMIT, false, &mut |_| {});
    assert_eq!(rung.removed, [worktree.join("target/debug")]);
}

#[test]
fn the_holders_of_dc_lease_status_are_the_holders_and_the_waiters() {
    let text = "readwyn-linux:\n  readwyn-work-1  free\n  readwyn-work-2  sid-a  held 3 min, \
                idle 4 s\n  waiting: sid-b (ticket 7, 12 s)\nreadwyn-macos:\n  closed since \
                2026-12-19 by the owner\n  readwyn-vm  free\n";
    assert_eq!(
        parse_holders(text),
        Ok(vec!["sid-a".into(), "sid-b".into()])
    );
    assert!(parse_holders("").is_err());
    assert!(parse_holders("error: no state\n").is_err());
}

#[test]
fn a_locked_worktree_stays_in_both_rungs() {
    kept_in_both_rungs("it is locked", Fixture::lock, old);
}

/// Waits for the next tick of the clock of the file system (some ms), so that each later change is
/// newer than each earlier one. No call sets the time that `changed` reads.
fn next_tick(f: &Fixture) -> SystemTime {
    let probe = f.dir.join("probe");
    let written = || {
        std::fs::write(&probe, "x").unwrap();
        changed(&probe).unwrap()
    };
    let first = written();
    loop {
        let now = written();
        if now > first {
            return now;
        }
    }
}

#[test]
fn a_worktree_that_changed_in_the_last_12_hours_stays_in_both_rungs() {
    type Change = fn(&Fixture, &Path);
    let changes: [(&str, Change); 4] = [
        ("HEAD", |f, path| {
            std::fs::write(f.git_folder(path).join("HEAD"), "ref: refs/heads/y\n").unwrap()
        }),
        ("index", |f, path| {
            std::fs::write(f.git_folder(path).join("index"), "y").unwrap()
        }),
        ("target", |_, path| {
            std::fs::write(path.join("target/.rustc_info.json"), "{}").unwrap()
        }),
        ("target/debug", |_, path| {
            std::fs::write(path.join("target/debug/new"), "y").unwrap()
        }),
    ];
    for (name, change) in changes {
        let (f, paths) = two_landed_worktrees();
        let tick = next_tick(&f);
        for path in &paths {
            change(&f, path);
        }
        let why = format!("/{name} changed 11 h ago, less than 12 h");
        let twelve_hours = Duration::from_secs(12 * 60 * 60);
        both_rungs_keep(
            &f,
            &paths,
            &why,
            tick + twelve_hours - Duration::from_nanos(1),
        );
    }
}

#[test]
fn a_process_that_starts_between_two_worktrees_keeps_the_second_in_rung_a() {
    let f = Fixture::new();
    let first = f.roots[0].join("a");
    let second = f.roots[0].join("b");
    f.folder(&first, &[]);
    f.folder(&second, &[]);
    f.list(&[
        (&first, "a-head", Some("repair/a")),
        (&second, "b-head", Some("repair/b")),
    ]);
    std::fs::write(
        f.dir.join("start-process"),
        format!("77 {}\n", second.display()),
    )
    .unwrap();
    let free = measure(10, 10);
    let host = f.host(&free);
    let made = [landed("a"), landed("b")];
    let lines = lines_of(|say| {
        let rung = remove_worktrees(&host, &made, false, say);
        assert_eq!(rung.removed, std::slice::from_ref(&first));
    });
    assert!(
        lines.iter().any(|l| l.contains("a process works in it")),
        "{lines:?}"
    );
}

#[test]
fn a_process_that_starts_between_two_worktrees_keeps_the_second_in_rung_b() {
    let f = Fixture::new();
    let first = f.roots[0].join("a-landed");
    let second = f.roots[1].join("b-landed");
    f.folder(&first, &["debug"]);
    f.folder(&second, &["debug"]);
    f.list(&[
        (&first, "a-head", Some("sid/a")),
        (&second, "b-head", Some("sid/b")),
    ]);
    f.in_base(&["a-head", "b-head"]);
    let calls = Cell::new(0);
    let free = || {
        calls.set(calls.get() + 1);
        if calls.get() == 2 {
            f.process(78, &second);
        }
        Ok(10 * GIB)
    };
    let host = f.host(&free);
    let lines = lines_of(|say| {
        let rung = clean_targets(&host, "origin/main", LIMIT, false, say);
        assert_eq!(rung.removed, [first.join("target/debug")]);
    });
    assert!(second.join("target/debug/file").exists());
    assert!(
        lines.iter().any(|l| l.contains("a process works in it")),
        "{lines:?}"
    );
}

#[test]
fn only_cargo_output_goes_from_a_build_folder() {
    let f = Fixture::new();
    let worktree = f.roots[1].join("sid-landed");
    f.folder(&worktree, &["debug", "release"]);
    let target = worktree.join("target");
    for nested in ["repair", "land", "journeys", "agent-guard"] {
        std::fs::create_dir_all(target.join(nested).join("debug")).unwrap();
        std::fs::write(target.join(nested).join("CACHEDIR.TAG"), "x").unwrap();
    }
    f.profile(&target.join("x86_64-unknown-linux-gnu/debug"));
    let new_layout = target.join("new-layout");
    std::fs::create_dir_all(new_layout.join("build/bitflags/0123/fingerprint")).unwrap();
    std::fs::write(new_layout.join(".cargo-lock"), "").unwrap();
    let linked_lock = target.join("linked-lock");
    std::fs::create_dir_all(&linked_lock).unwrap();
    std::os::unix::fs::symlink(
        new_layout.join(".cargo-lock"),
        linked_lock.join(".cargo-lock"),
    )
    .unwrap();
    let kept = [
        "approved-captures",
        "language-captures",
        "windows-captures",
        "linux-box-captures",
        "speech",
        "plan-logs",
        "runner-windows",
        "a-name-that-nobody-thought-of",
    ];
    for name in kept {
        std::fs::create_dir_all(target.join(name).join("debug")).unwrap();
        std::fs::write(target.join(name).join("file"), "x").unwrap();
    }
    std::fs::write(target.join("CACHEDIR.TAG"), "x").unwrap();
    std::os::unix::fs::symlink(target.join("debug"), target.join("linked")).unwrap();
    std::fs::write(worktree.join("Cargo.toml"), "[workspace]").unwrap();
    f.list(&[(&worktree, "landed-head", Some("sid/landed"))]);
    f.in_base(&["landed-head"]);
    let free = measure(10, 10);
    let host = f.host(&free);
    let rung = clean_targets(&host, "origin/main", LIMIT, false, &mut |_| {});
    assert_eq!(
        rung.removed,
        [
            "debug",
            "land",
            "new-layout",
            "release",
            "repair",
            "x86_64-unknown-linux-gnu"
        ]
        .map(|n| target.join(n))
    );
    for name in kept
        .iter()
        .chain(&["journeys", "agent-guard", "linked-lock"])
    {
        assert!(target.join(name).exists(), "{name}");
    }
    assert!(target.join("CACHEDIR.TAG").exists());
    assert!(std::fs::symlink_metadata(target.join("linked")).is_ok());
    assert!(worktree.join("Cargo.toml").exists());
}

#[test]
fn a_detached_head_an_open_branch_and_a_path_outside_the_roots_stay() {
    let f = Fixture::new();
    let detached = f.roots[0].join("detached");
    let open = f.roots[0].join("open");
    let elsewhere = f.dir.join("elsewhere").join("landed");
    let extra = f.roots[0].join(".git-cow").join("readwyn");
    let hidden = f.roots[1].join(".hidden");
    for path in [&detached, &open, &elsewhere, &extra, &hidden] {
        f.folder(path, &["debug"]);
    }
    f.list(&[
        (&detached, "detached-head", None),
        (&open, "open-head", Some("sid/open")),
        (&elsewhere, "landed-head", Some("sid/elsewhere")),
        (&extra, "landed-head", Some("sid/extra")),
        (&hidden, "landed-head", Some("sid/hidden")),
    ]);
    f.in_base(&["detached-head", "landed-head"]);
    let free = measure(10, 10);
    let host = f.host(&free);
    let lines = lines_of(|say| {
        assert!(
            clean_targets(&host, "origin/main", LIMIT, false, say)
                .removed
                .is_empty()
        );
    });
    for path in [&detached, &open, &elsewhere, &extra, &hidden] {
        assert!(
            path.join("target/debug/file").exists(),
            "{}",
            path.display()
        );
    }
    let joined = lines.join("\n");
    assert!(joined.contains("its head is detached"), "{joined}");
    assert!(
        joined.contains("its branch sid/open is not in origin/main"),
        "{joined}"
    );
    assert!(joined.contains("no folder of the roots"), "{joined}");
    assert!(joined.contains("its name starts with ."), "{joined}");
}

#[test]
fn the_measure_stops_the_ladder_at_the_limit() {
    let f = Fixture::new();
    let first = f.roots[0].join("a-landed");
    let second = f.roots[0].join("b-landed");
    f.folder(&first, &["debug"]);
    f.folder(&second, &["debug"]);
    f.list(&[
        (&first, "a-head", Some("sid/a")),
        (&second, "b-head", Some("sid/b")),
    ]);
    f.in_base(&["a-head", "b-head"]);
    let free = measure(40, 50);
    let host = f.host(&free);
    let lines = lines_of(|say| {
        let rung = clean_targets(&host, "origin/main", LIMIT, false, say);
        assert_eq!(rung.removed, [first.join("target/debug")]);
        assert_eq!(rung.free_kib, Some(50 * GIB));
    });
    assert!(second.join("target/debug/file").exists());
    assert!(
        lines.iter().any(|l| l.contains("the cleanup ends")),
        "{lines:?}"
    );
    let free = measure(47, 47);
    let host = f.host(&free);
    assert!(
        clean_targets(&host, "origin/main", LIMIT, false, &mut |_| {})
            .removed
            .is_empty()
    );
    assert!(second.join("target/debug/file").exists());
}

#[test]
fn space_that_the_disk_shows_later_keeps_the_next_worktree() {
    let f = Fixture::new();
    let first = f.roots[0].join("a-landed");
    let second = f.roots[0].join("b-landed");
    f.folder(&first, &["debug"]);
    f.folder(&second, &["debug"]);
    f.list(&[
        (&first, "a-head", Some("sid/a")),
        (&second, "b-head", Some("sid/b")),
    ]);
    f.in_base(&["a-head", "b-head"]);
    let waited = Cell::new(Duration::ZERO);
    let free = || {
        let shown = waited.get() >= Duration::from_secs(5);
        Ok(if shown { 50 } else { 44 } * GIB)
    };
    let pause = |time| waited.set(waited.get() + time);
    let mut host = f.host(&free);
    host.pause = &pause;
    let rung = clean_targets(&host, "origin/main", LIMIT, false, &mut |_| {});
    assert_eq!(rung.removed, [first.join("target/debug")]);
    assert_eq!(rung.free_kib, Some(50 * GIB));
    assert!(second.join("target/debug/file").exists());
}

#[test]
fn a_stop_ends_each_rung_before_the_next_worktree() {
    let f = Fixture::new();
    let worktree = f.roots[0].join("x");
    f.folder(&worktree, &["debug"]);
    f.list(&[(&worktree, "x-head", Some("repair/x"))]);
    f.branches(&["repair/x"]);
    f.in_base(&["x-head"]);
    let free = measure(10, 10);
    let mut host = f.host(&free);
    host.stop = &always;
    let lines = lines_of(|say| {
        assert!(
            remove_worktrees(&host, &[landed("x")], false, say)
                .removed
                .is_empty()
        );
        assert!(
            clean_targets(&host, "origin/main", LIMIT, false, say)
                .removed
                .is_empty()
        );
    });
    assert_eq!(
        lines
            .iter()
            .filter(|l| l.contains("the cleanup stops"))
            .count(),
        2
    );
    assert!(worktree.join("target/debug/file").exists());
}

#[test]
fn a_failed_measure_removes_nothing() {
    let f = Fixture::new();
    let worktree = f.roots[0].join("landed");
    f.folder(&worktree, &["debug"]);
    f.list(&[(&worktree, "head", Some("sid/landed"))]);
    f.in_base(&["head"]);
    let free = || Err::<u64, String>("df failed".into());
    let host = f.host(&free);
    let lines = lines_of(|say| {
        assert!(
            clean_targets(&host, "origin/main", LIMIT, false, say)
                .removed
                .is_empty()
        );
    });
    assert_eq!(
        lines,
        ["no build folder goes: the measure of the free space failed"]
    );
    assert!(worktree.join("target/debug/file").exists());
}

#[test]
fn without_the_folder_of_the_processes_nothing_goes() {
    let (f, paths) = two_landed_worktrees();
    std::fs::remove_dir_all(&f.proc_dir).unwrap();
    let why = "no check of the processes is possible";
    both_rungs_keep(&f, &paths, why, old());
    std::fs::create_dir_all(&f.proc_dir).unwrap();
    both_rungs_keep(&f, &paths, why, old());
}

#[test]
fn a_target_that_is_a_link_stays() {
    let f = Fixture::new();
    let worktree = f.roots[0].join("landed");
    let outside = f.dir.join("outside");
    f.folder(&outside, &["debug"]);
    f.folder(&worktree, &[]);
    std::os::unix::fs::symlink(outside.join("target"), worktree.join("target")).unwrap();
    f.list(&[(&worktree, "head", Some("sid/landed"))]);
    f.in_base(&["head"]);
    let free = measure(10, 10);
    let host = f.host(&free);
    let lines = lines_of(|say| {
        assert!(
            clean_targets(&host, "origin/main", LIMIT, false, say)
                .removed
                .is_empty()
        );
    });
    assert!(
        lines
            .iter()
            .any(|l| l.contains("target is no folder (a link or a file)")),
        "{lines:?}"
    );
    assert!(outside.join("target/debug/file").exists());
}

#[test]
fn a_dry_run_names_each_path_and_removes_nothing() {
    let f = Fixture::new();
    let repair = f.roots[0].join("x");
    let landed_tree = f.roots[1].join("landed");
    f.folder(&repair, &["debug"]);
    f.folder(&landed_tree, &["debug", "journeys"]);
    f.list(&[
        (&repair, "repair-head", Some("repair/x")),
        (&landed_tree, "landed-head", Some("sid/landed")),
    ]);
    f.in_base(&["landed-head"]);
    f.branches(&["repair/x"]);
    let free = measure(100, 100);
    let host = f.host(&free);
    let lines = lines_of(|say| {
        remove_worktrees(&host, &[landed("x")], true, say);
        clean_targets(&host, "origin/main", LIMIT, true, say);
    });
    let joined = lines.join("\n");
    assert!(
        joined.contains(&format!(
            "would remove the worktree {} of repair/x at head-of-repair/x: the repair landed \
             as abc",
            repair.display()
        )),
        "{joined}"
    );
    assert!(
        joined.contains(&format!(
            "would remove {}: cargo output; the branch sid/landed is in origin/main",
            landed_tree.join("target/debug").display()
        )),
        "{joined}"
    );
    assert!(!joined.contains("journeys"), "{joined}");
    assert!(repair.join("target/debug/file").exists());
    assert!(landed_tree.join("target/debug/file").exists());
    assert!(
        !f.calls()
            .iter()
            .any(|c| c.starts_with("cow ") || c.starts_with("branch "))
    );
}

#[test]
fn above_the_limit_the_landing_check_makes_no_line_and_no_git_call() {
    let f = Fixture::new();
    let free = measure(47, 47);
    let host = f.host(&free);
    assert!(landing_check(&host, LIMIT).is_empty());
    assert!(f.calls().is_empty());
}

#[test]
fn under_the_limit_the_landing_check_gives_the_lines_of_the_cleanup() {
    let f = Fixture::new();
    let worktree = f.roots[1].join("sid-landed");
    f.folder(&worktree, &["debug"]);
    f.list(&[(&worktree, "landed-head", Some("sid/landed"))]);
    f.in_base(&["landed-head"]);
    let free = measure(30, 30);
    let host = f.host(&free);
    let lines = landing_check(&host, LIMIT);
    assert!(
        lines.iter().all(|l| l.starts_with("host disk: ")),
        "{lines:?}"
    );
    assert!(
        lines[0].contains("30 GiB free, less than 47 GiB"),
        "{lines:?}"
    );
    assert!(
        lines.iter().any(|l| l.contains(&format!(
            "removed {}",
            worktree.join("target/debug").display()
        ))),
        "{lines:?}"
    );
    assert!(!worktree.join("target/debug").exists());
}

#[test]
fn a_failed_measure_gives_the_landing_one_line() {
    let f = Fixture::new();
    let free = || Err::<u64, String>("df -Pk failed".into());
    let host = f.host(&free);
    assert_eq!(landing_check(&host, LIMIT), ["host disk: df -Pk failed"]);
    assert!(f.calls().is_empty());
}
