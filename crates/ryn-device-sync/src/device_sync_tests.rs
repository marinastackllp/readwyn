use super::*;

#[test]
fn progress_shows_the_percent_and_the_estimated_page() {
    let progress = Progress {
        percent: 22,
        last_read: Some(Timestamp(1_790_000_000_000)),
    };
    assert_eq!(progress_label(progress, Some(880)), "22% · ~p. 194");
    assert_eq!(progress_label(progress, None), "22%");
    assert_eq!(progress_label(progress, Some(0)), "22%");
}

#[test]
fn a_library_status_has_its_library_label() {
    assert_eq!(library_status_label(ReadState::Unread), "To read");
    assert_eq!(library_status_label(ReadState::Reading), "Reading");
    assert_eq!(library_status_label(ReadState::Finished), "Read");
}
