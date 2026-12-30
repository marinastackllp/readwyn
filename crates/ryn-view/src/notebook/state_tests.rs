use super::super::tests::highlight;
use super::*;
use crate::asks::Asks;
use crate::book::tests::middlemarch;
use ryn_api::{ApiError, Level, LinkState, SavedWord, Target, WordBookInfo, WordGroup};

fn row(id: u64) -> BookRow {
    BookRow {
        id: BookId(id),
        title: format!("Book {id}"),
        highlights: 0,
        notes: 0,
        ..middlemarch().row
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
fn the_books_keep_the_current_book_or_select_the_first() {
    for (current, selects) in [(None, 1), (Some(9), 1), (Some(2), 2)] {
        let mut state = NotebookState {
            book: current.map(BookId),
            ..NotebookState::default()
        };
        let asked = state.books_request(Some(library())).expect("a library");
        assert_eq!(
            state.apply_books(&asked, vec![row(1), row(2)]),
            Some(BookId(selects)),
            "the Notebook shows {current:?}"
        );
        assert_eq!(state.books.len(), 2);
    }
}

#[test]
fn no_books_clear_the_current_book() {
    let mut state = NotebookState {
        book: Some(middlemarch().row.id),
        detail: Some(middlemarch()),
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
fn a_book_filters_the_words_while_it_has_words() {
    for (with_words, applied) in [(3, WordsApplied::Shown), (4, WordsApplied::LoadAgain)] {
        let mut state = NotebookState {
            words_book: Some(word_book(3)),
            ..NotebookState::default()
        };
        let asked = state.words_request();
        let loaded = words(vec![], &[with_words]);
        assert_eq!(state.apply_words(&asked, loaded), applied);
        let shows = applied == WordsApplied::Shown;
        assert_eq!(state.words_book, shows.then(|| word_book(3)));
        assert_eq!(state.words.is_some(), shows, "book {with_words} has words");
    }
}

#[test]
fn a_term_without_an_entry_says_if_no_dictionary_is_ready() {
    let no_entry = ryn_api::system::words("No entry in the dictionaries on this Mac.");
    let mut state = NotebookState::default();
    assert_eq!(state.no_entry_text(), no_entry);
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
    assert_eq!(state.no_entry_text(), no_entry);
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
    use ryn_api::DictionaryState::{NotDownloaded, Ready};
    let info = |(name, state): (&str, _)| ryn_api::DictionaryInfo {
        name: name.into(),
        state,
        downloadable: true,
        download_size: None,
        disk_size: None,
        kept: 0,
        installed_at: None,
        language: None,
        attribution: None,
    };
    for (list, is_ready, names) in [
        (vec![], true, vec![]),
        (vec![("WordNet", NotDownloaded)], false, vec![]),
        (
            vec![("WordNet", NotDownloaded), ("Wiktionary", Ready)],
            true,
            vec!["Wiktionary"],
        ),
    ] {
        let list: Vec<_> = list.into_iter().map(info).collect();
        assert_eq!(dictionary_ready(&list), is_ready, "{list:?}");
        assert_eq!(ready_dictionaries(&list), names);
    }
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
fn leaving_the_words_view_stops_the_speech_and_entering_it_loads_the_words() {
    let mut state = speaking("Fog").notebook;
    for (view, stop_speaking, load_words) in [
        (NotebookView::Words, false, true),
        (NotebookView::Highlights, true, false),
        (NotebookView::Highlights, false, false),
        (NotebookView::Words, false, true),
    ] {
        let spoke = state.word_speaks("Fog");
        assert_eq!(
            state.set_view(view),
            WordsFollowUp {
                stop_speaking,
                load_words,
            },
            "{view:?}, a word speaks: {spoke}"
        );
        assert_eq!(state.view, view);
        assert_eq!(state.word_speaks("Fog"), spoke && !stop_speaking);
    }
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

fn speaking(headword: &str) -> ViewState {
    let mut state = ViewState::default();
    state.notebook.view = NotebookView::Words;
    state.notebook.words = Some(words(vec![group(headword, &[headword], None)], &[]));
    begin_speech(&mut state);
    state
}

fn begin_speech(state: &mut ViewState) -> u64 {
    match state.notebook.begin_word_speech(0) {
        WordSpeech::Speak(request) => request.turn,
        other => panic!("the word does not speak: {other:?}"),
    }
}

#[test]
fn the_end_of_an_old_speech_changes_nothing() {
    let mut state = speaking("fog");
    let old = state.notebook.speeches_asked.last();
    let failed = || Err(ApiError::invalid("no voice"));
    assert!(state.notebook.stop_speech());
    assert!(!state.notebook.stop_speech(), "nothing speaks");
    assert_eq!(
        state.apply_word_speech_end(failed(), old),
        WordSpeechEnd::Stale,
        "after a stop"
    );
    let newer = begin_speech(&mut state);
    assert_eq!(
        state.apply_word_speech_end(failed(), old),
        WordSpeechEnd::Stale,
        "after a newer speech"
    );
    assert!(state.notebook.word_speaks("fog"));
    assert_eq!(state.notices.message, None);
    assert_eq!(
        state.apply_word_speech_end(Ok(()), newer),
        WordSpeechEnd::Done
    );
}

#[test]
fn the_end_of_a_speech_clears_the_word_and_shows_an_error() {
    for (result, end, message) in [
        (Ok(()), WordSpeechEnd::Done, None),
        (
            Err(ApiError::invalid("no voice")),
            WordSpeechEnd::Failed,
            Some("The word was not spoken. no voice"),
        ),
    ] {
        let mut state = speaking("fog");
        let turn = state.notebook.speeches_asked.last();
        assert_eq!(state.apply_word_speech_end(result, turn), end);
        assert_eq!(state.notebook.speaking_word, None);
        assert_eq!(state.notices.message.as_deref(), message);
        assert_eq!(state.notices.is_error, message.is_some());
    }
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
    let said = "Removed forlorn from My Words.";
    assert_eq!(state.words_said, Some((turn, said.into())));
    let Some(second) = state.remove_words_request(1) else {
        panic!("a request for the second group");
    };
    let newer = state.apply_remove_words(&second);
    let said = "Removed 2 words of fog from My Words.";
    assert!(!state.clear_words_said(turn));
    assert_eq!(state.words_said, Some((newer, said.into())));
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
    assert_eq!(remove_words_name("forlorn", 1), "Remove forlorn");
    assert_eq!(remove_words_name("fog", 2), "Remove 2 words of fog");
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
fn a_book_is_selected_only_with_a_library_and_the_newest_choice_counts() {
    let mut state = NotebookState::default();
    assert_eq!(state.begin_select_book(BookId(1), None), None);
    assert_eq!(state.book, None);
    let [first, second] = [(); 2].map(|()| {
        let asked = state.begin_select_book(BookId(1), Some(library()));
        asked.expect("a library is open")
    });
    assert_eq!((&first.library, first.book), (&library(), BookId(1)));
    assert_eq!(state.book, Some(BookId(1)));
    assert!(!state.detail_is_current(&first));
    assert!(state.detail_is_current(&second));
}

#[test]
fn a_changed_highlight_makes_the_waiting_load_of_its_book_old() {
    for (changed, stays) in [(2, true), (1, false)] {
        let mut state = NotebookState::default();
        let asked = state.begin_select_book(BookId(1), Some(library()));
        let asked = asked.expect("a library is open");
        state.highlights_changed(BookId(changed));
        assert_eq!(state.detail_is_current(&asked), stays, "book {changed}");
    }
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
fn without_a_search_the_book_list_shows_the_books_with_highlights() {
    let thumb = PathBuf::from("/covers/1.jpg");
    let mut first = row(1);
    first.thumb_path = Some(thumb.clone());
    first.highlights = 14;
    first.notes = 3;
    let mut second = row(2);
    second.highlights = 1;
    second.notes = 1;
    let state = NotebookState {
        books: vec![first, second, row(3)],
        ..NotebookState::default()
    };
    assert_eq!(state.book_row_count(), 3);
    assert_eq!(
        state.book_row(0),
        Some(NotebookBookRow {
            id: BookId(1),
            title: "Book 1",
            thumb: Some(&thumb),
            line: "14 highlights · 3 notes".into(),
        })
    );
    let line = |index| state.book_row(index).map(|row| row.line);
    assert_eq!(line(1).as_deref(), Some("1 highlight · 1 note"));
    assert_eq!(line(2).as_deref(), Some("0 highlights"));
    assert_eq!(line(3), None);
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
fn the_hits_keep_the_book_that_the_notebook_shows_or_select_the_first() {
    let both = || vec![hits(1, &["a"]), hits(2, &["b"])];
    for (book, found, select) in [
        (Some(2), both(), None),
        (Some(9), both(), Some(1)),
        (None, both(), Some(1)),
        (Some(2), vec![], None),
    ] {
        let mut state = NotebookState {
            book: book.map(BookId),
            ..NotebookState::default()
        };
        let turn = state.search.begin("fog").expect("a search runs");
        let count = found.len();
        assert_eq!(
            state.apply_hits(found, "fog".into(), turn),
            SearchApplied::Shown {
                select: select.map(BookId)
            },
            "the Notebook shows {book:?}, {count} books have hits"
        );
        state.search.begin("mist");
        assert_eq!(
            state.apply_hits(vec![hits(5, &["c"])], "fog".into(), turn),
            SearchApplied::Stale
        );
        assert_eq!(state.search.results().map(<[_]>::len), Some(count));
    }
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
fn opening_a_book_selects_it_and_only_a_guest_reads_privately() {
    for level in [None, Some(Level::Guest)] {
        let mut state = ViewState::default();
        state.library.current = Some(library());
        if level.is_some() {
            state.server.connection.target = Target::AnotherMac {
                address: "192.168.1.20:7313".into(),
            };
            state.server.connection.state = LinkState::Connected;
            state.server.connection.level = level;
        }
        let private = level.is_some();
        assert_eq!(
            state.begin_open_book_at(BookId(1)),
            OpenBookStart::Open {
                library: library(),
                private,
            }
        );
        assert_eq!(state.book.selected, Some(BookId(1)));
        assert_eq!(state.book.private_reading, private);
    }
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
    let none_yet = "No highlights yet. Highlight in the reader, or sync a device.";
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
