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
    let script = format!(
        "#!/bin/sh\nprintf '%s' \"$*\" > '{0}.part' && mv '{0}.part' '{0}'\n",
        started.display()
    );
    ryn_test_rules::script::write(&program, &script);
    let running = home.path().join("readwyn (deleted)");
    let entry = home.path().join("autostart/server.desktop");

    register_program(&running, &entry).expect("Readwyn server did not turn on");

    let entry = std::fs::read_to_string(&entry).unwrap();
    let exec = format!("\nExec={} --server\n", program.display());
    assert!(entry.contains(&exec), "{entry}");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while !started.exists() && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert_eq!(std::fs::read_to_string(&started).unwrap(), "--server");
}
