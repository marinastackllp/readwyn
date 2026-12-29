use std::path::{Path, PathBuf};
use std::process::Command;

use crate::{Result, run};

const FOLDER: &str = "FAKE_INCUS_FOLDER";
const LIST: &str = "list.json";
const CALLS: &str = "calls";

fn commands_with_a_list(test: &str, list: Option<&str>) -> Option<PathBuf> {
    if let Some(folder) = std::env::var_os(FOLDER) {
        ryn_incus::skip_pauses();
        return Some(PathBuf::from(folder));
    }
    let dir = tempfile::tempdir().unwrap();
    ryn_test_rules::script::write(
        &dir.path().join("incus"),
        &format!(
            r#"#!/bin/sh
cd "${FOLDER}" || exit 9
echo "$*" >> {CALLS}
case "$1 $2 $3" in
"list "*) cat {LIST} 2>/dev/null || {{ echo 'Error: Get "https://server": EOF' >&2; exit 1; }} ;;
"storage volume show") echo "Error: Storage volume not found" >&2; exit 1 ;;
esac
"#
        ),
    );
    if let Some(list) = list {
        std::fs::write(dir.path().join(LIST), list).unwrap();
    }
    let path = std::env::var("PATH").unwrap();
    let out = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "--nocapture"])
        .arg(format!("answer_of_the_server_tests::{test}"))
        .env(FOLDER, dir.path())
        .env("PATH", format!("{}:{path}", dir.path().display()))
        .env("READWYN_INCUS_REMOTE", "fake")
        .env("READWYN_LINUX_BOX", "vm")
        .env("READWYN_SPEECH_VM", "vm")
        .env("DC_LEASE_READWYN_STRANGERS", "1")
        .env("READWYN_STRANGER_SEAT", "readwyn-stranger-1")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout) + String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success() && text.contains("1 passed"), "{text}");
    None
}

fn command(words: &[&str]) -> Result<i32> {
    run(&words.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>())
}

fn was_called(folder: &Path, call: &str) -> bool {
    std::fs::read_to_string(folder.join(CALLS))
        .unwrap()
        .lines()
        .any(|line| line.starts_with(call))
}

#[test]
fn without_an_answer_no_command_takes_a_vm_as_stopped_or_missing() {
    let test = "without_an_answer_no_command_takes_a_vm_as_stopped_or_missing";
    let Some(folder) = commands_with_a_list(test, None) else {
        return;
    };
    let ended = std::thread::scope(|scope| {
        [
            &["down"][..],
            &["speech", "down"],
            &["up"],
            &["strangers", "free", "r1-a"],
        ]
        .map(|words| scope.spawn(move || command(words)))
        .map(|running| running.join().unwrap())
    });
    for without_an_answer in &ended[..3] {
        assert!(
            without_an_answer
                .as_ref()
                .is_err_and(|e| e.contains("no answer") && !e.contains("does not exist")),
            "{ended:?}"
        );
    }
    assert!(
        was_called(&folder, "stop fake:readwyn-stranger-1 "),
        "{ended:?}"
    );
}

#[test]
fn a_list_without_the_vm_means_that_the_vm_does_not_exist() {
    let test = "a_list_without_the_vm_means_that_the_vm_does_not_exist";
    if commands_with_a_list(test, Some("[]")).is_none() {
        return;
    }
    assert_eq!(command(&["down"]), Ok(0));
    let up = command(&["up"]);
    assert!(
        up.as_ref().is_err_and(|e| e.contains("does not exist")),
        "{up:?}"
    );
}

#[test]
fn a_running_vm_stops() {
    let running = r#"[{"name": "vm", "status": "Running"}]"#;
    let Some(folder) = commands_with_a_list("a_running_vm_stops", Some(running)) else {
        return;
    };
    assert_eq!(command(&["down"]), Ok(0));
    assert!(was_called(&folder, "stop fake:vm"));
}
