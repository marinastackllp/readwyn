use std::io::Write;

use super::*;

#[test]
fn the_log_appends_and_moves_a_full_log_aside() {
    let dir = tempfile::tempdir().unwrap();
    let path = file(dir.path());
    writeln!(open(&path).unwrap(), "first").unwrap();
    writeln!(open(&path).unwrap(), "second").unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "first\nsecond\n");
    fs::write(&path, vec![b'x'; LIMIT as usize + 1]).unwrap();
    writeln!(open(&path).unwrap(), "third").unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "third\n");
    let old = dir.path().join("server.log.1");
    assert_eq!(fs::metadata(old).unwrap().len(), LIMIT + 1);
}

const FOLDER: &str = "RYN_SERVER_LOG_TEST_FOLDER";

#[test]
fn an_error_of_the_background_server_goes_into_the_log() {
    if let Some(folder) = std::env::var_os(FOLDER) {
        redirect_stderr(Path::new(&folder));
        eprintln!("the reason of a failed start");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let test = "server_log::tests::an_error_of_the_background_server_goes_into_the_log";
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test, "--nocapture"])
        .env(FOLDER, dir.path())
        .stderr(std::process::Stdio::null())
        .status()
        .unwrap();
    assert!(status.success(), "{status}");
    let log = fs::read_to_string(file(dir.path())).unwrap();
    assert!(log.contains("readwyn --server: start at"), "{log}");
    assert!(log.contains("the reason of a failed start"), "{log}");
}
