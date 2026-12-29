use ryn_api::{ApiError, BookQueue};

use super::super::fixtures::*;
use super::*;

fn answer(state: &mut ViewState, answer: BookListState, books: Vec<BookEntry>) -> ListLoad {
    let seq = state.book_sources.list_request();
    state.apply_book_list(seq, Ok(list(answer, books)))
}

fn empty_page() -> ViewState {
    let mut state = page();
    state.book_sources.list = None;
    state
}

fn said(load: ListLoad) -> Option<String> {
    match load {
        ListLoad::Shown { said, .. } => said,
        ListLoad::Stale => panic!("the answer was stale"),
    }
}

#[test]
fn the_newest_books_stand_first_and_then_the_titles_in_order() {
    let mut books = entries();
    books[3].added = "2027-04-01".to_owned();
    books[0].title = "the zebra".to_owned();
    let list = ShownList::new(books);
    let ids: Vec<&str> = list.entries.iter().map(|book| book.id.as_str()).collect();
    assert_eq!(ids, [RIVERS, HARBOUR, ORCHARDS, CLOCKS]);
    let genres = [("Adventure", 2), ("Mystery", 2), ("Science", 1)];
    assert_eq!(
        list.genres,
        genres.map(|(name, count)| (name.to_owned(), count))
    );
}

#[test]
fn the_line_counts_the_books_their_size_and_those_of_the_library() {
    let mut state = page();
    assert_eq!(
        state.source_count_line().as_deref(),
        Some("4 books · 7.4 MB")
    );
    own(&mut state, &[(1, 5), (3, 6)]);
    assert_eq!(
        state.source_count_line().as_deref(),
        Some("4 books · 7.4 MB · 2 in Home library")
    );
    assert_eq!(
        state.source_opened_spoken().as_deref(),
        Some(
            "Classic books in editions made by Readwyn. The books are free. 4 books · 7.4 MB · 2 in Home library"
        )
    );
    state.book_sources.choose_genre(Some("Mystery".to_owned()));
    assert_eq!(
        state.source_count_line().as_deref(),
        Some("2 of 4 books · 4.2 MB")
    );
    assert_eq!(state.book_sources.genre_label(), "Genre: Mystery");
    assert_eq!(state.book_sources.genre_spoken(), "2 of 4 books");
}

#[test]
fn a_genre_ends_the_selection_of_the_hidden_books() {
    let mut state = page();
    let sources = &mut state.book_sources;
    sources.selection.toggle(CLOCKS.to_owned());
    sources.selection.toggle(HARBOUR.to_owned());
    sources.choose_genre(Some("Mystery".to_owned()));
    assert_eq!(sources.shown_ids(), [HARBOUR, ORCHARDS]);
    assert_eq!(sources.selection.len(), 1);
    assert_eq!(sources.shown_place(ORCHARDS), Some(1));
}

#[test]
fn a_new_list_without_the_genre_shows_all_books() {
    let mut state = page();
    state.book_sources.choose_genre(Some("Science".to_owned()));
    let mut books = entries();
    books.pop();
    answer(&mut state, BookListState::Fresh, books);
    assert_eq!(state.book_sources.genre, None);
    assert_eq!(state.book_sources.shown_count(), 3);
}

#[test]
fn a_kept_list_shows_at_once_and_the_new_one_without_a_word() {
    let mut state = empty_page();
    assert_eq!(state.book_sources.place(), ListPlace::Loading);
    let seq = state.book_sources.list_request();
    assert!(state.apply_kept_book_list(seq, Some(entries())));
    assert_eq!(state.book_sources.place(), ListPlace::Books);
    let load = state.apply_book_list(seq, Ok(list(BookListState::Fresh, entries())));
    assert_eq!(said(load), None);
}

#[test]
fn no_connection_keeps_the_list_and_names_its_day() {
    // At 10:00 UTC each time zone from -10:00 to +13:59 has the same day.
    let day = |date: &str| Timestamp::parse_rfc3339(&format!("{date}T10:00:00Z")).expect("a date");
    let now = day("2027-01-20");
    for (arrived, words) in [
        ("2027-01-18", "18\u{a0}January"),
        ("2026-12-18", "18\u{a0}December\u{a0}2026"),
    ] {
        let mut state = page();
        let mut kept = list(BookListState::Kept(BookListFault::NoConnection), entries());
        kept.arrived = Some(day(arrived));
        let seq = state.book_sources.list_request();
        state.apply_book_list(seq, Ok(kept));
        assert_eq!(state.book_sources.shown_count(), 4);
        let notice = state.source_notice(now).expect("a notice");
        assert_eq!(notice.title, "No connection");
        assert_eq!(
            notice.line,
            format!("This is the list from {words}. To download a book, connect to the internet.")
        );
    }
}

#[test]
fn a_try_again_runs_once_and_says_the_new_list() {
    let mut state = page();
    let kept = list(BookListState::Kept(BookListFault::NoConnection), entries());
    let seq = state.book_sources.list_request();
    state.apply_book_list(seq, Ok(kept));
    let seq = state.book_sources.try_again_request().expect("a try");
    assert_eq!(state.book_sources.try_again_request(), None);
    let load = state.apply_book_list(seq, Ok(list(BookListState::Fresh, entries())));
    assert_eq!(said(load).as_deref(), Some("4 books"));
    assert_eq!(state.source_notice(now()), None);
}

#[test]
fn a_bad_answer_keeps_the_shown_list() {
    let mut state = page();
    let seq = state.book_sources.list_request();
    // Not UI text: an error of a call.
    state.apply_book_list(seq, Err(ApiError::other("no")));
    assert_eq!(state.book_sources.shown_count(), 4);
    let notice = state.source_notice(now()).expect("a notice");
    assert_eq!(notice.title, "Can’t load the new list");
    assert_eq!(notice.line, "This is the last list. Try again later.");
}

#[test]
fn no_list_at_all_says_why() {
    let mut state = empty_page();
    let load = answer(
        &mut state,
        BookListState::Missing(BookListFault::NoConnection),
        Vec::new(),
    );
    let words = "Can’t load the books. Check the internet connection.";
    assert_eq!(said(load), None);
    assert_eq!(state.source_opened_spoken().as_deref(), Some(words));
    assert!(matches!(
        state.book_sources.place(),
        ListPlace::Missing { trying: false, .. }
    ));
    let seq = state.book_sources.try_again_request().expect("a try");
    assert!(matches!(
        state.book_sources.place(),
        ListPlace::Missing { trying: true, .. }
    ));
    let missing = BookListState::Missing(BookListFault::NoConnection);
    let load = state.apply_book_list(seq, Ok(list(missing, Vec::new())));
    assert_eq!(said(load).as_deref(), Some(words));
}

#[test]
fn a_source_without_books_says_that_they_come() {
    let mut state = empty_page();
    answer(&mut state, BookListState::Fresh, Vec::new());
    assert_eq!(
        state.source_opened_spoken().as_deref(),
        Some("No books yet. The first books will come soon.")
    );
    assert_eq!(state.book_sources.place(), ListPlace::Empty);
    assert_eq!(state.source_count_line(), None);
    assert_eq!(state.download_shown_label(), None);
}

#[test]
fn the_page_of_a_book_follows_a_corrected_entry_and_keeps_one_that_left() {
    let mut state = page();
    assert!(state.show_source_book(CLOCKS));
    let mut books = entries();
    books[0].title = "The Clocks of Lindau, corrected".to_owned();
    answer(&mut state, BookListState::Fresh, books);
    let open = state.book_sources.open.as_ref().expect("the page");
    assert_eq!(open.title, "The Clocks of Lindau, corrected");
    answer(&mut state, BookListState::Fresh, entries()[1..].to_vec());
    assert!(state.book_sources.open.is_some());
    assert_eq!(state.close_source_book().as_deref(), Some(CLOCKS));
}

#[test]
fn the_answer_about_the_files_of_another_library_changes_nothing() {
    let mut state = page();
    let asked = state.source_files_request().expect("a request");
    state.select_library(work());
    assert!(!state.apply_source_files(&asked, BTreeMap::new()));
    assert_eq!(state.window_library_name(), "Work library");
}

#[test]
fn the_entries_need_a_server_that_takes_books_now() {
    let mut state = page();
    assert_eq!(state.offered_book_source(), Some("Readwyn Classics"));
    let mut away = reads_only();
    away.level = Some(ryn_api::Level::Admin);
    state.apply_new_connection(away.clone());
    away.state = ryn_api::LinkState::Unreachable;
    state.server.connection = away;
    assert_eq!(state.offered_book_source(), None, "the server is away");
}

#[test]
fn the_page_needs_admin_access() {
    let mut state = page();
    assert!(state.can_open_book_source());
    state.apply_new_connection(reads_only());
    assert!(!state.is_admin());
    assert_eq!(state.screen, Screen::Library);
    assert!(state.screen_loads(Screen::BookSources).is_none());
}

#[test]
fn a_user_who_leaves_loses_the_genre_the_selection_and_the_book() {
    let mut state = page();
    state.book_sources.choose_genre(Some("Mystery".to_owned()));
    state.book_sources.selection.toggle(HARBOUR.to_owned());
    state.show_source_book(HARBOUR);
    look(&mut state, BookQueue::default());
    state.go(Screen::Stats);
    let sources = &state.book_sources;
    assert_eq!((&sources.genre, &sources.open), (&None, &None));
    assert!(sources.selection.is_empty());
    assert_eq!(sources.shown_count(), 4);
}

#[test]
fn an_empty_kept_list_is_no_news_about_the_books() {
    let mut state = empty_page();
    let seq = state.book_sources.list_request();
    assert!(!state.apply_kept_book_list(seq, Some(Vec::new())));
    assert_eq!(state.book_sources.place(), ListPlace::Loading);
}

#[test]
fn the_menu_of_the_genres_has_the_largest_ones_of_a_hostile_list() {
    let mut books = entries();
    for n in 0..200 {
        let genre = format!("A{n}");
        books.push(entry(10 + n, &format!("b{n}"), "B", &[&genre], 1));
    }
    let list = ShownList::new(books);
    assert_eq!(list.genres.len(), 100);
    for (genre, count) in [("Adventure", 2), ("Mystery", 2)] {
        assert!(list.genres.contains(&(genre.to_owned(), count)));
    }
    assert!(list.genres.is_sorted());
}
