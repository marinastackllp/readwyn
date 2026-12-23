//! What a script that starts `readwyn-cli` and stops it gets.

#![cfg(unix)]

use std::io::{BufRead, BufReader, Read};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

#[test]
fn a_kill_of_the_launcher_ends_the_command() {
    let folder = tempfile::tempdir().unwrap();
    let launcher = folder.path().join("readwyn-cli");
    ryn_test_rules::script::copy(Path::new(env!("CARGO_BIN_EXE_readwyn-cli")), &launcher);
    let app = folder.path().join("readwyn");
    ryn_test_rules::script::write(&app, "#!/bin/sh\necho \"$@\"\nexec sleep 120\n");

    let mut child = Command::new(&launcher)
        .args(["job", "wait", "7"])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut output = BufReader::new(child.stdout.take().unwrap());
    let mut line = String::new();
    output.read_line(&mut line).unwrap();
    assert_eq!(line, "--cli job wait 7\n");

    child.kill().unwrap();
    child.wait().unwrap();
    // The pipe ends when no process holds it, so also the command has ended.
    let (sender, ended) = mpsc::channel();
    std::thread::spawn(move || sender.send(output.read_to_end(&mut Vec::new()).is_ok()));
    assert_eq!(
        ended.recv_timeout(Duration::from_secs(30)),
        Ok(true),
        "the command runs on after the launcher"
    );
}
