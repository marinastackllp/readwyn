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

#[test]
fn the_usage_names_each_command_of_the_checks() {
    for command in COMMANDS {
        assert!(USAGE.contains(&format!("\n  {command}")), "{command}");
    }
}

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

#[test]
fn the_seats_have_the_users_of_the_guest_script_and_their_own_devices() {
    assert_eq!(VM, "readwyn-robots");
    assert_eq!(SHARE_VOLUME, "readwyn-robots-share");
    assert_eq!(seat_user(3), "robot3");
    assert!(SEAT.contains("\nuser=robot$seat\n"));
    assert_eq!(
        device_names(3),
        (
            "readwyn-robots-3-device".to_owned(),
            "robot3-usb".to_owned()
        )
    );
}

#[test]
fn the_files_of_the_checks_are_in_the_folders_of_the_speech_checks() {
    if let Some(root) = ryn_test_rules::tree::source_tree() {
        for file in [CHECKS_FILE, TASKS_FILE] {
            assert!(root.join(file).is_file(), "{file}");
        }
    }
    let script = build_script("/work/readwyn-private/abc");
    assert!(
        script.contains("tools/linux-driver/speech/downloads.txt"),
        "{script}"
    );
}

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
    assert!(script.contains("/dev/disk/by-id/*incus_robot3--device;"));
    assert!(script.contains("*-part*) continue"));
    assert!(script.contains("findmnt -no SOURCE /"));
    assert!(script.contains("MOUNTPOINTS"));
    assert!(script.contains(r#"disk=$(readlink -f "$link")"#));
}

#[test]
fn only_a_command_without_a_new_effect_runs_again_after_a_drop() {
    assert!(repeatable(&["speech", "12"]));
    assert!(repeatable(&["check", "state"]));
    assert!(repeatable(&["reset", "base"]));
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

#[cfg(target_os = "linux")]
#[test]
fn the_build_of_the_checks_comes_whole_into_the_vm() {
    use std::os::unix::fs::PermissionsExt;
    let root = tempfile::tempdir().unwrap();
    let path = |name: &str| root.path().join(name);
    let bash = |stubs: &str, script: &str| {
        let script = format!("{stubs}\n{script}")
            .replace("/tmp/", &format!("{}/tmp/", root.path().display()))
            .replace("/opt/robots", &path("opt").display().to_string());
        let output = std::process::Command::new("bash")
            .args(["-c", &script])
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        String::from_utf8(output.stdout).unwrap()
    };
    for (folder, file) in [("bin", "checks"), ("data", "book"), ("not-sent", "log")] {
        let folder = path("tmp/speech-share").join(folder);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join(file), file).unwrap();
        let private = std::fs::Permissions::from_mode(0o700);
        std::fs::set_permissions(folder.join(file), private).unwrap();
    }
    let run = crate::CopyRun::new(4242, 1_700_000_000, 1, build_files());
    let sum = crate::stream_sum(&bash("", &run.pack_script())).unwrap();
    let packed = path("tmp").join(format!("{}.tar.zst", run.tag));
    std::fs::rename(packed, path("stream")).unwrap();
    let stubs = format!(
        "nc() {{ if [ -e {ended} ]; then cat {stream}; else touch {ended}; head -c 99 {stream}; fi; }}\n\
         sleep() {{ [ ! -e /opt/robots ] || echo unpacked >{early}; }}",
        ended = path("ended").display(),
        stream = path("stream").display(),
        early = path("early").display(),
    );
    bash(&stubs, &run.receive_script("10.0.0.5", &sum));
    assert!(path("ended").exists() && !path("early").exists());
    for file in ["bin/checks", "data/book"] {
        let mode = path("opt").join(file).metadata().unwrap().permissions();
        assert_eq!(mode.mode() & 0o777, 0o755, "{file}");
    }
    assert!(!path("opt/not-sent").exists());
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

#[test]
fn a_run_of_cargo_gives_the_tests_the_private_files() {
    let words = crate::test_run_words(words(&["cargo", "test", "-p", "ryn-kindle"]));
    let script = cargo_script(&words, "/work/readwyn-private/0123");
    let (before, _) = script
        .split_once("cargo test -p ryn-kindle")
        .expect("the command");
    assert!(
        before.contains("export READWYN_PRIVATE=/work/readwyn-private/0123\n"),
        "{script}"
    );
}
