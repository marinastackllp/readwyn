use super::super::tests::middlemarch;
use super::*;
use crate::book::MoreAction;
use crate::state::Screen;
use ryn_api::{
    BookId, DeveloperKeyState, LibraryId, LibraryInfo, ReadingStatus, ServiceInfo, ServiceProgress,
};

const DAY: i64 = 86_400_000;

fn goodreads(connected: bool) -> ServiceInfo {
    ServiceInfo {
        id: "goodreads".into(),
        name: "Goodreads".into(),
        connected,
        unreadable: false,
        last_synced: None,
        developer_key: DeveloperKeyState::Configured,
    }
}

fn page(reading: bool, last_sent: Option<ServiceProgressSent>) -> ViewState {
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("a".into()));
    let mut detail = middlemarch();
    detail.row.status = Some(ReadingStatus::CurrentlyReading);
    detail.row.percent_read = Some(42.6);
    detail.service_progress = vec![ServiceProgress {
        service: "goodreads".into(),
        currently_reading: reading,
        last_sent,
    }];
    state.book.selected = Some(detail.row.id);
    state.book.detail = Some(detail);
    state.sync.services = vec![goodreads(true)];
    state
}

#[test]
fn the_menu_offers_the_progress_only_with_a_connected_service() {
    let mut state = page(true, None);
    let detail = state.book.detail.clone().unwrap();
    assert!(
        state
            .book_more_actions(&detail)
            .contains(&MoreAction::SendProgress)
    );
    state.sync.services = vec![goodreads(false)];
    assert!(
        !state
            .book_more_actions(&detail)
            .contains(&MoreAction::SendProgress)
    );
    assert!(state.book_progress_items(&detail).is_empty());
}

#[test]
fn the_line_gives_the_progress_and_the_last_progress_sent() {
    let state = page(true, None);
    let detail = state.book.detail.clone().unwrap();
    let items = state.book_progress_items(&detail);
    assert_eq!(
        items,
        [SendProgressItem {
            service: "goodreads".into(),
            label: "Send progress to Goodreads".into(),
            line: "43% · never sent".into(),
            enabled: true,
        }]
    );
    let sent = ServiceProgressSent {
        percent: 30,
        at: Timestamp::now(),
    };
    let state = page(true, Some(sent));
    let items = state.book_progress_items(&detail_of(&state));
    let date = day_and_month(sent.at, Timestamp::now());
    assert_eq!(items[0].line, format!("43% · last sent 30% on {date}"));
}

fn detail_of(state: &ViewState) -> BookDetail {
    state.book.detail.clone().unwrap()
}

#[test]
fn a_book_off_currently_reading_on_the_service_cannot_send() {
    let mut state = page(false, None);
    let items = state.book_progress_items(&detail_of(&state));
    assert!(!items[0].enabled);
    assert_eq!(items[0].line, "Sync the status with Goodreads first");
    assert!(!state.ask_send_progress("goodreads"));
    assert!(state.send_progress_alert().is_none());
}

#[test]
fn the_alert_asks_first_and_cancel_sends_nothing() {
    let mut state = page(true, None);
    assert!(state.ask_send_progress("goodreads"));
    let (title, text, button) = state.send_progress_alert().unwrap();
    assert_eq!(title, "Send progress to Goodreads?");
    assert_eq!(
        text,
        "Readwyn sends 43% for “Middlemarch”. Goodreads posts it in your feed."
    );
    assert_eq!(button, "Send 43%");
    assert!(state.shows_sheet_over_screen());
    state.cancel_send_progress();
    assert!(state.send_progress_request().is_none());
}

#[test]
fn the_alert_closes_with_a_switch_of_the_library_or_a_change_of_the_place() {
    let other = LibraryId("b".into());
    let leaves: [&dyn Fn(&mut ViewState); 3] = [
        &|state| {
            state.choose_library(other.clone());
        },
        &|state| {
            state.set_libraries(vec![LibraryInfo {
                id: other.clone(),
                name: "Work".into(),
                data_folder: "/libraries/work".into(),
            }])
        },
        &|state| state.go(Screen::Library),
    ];
    let still_open = leaves.map(|leave| {
        let mut state = page(true, None);
        assert!(state.ask_send_progress("goodreads"));
        leave(&mut state);
        state.send_progress_alert().is_some()
    });
    assert_eq!(still_open, [false; 3]);
}

#[test]
fn the_alert_names_the_last_progress_sent() {
    let sent = ServiceProgressSent {
        percent: 30,
        at: Timestamp(27 * DAY),
    };
    let mut state = page(true, Some(sent));
    assert!(state.ask_send_progress("goodreads"));
    let (_, text, _) = state.send_progress_alert().unwrap();
    let date = day_and_month(sent.at, Timestamp::now());
    assert_eq!(
        text,
        format!(
            "Readwyn sends 43% for “Middlemarch”. The last progress sent was 30% on {date}. \
             Goodreads posts it in your feed."
        )
    );
}

#[test]
fn the_send_closes_the_alert_and_keeps_the_last_progress_sent() {
    let mut state = page(true, None);
    assert!(state.ask_send_progress("goodreads"));
    let request = state.send_progress_request().unwrap();
    assert_eq!(request.service, "goodreads");
    assert_eq!(request.target.book, BookId(1));
    assert!(state.book.send_progress.is_none());
    let sent = ServiceProgressSent {
        percent: 43,
        at: Timestamp(30 * DAY),
    };
    state.apply_progress_sent(&request, sent);
    assert_eq!(
        state.notices.message.as_deref(),
        Some("Sent 43% to Goodreads.")
    );
    assert_eq!(detail_of(&state).service_progress[0].last_sent, Some(sent));
}
