//! The "More actions" menu of a book (`BookMenu.dc.html`, `BookMenuShelf.dc.html`,
//! `BookMenuRating.dc.html`), a finished book set back to Reading
//! (`BookStatusReread.dc.html`, `BookReread.dc.html`), and the menu that the Menu key opens
//! over the library.

use super::tests::middlemarch;
use super::*;
use crate::state::{Screen, ViewState};

fn at(text: &str) -> Timestamp {
    Timestamp::parse_rfc3339(&format!("{text}T12:00:00Z")).unwrap()
}

/// Middlemarch, finished on 12\u{a0}Oct\u{a0}2026 after a first read in 2019.
fn finished() -> BookDetail {
    let mut detail = middlemarch();
    detail.row.status = Some(ReadingStatus::Read);
    detail.row.percent_read = Some(100.0);
    detail.reads = vec![
        ReadRecord {
            number: 1,
            started: Some(at("2019-03-12")),
            finished: Some(at("2019-05-30")),
            outcome: ReadOutcome::Finished,
            rating: Some(16),
        },
        ReadRecord {
            number: 2,
            started: Some(at("2026-10-02")),
            finished: Some(at("2026-10-12")),
            outcome: ReadOutcome::Finished,
            rating: Some(16),
        },
    ];
    detail
}

/// `BookMenu.dc.html`: Read privately and Listen, then the reading data of the user with
/// "Share review…" for a book with a review, then the details, then the device with
/// "Remove from device" for a book on the device.
#[test]
fn the_menu_of_a_book_has_its_reading_data_and_the_copy_on_the_device() {
    use MoreAction::*;
    let facts = MoreFacts {
        admin: true,
        device: true,
        can_save: true,
        on_device: true,
        ..MoreFacts::default()
    };
    assert_eq!(
        more_actions(&middlemarch(), facts),
        vec![
            ReadPrivately,
            Listen,
            Rule,
            Status,
            Shelves,
            Rating,
            SetProgress,
            Highlights,
            ShareReview,
            Rule,
            EditDetails,
            FetchMetadata,
            CountWords,
            Split,
            MergeWithOthers,
            CreateAudiobook,
            Rule,
            SendToDevice,
            RemoveFromDevice,
            ShowInFinder,
            OpenFile,
            Rule,
            Remove,
        ]
    );
    // Without a copy on the device, "Remove from device" does not show.
    let elsewhere = MoreFacts {
        on_device: false,
        ..facts
    };
    assert!(!more_actions(&middlemarch(), elsewhere).contains(&RemoveFromDevice));
    // Without review text, "Share review…" does not show.
    let mut unreviewed = middlemarch();
    unreviewed.review = Some("  ".into());
    assert!(!more_actions(&unreviewed, facts).contains(&ShareReview));
}

/// A comic has no Listen and no Highlights; the status, the shelves, the rating, and the
/// progress stay.
#[test]
fn a_comic_has_no_listen_and_no_highlights_in_its_menu() {
    let mut comic = middlemarch();
    comic.row.formats = vec![Format::Cbz];
    comic.comic = Some(ryn_api::ComicFacts {
        pages: 24,
        page: 12,
        direction: ryn_api::ReadingDirection::LeftToRight,
    });
    let facts = MoreFacts {
        can_save: true,
        ..MoreFacts::default()
    };
    let actions = more_actions(&comic, facts);
    assert!(!actions.contains(&MoreAction::Listen), "{actions:?}");
    assert!(!actions.contains(&MoreAction::Highlights), "{actions:?}");
    assert!(actions.contains(&MoreAction::Status), "{actions:?}");
    assert!(actions.contains(&MoreAction::SetProgress), "{actions:?}");
}

#[test]
fn the_items_of_the_menu_say_the_rating_the_progress_and_the_highlights() {
    assert_eq!(rating_item(Some(16)), "Your rating: 4 of 5");
    assert_eq!(rating_item(Some(14)), "Your rating: 3½ of 5");
    assert_eq!(rating_item(Some(15)), "Your rating: 3¾ of 5");
    assert_eq!(rating_item(Some(1)), "Your rating: ¼ of 5");
    assert_eq!(rating_item(None), "Your rating: Not rated");
    assert_eq!(rating_item(Some(0)), "Your rating: Not rated");
    assert_eq!(
        progress_item_line(Some(22.3)),
        "22% read · on the Details tab"
    );
    let mut detail = middlemarch();
    assert_eq!(
        highlights_item_line(&detail),
        "14 highlights · on the Highlights tab"
    );
    detail.row.highlights = 1;
    assert_eq!(
        highlights_item_line(&detail),
        "1 highlight · on the Highlights tab"
    );
    detail.row.highlights = 0;
    assert_eq!(
        highlights_item_line(&detail),
        "None yet · on the Highlights tab"
    );
    assert_eq!(
        remove_from_device_line("Kobo Clara 2E"),
        "Kobo Clara 2E · stays in the library"
    );
}

/// `BookMenuRating.dc.html`: five whole ratings from 5 stars down, the checked one is the
/// rating of the book, and a rating with a part of a star
/// checks none. The submenu opens on the checked
/// rating, else on 5 stars.
#[test]
fn the_rating_submenu_has_five_whole_ratings_and_opens_on_the_rating() {
    let choices = rating_choices(Some(16));
    let labels: Vec<&str> = choices.iter().map(|c| c.label.as_str()).collect();
    assert_eq!(
        labels,
        ["5 stars", "4 stars", "3 stars", "2 stars", "1 star"]
    );
    let chosen: Vec<bool> = choices.iter().map(|c| c.chosen).collect();
    assert_eq!(chosen, [false, true, false, false, false]);
    assert_eq!(choices[0].rating(), 20);
    assert_eq!(choices[4].rating(), 4);
    assert_eq!(rating_first_choice(Some(16)), 1);
    for part in [13, 14, 15] {
        assert!(rating_choices(Some(part)).iter().all(|c| !c.chosen));
        assert_eq!(rating_first_choice(Some(part)), 0);
    }
    assert_eq!(rating_first_choice(None), 0);
}

/// `BookStatusReread.dc.html`: for a finished book, Read says the day of the last finish,
/// and Reading says that it starts a new read and keeps that finish, also as its
/// description for a screen reader.
#[test]
fn the_status_menu_of_a_finished_book_says_that_reading_starts_a_new_read() {
    let today = at("2026-10-17");
    let detail = finished();
    let finish = last_finish(&detail);
    assert_eq!(finish, Some(at("2026-10-12")));
    let choices = status_choices_after(detail.row.status, finish, today);
    assert!(choices[3].chosen);
    assert_eq!(choices[3].sub.as_deref(), Some("Finished 12\u{a0}Oct"));
    assert_eq!(
        choices[2].sub.as_deref(),
        Some("Starts a new read. Your finish on 12\u{a0}Oct stays.")
    );
    assert_eq!(
        status_choice_description(&choices[2], today).as_deref(),
        Some("Starts a new read. Your finish on 12\u{a0}Oct stays.")
    );
    assert_eq!(
        status_choice_description(&choices[3], today).as_deref(),
        Some("For a book that you finished.")
    );
    // A book that is not finished keeps the choices of the status menu.
    let reading = status_choices_after(Some(ReadingStatus::CurrentlyReading), finish, today);
    assert_eq!(
        reading,
        status_choices(Some(ReadingStatus::CurrentlyReading), today)
    );
}

/// `BookReread.dc.html`: the toast of a new read, and the row "Reading now · New read" of
/// the history.
#[test]
fn a_finished_book_set_back_to_reading_says_its_new_read() {
    let detail = finished();
    assert_eq!(
        reread_said(
            &detail,
            Some(ReadingStatus::Read),
            Some(ReadingStatus::CurrentlyReading)
        )
        .as_deref(),
        Some(
            "Started a new read of Middlemarch. Your finish on 12\u{a0}Oct stays in Reading history."
        )
    );
    assert_eq!(
        reread_said(
            &detail,
            Some(ReadingStatus::ToRead),
            Some(ReadingStatus::CurrentlyReading)
        ),
        None
    );
    assert_eq!(
        reread_said(
            &middlemarch(),
            Some(ReadingStatus::Read),
            Some(ReadingStatus::CurrentlyReading)
        ),
        None
    );
    let mut reads = detail.reads.clone();
    reads.push(ReadRecord {
        number: 3,
        started: Some(at("2026-10-17")),
        finished: None,
        outcome: ReadOutcome::InProgress,
        rating: None,
    });
    let lines = history(&reads);
    assert_eq!(lines[0].label, "Reading now");
    assert_eq!(lines[0].note, Some("New read"));
    assert_eq!(lines[0].dates, "Since 17\u{a0}Oct\u{a0}2026");
    assert_eq!(lines[1].note, None);
    // A first read has no note.
    let first = history(&reads[2..]);
    assert_eq!(first[0].note, None);
}

/// A book read to the end has no "left" figure, also after a new read starts.
#[test]
fn a_book_read_to_the_end_has_no_time_left() {
    let mut detail = finished();
    detail.row.status = Some(ReadingStatus::CurrentlyReading);
    let labels: Vec<String> = stats(&detail).into_iter().map(|s| s.label).collect();
    assert!(!labels.iter().any(|l| l == "left"), "{labels:?}");
    assert_eq!(stats(&middlemarch()).len(), 4);
}

/// The Menu key on a book of the library opens its menu in place. The book is the book of
/// the menu, and the screen stays.
#[test]
fn the_menu_of_a_book_in_place_keeps_the_screen() {
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("a".into()));
    let screen = state.screen;
    state.book.detail = Some({
        let mut other = middlemarch();
        other.row.id = BookId(2);
        other
    });
    state.hold_book_menu(BookId(1));
    assert_eq!(state.screen, screen);
    assert_ne!(state.screen, Screen::Book);
    assert_eq!(state.book.selected, Some(BookId(1)));
    assert!(
        state.book.detail.is_none(),
        "the detail of another book went"
    );
    assert!(state.held_menu_detail(BookId(1)).is_none());
    state.book.detail = Some(middlemarch());
    assert!(state.held_menu_detail(BookId(1)).is_some());
}
