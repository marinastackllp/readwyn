use super::tests::{clara, ereaders, kobo_backup};
use super::*;
use crate::sync::time_zone_tests::berlin;

const IN_SUMMER: &str = "2026-10-20T12-02-00Z.1a2b3c4d";

#[test]
fn a_backup_from_before_a_clock_change_shows_the_time_at_which_it_was_made() {
    let now = Timestamp::parse_rfc3339("2026-12-08T15:00:00Z").unwrap();
    let mut state = BackupsState::default();
    state.apply_list(Ok(vec![kobo_backup(
        "2026-10-20T12-02-00Z",
        Some("1a2b3c4d"),
    )]));
    let groups = state.groups(&ereaders(), &[clara()], now, berlin);
    assert_eq!(groups[0].rows[0].time, "20\u{a0}Oct, 14:02");

    assert!(state.ask_restore(IN_SUMMER, &ereaders(), &[clara()]));
    let alert = state.restore_alert(None, now, berlin).unwrap();
    assert!(
        alert.title.contains("20\u{a0}Oct, 14:02"),
        "{}",
        alert.title
    );

    let request = state.take_restore(None, false, now, berlin).unwrap();
    let report = RestoreReport {
        files: vec![".kobo/KoboReader.sqlite".into()],
        backup: Some(IN_SUMMER.into()),
        left_out: Vec::new(),
    };
    state.apply_restore(&request, Ok(report), now, berlin);
    let note = state.note().unwrap();
    assert_eq!(note.matches("20\u{a0}Oct, 14:02").count(), 2, "{note}");
}
