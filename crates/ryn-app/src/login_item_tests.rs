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
