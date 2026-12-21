use super::*;

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|w| (*w).to_owned()).collect()
}

#[test]
fn a_seat_is_a_number_from_one_to_the_count_of_seats() {
    assert_eq!(seat_number(Some(&"3".to_owned())), Ok(3));
    assert!(seat_number(Some(&"0".to_owned())).is_err());
    assert_eq!(seat_number(Some(&SEATS.to_string())), Ok(SEATS));
    assert!(seat_number(Some(&(SEATS + 1).to_string())).is_err());
    assert!(seat_number(None).is_err());
}

/// The speech checks keep only the commands that a check needs. `start`, `key`, `type`,
/// `wait`, `end`, and the check of the result of one seat are no commands, and `robots` is
/// no other name of `speech`.
#[test]
fn the_commands_are_the_commands_of_the_checks() {
    assert_eq!(
        COMMANDS,
        [
            "setup", "build", "cargo", "homes", "tasks", "check", "stop", "down"
        ]
    );
    for gone in ["start", "key", "type", "wait", "end", "replay", "robots"] {
        assert!(!COMMANDS.contains(&gone), "{gone}");
    }
    assert!(USAGE.starts_with("usage: readwyn-linux speech COMMAND"));
    for command in COMMANDS {
        assert!(USAGE.contains(&format!("\n  {command}")), "{command}");
    }
    assert!(USAGE.contains("check [--seats N] [--run RUN] [ID...]"));
    assert!(!USAGE.contains("replay"), "{USAGE}");
}

/// The VM of the checks is the one slot of the pool `readwyn-speech` of `dc-lease`. A build
/// and a run of cargo compile in a work container of `readwyn-linux` first; a build then
/// copies into the VM (`docs/platforms/vm-linux.md`, "The speech checks").
#[test]
fn each_command_takes_the_lease_of_the_pools_that_it_uses() {
    assert_eq!(SPEECH_POOL, "readwyn-speech");
    assert_eq!(pools(&words(&["cargo", "test"])), [crate::WORK_POOL]);
    assert_eq!(pools(&words(&["build"])), [crate::WORK_POOL, SPEECH_POOL]);
    for command in ["setup", "homes", "check", "stop", "down"] {
        assert_eq!(pools(&words(&[command])), [SPEECH_POOL], "{command}");
    }
    assert_eq!(
        pools(&words(&["check", "--seats", "4", "table-cells"])),
        [SPEECH_POOL]
    );
    for list in [
        &[][..],
        &["tasks"],
        &["start", "1", "reading-01"],
        &["help"],
    ] {
        assert!(pools(&words(list)).is_empty(), "{list:?}");
    }
}

/// The instances and the users in the VM keep the names of the robot users, for which the
/// VM was made: a new name would need a new VM and new volumes.
#[test]
fn the_instances_keep_the_names_of_the_robot_users() {
    assert_eq!(VM, "readwyn-robots");
    assert_eq!(SHARE_VOLUME, "readwyn-robots-share");
    assert_eq!(seat_user(3), "robot3");
    assert_eq!(
        device_names(3),
        (
            "readwyn-robots-3-device".to_owned(),
            "robot3-usb".to_owned()
        )
    );
}

/// The checks, the start states, and the record of a run are in folders named for the
/// speech checks.
#[test]
fn the_files_of_the_checks_are_in_the_folders_of_the_speech_checks() {
    assert_eq!(CHECKS_FILE, "tools/linux-driver/speech/checks.json");
    assert_eq!(TASKS_FILE, "tools/linux-driver/speech/tasks.json");
    assert_eq!(STATE_DIR, "target/speech");
    let script = build_script("/work/readwyn-private/abc");
    assert!(
        script.contains("tools/linux-driver/speech/downloads.txt"),
        "{script}"
    );
    assert!(!script.contains("robots/downloads.txt"), "{script}");
}

/// The books of the homes are private files: the build takes them from the folder of the
/// private files in the build container, never from the tree.
#[test]
fn the_books_of_the_build_come_from_the_private_files() {
    let script = build_script("/work/readwyn-private/abc");
    assert!(
        script.contains("corpus=/work/readwyn-private/abc/corpus\n"),
        "{script}"
    );
    assert!(
        script.contains(r#"cp "/work/readwyn-private/abc/$from""#),
        "{script}"
    );
    for line in script.lines().filter(|l| l.contains("corpus/")) {
        assert!(
            line.contains("$corpus/") || line.starts_with("corpus="),
            "a book of the tree: {line}"
        );
    }
}

/// Each line of `speech/downloads.txt` names a private file and the name of its copy.
#[test]
fn each_download_of_the_speech_checks_is_a_private_file() {
    let Some(root) = ryn_test_rules::tree::source_tree() else {
        return;
    };
    let list = std::fs::read_to_string(root.join("tools/linux-driver/speech/downloads.txt"))
        .expect("downloads.txt");
    let lines: Vec<&str> = list.lines().filter(|l| !l.trim().is_empty()).collect();
    assert!(!lines.is_empty(), "downloads.txt is empty");
    for line in lines {
        let (from, to) = line.split_once(' ').expect("a file and a name");
        assert!(!to.is_empty() && !to.contains('/'), "{line}");
        let Some(file) = ryn_test_rules::private::file(from) else {
            return;
        };
        assert!(file.is_file(), "{from}");
    }
}

#[test]
fn the_disk_of_a_device_is_found_by_its_serial_and_never_a_disk_in_use() {
    let script = disk_script("robot3-device");
    // Incus doubles each hyphen of the device name in the serial of the disk.
    assert!(script.contains("/dev/disk/by-id/*incus_robot3--device;"));
    // A partition link is no disk.
    assert!(script.contains("*-part*) continue"));
    // The disk of the root file system and a disk with a mounted partition give nothing.
    assert!(script.contains("findmnt -no SOURCE /"));
    assert!(script.contains("MOUNTPOINTS"));
    assert!(script.contains(r#"disk=$(readlink -f "$link")"#));
}

#[test]
fn only_a_command_without_a_new_effect_runs_again_after_a_drop() {
    assert!(repeatable(&["speech", "12"]));
    assert!(repeatable(&["check", "state"]));
    assert!(repeatable(&["reset", "base"]));
    // A step carries its token: the seat sends its keys once.
    assert!(repeatable(&["key", "run/check/3", "12", "Tab"]));
    assert!(repeatable(&["type", "run/check/4", "15", "Emma"]));
    assert!(!repeatable(&["start"]));
    assert!(!repeatable(&[
        "check",
        "highlight-text",
        "1",
        "x",
        "yellow",
        ""
    ]));
}

/// Incus makes the serial `incus_NAME` of a USB disk from the name of the device, and QEMU
/// refuses the serial of 20 characters of seat 10 (`incus_robot10-device`) and takes the 19
/// characters of seat 9.
#[test]
fn the_serial_of_the_usb_disk_of_each_seat_fits_qemu() {
    for seat in 1..=SEATS {
        let (_, name) = device_names(seat);
        let serial = format!("incus_{name}");
        assert!(
            serial.len() < 20,
            "{serial} has {} characters",
            serial.len()
        );
    }
}

/// The copy of the build into the VM ended early in about 4 builds of 10 ("zstd: unexpected
/// end of file", the sender ended with 124): the VM unpacked any stream that was not empty.
/// It now takes the stream only if its sum is the sum of the container, and opens the files
/// to the seats after the unpack.
#[test]
fn the_build_of_the_checks_comes_whole_into_the_vm() {
    let files = build_files();
    assert_eq!(files.from, "/tmp/speech-share");
    assert_eq!(files.entries, ["bin", "data"]);
    assert_eq!(files.into, "/opt/robots");
    let run = crate::CopyRun::new(4242, 1_700_000_000, 1, files);
    let pack = run.pack_script();
    assert!(
        pack.contains("cd /tmp/speech-share\n") && pack.contains(".tar.zst bin data\n"),
        "{pack}"
    );
    let receive = run.receive_script("10.0.0.5", &"ab".repeat(32));
    let check = receive.find(&format!("{}  ", "ab".repeat(32))).unwrap();
    let unpack = receive.find("tar -C /opt/robots --zstd -xf").unwrap();
    let open = receive
        .find("chmod -R a+rX /opt/robots/bin /opt/robots/data")
        .unwrap();
    assert!(check < unpack && unpack < open, "{receive}");
    assert!(!receive.contains("[[ -s"), "{receive}");
}

fn check(id: &str, says: &[&str]) -> checks::Check {
    checks::Check {
        id: id.to_owned(),
        task: "reading-01".to_owned(),
        cause: "a cause".to_owned(),
        steps: vec![checks::Step {
            action: checks::Action::Key(words(&["Tab"])),
            says: words(says),
            not: Vec::new(),
            once: Vec::new(),
        }],
    }
}

/// A run of no check would pass with "0 checks failed": it is an error.
#[test]
fn a_run_of_no_check_is_an_error() {
    assert!(chosen(Vec::new(), &[]).is_err());
    let all = vec![check("a", &["Library"]), check("b", &["Book"])];
    assert_eq!(chosen(all.clone(), &[]).map(|c| c.len()), Ok(2));
    let one = chosen(all.clone(), &words(&["b"])).unwrap_or_default();
    assert_eq!(one.len(), 1);
    assert_eq!(one[0].id, "b");
    assert!(chosen(all, &words(&["c"])).is_err());
}

/// A check whose steps name no text passes whatever Orca says: it is an error.
#[test]
fn a_check_that_judges_nothing_is_an_error() {
    let error = chosen(vec![check("a", &["Library"]), check("b", &[])], &[]);
    assert!(
        error.as_ref().is_err_and(|e| e.contains("check b")),
        "{error:?}"
    );
    let mut only_not = check("c", &[]);
    only_not.steps[0].not = words(&["Unlabelled"]);
    assert!(chosen(vec![only_not], &[]).is_ok());
}
