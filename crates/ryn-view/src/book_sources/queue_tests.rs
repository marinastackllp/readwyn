use ryn_api::{
    BookQueueFault, BookQueueState, BookQueueStop, LibraryId, QueuedBook, QueuedBookState,
};

use super::super::fixtures::*;
use super::*;
use crate::library::card::{CardSection, card_sections};

fn notice(queue: BookQueue) -> Notice {
    let mut state = page();
    look(&mut state, queue);
    state.source_notice(now()).expect("a notice")
}

fn actions(notice: &Notice) -> Vec<NoticeAction> {
    notice.buttons.iter().map(|button| button.action).collect()
}

fn stopped(stop: BookQueueStop) -> BookQueue {
    queue(BookQueueState::Stopped(stop))
}

#[test]
fn a_running_queue_names_its_place_its_book_and_its_time() {
    let notice = notice(queue(BookQueueState::Running));
    assert_eq!(notice.title, "Downloading 4 of 12 books");
    assert_eq!(notice.now.as_deref(), Some("· now: The Clocks of Lindau"));
    assert_eq!(notice.line, "7.4 of 22.8 MB · about 1 min left");
    assert_eq!(notice.share.map(|share| (share * 100.0) as u32), Some(32));
    assert_eq!(actions(&notice), [NoticeAction::Stop]);
    assert_eq!(
        notice.buttons[0].spoken.as_deref(),
        Some("Stop the download")
    );
    assert_eq!(notice.spoken, "Downloading 4 of 12 books");
}

#[test]
fn a_queue_of_one_book_names_the_book() {
    let running = notice(one_book(BookQueueState::Running, PART));
    assert_eq!(running.title, "Downloading The Clocks of Lindau");
    assert_eq!(running.now, None);
    assert_eq!(running.line, "1.0 of 1.8 MB · about 1 min left");
    let stopped = notice(one_book(
        BookQueueState::Stopped(BookQueueStop::DiskFull),
        PART,
    ));
    assert_eq!(
        stopped.line,
        "Make space on the disk. The Clocks of Lindau is not in Home library yet."
    );
    let failed = notice(ended(0, &[BookQueueFault::DamagedFile]));
    assert_eq!(failed.title, "The Grammar of Rivers did not download");
    assert_eq!(failed.line, "The file arrived damaged.");
}

#[test]
fn a_queue_for_another_library_names_the_library() {
    let mut state = page();
    state.select_library(work());
    look(&mut state, queue(BookQueueState::Running));
    let notice = state.source_notice(now()).expect("a notice");
    assert_eq!(notice.title, "Downloading 4 of 12 books to Home library");
}

#[test]
fn a_failed_book_stands_before_the_bytes_while_the_queue_runs() {
    let mut queue = queue(BookQueueState::Running);
    queue.libraries[0].added = 2;
    queue.books.push(queued(
        RIVERS,
        "The Grammar of Rivers",
        QueuedBookState::Failed(BookQueueFault::DamagedFile),
    ));
    let notice = notice(queue);
    assert_eq!(notice.title, "Downloading 4 of 12 books");
    assert_eq!(
        notice.line,
        "1 not downloaded · 7.4 of 22.8 MB · about 1 min left"
    );
}

#[test]
fn the_time_left_is_in_minutes_and_from_one_hour_in_hours() {
    let words = |seconds| (Left::after_a_line(seconds), Left::alone(seconds));
    let pair = |a: &str, b: &str| (a.to_owned(), b.to_owned());
    assert_eq!(words(1), pair("about 1 min left", "About 1 min left"));
    assert_eq!(words(61), pair("about 2 min left", "About 2 min left"));
    assert_eq!(
        words(59 * 60),
        pair("about 59 min left", "About 59 min left")
    );
    assert_eq!(words(60 * 60), pair("about 1 h left", "About 1 h left"));
    assert_eq!(words(100 * 60), pair("about 2 h left", "About 2 h left"));
    assert_eq!(with_time_left("x".to_owned(), None), "x");
}

#[test]
fn a_stop_gives_its_reason_the_step_and_what_arrived() {
    use BookQueueStop::*;
    let arrived = "3 of 12 books are in Home library.";
    let cases = [
        (
            User,
            "The download stopped",
            "3 of 12 books are in Home library. 9 books wait.",
        ),
        (
            DiskFull,
            "The download stopped: the disk is full.",
            "Make space on the disk. 3 of 12 books are in Home library.",
        ),
        (
            NoNetwork,
            "The download stopped: the connection was lost.",
            arrived,
        ),
        (
            LibraryOutOfReach,
            "The download stopped: can’t reach Sid’s iMac.",
            arrived,
        ),
        (
            LibraryDiskFull,
            "The download stopped: Sid’s iMac is almost out of space.",
            "Make space there. 3 of 12 books are in Home library.",
        ),
        (
            NotAllowed,
            "The download stopped: you need Admin access to Sid’s iMac to add books.",
            arrived,
        ),
        (
            LibraryGone,
            "The download stopped: Home library does not exist any more.",
            "9 books did not download.",
        ),
    ];
    for (stop, title, line) in cases {
        let notice = notice(far(stopped(stop)));
        assert_eq!((notice.title.as_str(), notice.line.as_str()), (title, line));
        let buttons = actions(&notice);
        if stop == LibraryGone {
            assert_eq!(buttons, [NoticeAction::CancelDownload]);
        } else {
            assert_eq!(
                buttons,
                [NoticeAction::Continue, NoticeAction::CancelDownload]
            );
        }
    }
    assert_eq!(
        notice(stopped(User)).spoken,
        "The download stopped. 3 of 12 books are in Home library. 9 books wait."
    );
    assert_eq!(notice(stopped(User)).kind, NoticeKind::Stopped);
    assert_eq!(notice(stopped(NoNetwork)).kind, NoticeKind::Unreachable);
}

#[test]
fn a_library_on_this_computer_has_its_own_reasons() {
    assert_eq!(
        notice(stopped(BookQueueStop::LibraryOutOfReach)).title,
        "The download stopped: can’t open Home library."
    );
    assert_eq!(
        notice(stopped(BookQueueStop::LibraryDiskFull)).title,
        "The download stopped: the disk is full."
    );
    let error = notice(stopped(BookQueueStop::DiskError));
    assert_eq!(
        error.title,
        "The download stopped: Readwyn can’t write to the disk."
    );
    assert_eq!(error.line, "3 of 12 books are in Home library.");
}

#[test]
fn books_for_two_libraries_name_no_library() {
    let mut two = stopped(BookQueueStop::NoNetwork);
    two.libraries[0].added = 2;
    two.libraries.push(BookQueueLibrary {
        id: work(),
        name: "Work library".to_owned(),
        computer: None,
        added: 1,
    });
    assert_eq!(notice(two).line, "3 of 12 books downloaded.");
    let mut end = ended(11, &[BookQueueFault::DamagedFile]);
    end.libraries[0].added = 10;
    end.libraries.push(BookQueueLibrary {
        id: work(),
        added: 1,
        ..library(1)
    });
    assert_eq!(
        notice(end).line,
        "The Grammar of Rivers: the file arrived damaged. The other 11 books downloaded."
    );
}

#[test]
fn failed_books_give_the_reason_of_the_first_one() {
    use BookQueueFault::*;
    let one = notice(ended(11, &[DamagedFile]));
    assert_eq!(one.title, "1 of 12 books did not download");
    assert_eq!(
        one.line,
        "The Grammar of Rivers: the file arrived damaged. The other 11 books are in Home library."
    );
    assert!(one.dismiss);
    assert_eq!(
        one.buttons[0].spoken.as_deref(),
        Some("Try again to download The Grammar of Rivers")
    );
    let three = notice(ended(9, &[NotOnServer, DamagedFile, DamagedFile]));
    assert_eq!(three.title, "3 of 12 books did not download");
    assert_eq!(
        three.line,
        "The Grammar of Rivers: the server does not have the file. The other 9 books are in Home library."
    );
    assert_eq!(
        three.buttons[0].spoken.as_deref(),
        Some("Try again to download 3 books")
    );
    let all = notice(ended(0, &[LibraryRefused; 12]));
    assert_eq!(all.title, "None of the 12 books downloaded");
    assert_eq!(
        all.line,
        "The Grammar of Rivers: Home library did not accept the file."
    );
}

#[test]
fn the_queue_goes_before_the_list() {
    let mut state = page();
    let seq = state.book_sources.list_request();
    let kept = list(
        ryn_api::BookListState::Kept(ryn_api::BookListFault::NoConnection),
        entries(),
    );
    state.apply_book_list(seq, Ok(kept));
    let notice = state.source_notice(now()).expect("the list");
    assert_eq!(notice.kind, NoticeKind::Offline);
    assert!(!notice.of_queue());
    look(&mut state, stopped(BookQueueStop::DiskFull));
    let notice = state.source_notice(now()).expect("the queue");
    assert_eq!(notice.kind, NoticeKind::Fault);
}

fn card(state: &mut ViewState, queue: BookQueue) -> QueueCard {
    look(state, queue);
    state.queue_card().expect("a section")
}

fn card_actions(card: &QueueCard) -> Vec<NoticeAction> {
    card.buttons.iter().map(|button| button.action).collect()
}

#[test]
fn the_sidebar_has_the_downloads_on_each_page_without_the_notice() {
    let mut state = page();
    look(&mut state, queue(BookQueueState::Running));
    assert_eq!(state.queue_card(), None);
    assert!(state.show_source_book(CLOCKS));
    let on_book = state.queue_card().expect("the page of a book");
    assert_eq!(on_book.title, "Downloading books");
    elsewhere(&mut state);
    let card = state.queue_card().expect("the library");
    assert_eq!(card.line, "4 of 12 · about 1 min left");
    assert_eq!(card.opens.as_deref(), Some("Opens Readwyn Classics."));
    assert_eq!(card_actions(&card), []);
    let sections = card_sections(&state);
    assert_eq!(sections, [CardSection::Downloads(card)]);
}

#[test]
fn the_sidebar_has_one_book_and_the_reasons_of_a_stop() {
    let mut state = page();
    elsewhere(&mut state);
    let one = card(&mut state, one_book(BookQueueState::Running, PART));
    assert_eq!(
        (one.title.as_str(), one.line.as_str()),
        ("Downloading a book", "About 1 min left")
    );
    use BookQueueStop::*;
    let cases = [
        (User, "9 books wait."),
        (DiskFull, "The disk is full. 9 books wait."),
        (LibraryOutOfReach, "Can’t reach Sid’s iMac. 9 books wait."),
        (NoNetwork, "The connection was lost. 9 books wait."),
        (
            LibraryDiskFull,
            "Sid’s iMac is almost out of space. 9 books wait.",
        ),
    ];
    for (stop, line) in cases {
        let card = card(&mut state, far(stopped(stop)));
        assert_eq!(card.title, "The download stopped");
        assert_eq!(card.line, line);
        assert_eq!(
            card_actions(&card),
            [NoticeAction::Show, NoticeAction::Continue]
        );
    }
    let gone = card(&mut state, stopped(LibraryGone));
    assert_eq!(
        gone.line,
        "Home library does not exist any more. 9 books did not download."
    );
    assert_eq!(card_actions(&gone), [NoticeAction::CancelDownload]);
}

#[test]
fn the_sidebar_shows_no_page_for_another_library_or_without_admin_access() {
    let mut state = page();
    state.select_library(work());
    elsewhere(&mut state);
    let runs = card(&mut state, queue(BookQueueState::Running));
    assert_eq!(runs.line, "4 of 12 to Home library · about 1 min left");
    assert_eq!(runs.opens, None);
    assert_eq!(card_actions(&runs), [NoticeAction::Stop]);
    let stop = card(&mut state, stopped(BookQueueStop::DiskFull));
    assert_eq!(
        stop.line,
        "The disk is full. 9 books wait for Home library."
    );
    assert_eq!(
        card_actions(&stop),
        [NoticeAction::Continue, NoticeAction::CancelDownload]
    );

    let mut guest = page();
    guest.apply_new_connection(reads_only());
    let far = card(&mut guest, far(stopped(BookQueueStop::NotAllowed)));
    assert_eq!(
        far.line,
        "You need Admin access to Sid’s iMac to add books. 9 books wait."
    );
    assert_eq!(
        card_actions(&far),
        [NoticeAction::Continue, NoticeAction::CancelDownload]
    );
}

#[test]
fn a_dismissed_book_keeps_its_mark_until_the_user_leaves() {
    let mut state = page();
    let mut end = ended(1, &[BookQueueFault::DamagedFile]);
    end.books.push(QueuedBook {
        library: LibraryId("work".to_owned()),
        ..queued(
            HARBOUR,
            "The Harbour at Wexley",
            QueuedBookState::Failed(BookQueueFault::DamagedFile),
        )
    });
    look(&mut state, end);
    let request = state.dismiss_queue();
    assert_eq!(request, QueueRequest::Control(BookQueueControl::DismissAll));
    look(&mut state, BookQueue::default());
    let failed = super::super::EntryState::Failed(BookQueueFault::DamagedFile);
    assert_eq!(state.entry_state(RIVERS), failed);
    assert_eq!(state.entry_state(HARBOUR), Default::default());
    assert_eq!(state.source_notice(now()), None);

    let mut starts_again = state.clone();
    let again = starts_again.entry_request(RIVERS, super::super::EntryAction::TryAgain);
    assert!(matches!(again, Some(QueueRequest::Start { .. })));
    let mut runs = one_book(BookQueueState::Running, QueuedBookState::Waiting);
    runs.books[0].entry = RIVERS.to_owned();
    look(&mut starts_again, runs);
    look(&mut starts_again, BookQueue::default());
    assert_eq!(starts_again.entry_state(RIVERS), Default::default());

    elsewhere(&mut state);
    state.open_book_source();
    assert_eq!(state.entry_state(RIVERS), Default::default());
}
