use super::*;
use ryn_api::test_book_rows::numbered_row as row;
use ryn_api::{ApiError, BookId, Connection, LibraryId, Target};

type Change = fn(&mut ViewState) -> SelectionChange;

fn library() -> ViewState {
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("home".into()));
    state.library.rows = vec![row(1), row(2), row(3)];
    state.selection.select_all(&[BookId(1), BookId(2)]);
    state
}

fn status(state: &mut ViewState) -> SelectionChange {
    let status = Some(ReadingStatus::Read);
    let change = state.change_selection_status(&OpenStores::default(), status);
    change.expect("a library is open")
}

fn shelf(state: &mut ViewState) -> SelectionChange {
    let change = state.change_selection_shelf(&OpenStores::default(), "Victorian".into(), true);
    change.expect("a library is open")
}

fn refusal() -> ApiResult<()> {
    Err(ApiError::other("The disk is full."))
}

#[test]
fn a_refusal_that_two_calls_give_shows_one_time() {
    for change in [status as Change, shelf] {
        let mut state = library();
        let asked = change(&mut state);
        assert_eq!(state.open_selection_changes(), std::slice::from_ref(&asked));
        assert!(state.end_selection_change(&asked, &refusal()));
        let message = state.notices.message.take();
        assert_eq!(message.as_deref(), Some("The disk is full."));
        assert!(!state.end_selection_change(&asked, &refusal()));
        assert_eq!(state.notices.message, None);
        assert_eq!(state.open_selection_changes(), []);
    }
}

#[test]
fn a_refused_change_that_a_newer_one_replaces_is_not_lost() {
    for change in [status as Change, shelf] {
        let mut state = library();
        let (older, newer) = (change(&mut state), change(&mut state));
        assert!(!state.end_selection_change(&older, &refusal()));
        assert_eq!(state.notices.message, None, "the newer one tells its end");
        assert_eq!(state.open_selection_changes(), std::slice::from_ref(&newer));
        assert!(state.end_selection_change(&newer, &refusal()));

        let mut state = library();
        let (older, newer) = (change(&mut state), change(&mut state));
        assert!(!state.end_selection_change(&newer, &Ok(())));
        assert!(!state.end_selection_change(&older, &refusal()));
        assert_eq!(state.notices.message, None);
    }
}

#[test]
fn a_refused_change_is_lost_if_the_newer_one_is_of_another_field_place_or_set_of_books() {
    let cases: [(&str, Change); 5] = [
        ("field", shelf),
        ("shelf", |state| {
            let stores = OpenStores::default();
            let change = state.change_selection_shelf(&stores, "To sort".into(), true);
            change.expect("a library is open")
        }),
        ("library", |state| {
            state.library.current = Some(LibraryId("work".into()));
            status(state)
        }),
        ("computer", |state| {
            state.server.connection = Connection {
                target: Target::AnotherMac {
                    address: "study:7313".into(),
                },
                ..Connection::this_mac("Study")
            };
            status(state)
        }),
        ("books", |state| {
            state.selection.toggle(BookId(2));
            status(state)
        }),
    ];
    for (what, other) in cases {
        let mut state = library();
        let first = if what == "shelf" { shelf } else { status };
        let asked = first(&mut state);
        let newer = other(&mut state);
        assert!(state.end_selection_change(&asked, &refusal()), "{what}");
        assert_eq!(state.open_selection_changes(), [newer], "{what}");
    }
}

#[test]
fn a_second_try_after_the_user_sorts_the_list_is_a_try_of_the_same_change() {
    for change in [status as Change, shelf] {
        for waits in [false, true] {
            let mut state = library();
            let first = change(&mut state);
            if !waits {
                assert!(state.end_selection_change(&first, &refusal()));
            }
            state.library.rows.reverse();
            let second = change(&mut state);
            if waits {
                assert!(!state.end_selection_change(&first, &refusal()));
            }
            assert!(!state.end_selection_change(&second, &Ok(())));
            assert!(!state.notices.has_failures());
        }
    }
}
