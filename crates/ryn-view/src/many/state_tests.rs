use super::*;
use ryn_api::{Format, Shared, Timestamp};

fn row(id: u64) -> BookRow {
    BookRow {
        id: BookId(id),
        title: format!("Book {id}"),
        authors: vec![],
        series: None,
        status: None,
        shelves: vec![],
        rating: None,
        percent_read: None,
        last_read: None,
        date_added: Timestamp(0),
        languages: vec![],
        formats: vec![Format::Epub],
        readable: true,
        cover_path: None,
        thumb_path: None,
        highlights: 0,
        notes: 0,
        reviewed: false,
        series_group: None,
    }
}

fn state_with_books() -> ViewState {
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("home".into()));
    state.library.rows = vec![row(1), row(2), row(3)];
    state
}

fn shared() -> BooksDetails {
    BooksDetails {
        books: 2,
        authors: Shared::Mixed,
        series: Shared::Mixed,
        publisher: Shared::Mixed,
        pubdate: Shared::Mixed,
        language: Shared::Mixed,
        genres: Shared::Mixed,
        tags: Shared::Mixed,
        section: Shared::Mixed,
    }
}

#[test]
fn the_edit_of_many_books_needs_two_selected_books_on_the_library_screen() {
    let mut state = state_with_books();
    state.selection.toggle(BookId(1));
    assert!(state.open_edit_many_request().is_none());
    state.selection.toggle(BookId(2));
    let (target, _) = state.open_edit_many_request().unwrap();
    assert_eq!(target.library, LibraryId("home".into()));
    assert_eq!(target.books, vec![BookId(1), BookId(2)]);
    state.screen = Screen::Book;
    assert!(state.open_edit_many_request().is_none());
}

#[test]
fn the_sheet_of_many_books_opens_only_while_the_user_still_selects_them() {
    type Step = fn(&mut ViewState);
    let steps: [(&str, Step, bool); 6] = [
        ("nothing", |_| {}, true),
        (
            "a refresh without a book",
            |s| {
                let mut rows = s.library.rows.clone();
                rows.retain(|row| row.id != BookId(1));
                s.set_rows(rows, Default::default());
            },
            true,
        ),
        (
            "a book out of the selection",
            |s| s.selection.toggle(BookId(1)),
            false,
        ),
        (
            "one more book in the selection",
            |s| s.selection.toggle(BookId(3)),
            false,
        ),
        ("a cleared selection", |s| s.selection.clear(), false),
        (
            "a removal",
            |s| {
                s.pend_removal(LibraryId("home".into()), vec![BookId(1), BookId(2)]);
            },
            false,
        ),
    ];
    for (what, step, opens) in steps {
        let mut state = state_with_books();
        state.selection.toggle(BookId(1));
        state.selection.toggle(BookId(2));
        let (_, draft) = state.open_edit_many_request().unwrap();
        step(&mut state);
        let form = state.apply_open_edit_many(draft, shared());
        assert_eq!(form.is_some(), opens, "{what}");
    }
}

#[test]
fn a_plain_click_ends_the_selection_and_opens_only_a_book_that_is_here() {
    let mut state = state_with_books();
    state.selection.toggle(BookId(1));
    assert_eq!(state.plain_click_book(BookId(2)), BookOpen::Open);
    assert!(state.selection.is_empty());

    state.server.connection.state = ryn_api::LinkState::Unreachable;
    state.library.offline.insert(BookId(3));
    state.selection.toggle(BookId(1));
    assert_eq!(state.plain_click_book(BookId(2)), BookOpen::Away);
    assert!(state.selection.is_empty());
    assert_eq!(state.plain_click_book(BookId(3)), BookOpen::Open);
    assert_eq!(state.book_open(BookId(2)), BookOpen::Away);
}

#[test]
fn the_draft_names_each_author_once_and_makes_the_form() {
    let mut state = state_with_books();
    state.library.rows[0].authors = vec!["Ann".into(), "Bo".into()];
    state.library.rows[1].authors = vec!["Bo".into()];
    state.selection.toggle(BookId(1));
    state.selection.toggle(BookId(2));
    let (_, draft) = state.open_edit_many_request().unwrap();
    assert_eq!(draft.authors, ["Ann", "Bo"]);
    assert_eq!(draft.on_device, 0);
    assert_eq!(draft.device, None);
    let form = draft.apply_open_edit_many(shared());
    assert_eq!(form.heading, "2 books · Ann and Bo");
    assert_eq!(form.books, vec![BookId(1), BookId(2)]);
    assert_eq!(form.titles, ["Book 1", "Book 2"]);
}

#[test]
fn a_book_that_the_list_hides_is_not_part_of_the_selection() {
    let mut state = state_with_books();
    state.selection.toggle(BookId(1));
    state.selection.toggle(BookId(2));
    state.library.extras.only_offline = true;
    state.library.offline.insert(BookId(2));
    assert_eq!(state.selected_books(), vec![BookId(2)]);
    assert_eq!(state.shown_order(), vec![BookId(2)]);
}

#[test]
fn the_remove_request_takes_the_selection_only_with_a_library() {
    let mut state = state_with_books();
    state.selection.toggle(BookId(1));
    state.selection.toggle(BookId(3));
    state.library.current = None;
    assert!(state.remove_selection_request().is_none());
    assert_eq!(state.selection.len(), 2);
    state.library.current = Some(LibraryId("home".into()));
    let target = state.remove_selection_request().unwrap();
    assert_eq!(target.books, vec![BookId(1), BookId(3)]);
    assert!(state.selection.is_empty());
}

#[test]
fn the_shelf_menu_counts_the_selected_books_on_each_shelf() {
    let mut state = state_with_books();
    state.library.rows[0].shelves = vec!["a".into()];
    state.library.rows[1].shelves = vec!["a".into(), "b".into()];
    state.selection.toggle(BookId(1));
    state.selection.toggle(BookId(2));
    assert_eq!(
        state.selection_shelves(),
        [
            SelectionShelf {
                name: "a".into(),
                on: 2
            },
            SelectionShelf {
                name: "b".into(),
                on: 1
            },
        ]
    );
}

#[test]
fn the_first_shelf_of_the_menu_says_what_comes_after_the_shelves() {
    let some = SelectionShelf {
        name: "Book club".into(),
        on: 2,
    };
    assert_eq!(
        some.first_spoken(21),
        "2 of the 21 books. After the shelves: New shelf, a field for the name of a new shelf, \
         and then Add. Down after the last shelf goes to the field."
    );
    for on in [0, 21] {
        let shelf = SelectionShelf {
            name: "Book club".into(),
            on,
        };
        assert_eq!(
            shelf.first_spoken(21),
            "After the shelves: New shelf, a field for the name of a new shelf, and then Add. \
             Down after the last shelf goes to the field."
        );
    }
}

#[test]
fn the_heading_of_the_edit_names_no_author_of_books_without_one() {
    let mut state = state_with_books();
    for row in &mut state.library.rows[..2] {
        row.authors = vec!["Unknown".into()];
    }
    state.library.rows[2].authors = vec!["Jane Austen".into()];
    let heading = |state: &ViewState| {
        let (_, draft) = state.open_edit_many_request().unwrap();
        draft.apply_open_edit_many(shared()).heading
    };
    state.selection.toggle(BookId(1));
    state.selection.toggle(BookId(2));
    assert_eq!(heading(&state), "2 books");
    state.selection.toggle(BookId(3));
    assert_eq!(heading(&state), "3 books · Jane Austen");
}

#[test]
fn the_remove_alert_names_the_selected_books() {
    let mut state = state_with_books();
    state.selection.toggle(BookId(1));
    state.selection.toggle(BookId(2));
    let (title, text, button) = state.remove_selection_alert();
    assert_eq!(title, "Remove 2 books from the library?");
    assert_eq!(
        text,
        "“Book 1” and “Book 2” go, with their files. The toast after the removal offers Undo for a few seconds. Then you can’t bring them back. Their data leaves the disk when you free the space of the library."
    );
    assert_eq!(button, "Remove 2 books");
}

#[test]
fn the_remove_alert_names_the_reviews_of_the_selected_books() {
    let mut state = state_with_books();
    let goes = |state: &ViewState| {
        let (_, text, _) = state.remove_selection_alert();
        text.split(" The toast").next().unwrap().to_owned()
    };
    state.library.rows[2].reviewed = true;
    state.selection.toggle(BookId(1));
    state.selection.toggle(BookId(2));
    assert_eq!(goes(&state), "“Book 1” and “Book 2” go, with their files.");
    state.library.rows[0].reviewed = true;
    assert_eq!(
        goes(&state),
        "“Book 1” and “Book 2” go, with their files and your review."
    );
    state.library.rows[1].reviewed = true;
    state.library.rows[1].highlights = 9;
    assert_eq!(
        goes(&state),
        "“Book 1” and “Book 2” go, with their files, 9 highlights and your reviews."
    );
}

#[test]
fn a_saved_edit_says_how_many_books_changed() {
    let mut state = ViewState::default();
    state.apply_save_many(BooksEditReport {
        books_changed: 0,
        ..BooksEditReport::default()
    });
    assert_eq!(state.notices.message.as_deref(), Some("Nothing changed."));
    state.apply_save_many(BooksEditReport {
        books_changed: 1,
        ..BooksEditReport::default()
    });
    assert_eq!(state.notices.message.as_deref(), Some("Saved 1 book."));
    assert!(!state.notices.is_error);
}

#[test]
fn the_selection_bar_shows_on_the_library_with_two_selected_books_in_the_list() {
    let mut state = state_with_books();
    state.selection.toggle(BookId(1));
    assert_eq!(state.selection_bar_count(), None);
    state.selection.toggle(BookId(2));
    assert_eq!(state.selection_bar_count(), Some(2));
    state.screen = Screen::Book;
    assert_eq!(state.selection_bar_count(), None);
    state.screen = Screen::Library;
    state.library.extras.only_offline = true;
    state.library.offline.insert(BookId(2));
    assert_eq!(state.selection_bar_count(), None);
}

#[test]
fn only_an_admin_removes_two_or_more_selected_books() {
    let mut state = state_with_books();
    state.selection.toggle(BookId(1));
    assert!(!state.can_remove_selection());
    state.selection.toggle(BookId(2));
    assert!(state.can_remove_selection());
    state.server.connection.target = ryn_api::Target::AnotherMac {
        address: "192.168.1.20:7313".into(),
    };
    state.server.connection.state = ryn_api::LinkState::Connected;
    state.server.connection.level = Some(ryn_api::Level::Guest);
    assert!(!state.can_remove_selection());
}

#[test]
fn a_status_of_the_menu_has_the_check_if_every_selected_book_has_it() {
    let mut state = state_with_books();
    state.library.rows[0].status = Some(ReadingStatus::Read);
    state.library.rows[1].status = Some(ReadingStatus::Read);
    state.selection.toggle(BookId(1));
    state.selection.toggle(BookId(2));
    let choices = state.selection_status_choices();
    let statuses: Vec<Option<ReadingStatus>> = choices.iter().map(|c| c.status).collect();
    assert_eq!(
        statuses,
        [
            Some(ReadingStatus::ToRead),
            Some(ReadingStatus::NextUp),
            Some(ReadingStatus::CurrentlyReading),
            Some(ReadingStatus::Read),
            Some(ReadingStatus::DidNotFinish),
            None,
        ]
    );
    let chosen: Vec<bool> = choices.iter().map(|c| c.chosen).collect();
    assert_eq!(chosen, [false, false, false, true, false, false]);
    state.library.rows[1].status = None;
    assert!(state.selection_status_choices().iter().all(|c| !c.chosen));
}

#[test]
fn reading_says_that_books_at_100_start_a_new_read_at_zero() {
    let mut state = state_with_books();
    state.selection.toggle(BookId(1));
    state.selection.toggle(BookId(2));
    let line = |state: &ViewState| state.selection_status_choices()[2].sub;
    assert_eq!(line(&state), None);
    state.library.rows[1].status = Some(ReadingStatus::Read);
    state.library.rows[1].percent_read = Some(100.0);
    assert_eq!(line(&state), Some("Books at 100% start a new read at 0%"));
    assert_eq!(state.selection_status_choices()[3].sub, None);
}

#[test]
fn a_shelf_of_the_menu_is_on_off_or_mixed_and_a_click_sets_all_or_none() {
    let shelf = |on| SelectionShelf {
        name: "a".into(),
        on,
    };
    assert_eq!(shelf(0).check(3), ShelfCheck::Off);
    assert_eq!(shelf(3).check(3), ShelfCheck::On);
    assert_eq!(shelf(2).check(3), ShelfCheck::Mixed);
    assert_eq!(shelf(0).share_line(3), None);
    assert_eq!(shelf(3).share_line(3), None);
    assert_eq!(shelf(2).share_line(3).as_deref(), Some("2 of the 3 books"));
    assert!(shelf(0).click_sets(3));
    assert!(shelf(2).click_sets(3));
    assert!(!shelf(3).click_sets(3));
}

#[test]
fn the_selection_left_the_list_when_its_books_no_longer_show() {
    let mut state = state_with_books();
    state.selection.toggle(BookId(1));
    state.selection.toggle(BookId(2));
    assert!(!state.selection_left_the_list(2));
    state.set_rows(vec![row(3)], ryn_api::Facets::default());
    assert!(state.selection.is_empty());
    assert!(state.selection_left_the_list(2));
    state.screen = Screen::Book;
    assert!(!state.selection_left_the_list(2));
}

#[test]
fn the_selection_left_the_list_when_one_book_stays() {
    let mut state = state_with_books();
    state.selection.toggle(BookId(1));
    state.selection.toggle(BookId(2));
    state.set_rows(vec![row(1), row(3)], ryn_api::Facets::default());
    assert!(state.selection_left_the_list(2));
}

#[test]
fn no_selection_left_the_list_without_a_bar_before() {
    let mut state = state_with_books();
    state.set_rows(vec![row(3)], ryn_api::Facets::default());
    assert!(!state.selection_left_the_list(1));
    assert!(!state.selection_left_the_list(0));
}

#[test]
fn the_footer_names_the_device_only_for_a_change_that_a_send_carries() {
    use crate::many::ManyField;
    let sheet = |kind: ryn_api::DeviceKind, formats: [Format; 2]| {
        let mut state = state_with_books();
        for (row, format) in state.library.rows.iter_mut().zip(formats) {
            row.formats = vec![format];
        }
        state.sync.set_devices(vec![ryn_api::DeviceInfo {
            name: "E-reader".into(),
            model: Some(format!("{} Model", kind.maker())),
            kind,
            ..Default::default()
        }]);
        state.sync.device_contents = Some(ryn_api::DeviceContents {
            in_library: vec![BookId(1), BookId(2)],
            ..Default::default()
        });
        state.selection.toggle(BookId(1));
        state.selection.toggle(BookId(2));
        let (_, draft) = state.open_edit_many_request().unwrap();
        draft.apply_open_edit_many(shared())
    };
    let books = [Format::Epub, Format::Epub];

    let mut form = sheet(ryn_api::DeviceKind::Kobo, books);
    form.set_mode(ManyField::Tags, crate::many::Mode::Add);
    form.tags.names.push("To sort".into());
    form.published = "1871".into();
    assert_eq!(form.changes(), 2);
    assert_eq!(form.summary_parts().1, None);
    form.series = "Classics".into();
    assert_eq!(
        form.summary_parts().1.as_deref(),
        Some(
            "2 of these books are on your Kobo. They keep the old details until you send them again."
        )
    );

    let mut form = sheet(ryn_api::DeviceKind::Kindle, books);
    form.series = "Classics".into();
    assert_eq!(form.summary_parts().1, None);
    form.authors.names.push("George Eliot".into());
    assert!(form.summary_parts().1.is_some());

    let mut form = sheet(ryn_api::DeviceKind::Kobo, [Format::Cbz, Format::Cbz]);
    form.series = "Classics".into();
    assert_eq!(form.summary_parts().1, None);
}
