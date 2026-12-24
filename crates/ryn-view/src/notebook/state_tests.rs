use super::super::tests::highlight;
use super::*;
use crate::asks::Asks;
use ryn_api::{ApiError, Format, LinkState, SavedWord, WordBookInfo, WordGroup};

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

fn library() -> LibraryId {
    LibraryId("a".into())
}

fn word_book(id: u64) -> WordBook {
    WordBook {
        library: library(),
        book: BookId(id),
    }
}

fn group(headword: &str, terms: &[&str], book: Option<WordBook>) -> WordGroup {
    WordGroup {
        headword: headword.into(),
        entry: None,
        terms: terms
            .iter()
            .map(|term| SavedWord {
                term: (*term).into(),
                book: book.clone(),
                book_title: None,
                saved_at: Timestamp(0),
            })
            .collect(),
    }
}

fn words(groups: Vec<WordGroup>, books: &[u64]) -> MyWords {
    MyWords {
        groups,
        books: books
            .iter()
            .map(|id| WordBookInfo {
                book: word_book(*id),
                title: format!("Book {id}"),
                thumb_path: None,
                words: 1,
            })
            .collect(),
        total: 1,
    }
}

fn hits(book: u64, ids: &[&str]) -> HighlightHits {
    HighlightHits {
        book: BookId(book),
        title: format!("Book {book}"),
        authors: vec![],
        annotations: ids
            .iter()
            .map(|id| highlight(id, HighlightColor::Yellow))
            .collect(),
    }
}

fn reader_book() -> ReaderBook {
    ReaderBook {
        opened_from_device: None,
        book: BookId(1),
        title: "Book".into(),
        chapters: vec!["one.xhtml".into(), "two.xhtml".into()],
        chapter_lengths: vec![100, 200],
        toc: vec![],
        position: None,
        language: None,
        bookmarks: vec![],
    }
}

#[test]
fn the_books_select_the_first_book_if_the_current_book_went() {
    let mut state = NotebookState {
        book: Some(BookId(9)),
        ..NotebookState::default()
    };
    let asked = state.books_request(Some(library())).expect("a library");
    assert_eq!(
        state.apply_books(&asked, vec![row(1), row(2)]),
        Some(BookId(1))
    );
    assert_eq!(state.books.len(), 2);
}

#[test]
fn the_books_reload_the_detail_of_a_current_book_without_detail() {
    let mut state = NotebookState {
        book: Some(BookId(2)),
        ..NotebookState::default()
    };
    let asked = state.books_request(Some(library())).expect("a library");
    assert_eq!(
        state.apply_books(&asked, vec![row(1), row(2)]),
        Some(BookId(2))
    );
}

#[test]
fn no_books_clear_the_current_book() {
    let mut state = NotebookState {
        book: Some(BookId(2)),
        ..NotebookState::default()
    };
    let asked = state.books_request(Some(library())).expect("a library");
    assert_eq!(state.apply_books(&asked, vec![]), None);
    assert_eq!(state.book, None);
    assert!(state.detail.is_none());
}

#[test]
fn the_books_of_an_earlier_load_change_nothing() {
    let mut state = NotebookState::default();
    let before = state.books_request(Some(library())).expect("a library");
    let after = state.books_request(Some(library())).expect("a library");
    assert_eq!(state.apply_books(&after, vec![row(2)]), Some(BookId(2)));
    assert_eq!(state.apply_books(&before, vec![row(1), row(2)]), None);
    assert_eq!(state.books.len(), 1);
    assert_eq!(state.books_request(None), None);
}

#[test]
fn the_words_request_has_the_book_the_query_and_a_new_number() {
    let mut state = NotebookState {
        words_book: Some(word_book(3)),
        words_query: "fog".into(),
        ..NotebookState::default()
    };
    assert_eq!(
        state.words_request(),
        WordsRequest {
            only: Some(word_book(3)),
            query: "fog".into(),
            seq: 1,
        }
    );
    assert_eq!(state.words_request().seq, 2);
}

#[test]
fn a_book_whose_last_word_went_shows_every_book_again() {
    let mut state = NotebookState {
        words_book: Some(word_book(3)),
        ..NotebookState::default()
    };
    let asked = state.words_request();
    assert_eq!(
        state.apply_words(&asked, words(vec![], &[4])),
        WordsApplied::LoadAgain
    );
    assert_eq!(state.words_book, None);
    assert!(state.words.is_none());
}

#[test]
fn the_words_of_a_book_that_has_words_show() {
    let mut state = NotebookState {
        words_book: Some(word_book(3)),
        ..NotebookState::default()
    };
    let asked = state.words_request();
    assert_eq!(
        state.apply_words(&asked, words(vec![], &[3])),
        WordsApplied::Shown
    );
    assert_eq!(state.words_book, Some(word_book(3)));
    assert!(state.words.is_some());
}

#[test]
fn a_term_without_an_entry_says_if_no_dictionary_is_ready() {
    let mut state = NotebookState::default();
    assert_eq!(state.no_entry_text(), ryn_text::text!("notebook-no-entry"));
    let reply = |ready: bool| WordsReply {
        words: words(vec![], &[3]),
        dictionary_ready: ready,
        ready_dictionaries: None,
    };
    let asked = state.words_request();
    assert_eq!(
        state.apply_words_reply(&asked, reply(false)),
        WordsApplied::Shown
    );
    assert_eq!(
        state.no_entry_text(),
        "No dictionary is ready. Download one in Settings › Reading › Look up."
    );
    let asked = state.words_request();
    assert_eq!(
        state.apply_words_reply(&asked, reply(true)),
        WordsApplied::Shown
    );
    assert_eq!(state.no_entry_text(), ryn_text::text!("notebook-no-entry"));
}

#[test]
fn a_change_of_the_ready_dictionaries_or_of_their_order_loads_the_words_once() {
    let names = |names: &[&str]| names.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>();
    let mut state = NotebookState::default();
    assert!(!state.apply_polled_dictionaries(names(&["WordNet"])));
    let asked = state.words_request();
    let reply = WordsReply {
        words: words(vec![], &[3]),
        dictionary_ready: true,
        ready_dictionaries: Some(names(&["WordNet", "macOS Dictionary"])),
    };
    state.apply_words_reply(&asked, reply);
    for (ready, loads) in [
        (names(&["WordNet", "macOS Dictionary"]), false),
        (names(&["macOS Dictionary", "WordNet"]), true),
        (names(&["macOS Dictionary", "WordNet"]), false),
        (names(&["macOS Dictionary"]), true),
    ] {
        assert_eq!(
            state.apply_polled_dictionaries(ready.clone()),
            loads,
            "{ready:?}"
        );
    }
}

#[test]
fn only_a_ready_dictionary_or_an_empty_list_counts_as_ready() {
    let info = |state: ryn_api::DictionaryState| ryn_api::DictionaryInfo {
        name: "Open English WordNet".into(),
        state,
        downloadable: true,
        download_size: None,
        disk_size: None,
        kept: 0,
        installed_at: None,
        language: None,
        attribution: None,
    };
    assert!(dictionary_ready(&[]));
    assert!(!dictionary_ready(&[info(
        ryn_api::DictionaryState::NotDownloaded
    )]));
    assert!(dictionary_ready(&[
        info(ryn_api::DictionaryState::NotDownloaded),
        info(ryn_api::DictionaryState::Ready),
    ]));
}

#[test]
fn a_word_group_speaks_then_stops() {
    let mut state = NotebookState {
        words: Some(words(
            vec![group("Fog", &["fog"], Some(word_book(3)))],
            &[3],
        )),
        ..NotebookState::default()
    };
    assert_eq!(state.begin_word_speech(1), WordSpeech::NoGroup);
    assert_eq!(state.speeches_asked.last(), 0);
    assert_eq!(
        state.begin_word_speech(0),
        WordSpeech::Speak(SpeechRequest {
            headword: "Fog".into(),
            book: Some(word_book(3)),
            turn: 1,
        })
    );
    assert!(state.word_speaks("Fog"));
    assert_eq!(state.begin_word_speech(0), WordSpeech::Stop);
    assert_eq!(state.speeches_asked.last(), 1);
}

#[test]
fn a_stop_counts_only_if_a_group_speaks() {
    let mut state = NotebookState::default();
    assert!(!state.stop_speech());
    assert_eq!(state.speeches_asked.last(), 0);
    state.speaking_word = Some("fog".into());
    assert!(state.stop_speech());
    assert_eq!(state.speeches_asked.last(), 1);
    assert_eq!(state.speaking_word, None);
}

#[test]
fn leaving_the_words_view_stops_the_speech_and_entering_it_loads_the_words() {
    let mut state = NotebookState {
        view: NotebookView::Words,
        speaking_word: Some(ryn_api::word_key("Fog")),
        ..NotebookState::default()
    };
    assert_eq!(
        state.set_view(NotebookView::Highlights),
        WordsFollowUp {
            stop_speaking: true,
            load_words: false,
        }
    );
    assert_eq!(state.view, NotebookView::Highlights);
    assert_eq!(state.speaking_word, None);
    assert_eq!(state.speeches_asked.last(), 1);
    assert_eq!(
        state.set_view(NotebookView::Highlights),
        WordsFollowUp {
            stop_speaking: false,
            load_words: false,
        }
    );
    assert_eq!(
        state.set_view(NotebookView::Words),
        WordsFollowUp {
            stop_speaking: false,
            load_words: true,
        }
    );
    assert_eq!(state.view, NotebookView::Words);
}

#[test]
fn entering_the_words_view_keeps_the_speech() {
    let mut state = NotebookState {
        speaking_word: Some(ryn_api::word_key("Fog")),
        ..NotebookState::default()
    };
    assert!(!state.set_view(NotebookView::Words).stop_speaking);
    assert!(state.word_speaks("Fog"));
}

#[test]
fn a_book_of_the_words_view_stops_the_speech_and_loads_the_words() {
    let mut state = NotebookState {
        speaking_word: Some(ryn_api::word_key("Fog")),
        ..NotebookState::default()
    };
    assert_eq!(
        state.select_words_book(Some(word_book(3))),
        WordsFollowUp {
            stop_speaking: true,
            load_words: true,
        }
    );
    assert_eq!(state.words_book, Some(word_book(3)));
    assert_eq!(
        state.select_words_book(None),
        WordsFollowUp {
            stop_speaking: false,
            load_words: true,
        }
    );
    assert_eq!(state.words_book, None);
}

#[test]
fn a_toggle_of_the_speaking_group_stops_its_speech() {
    let mut state = NotebookState {
        speaking_word: Some(ryn_api::word_key("Fog")),
        ..NotebookState::default()
    };
    assert!(!state.toggle_word_group("Mist"));
    assert!(state.word_group_open("Mist"));
    assert!(state.toggle_word_group("Fog"));
    assert!(state.word_group_open("Fog"));
    assert_eq!(state.speaking_word, None);
    assert!(!state.toggle_word_group("Fog"));
    assert!(!state.word_group_open("Fog"));
}

#[test]
fn the_detail_of_another_book_is_stale_and_the_highlights_build_on_the_notebook() {
    let mut state = ViewState::default();
    let other = state
        .notebook
        .begin_select_book(BookId(2), Some(library()))
        .expect("a library is open");
    let asked = state
        .notebook
        .begin_select_book(BookId(1), Some(library()))
        .expect("a library is open");
    assert_eq!(
        state.notebook_detail_reply(&other),
        NotebookDetailReply::Stale
    );
    assert_eq!(
        state.notebook_detail_reply(&asked),
        NotebookDetailReply::Show {
            build_highlights: false
        }
    );
    state.screen = Screen::Notebook;
    assert_eq!(
        state.notebook_detail_reply(&asked),
        NotebookDetailReply::Show {
            build_highlights: true
        }
    );
}

#[test]
fn the_end_of_an_old_speech_changes_nothing() {
    let mut state = ViewState::default();
    state.notebook.speeches_asked = Asks::at(2);
    state.notebook.speaking_word = Some("fog".into());
    assert_eq!(
        state.apply_word_speech_end(Err(ApiError::invalid("no voice")), 1),
        WordSpeechEnd::Stale
    );
    assert!(state.notebook.speaking_word.is_some());
    assert_eq!(state.notices.message, None);
}

#[test]
fn the_end_of_a_speech_clears_the_word_and_shows_an_error() {
    let mut state = ViewState::default();
    state.notebook.speeches_asked = Asks::at(2);
    state.notebook.speaking_word = Some("fog".into());
    assert_eq!(state.apply_word_speech_end(Ok(()), 2), WordSpeechEnd::Done);
    assert_eq!(state.notebook.speaking_word, None);
    assert_eq!(state.notices.message, None);

    state.notebook.speaking_word = Some("fog".into());
    assert_eq!(
        state.apply_word_speech_end(Err(ApiError::invalid("no voice")), 2),
        WordSpeechEnd::Failed
    );
    assert_eq!(state.notebook.speaking_word, None);
    assert_eq!(state.notices.message.as_deref(), Some("no voice"));
    assert!(state.notices.is_error);
}

#[test]
fn the_remove_request_has_the_terms_and_tells_if_the_group_speaks() {
    let mut state = NotebookState {
        words: Some(words(vec![group("Fog", &["fog", "fogs"], None)], &[])),
        ..NotebookState::default()
    };
    assert_eq!(state.remove_words_request(1), None);
    assert_eq!(
        state.remove_words_request(0),
        Some(RemoveWordsRequest {
            terms: vec!["fog".into(), "fogs".into()],
            speaks: false,
            headword: "Fog".into(),
            index: 0,
        })
    );
    state.speaking_word = Some(ryn_api::word_key("Fog"));
    assert!(state.remove_words_request(0).is_some_and(|r| r.speaks));
}

#[test]
fn a_remove_says_which_word_went_until_a_newer_remove_or_the_end_of_its_turn() {
    let mut state = NotebookState {
        words: Some(words(
            vec![
                group("forlorn", &["forlorn"], None),
                group("fog", &["fog", "fogs"], None),
            ],
            &[],
        )),
        ..NotebookState::default()
    };
    let Some(first) = state.remove_words_request(0) else {
        panic!("a request for the first group");
    };
    let turn = state.apply_remove_words(&first);
    assert_eq!(
        state.words_said,
        Some((turn, words_removed_text("forlorn", 1)))
    );
    assert!(words_removed_text("forlorn", 1).contains("forlorn"));
    let Some(second) = state.remove_words_request(1) else {
        panic!("a request for the second group");
    };
    let newer = state.apply_remove_words(&second);
    assert_ne!(turn, newer);
    assert!(!state.clear_words_said(turn));
    assert!(state.words_said.is_some());
    assert!(state.clear_words_said(newer));
    assert_eq!(state.words_said, None);
}

#[test]
fn another_view_ends_what_a_remove_said() {
    let mut state = NotebookState {
        words: Some(words(vec![group("fog", &["fog"], None)], &[])),
        ..NotebookState::default()
    };
    let Some(request) = state.remove_words_request(0) else {
        panic!("a request");
    };
    state.apply_remove_words(&request);
    state.set_view(NotebookView::Highlights);
    assert_eq!(state.words_said, None);
}

#[test]
fn a_word_group_says_the_key_to_its_remove_button() {
    let said = |sense, removable| word_group_description(sense, removable);
    assert_eq!(said(None, Some(1)).as_deref(), Some("Tab goes to Remove."));
    assert_eq!(
        said(Some("Sad and alone."), Some(1)).as_deref(),
        Some("Sad and alone. Tab goes to Remove.")
    );
    assert_eq!(
        said(Some("Sad and alone."), None).as_deref(),
        Some("Sad and alone.")
    );
    assert_eq!(said(None, None), None);
}

#[test]
fn remove_names_the_word_that_it_removes() {
    assert!(remove_words_name("forlorn", 1).contains("forlorn"));
    assert!(remove_words_name("forlorn", 1).starts_with(&remove_words_label(1)));
    assert!(remove_words_name("fog", 2).starts_with(&remove_words_label(2)));
    assert!(remove_words_name("fog", 2).contains("fog"));
}

#[test]
fn the_focus_after_a_remove_goes_to_the_group_in_its_place() {
    let mut state = NotebookState {
        words: Some(words(
            vec![group("a", &["a"], None), group("b", &["b"], None)],
            &[],
        )),
        ..NotebookState::default()
    };
    assert_eq!(state.group_after_remove(0), Some(0));
    assert_eq!(state.group_after_remove(1), Some(1));
    assert_eq!(state.group_after_remove(2), Some(1));
    state.words = Some(words(vec![], &[]));
    assert_eq!(state.group_after_remove(0), None);
    state.words = None;
    assert_eq!(state.group_after_remove(0), None);
}

#[test]
fn the_words_that_load_give_the_count_of_my_words() {
    let mut state = NotebookState {
        counts: Some(NotebookCounts {
            highlights: 4,
            words: 3,
            ..NotebookCounts::default()
        }),
        ..NotebookState::default()
    };
    let mut loaded = words(vec![group("fog", &["fog", "fogs"], None)], &[]);
    loaded.total = 2;
    let asked = state.words_request();
    assert_eq!(state.apply_words(&asked, loaded), WordsApplied::Shown);
    assert_eq!(
        state.counts,
        Some(NotebookCounts {
            highlights: 4,
            words: 2,
            ..NotebookCounts::default()
        })
    );
    let mut fresh = NotebookState::default();
    let asked = fresh.words_request();
    fresh.apply_words(&asked, words(vec![], &[]));
    assert_eq!(fresh.counts, None);
}

#[test]
fn a_book_is_selected_only_with_a_library() {
    let mut state = NotebookState::default();
    assert_eq!(state.begin_select_book(BookId(1), None), None);
    assert_eq!(state.book, None);
    let first = state.begin_select_book(BookId(1), Some(library()));
    assert_eq!(
        first,
        Some(NotebookSelect {
            library: library(),
            book: BookId(1),
            seq: 1,
        })
    );
    assert_eq!(state.book, Some(BookId(1)));
    let Some(first) = first else { return };
    assert!(state.detail_is_current(&first));
    let Some(second) = state.begin_select_book(BookId(1), Some(library())) else {
        panic!("a library is open");
    };
    assert!(!state.detail_is_current(&first));
    assert!(state.detail_is_current(&second));
    state.highlights_changed(BookId(2));
    assert!(state.detail_is_current(&second));
    state.highlights_changed(BookId(1));
    assert!(!state.detail_is_current(&second));
}

#[test]
fn an_export_needs_a_library_and_a_book() {
    let mut state = ViewState::default();
    state.library.current = Some(library());
    assert_eq!(state.notebook_export_request(ExportFormat::Markdown), None);
    state.notebook.book = Some(BookId(1));
    assert_eq!(
        state.notebook_export_request(ExportFormat::Markdown),
        Some(ExportRequest {
            library: library(),
            book: BookId(1),
            format: ExportFormat::Markdown,
            pages: None,
        })
    );
    state.library.current = None;
    assert_eq!(state.notebook_export_request(ExportFormat::Markdown), None);
}

#[test]
fn an_empty_query_ends_the_search_and_counts_as_a_turn() {
    let mut search = HighlightSearch {
        hits: Some(("fog".into(), vec![hits(1, &["a"])])),
        asked: Asks::at(4),
    };
    assert_eq!(search.begin("  "), None);
    assert_eq!(search.asked.last(), 5);
    assert!(search.results().is_none());
    assert_eq!(search.begin("fog"), Some(6));
}

#[test]
fn an_old_search_reply_changes_nothing() {
    let mut search = HighlightSearch {
        hits: None,
        asked: Asks::at(2),
    };
    assert_eq!(
        search.apply_hits(vec![hits(1, &["a"])], "fog".into(), 1, None),
        SearchApplied::Stale
    );
    assert!(search.hits.is_none());
}

#[test]
fn the_hits_select_their_first_book_if_the_current_book_has_none() {
    let mut search = HighlightSearch {
        hits: None,
        asked: Asks::at(2),
    };
    let reply = vec![hits(1, &["a"]), hits(2, &["b"])];
    assert_eq!(
        search.apply_hits(reply.clone(), "fog".into(), 2, Some(BookId(9))),
        SearchApplied::Shown {
            select: Some(BookId(1))
        }
    );
    assert_eq!(
        search.apply_hits(reply, "fog".into(), 2, Some(BookId(2))),
        SearchApplied::Shown { select: None }
    );
    assert_eq!(
        search.apply_hits(vec![], "fog".into(), 2, None),
        SearchApplied::Shown { select: None }
    );
}

#[test]
fn a_search_shows_only_the_highlights_with_hits() {
    let mut search = HighlightSearch::default();
    assert!(search.shows(BookId(1), "a"));
    search.hits = Some(("fog".into(), vec![hits(1, &["a"])]));
    assert!(search.shows(BookId(1), "a"));
    assert!(!search.shows(BookId(1), "b"));
    assert!(!search.shows(BookId(2), "a"));
}

#[test]
fn without_a_search_the_book_list_shows_the_books_with_highlights() {
    let thumb = PathBuf::from("/covers/1.jpg");
    let mut first = row(1);
    first.thumb_path = Some(thumb.clone());
    first.highlights = 2;
    first.notes = 1;
    let state = NotebookState {
        books: vec![first, row(2)],
        ..NotebookState::default()
    };
    assert_eq!(state.book_row_count(), 2);
    assert_eq!(
        state.book_row(0),
        Some(NotebookBookRow {
            id: BookId(1),
            title: "Book 1",
            thumb: Some(&thumb),
            line: "2 highlights · 1 note".into(),
        })
    );
    assert_eq!(
        state.book_row(1).map(|r| r.line),
        Some("0 highlights".into())
    );
    assert_eq!(state.book_row(2), None);
}

#[test]
fn with_a_search_the_book_list_shows_the_books_with_hits() {
    let thumb = PathBuf::from("/covers/2.jpg");
    let mut second = row(2);
    second.thumb_path = Some(thumb.clone());
    let mut state = NotebookState {
        books: vec![row(1), second],
        ..NotebookState::default()
    };
    state.search.hits = Some(("fog".into(), vec![hits(2, &["a"]), hits(5, &["b", "c"])]));
    assert_eq!(state.book_row_count(), 2);
    assert_eq!(
        state.book_row(0),
        Some(NotebookBookRow {
            id: BookId(2),
            title: "Book 2",
            thumb: Some(&thumb),
            line: "1 match".into(),
        })
    );
    assert_eq!(
        state.book_row(1),
        Some(NotebookBookRow {
            id: BookId(5),
            title: "Book 5",
            thumb: None,
            line: "2 matches".into(),
        })
    );
    assert_eq!(state.book_row(2), None);
}

#[test]
fn a_search_without_hits_says_so() {
    let mut state = NotebookState::default();
    assert_eq!(state.no_hits(), None);
    state.search.hits = Some(("fog".into(), vec![hits(1, &["a"])]));
    assert_eq!(state.no_hits(), None);
    state.search.hits = Some(("fog".into(), vec![]));
    assert_eq!(
        state.no_hits().as_deref(),
        Some("No highlights or notes hold “fog”.")
    );
    assert_eq!(state.book_row_count(), 0);
}

#[test]
fn the_hits_keep_the_book_that_the_notebook_shows() {
    let mut state = NotebookState {
        book: Some(BookId(2)),
        ..NotebookState::default()
    };
    let turn = state.search.begin("fog");
    assert_eq!(turn, Some(1));
    assert_eq!(
        state.apply_hits(vec![hits(1, &["a"]), hits(2, &["b"])], "fog".into(), 1),
        SearchApplied::Shown { select: None }
    );
    state.book = Some(BookId(9));
    assert_eq!(
        state.apply_hits(vec![hits(1, &["a"])], "fog".into(), 1),
        SearchApplied::Shown {
            select: Some(BookId(1))
        }
    );
    assert_eq!(
        state.apply_hits(vec![], "mist".into(), 0),
        SearchApplied::Stale
    );
    assert_eq!(state.search.results().map(<[_]>::len), Some(1));
}

#[test]
fn opening_a_book_needs_a_library() {
    let mut state = ViewState::default();
    assert_eq!(
        state.begin_open_book_at(BookId(1)),
        OpenBookStart::NoLibrary
    );
    assert_eq!(state.book.selected, None);
}

#[test]
fn a_book_that_is_away_does_not_open() {
    let mut state = ViewState::default();
    state.library.current = Some(library());
    state.server.connection.state = LinkState::Unreachable;
    assert_eq!(state.begin_open_book_at(BookId(1)), OpenBookStart::Away);
    assert_eq!(state.book.selected, None);
    assert_eq!(
        state.notices.message.as_deref(),
        Some("This book is not available offline. It opens when its library is back.")
    );
    assert!(!state.notices.is_error);
}

#[test]
fn opening_a_book_selects_it() {
    let mut state = ViewState::default();
    state.library.current = Some(library());
    assert_eq!(
        state.begin_open_book_at(BookId(1)),
        OpenBookStart::Open {
            library: library(),
            private: false,
        }
    );
    assert_eq!(state.book.selected, Some(BookId(1)));
    assert_eq!(state.book.private_reading, state.reads_privately());
}

#[test]
fn a_highlight_with_a_place_moves_the_start_of_the_reader() {
    let mut at = highlight("a", HighlightColor::Yellow);
    at.chapter_index = Some(1);
    at.chapter_progress = 0.5;
    assert_eq!(
        open_place(&reader_book(), Some(&at), &[]),
        Some(ReadingPosition {
            chapter: "two.xhtml".into(),
            offset: 100,
        })
    );
}

#[test]
fn a_highlight_without_a_place_keeps_the_start_of_the_reader() {
    let at = highlight("a", HighlightColor::Yellow);
    assert_eq!(open_place(&reader_book(), Some(&at), &[]), None);
    assert_eq!(open_place(&reader_book(), None, &[]), None);
}

#[test]
fn a_label_in_the_text_gives_back_its_plain_digits() {
    assert_eq!(label_drawn("¹"), "1");
    assert_eq!(label_drawn("¹²"), "12");
    assert_eq!(label_drawn(&label_in_text("307")), "307");
    assert_eq!(label_drawn("*"), "*");
    assert_eq!(label_drawn("a"), "a");
}

#[test]
fn a_library_whose_highlights_did_not_load_does_not_say_that_it_has_none() {
    use super::super::no_book_text;

    let mut state = ViewState::default();
    state.library.loaded = true;
    let none_yet = no_book_text(&BooksLoad::Loaded);
    assert_eq!(no_book_text(state.notebook_books_load()), none_yet);

    state.select_library(library());
    let asked = state.notebook.books_request(Some(library())).unwrap();
    assert_eq!(no_book_text(state.notebook_books_load()), "Loading…");
    state.notebook.apply_books(&asked, vec![]);
    assert_eq!(no_book_text(state.notebook_books_load()), none_yet);

    state.select_library(LibraryId("b".into()));
    assert_eq!(no_book_text(state.notebook_books_load()), "Loading…");
    let asked = state.notebook.books_request(state.library.current.clone());
    let asked = asked.unwrap();
    state
        .notebook
        .apply_books_failed(&asked, "The iMac is away.");
    assert_eq!(
        *state.notebook_books_load(),
        BooksLoad::Failed("The iMac is away.".into())
    );
    assert_eq!(
        no_book_text(state.notebook_books_load()),
        "The highlights did not load"
    );

    let again = state.notebook.books_request(state.library.current.clone());
    let again = again.unwrap();
    assert_eq!(no_book_text(state.notebook_books_load()), "Loading…");
    state.notebook.apply_books_failed(&asked, "Late.");
    assert_eq!(no_book_text(state.notebook_books_load()), "Loading…");
    state.notebook.apply_books(&again, vec![row(1)]);
    let later = state.notebook.books_request(state.library.current.clone());
    state
        .notebook
        .apply_books_failed(&later.unwrap(), "The iMac is away.");
    assert_eq!(*state.notebook_books_load(), BooksLoad::Loaded);
    assert_eq!(state.notebook.books.len(), 1);
}

#[test]
fn a_failed_first_load_of_the_words_keeps_its_reason_until_the_next_load() {
    let mut state = NotebookState::default();
    let first = state.words_request();
    let second = state.words_request();
    state.apply_words_failed(&first, "Late.");
    assert_eq!(state.words_failed, None);
    state.apply_words_failed(&second, "The iMac is away.");
    assert_eq!(state.words_failed.as_deref(), Some("The iMac is away."));

    let again = state.words_request();
    assert_eq!(state.words_failed, None);
    state.apply_words(&again, words(vec![], &[]));
    let later = state.words_request();
    state.apply_words_failed(&later, "The iMac is away.");
    assert_eq!(state.words_failed, None, "the words that show stay");
}
