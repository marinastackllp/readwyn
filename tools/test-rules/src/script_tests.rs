use super::*;

#[test]
fn a_script_runs_at_once_after_its_write() {
    let dir = std::env::temp_dir().join(format!("ryn-script-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("dir");
    let path = dir.join("stand-in");
    write(&path, "#!/bin/sh\necho \"ran $1\"\n");
    let out = Command::new(&path).arg("once").output().expect("run");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "ran once\n");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_copy_of_a_program_runs_at_once() {
    let dir = std::env::temp_dir().join(format!("ryn-script-copy-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("dir");
    let from = dir.join("from");
    write(&from, "#!/bin/sh\necho copied\n");
    let to = dir.join("to");
    copy(&from, &to);
    let out = Command::new(&to).output().expect("run");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "copied\n");
    let _ = std::fs::remove_dir_all(&dir);
}
