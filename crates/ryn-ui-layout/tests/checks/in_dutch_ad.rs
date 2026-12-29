use crate::common::in_language;
use ryn_api::*;

#[test]
fn the_import_line_of_the_status_stack_goes_on_after_its_dot_in_small_letters() {
    ryn_test_rules::own_process!();
    in_language("nl");
    let job = |seconds| Job {
        id: JobId(1),
        kind: JobKind::Import,
        library: LibraryId("calibre".into()),
        state: JobState::Running,
        done: 214,
        total: 1206,
        percent: 17,
        current: None,
        step: None,
        seconds_left: Some(seconds),
        message: None,
        warnings: Vec::new(),
        problem_books: 0,
        device: None,
    };
    assert_eq!(
        ryn_view::library::import_stack_line(&job(330)),
        "214 van 1.206 · nog 6 min"
    );
    assert_eq!(
        ryn_view::library::import_stack_line(&job(20)),
        "214 van 1.206 · nog minder dan een minuut"
    );
    assert_eq!(
        ryn_view::library::import_card_line(&job(330)),
        "Nog ongeveer 6 min"
    );
}
