use std::path::PathBuf;

use super::*;

fn report(name: &str) -> CrashReport {
    CrashReport {
        path: PathBuf::from("/Crash Reports").join(name),
    }
}

#[test]
fn dismiss_takes_the_report_and_hides_the_card() {
    let mut notice = CrashNotice::default();
    assert_eq!(notice.report(), None, "before the report loads");
    notice.apply_report(Some(report("a.txt")));
    assert_eq!(notice.report(), Some(&report("a.txt")));
    assert_eq!(notice.dismiss(), Some(report("a.txt")));
    assert_eq!(notice.report(), None);
    assert_eq!(notice.dismiss(), None, "a second click dismisses nothing");
}
