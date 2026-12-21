use std::path::PathBuf;

use super::*;

fn report(name: &str) -> CrashReport {
    CrashReport {
        path: PathBuf::from("/Crash Reports").join(name),
    }
}

#[test]
fn no_card_shows_before_the_report_loads() {
    assert_eq!(CrashNotice::default().report(), None);
}

#[test]
fn a_pending_report_shows_the_card() {
    let mut notice = CrashNotice::default();
    notice.apply_report(Some(report("a.txt")));
    assert_eq!(notice.report(), Some(&report("a.txt")));
    notice.apply_report(None);
    assert_eq!(notice.report(), None);
}

#[test]
fn dismiss_takes_the_report_and_hides_the_card() {
    let mut notice = CrashNotice::default();
    notice.apply_report(Some(report("a.txt")));
    assert_eq!(notice.dismiss(), Some(report("a.txt")));
    assert_eq!(notice.report(), None);
    assert_eq!(notice.dismiss(), None, "a second click dismisses nothing");
}

#[test]
fn the_window_state_holds_the_card() {
    let mut state = crate::state::ViewState::default();
    state.crash.apply_report(Some(report("a.txt")));
    assert_eq!(state.crash.report(), Some(&report("a.txt")));
}
