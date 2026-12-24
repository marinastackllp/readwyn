use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use crate::{Incus, capture, testvm, win_vm};

const FOLDER: &str = "FAKE_INCUS_FOLDER";

fn folder_of_the_child() -> Option<PathBuf> {
    std::env::var_os(FOLDER).map(PathBuf::from)
}

fn fake_incus(folder: &Path, body: &str) {
    for name in ["bin", "tmp"] {
        std::fs::create_dir(folder.join(name)).unwrap();
    }
    ryn_test_rules::script::write(
        &folder.join("bin/incus"),
        &format!(
            r#"#!/bin/sh
cd "${FOLDER}" || exit 9
wait_for() {{
    tries=0
    until [ -e "$1" ]; do
        tries=$((tries + 1))
        [ $tries -lt 600 ] || exit 9
        sleep 0.1
    done
}}
vm=$READWYN_WIN_VM
{body}
"#
        ),
    );
}

fn driver(folder: &Path, vm: &str, test: &str) -> Child {
    Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            &format!("fake_incus_tests::{test}"),
            "--nocapture",
        ])
        .env(FOLDER, folder)
        .env("TMPDIR", folder.join("tmp"))
        .env(
            "PATH",
            format!(
                "{}:{}",
                folder.join("bin").display(),
                std::env::var("PATH").unwrap()
            ),
        )
        .env("READWYN_INCUS_REMOTE", "fake")
        .env("READWYN_WIN_VM", vm)
        .stdout(Stdio::piped())
        .spawn()
        .unwrap()
}

const VMS: [&str; 2] = ["readwyn-win-1", "readwyn-win-2"];

fn on_both_vms(folder: &Path, test: &str) -> [String; 2] {
    VMS.map(|vm| driver(folder, vm, test)).map(|child| {
        let out = child.wait_with_output().unwrap();
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        assert!(out.status.success(), "{text}");
        text
    })
}

#[test]
fn two_captures_at_one_time_each_give_the_pictures_of_their_own_vm() {
    if let Some(folder) = folder_of_the_child() {
        let out = folder.join("out").join(win_vm());
        capture::pull_captures(&Incus::new().unwrap(), &win_vm(), &out).unwrap();
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    for vm in VMS {
        std::fs::create_dir(dir.path().join(vm)).unwrap();
        std::fs::write(dir.path().join(vm).join("light-library.png"), vm).unwrap();
    }
    fake_incus(
        dir.path(),
        r#"[ "$vm" = readwyn-win-1 ] || wait_for pulled-1
tar -cf "$5" -C "$vm" light-library.png
if [ "$vm" = readwyn-win-1 ]; then
    : > pulled-1
    wait_for pulled-2
else
    : > pulled-2
fi"#,
    );
    on_both_vms(
        dir.path(),
        "two_captures_at_one_time_each_give_the_pictures_of_their_own_vm",
    );
    let pictures = VMS.map(|vm| {
        std::fs::read_to_string(dir.path().join("out").join(vm).join("light-library.png")).unwrap()
    });
    assert_eq!(pictures, VMS);
}

#[test]
fn two_commands_at_one_time_each_give_the_status_and_the_output_of_their_own_vm() {
    if let Some(folder) = folder_of_the_child() {
        let code = testvm::run_in_session(
            &Incus::new().unwrap(),
            &win_vm(),
            "a.exe",
            Duration::from_secs(60),
        );
        std::fs::write(folder.join(format!("ended-{}", win_vm())), "").unwrap();
        println!("the status is {code:?}");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    fake_incus(
        dir.path(),
        r#"[ "$vm" = readwyn-win-1 ] || wait_for failed-1
[ "$1 $2" = "file pull" ] || exit 0
case "$vm $4" in
*win-1*.done) echo 1 > "$5" ;;
*win-1*.log)
    : > failed-1
    wait_for passed-2
    echo "the output of $vm" > "$5" ;;
*win-2*.done)
    echo 0 > "$5"
    : > passed-2 ;;
*win-2*.log)
    wait_for ended-readwyn-win-1
    echo "the output of $vm" > "$5" ;;
esac"#,
    );
    let [first, second] = on_both_vms(
        dir.path(),
        "two_commands_at_one_time_each_give_the_status_and_the_output_of_their_own_vm",
    );
    assert!(first.contains("the status is Ok(1)"), "{first}");
    assert!(first.contains("the output of readwyn-win-1"), "{first}");
    assert!(second.contains("the status is Ok(0)"), "{second}");
    assert!(second.contains("the output of readwyn-win-2"), "{second}");
}
