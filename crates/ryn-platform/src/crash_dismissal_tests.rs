//! A dismissal is all or nothing: a removal of the old reports that stopped is finished by
//! the next start.

use super::*;

const NOON: i64 = 1_794_916_800;

fn reports_in(folder: &Path) -> Vec<String> {
    report_names(folder).unwrap()
}

/// The state that a power loss during the removal of a dismissal leaves: the newest report
/// is dismissed, and more than the kept reports are there.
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

/// Reports that the user did not dismiss stay, however many there are: only a dismissal
/// removes reports.
#[test]
fn the_start_keeps_the_reports_of_a_pending_report() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    let folder = paths.crash_reports_folder();
    for i in 0..KEPT_REPORTS + 3 {
        write_report(&folder, &report_name("app", NOON + i as i64, 1), "r");
    }
    // The sixth report was dismissed; the newer ones came later.
    fs::write(folder.join(DISMISSED), report_name("app", NOON + 5, 1)).unwrap();
    finish_dismissal(&folder);
    assert_eq!(reports_in(&folder).len(), KEPT_REPORTS + 3);
    // Without a file `dismissed`, every report is pending.
    fs::remove_file(folder.join(DISMISSED)).unwrap();
    finish_dismissal(&folder);
    assert_eq!(reports_in(&folder).len(), KEPT_REPORTS + 3);
    // A folder that is missing is no error.
    finish_dismissal(&dir.path().join("missing"));
}

/// A dismissal whose file `dismissed` does not write fails, and no report goes.
#[test]
fn a_dismissal_that_cannot_write_its_mark_removes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    let folder = paths.crash_reports_folder();
    for i in 0..KEPT_REPORTS + 2 {
        write_report(&folder, &report_name("app", NOON + i as i64, 1), "r");
    }
    // A folder in place of the file `dismissed`: its read fails, so the write never runs.
    fs::create_dir(folder.join(DISMISSED)).unwrap();
    let report = pending(&paths).unwrap().unwrap();
    assert!(dismiss(&paths, &report).is_err());
    assert_eq!(reports_in(&folder).len(), KEPT_REPORTS + 2);
}
