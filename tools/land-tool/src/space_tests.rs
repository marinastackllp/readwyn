use super::*;

use std::cell::Cell;
use std::process::Command;
use std::time::{Duration, SystemTime};

/// A stand-in VM: the stand-in folder `root` of the scripts ([`Where::StandIn`]), a folder
/// `bin` with a stand-in `df`, `ps`, and `date`, and a folder `canary` that is the `HOME`
/// and the `TMPDIR` of each script. The canary holds an old entry of each pattern of the
/// cleanup: the drop of the stand-in fails the test if one of them is gone, because no path
/// of the cleanup comes from the environment.
///
/// The stand-in `df` gives a free space that grows by the size of each folder of `SIZES`
/// that the cleanup removed, so each rung of the ladder has a known effect. The stand-in
/// `ps` prints the file `busy` of `bin` at each call, and the file `busy-N` at the call N.
struct Vm {
    root: tempfile::TempDir,
    bin: tempfile::TempDir,
    canary: tempfile::TempDir,
}

/// The KiB that the stand-in `df` adds for each removed folder, and the folders.
const SIZES: [(&str, u64); 5] = [
    ("journeys-tree-gone", 600),
    ("journeys-tree-old", 600),
    ("readwyn-check/target/repair-tests", 600),
    ("readwyn-check/target/debug/incremental", 600),
    ("readwyn-check/target", 6000),
];

/// The entries of the canary folder: the files and the folders, under `home` and `tmp`.
const CANARY_FILES: [&str; 2] = ["tmp/.tmpOLD", "tmp/journeys-OLD.plist"];
const CANARY_FOLDERS: [&str; 5] = [
    "tmp/journeys/old-run",
    "home/journeys-tree-canary",
    "home/readwyn-check/target/repair-tests",
    "home/readwyn-check/target/debug/incremental",
    "home/readwyn-check/tree",
];

const NOW: u64 = 2_000_000_000;

/// A time `hours` before now, for the times of the files of the temporary folders: `find
/// -mmin` reads the clock of the computer, not the stand-in `date`.
fn hours_ago(hours: u64) -> SystemTime {
    SystemTime::now() - Duration::from_secs(hours * 3600)
}

/// Makes the file `path` (or the folder, if `folder`) with the time `time`.
fn aged(path: &Path, folder: bool, time: SystemTime) {
    std::fs::create_dir_all(if folder { path } else { path.parent().unwrap() }).unwrap();
    if !folder {
        std::fs::write(path, "x").unwrap();
    }
    std::fs::File::open(path)
        .unwrap()
        .set_modified(time)
        .unwrap();
}

impl Vm {
    /// A stand-in folder with each folder of `SIZES`, a live tree of the checkout `live`,
    /// and the free space `free_kib` before the cleanup. `busy` is the output of each call of
    /// the stand-in `ps`.
    fn new(free_kib: u64, busy: &str, live: &Path) -> Vm {
        let root = tempfile::tempdir().unwrap();
        let bin = tempfile::tempdir().unwrap();
        let canary = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join(STAND_IN_MARKER), "").unwrap();
        for (folder, _) in SIZES {
            std::fs::create_dir_all(root.path().join(folder)).unwrap();
        }
        std::fs::create_dir_all(root.path().join("readwyn-check/tree/crates")).unwrap();
        std::fs::create_dir_all(root.path().join("readwyn-check/target/debug/deps")).unwrap();
        let mark = |tree: &str, time: u64, host: &str, checkout: &str| {
            let file = root.path().join(tree).join(TREE_USE);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, format!("{time} {host} {checkout}\n")).unwrap();
        };
        mark("journeys-tree-gone", NOW, "t3", "/no/such/checkout");
        mark("journeys-tree-old", NOW - 86_400 - 1, "mac", "/Users/u/x");
        mark("journeys-tree-live", NOW, "t3", &live.display().to_string());
        mark("journeys-tree-mac", NOW, "mac", "/Users/u/y");
        for entry in CANARY_FILES {
            aged(&canary.path().join(entry), false, hours_ago(48));
        }
        for entry in CANARY_FOLDERS {
            aged(&canary.path().join(entry), true, hours_ago(48));
        }
        let mut df = format!("#!/bin/sh\nfree={free_kib}\n");
        for (folder, kib) in SIZES {
            df.push_str(&format!(
                "[ -e '{}/{folder}' ] || free=$((free + {kib}))\n",
                root.path().display()
            ));
        }
        df.push_str(
            "echo 'Filesystem 1024-blocks Used Available Capacity Mounted on'\n\
             echo \"/dev/disk3s5 189557616 1 $free 80% /System/Volumes/Data\"\n",
        );
        ryn_test_rules::script::write(&bin.path().join("df"), &df);
        let b = bin.path().display();
        ryn_test_rules::script::write(
            &bin.path().join("ps"),
            &format!(
                "#!/bin/sh\nn=$(cat '{b}/count' 2>/dev/null || echo 0); n=$((n + 1)); \
                 echo $n > '{b}/count'\n[ -f '{b}/busy-'$n ] && cat '{b}/busy-'$n\n\
                 [ -f '{b}/busy' ] && cat '{b}/busy'\nexit 0\n"
            ),
        );
        if !busy.is_empty() {
            std::fs::write(bin.path().join("busy"), busy).unwrap();
        }
        ryn_test_rules::script::write(
            &bin.path().join("date"),
            &format!("#!/bin/sh\necho {NOW}\n"),
        );
        Vm { root, bin, canary }
    }

    fn place(&self) -> Where {
        Where::StandIn(self.root.path().to_path_buf())
    }

    /// Runs `script` as the VM does, with the canary as `HOME` and `TMPDIR`, and gives its
    /// output.
    fn run(&self, script: &str) -> Result<String, String> {
        let path = format!(
            "{}:{}",
            self.bin.path().display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let out = Command::new("sh")
            .args(["-c", script])
            .env("HOME", self.canary.path().join("home"))
            .env("TMPDIR", self.canary.path().join("tmp"))
            .env("PATH", path)
            .output()
            .map_err(|e| e.to_string())?;
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        if !out.status.success() && !text.contains("ryn-disk: refused ") {
            return Err(String::from_utf8_lossy(&out.stderr).into_owned());
        }
        Ok(text)
    }

    fn has(&self, folder: &str) -> bool {
        self.root.path().join(folder).exists()
    }

    /// The cleanup to `limit_kib`, and the number of scripts after the probe.
    fn space_and_calls(&self, limit_kib: u64) -> (Space, usize) {
        let place = self.place();
        let probe = self.run(&probe_script(&place));
        let calls = Cell::new(0);
        let space = make_space_for(
            &place,
            &[],
            probe,
            &mut |script| {
                calls.set(calls.get() + 1);
                self.run(script)
            },
            limit_kib,
            "t3",
            &|p| p.exists(),
        );
        (space, calls.get())
    }

    fn space(&self, limit_kib: u64) -> Space {
        self.space_and_calls(limit_kib).0
    }
}

impl Drop for Vm {
    fn drop(&mut self) {
        if std::thread::panicking() {
            return;
        }
        for entry in CANARY_FILES.iter().chain(&CANARY_FOLDERS) {
            assert!(
                self.canary.path().join(entry).exists(),
                "the cleanup removed {entry} of the canary: a path came from HOME or TMPDIR"
            );
        }
    }
}

fn live() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

#[test]
fn the_probe_gives_the_free_space_each_tree_with_its_marker_and_the_plan() {
    let checkout = live();
    let vm = Vm::new(5000, "", checkout.path());
    std::fs::create_dir_all(vm.root.path().join("journeys-tree-bare")).unwrap();
    // A name with a space or another character outside [A-Za-z0-9._-] is left out.
    std::fs::create_dir_all(vm.root.path().join("journeys-tree-a b")).unwrap();
    std::fs::create_dir_all(vm.root.path().join("journeys-tree-a$b")).unwrap();
    // A checkout with a space in its path reads whole.
    let file = vm.root.path().join("journeys-tree-space").join(TREE_USE);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, format!("{NOW} t3 /a b/c\n")).unwrap();
    let probe = parse_probe(&vm.run(&probe_script(&vm.place())).unwrap()).unwrap();
    assert_eq!(probe.free_kib, 5000);
    assert_eq!(probe.now, NOW);
    assert!(probe.busy.is_empty());
    let gone = probe
        .trees
        .iter()
        .find(|(name, _)| name == "journeys-tree-gone")
        .unwrap();
    assert_eq!(
        gone.1,
        Some(TreeUse {
            time: NOW,
            host: "t3".into(),
            checkout: "/no/such/checkout".into(),
        })
    );
    let space = probe
        .trees
        .iter()
        .find(|(name, _)| name == "journeys-tree-space")
        .unwrap();
    assert_eq!(space.1.as_ref().unwrap().checkout, "/a b/c");
    assert!(probe.trees.contains(&("journeys-tree-bare".into(), None)));
    assert_eq!(probe.trees.len(), 6, "{:?}", probe.trees);
    // The plan names each path in the stand-in folder, and nothing of the canary.
    let root = vm.root.path().display().to_string();
    assert_eq!(
        probe.plan,
        [
            (1, format!("{root}/readwyn-check/target/repair-tests")),
            (2, format!("{root}/readwyn-check/target/debug/incremental")),
            (3, format!("{root}/readwyn-check/target")),
        ]
    );
    // A probe that did not end gives no free space.
    assert!(parse_probe("ryn-disk: free 5000\n").is_err());
}

#[test]
fn a_tree_is_stale_without_a_marker_after_24_hours_or_without_its_checkout_here() {
    // The 24 hours are a fixed value of the rule (`docs/platforms/vm-macos.md`).
    assert_eq!(STALE_AFTER, 86_400);
    let checkout = live();
    let mark = |time: u64, host: &str, checkout: &str| {
        Some(TreeUse {
            time,
            host: host.into(),
            checkout: checkout.into(),
        })
    };
    let here = checkout.path().display().to_string();
    let now = 1_000_000;
    let probe = Probe {
        free_kib: 0,
        now,
        busy: Vec::new(),
        trees: vec![
            ("journeys-tree-bare".into(), None),
            ("journeys-tree-old".into(), mark(now - 86_401, "t3", &here)),
            ("journeys-tree-day".into(), mark(now - 86_400, "t3", &here)),
            (
                "journeys-tree-gone".into(),
                mark(now, "t3", "/no/such/checkout"),
            ),
            (
                "journeys-tree-mac".into(),
                mark(now, "mac", "/no/such/checkout"),
            ),
            ("journeys-tree-live".into(), mark(now, "t3", &here)),
            ("journeys-tree-..".into(), None),
            ("journeys-tree-a b".into(), None),
        ],
        plan: Vec::new(),
    };
    assert_eq!(
        stale_trees(&probe, "t3", &|p| p.exists(), &[]),
        [
            "journeys-tree-bare",
            "journeys-tree-old",
            "journeys-tree-gone"
        ]
    );
    // The trees of `keep` stay.
    assert_eq!(
        stale_trees(
            &probe,
            "t3",
            &|p| p.exists(),
            &["journeys-tree-gone".into(), "journeys-tree-bare".into()]
        ),
        ["journeys-tree-old"]
    );
    // Without the name of this computer, no checkout counts as gone: also not the checkout
    // of a marker that names the unknown host.
    let mut unknown = probe.clone();
    unknown.trees[3].1.as_mut().unwrap().host = UNKNOWN_HOST.into();
    assert_eq!(
        stale_trees(&unknown, UNKNOWN_HOST, &|_| false, &[]),
        ["journeys-tree-bare", "journeys-tree-old"]
    );
}

#[test]
fn enough_space_removes_nothing() {
    let checkout = live();
    let vm = Vm::new(5000, "", checkout.path());
    let (space, calls) = vm.space_and_calls(5000);
    assert_eq!(
        space,
        Space::Enough {
            free_gib: 0,
            note: None
        }
    );
    assert_eq!(calls, 0);
    for (folder, _) in SIZES {
        assert!(vm.has(folder), "{folder}");
    }
}

#[test]
fn the_first_rung_removes_the_stale_trees_and_the_test_target_and_stops_at_the_limit() {
    let checkout = live();
    let vm = Vm::new(4000, "", checkout.path());
    let Space::Enough { note, .. } = vm.space(5000) else {
        panic!("no space");
    };
    let note = note.unwrap();
    for removed in [
        "~/journeys-tree-gone",
        "~/journeys-tree-old",
        "~/readwyn-check/target/repair-tests",
    ] {
        assert!(note.contains(removed), "{note}");
    }
    assert!(!note.contains(['(', ')']), "{note}");
    assert!(!vm.has("journeys-tree-gone"));
    assert!(!vm.has("journeys-tree-old"));
    // The tree of a live checkout, the tree of another computer, and the warm folders stay.
    assert!(vm.has("journeys-tree-live"));
    assert!(vm.has("journeys-tree-mac"));
    assert!(vm.has("readwyn-check/target/debug/incremental"));
    assert!(vm.has("readwyn-check/target/debug/deps"));
    assert!(vm.has("readwyn-check/tree/crates"));
}

#[test]
fn the_second_rung_removes_the_incremental_data_and_keeps_the_target_folder() {
    let checkout = live();
    let vm = Vm::new(3000, "", checkout.path());
    let Space::Enough { note, .. } = vm.space(5000) else {
        panic!("no space");
    };
    assert!(
        note.unwrap()
            .contains("~/readwyn-check/target/debug/incremental")
    );
    assert!(!vm.has("readwyn-check/target/debug/incremental"));
    assert!(vm.has("readwyn-check/target/debug/deps"));
}

#[test]
fn the_last_rung_removes_the_target_folder_and_a_short_disk_names_the_largest_folders() {
    let checkout = live();
    // The third rung gives the limit.
    let vm = Vm::new(1000, "", checkout.path());
    let Space::Enough { note, .. } = vm.space(5000) else {
        panic!("no space");
    };
    assert!(note.unwrap().contains("~/readwyn-check/target"));
    assert!(!vm.has("readwyn-check/target"));
    assert!(vm.has("readwyn-check/tree/crates"));
    assert!(vm.has("journeys-tree-live"));

    // No rung gives the limit.
    let vm = Vm::new(1000, "", checkout.path());
    let Space::Short { why, full } = vm.space(1_000_000) else {
        panic!("space");
    };
    assert!(full);
    assert!(why.contains("after the cleanup"), "{why}");
    assert!(why.contains("the largest folders: "), "{why}");
    assert!(why.contains("journeys-tree-live"), "{why}");
    assert!(!why.contains(['(', ')', '\n']), "{why}");
}

#[test]
fn a_build_that_the_probe_sees_stops_the_cleanup_before_the_ladder() {
    let checkout = live();
    let vm = Vm::new(
        1000,
        "  4242 /Users/admin/.cargo/bin/cargo\n",
        checkout.path(),
    );
    let (space, calls) = vm.space_and_calls(5000);
    let Space::Short { why, full } = space else {
        panic!("{space:?}");
    };
    assert!(!full);
    assert!(why.contains("4242 /Users/admin/.cargo/bin/cargo"), "{why}");
    // The probe alone stops it: no script of the ladder ran.
    assert_eq!(calls, 0);
    for (folder, _) in SIZES {
        assert!(vm.has(folder), "{folder}");
    }
}

#[test]
fn a_build_that_starts_after_the_probe_stops_the_ladder_before_its_first_removal() {
    let checkout = live();
    let vm = Vm::new(1000, "", checkout.path());
    // The first call of `ps` is the probe, the second the ladder.
    std::fs::write(vm.bin.path().join("busy-2"), "  4343 rustc\n").unwrap();
    let (space, calls) = vm.space_and_calls(5000);
    let Space::Short { why, full } = space else {
        panic!("{space:?}");
    };
    assert_eq!(calls, 1);
    assert!(!full);
    assert!(why.contains("4343 rustc"), "{why}");
    for (folder, _) in SIZES {
        assert!(vm.has(folder), "{folder}");
    }
}

#[test]
fn the_process_check_matches_cargo_rustc_and_clippy_and_no_other_process() {
    let processes = "'  7 /Users/admin/.cargo/bin/cargo' '  8 rustc' '  9 clippy-driver' \
                     ' 10 cargo-watch' ' 11 /bin/zsh'";
    let out = Command::new("sh")
        .args([
            "-c",
            &format!("ps() {{ printf '%s\\n' {processes}; }}\n{BUSY}"),
        ])
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "ryn-disk: busy 7 /Users/admin/.cargo/bin/cargo\nryn-disk: busy 8 rustc\n\
         ryn-disk: busy 9 clippy-driver\n"
    );
}

#[test]
fn the_first_rung_removes_the_temporary_files_older_than_24_hours() {
    let checkout = live();
    let vm = Vm::new(4000, "", checkout.path());
    let tmp = vm.root.path().join("tmp");
    let old_temp = tmp.join(".tmpABC");
    aged(&old_temp, false, hours_ago(25));
    let old_plist = tmp.join("journeys-1.plist");
    aged(&old_plist, false, hours_ago(25));
    let old_record = tmp.join("journeys/read-1");
    aged(&old_record.join("outcome.txt"), false, hours_ago(25));
    aged(&old_record, true, hours_ago(25));
    // Younger than 24 hours: it stays.
    let young_temp = tmp.join(".tmpYOUNG");
    aged(&young_temp, false, hours_ago(23));
    let new_temp = tmp.join(".tmpNEW");
    std::fs::write(&new_temp, "x").unwrap();
    let other = tmp.join("other-file");
    aged(&other, false, hours_ago(25));
    // A name with a space or a line end is left out of the plan: each line holds one path.
    let odd = tmp.join(".tmp a");
    aged(&odd, false, hours_ago(25));
    let broken = tmp.join(".tmpB\nC");
    aged(&broken, false, hours_ago(25));
    aged(&tmp.join(".tmpB"), false, hours_ago(1));
    let Space::Enough { note, .. } = vm.space(5000) else {
        panic!("no space");
    };
    let note = note.unwrap();
    assert!(
        note.contains("3 temporary files older than 24 hours"),
        "{note}"
    );
    assert!(!old_temp.exists());
    assert!(!old_plist.exists());
    assert!(!old_record.exists());
    assert!(young_temp.exists());
    assert!(new_temp.exists());
    assert!(other.exists());
    assert!(odd.exists());
    assert!(broken.exists());
    assert!(tmp.join(".tmpB").exists());
    assert!(tmp.join("journeys").exists());
}

#[test]
fn the_stand_in_reads_no_folder_of_the_environment_and_removes_nothing_of_the_canary() {
    let checkout = live();
    let vm = Vm::new(1000, "", checkout.path());
    let probe = parse_probe(&vm.run(&probe_script(&vm.place())).unwrap()).unwrap();
    let root = format!("{}/", vm.root.path().display());
    for (_, path) in &probe.plan {
        assert!(path.starts_with(&root), "{path}");
    }
    // Each rung runs; the drop of `vm` checks each canary.
    let Space::Short { full: true, .. } = vm.space(1_000_000) else {
        panic!("the ladder did not run to its end");
    };
    assert!(!vm.has("readwyn-check/target"));
    // The scripts of a stand-in name no temporary folder of the system and no variable of
    // the environment.
    for script in [
        probe_script(&vm.place()),
        ladder_script(&vm.place(), &Plan::default(), 1),
    ] {
        let script = script.replace(&root, "ROOT/");
        for word in [
            "TMPDIR", "HOME", "getconf", "/private", "\"/tmp", " /tmp", "=/tmp",
        ] {
            assert!(!script.contains(word), "{word} in {script}");
        }
    }
}

#[test]
fn a_plan_with_a_path_outside_the_stand_in_folder_refuses_before_a_removal() {
    let checkout = live();
    let vm = Vm::new(1000, "", checkout.path());
    let root = vm.root.path().display().to_string();
    let canary = vm.canary.path().join("tmp/.tmpOLD").display().to_string();
    for bad in [
        canary,
        format!("{root}/../x"),
        format!("{root}/./readwyn-check"),
        format!("{root}//readwyn-check"),
        format!("{root}/readwyn-check/"),
        format!("{root}/a'b"),
        root.clone(),
        "readwyn-check/target".to_owned(),
    ] {
        let probe = format!(
            "ryn-disk: free 10\nryn-disk: now 1\nryn-disk: plan\t1\t{bad}\nryn-disk: end\n"
        );
        let space = make_space_for(
            &vm.place(),
            &[],
            Ok(probe),
            &mut |_| panic!("a script ran after a plan with {bad}"),
            1000,
            "t3",
            &|_| true,
        );
        assert!(
            matches!(&space, Space::Refused { why } if why.contains("refused to run: its plan names")),
            "{bad}: {space:?}"
        );
    }
    // A stand-in has one root: its folder.
    assert_eq!(vm.place().roots(), [format!("{root}/")]);
}

#[test]
fn a_stand_in_folder_without_its_marker_refuses_and_removes_nothing() {
    let checkout = live();
    let vm = Vm::new(1000, "", checkout.path());
    std::fs::remove_file(vm.root.path().join(STAND_IN_MARKER)).unwrap();
    let (space, calls) = vm.space_and_calls(5000);
    let Space::Refused { why } = space else {
        panic!("{space:?}");
    };
    assert!(why.contains(&format!("has no {STAND_IN_MARKER}")), "{why}");
    assert!(why.ends_with(": no build ran"), "{why}");
    assert_eq!(calls, 0);
    for (folder, _) in SIZES {
        assert!(vm.has(folder), "{folder}");
    }
}

#[test]
fn the_guard_of_the_vm_refuses_a_computer_that_is_not_the_vm() {
    // The guard of the VM runs before any path: it refuses at the first check that fails,
    // prints no `end`, and exits with 3. The macOS check runs this test in the VM, where
    // the guard passes. So stand-ins give each answer of the guard: `uname` and `id` on
    // PATH, `sysctl` and the marker in place of their paths, and `HOME`.
    let dir = tempfile::tempdir().unwrap();
    let bin = dir.path().join("bin");
    std::fs::create_dir(&bin).unwrap();
    let sysctl = dir.path().join("sysctl");
    let marker = dir.path().join("ryn-journeys-vm");
    let guard = vm_guard()
        .replace("/usr/sbin/sysctl", &sysctl.display().to_string())
        .replace(VM_MARKER, &marker.display().to_string());
    let answer = |program: &Path, text: &str| {
        ryn_test_rules::script::write(program, &format!("#!/bin/sh\necho {text}\n"));
    };
    let host_path = std::env::var("PATH").unwrap_or_default();
    let run = |guard: &str, path: &str, home: &str| {
        let out = Command::new("sh")
            .args(["-c", &format!("{guard}echo ryn-disk: end")])
            .env("PATH", path)
            .env("HOME", home)
            .env_remove("CARGO_MANIFEST_DIR")
            .output()
            .unwrap();
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
        )
    };
    let path = format!("{}:{host_path}", bin.display());
    let refused = |why: &str| (Some(3), format!("ryn-disk: refused {why}\n"));
    answer(&bin.join("uname"), "Linux");
    answer(&sysctl, "1");
    answer(&bin.join("id"), VM_USER);
    assert_eq!(
        run(&guard, &path, VM_HOME),
        refused("the system is not macOS")
    );
    // A computer that calls itself macOS is not yet the VM.
    answer(&bin.join("uname"), "Darwin");
    answer(&sysctl, "0");
    assert_eq!(
        run(&guard, &path, VM_HOME),
        refused("the machine is not a VM")
    );
    // A VM is not yet a Readwyn VM.
    answer(&sysctl, "1");
    let (code, out) = run(&guard, &path, VM_HOME);
    assert_eq!(code, Some(3), "{out}");
    let no_marker = format!("ryn-disk: refused {} is not there: ", marker.display());
    assert!(out.starts_with(&no_marker), "{out}");
    // The user and the home folder are those of the VM.
    std::fs::write(&marker, "").unwrap();
    answer(&bin.join("id"), "someone");
    assert_eq!(
        run(&guard, &path, VM_HOME),
        refused(&format!("the user is not {VM_USER}"))
    );
    answer(&bin.join("id"), VM_USER);
    assert_eq!(
        run(&guard, &path, "/Users/someone"),
        refused(&format!("HOME is not {VM_HOME}"))
    );
    // With the answers of the VM, the guard lets the script run: each check has its stand-in.
    assert_eq!(
        run(&guard, &path, VM_HOME),
        (Some(0), "ryn-disk: end\n".to_owned())
    );
    // The guard as it is refuses this computer with a `HOME` that is not that of the VM,
    // whatever this computer is.
    let (code, out) = run(&vm_guard(), &host_path, &dir.path().display().to_string());
    assert_eq!(code, Some(3), "{out}");
    assert!(out.starts_with("ryn-disk: refused "), "{out}");
    assert!(!out.contains("end"), "{out}");
    // A script that a cargo process runs is a test with a stand-in `orchard`, also on a
    // computer that passes each other check.
    let out = Command::new("sh")
        .args(["-c", &format!("{}echo ryn-disk: end", vm_guard())])
        .env("CARGO_MANIFEST_DIR", "/x")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(3));
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "ryn-disk: refused a cargo process runs the script: a test with a stand-in orchard\n"
    );
    // `parse_probe` and `parse_ladder` read a refusal as an error with its reason.
    let refused = "ryn-disk: refused the machine is not a VM\n";
    assert_eq!(
        parse_probe(refused),
        Err("the cleanup of the macOS VM refused to run: the machine is not a VM".into())
    );
    assert!(parse_ladder(refused).is_err());
    // The guard checks cargo, the system, the VM, the marker, the user, and the home, in
    // this order, and both scripts of the VM start with it.
    let guard = vm_guard();
    assert!(guard.starts_with("set -u\n"), "{guard}");
    for script in scripts_of_the_vm(&Plan::default()) {
        assert!(
            script.starts_with(&format!("/bin/sh <<'RYN_DISK_SCRIPT'\n{guard}")),
            "{script}"
        );
    }
    let mut at = 0;
    for part in [
        "CARGO_MANIFEST_DIR",
        "uname -s",
        "/usr/sbin/sysctl -n kern.hv_vmm_present",
        "[ -f /etc/ryn-journeys-vm ]",
        "\"$(id -un)\" = admin",
        "\"${HOME:-}\" = /Users/admin",
    ] {
        let found = guard[at..].find(part).unwrap_or_else(|| panic!("{part}"));
        at += found + part.len();
    }
}

#[test]
fn a_cleanup_that_does_not_end_or_does_not_answer_gives_no_build() {
    let dir = tempfile::tempdir().unwrap();
    let place = Where::StandIn(dir.path().to_path_buf());
    let probe = Ok("ryn-disk: free 10\nryn-disk: now 1\nryn-disk: end\n".to_owned());
    let space = make_space_for(
        &place,
        &[],
        probe,
        &mut |_| Ok("ryn-disk: free 10\n".into()),
        1000,
        "t3",
        &|_| true,
    );
    assert!(
        matches!(&space, Space::Refused { why } if why.contains("did not end")),
        "{space:?}"
    );
    let space = make_space_for(
        &place,
        &[],
        Err("no answer (x)".into()),
        &mut |_| unreachable!(),
        1000,
        "t3",
        &|_| true,
    );
    assert_eq!(
        space,
        Space::Refused {
            why: "no answer x: no build ran".into(),
        }
    );
}

#[test]
fn the_temporary_folder_of_the_user_comes_from_getconf_and_a_line_end_refuses() {
    let bin = tempfile::tempdir().unwrap();
    let run = |value: &str| {
        ryn_test_rules::script::write(
            &bin.path().join("getconf"),
            &format!("#!/bin/sh\nprintf '%s\\n' '{value}'\n"),
        );
        let out = Command::new("sh")
            .args(["-c", &format!("{REFUSE}{}echo \"ok $temp_2\"", user_temp())])
            .env(
                "PATH",
                format!(
                    "{}:{}",
                    bin.path().display(),
                    std::env::var("PATH").unwrap_or_default()
                ),
            )
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    // `VM_ROOTS[2]` is the root of the temporary folders of the users of the VM.
    assert_eq!(
        run("/var/folders/x3/abc/T/"),
        format!("ok {}x3/abc/T\n", VM_ROOTS[2])
    );
    assert_eq!(
        run("/var/folders/x3/a\nb/T/"),
        "ryn-disk: refused the temporary folder of the user has a line end\n"
    );
    assert_eq!(
        run("/tmp/x/"),
        format!(
            "ryn-disk: refused the temporary folder of the user is not under {}\n",
            VM_ROOTS[2].trim_end_matches('/')
        )
    );
    assert_eq!(
        run("/var/folders/../x/"),
        "ryn-disk: refused the temporary folder of the user has ..\n"
    );
}

#[test]
fn a_link_in_the_temporary_folder_never_leads_the_cleanup_outside_it() {
    let checkout = live();
    let vm = Vm::new(1000, "", checkout.path());
    // `tmp/journeys` is a link to a folder outside the stand-in folder, with an old entry.
    let victim = tempfile::tempdir().unwrap();
    aged(&victim.path().join("precious"), true, hours_ago(48));
    std::fs::create_dir_all(vm.root.path().join("tmp")).unwrap();
    std::os::unix::fs::symlink(victim.path(), vm.root.path().join("tmp/journeys")).unwrap();
    let probe = vm.run(&probe_script(&vm.place())).unwrap();
    assert!(!probe.contains("journeys/precious"), "{probe}");
    let Space::Short { full: true, .. } = vm.space(1_000_000) else {
        panic!("the ladder did not run to its end");
    };
    assert!(victim.path().join("precious").exists());
    // A link that appears after the probe: the ladder does not follow it either.
    let plan = Plan {
        temporary: vec![format!(
            "{}/tmp/journeys/precious",
            vm.root.path().display()
        )],
        ..Plan::default()
    };
    vm.run(&ladder_script(&vm.place(), &plan, 1_000_000_000))
        .unwrap();
    assert!(victim.path().join("precious").exists());
}

#[test]
fn the_ladder_of_the_most_temporary_files_with_the_longest_paths_fits_one_argument() {
    // The longest real path: the root of the temporary folders of the users (`VM_ROOTS[2]`),
    // `xx/<30 characters>/T/.tmp<name>`. The stand-in root has the same length.
    let stand_in = "/stand/in/vm/folders/";
    assert_eq!(stand_in.len(), VM_ROOTS[2].len());
    let folder = format!("{stand_in}xx/{}/T", "a".repeat(30));
    let mut probe = "ryn-disk: free 10\nryn-disk: now 1\n".to_owned();
    for n in 0..1500 {
        probe.push_str(&format!("ryn-disk: plan\t1\t{folder}/.tmp{n:0>20}\n"));
    }
    probe.push_str("ryn-disk: end\n");
    let probe = parse_probe(&probe).unwrap();
    // Only the plan check reads the stand-in folder, and no script runs.
    let place = Where::StandIn(stand_in.into());
    let plan = checked_plan(&place, &probe, &[]).unwrap();
    assert_eq!(plan.temporary.len(), 1000);
    let [_, ladder] = scripts_of_the_vm(&plan);
    assert!(ladder.len() < 120 * 1024, "{} bytes", ladder.len());
}

#[test]
fn a_refusal_of_the_guard_is_an_answer_with_its_reason_and_another_failure_an_error() {
    let refusal = "ryn-disk: refused the machine is not a VM\n".to_owned();
    assert_eq!(
        answer(false, refusal.clone(), || "exit status 3".into()),
        Ok(refusal.clone())
    );
    assert_eq!(
        make_space_for(
            &Where::StandIn("/x".into()),
            &[],
            answer(false, refusal, || "exit status 3".into()),
            &mut |_| unreachable!(),
            1000,
            "t3",
            &|_| true,
        ),
        Space::Refused {
            why:
                "the cleanup of the macOS VM refused to run: the machine is not a VM: no build ran"
                    .into()
        }
    );
    assert_eq!(
        answer(false, "ryn-disk: free 1\n".into(), || "exit status 1"
            .into()),
        Err("exit status 1".into())
    );
    assert_eq!(answer(true, "x".into(), || unreachable!()), Ok("x".into()));
}
