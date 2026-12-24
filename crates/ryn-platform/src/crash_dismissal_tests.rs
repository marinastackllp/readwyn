use super::*;

const NOON: i64 = 1_794_916_800;

fn reports_in(folder: &Path) -> Vec<String> {
    report_names(folder).unwrap()
}

#[test]
fn the_start_finishes_a_dismissal_whose_removal_stopped() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    let folder = paths.crash_reports_folder();
    for i in 0..KEPT_REPORTS + 3 {
        write_report(&folder, &report_name("app", NOON + i as i64, 1), "r");
    }
    fs::write(folder.join(DISMISSED), reports_in(&folder).join("\n")).unwrap();
    fs::write(folder.join("notes.txt"), "the user's own file").unwrap();

    finish_dismissal(&folder);
    let left = reports_in(&folder);
    assert_eq!(left.len(), KEPT_REPORTS);
    assert_eq!(left[0], report_name("app", NOON + 3, 1));
    assert_eq!(pending(&paths).unwrap(), None);
    assert!(folder.join("notes.txt").exists());
}

#[test]
fn the_start_keeps_the_reports_of_a_pending_report() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    let folder = paths.crash_reports_folder();
    for i in 0..KEPT_REPORTS + 3 {
        write_report(&folder, &report_name("app", NOON + i as i64, 1), "r");
    }
    fs::write(folder.join(DISMISSED), reports_in(&folder)[..=5].join("\n")).unwrap();
    finish_dismissal(&folder);
    assert_eq!(reports_in(&folder).len(), KEPT_REPORTS + 3);
    fs::remove_file(folder.join(DISMISSED)).unwrap();
    finish_dismissal(&folder);
    assert_eq!(reports_in(&folder).len(), KEPT_REPORTS + 3);
    finish_dismissal(&dir.path().join("missing"));
}

#[test]
fn a_dismissal_that_cannot_write_its_mark_removes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    let folder = paths.crash_reports_folder();
    for i in 0..KEPT_REPORTS + 2 {
        write_report(&folder, &report_name("app", NOON + i as i64, 1), "r");
    }
    fs::create_dir(folder.join(DISMISSED)).unwrap();
    let report = pending(&paths).unwrap().unwrap();
    assert!(dismiss(&paths, &report).is_err());
    assert_eq!(reports_in(&folder).len(), KEPT_REPORTS + 2);
}

fn dismiss_named(paths: &Paths, name: &str) {
    let path = paths.crash_reports_folder().join(name);
    dismiss(paths, &CrashReport { path }).unwrap();
}

#[test]
fn a_report_after_a_dismissal_is_pending_although_the_clock_went_back() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    let folder = paths.crash_reports_folder();
    let first = report_name("app", NOON, 1);
    write_report(&folder, &first, "r");
    dismiss_named(&paths, &first);
    assert_eq!(pending(&paths).unwrap(), None);

    let second = report_name("app", NOON - 86_400, 2);
    write_report(&folder, &second, "r");
    assert_eq!(
        pending(&paths).unwrap().map(|report| report.path),
        Some(folder.join(&second))
    );
    dismiss_named(&paths, &second);
    assert_eq!(pending(&paths).unwrap(), None);
    assert_eq!(reports_in(&folder), [second, first]);
}

#[test]
fn the_start_keeps_a_new_report_of_a_clock_that_went_back() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    let folder = paths.crash_reports_folder();
    let names: Vec<String> = (0..KEPT_REPORTS)
        .map(|i| report_name("app", NOON + i as i64, 1))
        .collect();
    for name in &names {
        write_report(&folder, name, "r");
    }
    dismiss_named(&paths, &names[KEPT_REPORTS - 1]);
    let new = report_name("app", NOON - 86_400, 2);
    write_report(&folder, &new, "r");

    finish_dismissal(&folder);
    assert_eq!(
        pending(&paths).unwrap().map(|report| report.path),
        Some(folder.join(&new))
    );
    dismiss_named(&paths, &new);
    assert_eq!(pending(&paths).unwrap(), None);
    assert_eq!(reports_in(&folder), names);
}
