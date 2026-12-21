use super::*;

#[test]
fn a_machine_without_the_marker_is_no_journeys_vm() {
    let folder = tempfile::tempdir().unwrap();
    let marker = folder.path().join("ryn-journeys-vm");
    let e = guard_at(&marker).unwrap_err();
    assert!(e.contains("no journeys VM"), "{e}");
    std::fs::write(&marker, "x").unwrap();
    assert_eq!(guard_at(&marker), Ok(()));
}

#[test]
fn the_script_writes_the_marker_at_its_path() {
    let script = mark_script();
    assert!(script.ends_with(&format!("> {MARKER}\n")), "{script}");
    assert!(MARKER.starts_with("/etc/"));
}
