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
    let newest = report_name("app", NOON + (KEPT_REPORTS + 2) as i64, 1);
    fs::write(folder.join(DISMISSED), &newest).unwrap();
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
    fs::write(folder.join(DISMISSED), report_name("app", NOON + 5, 1)).unwrap();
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
