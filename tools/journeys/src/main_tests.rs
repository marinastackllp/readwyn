use super::*;

#[test]
fn the_guest_without_the_marker_refuses_and_touches_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let record = folder.path().join("record");
    let args: Vec<String> = vec![
        "missing-journey.json".into(),
        "--record".into(),
        record.display().to_string(),
    ];
    let e = guest_command_with(&args, &folder.path().join("no-marker")).unwrap_err();
    assert!(e.contains("no journeys VM"), "{e}");
    assert!(!record.exists());
}
