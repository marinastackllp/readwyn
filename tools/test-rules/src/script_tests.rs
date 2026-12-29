use super::*;

#[test]
fn a_script_runs_at_once_after_its_write() {
    let dir = tempfile::tempdir().expect("dir");
    let path = dir.path().join("stand-in");
    write(&path, "#!/bin/sh\necho \"ran $1\"\n");
    let out = Command::new(&path).arg("once").output().expect("run");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "ran once\n");
}

#[test]
fn a_copy_of_a_program_runs_at_once() {
    let dir = tempfile::tempdir().expect("dir");
    let from = dir.path().join("from");
    write(&from, "#!/bin/sh\necho copied\n");
    let to = dir.path().join("to");
    copy(&from, &to);
    let out = Command::new(&to).output().expect("run");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "copied\n");
}
