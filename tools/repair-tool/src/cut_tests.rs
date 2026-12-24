use super::*;

fn mark(folder: &Path, name: &str) -> Mark {
    let parts = ["owner", "journeys macos run", "macos-clippy macos clippy"];
    Mark::new(
        folder.join(format!("{name}.running")),
        "t1 on c1".into(),
        parts.map(str::to_owned).to_vec(),
    )
}

#[test]
fn a_mark_names_each_part_that_did_not_end() {
    let dir = tempfile::tempdir().expect("temp");
    let mark = mark(dir.path(), "daily-check");
    mark.write();
    mark.ended(&["owner".into()]);
    mark.split(
        "journeys macos run",
        vec!["journeys macos gate".into(), "journeys macos listen".into()],
    );
    mark.ended(&["journeys macos gate".into()]);
    let cut = Cut::read(&dir.path().join("daily-check.running")).expect("mark");
    assert_eq!(cut.start, "t1 on c1");
    assert_eq!(
        cut.left,
        ["journeys macos listen", "macos-clippy macos clippy"]
    );
    let finding = cut.finding();
    assert_eq!(finding.id(), "detect-run-any-not-run");
    let output = finding.output.join("\n");
    assert!(output.contains("journeys macos listen"), "{output}");
    assert!(output.contains("macos-clippy macos clippy"), "{output}");
    assert!(!output.contains("gate"), "{output}");
    assert_eq!(mark.finish(), cut.left);
    assert!(Cut::read(&dir.path().join("daily-check.running")).is_some());
    mark.ended(&cut.left);
    assert!(mark.finish().is_empty());
    assert_eq!(Cut::read(&dir.path().join("daily-check.running")), None);
}

#[test]
fn a_run_that_still_runs_is_not_a_cut_run() {
    let dir = tempfile::tempdir().expect("temp");
    mark(dir.path(), "daily-check").write();
    let lock = File::create(dir.path().join("daily-check.lock")).expect("lock");
    lock.lock().expect("lock");
    assert!(cut_lines(dir.path()).is_empty());
    lock.unlock().expect("unlock");
    assert_eq!(cut_lines(dir.path()).len(), 3);
}
