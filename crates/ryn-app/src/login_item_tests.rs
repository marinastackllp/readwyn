use super::*;

#[test]
fn the_autostart_entry_runs_the_server_at_login() {
    let entry = autostart_entry("/usr/bin/readwyn");
    assert!(entry.starts_with("[Desktop Entry]\n"), "{entry}");
    assert!(
        entry.contains("\nExec=/usr/bin/readwyn --server\n"),
        "{entry}"
    );
    assert!(entry.contains("\nNoDisplay=true\n"), "{entry}");
    let quoted = autostart_entry("/opt/Read wyn/readwyn");
    assert!(
        quoted.contains("\nExec=\"/opt/Read wyn/readwyn\" --server\n"),
        "{quoted}"
    );
}

#[test]
fn after_a_new_package_replaced_the_running_app_the_server_starts_from_the_new_file() {
    let home = tempfile::tempdir().unwrap();
    let program = home.path().join("readwyn");
    let started = home.path().join("started");
    let pipe = std::ffi::CString::new(started.as_os_str().as_encoded_bytes()).unwrap();
    // SAFETY: the path lives until the call returns.
    assert_eq!(unsafe { libc::mkfifo(pipe.as_ptr(), 0o600) }, 0);
    let script = format!("#!/bin/sh\nprintf '%s' \"$*\" > '{}'\n", started.display());
    ryn_test_rules::script::write(&program, &script);
    let running = home.path().join("readwyn (deleted)");
    let entry = home.path().join("autostart/server.desktop");

    register_program(&running, &entry).expect("Readwyn server did not turn on");

    let entry = std::fs::read_to_string(&entry).unwrap();
    let exec = format!("\nExec={} --server\n", program.display());
    assert!(entry.contains(&exec), "{entry}");
    let (said, arguments) = std::sync::mpsc::channel();
    std::thread::spawn(move || said.send(std::fs::read_to_string(&started).unwrap()));
    let arguments = arguments
        .recv_timeout(std::time::Duration::from_secs(30))
        .expect("the server did not start");
    assert_eq!(arguments, "--server");
}

#[test]
fn a_server_that_did_not_start_gets_no_second_sentence() {
    let error = not_running("no such file");
    assert_eq!(error.mark, Some(ryn_api::ErrorMark::SaysWhatFailed));
}
