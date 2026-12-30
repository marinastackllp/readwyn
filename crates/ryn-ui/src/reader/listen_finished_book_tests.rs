use super::page_follows_tests::{LAST, LAST_CHAPTER, Listening, VIEWS, in_view, listening_to};
use super::without_frames_tests::{PARAGRAPHS, Reads, WORDS, hear, opened_at, path_of, speak};
use super::*;
use ryn_view::reader::continuous::PicturePlace;
use ryn_view::reader::keyselect::{CaretMove, KeyStep};

pub(super) fn use_lower_window(listening: &mut Listening<'_>) {
    let window = gpui::size(px(1024.0), px(420.0));
    listening.cx.simulate_resize(window);
    hear(&listening.reader, listening.cx);
}

pub(super) fn use_larger_text(listening: &mut Listening<'_>) {
    listening.set(|settings| settings.font_size = Some(30.0));
}

const NEW_LAYOUTS: [fn(&mut Listening<'_>); 2] = [use_lower_window, use_larger_text];

fn turn_to_the_end(listening: &mut Listening<'_>) {
    listening.act(|reader, cx| reader.go_to_end_of_book(true, cx));
    listening.act(ReaderView::previous_page);
    listening.act(ReaderView::next_page);
}

pub(super) fn place_stored_at_quit(listening: &mut Listening<'_>) -> Option<(String, u32)> {
    let place = |reader: &mut ReaderView, _: &mut Context<ReaderView>| reader.model.place_at_end();
    if let Some(last) = listening.reader.update(listening.cx, place) {
        last.store(&*listening.backend).unwrap();
    }
    listening.stored()
}

fn assert_read(listening: &mut Listening<'_>, end: u32, what: &str) {
    assert_eq!(listening.percent(), 100, "{what}");
    let stored = Some((path_of(LAST_CHAPTER), end));
    assert_eq!(place_stored_at_quit(listening), stored, "{what}: the quit");
}

#[gpui::test]
fn a_new_layout_does_not_unread_a_book_that_the_voice_turned_to_its_end(
    cx: &mut gpui::TestAppContext,
) {
    for turn in [PageTurn::None, PageTurn::Slide] {
        for new_layout in NEW_LAYOUTS {
            let settings = ReaderSettings {
                page_turn: turn,
                ..in_view(ReadingView::Pages)
            };
            let start = (LAST_CHAPTER, 360);
            listening_to(cx, Reads::default(), settings, start, |listening| {
                listening.hear(LAST_CHAPTER, 600);
                assert_read(
                    listening,
                    (LAST + 1) * 5,
                    "the voice turned to the last page",
                );
                new_layout(listening);
                for word in (601..LAST).step_by(20) {
                    listening.hear(LAST_CHAPTER, word);
                    assert!(listening.shows(LAST_CHAPTER, word), "the page follows");
                    assert_read(listening, (LAST + 1) * 5, "the voice reads on");
                }
            });
        }
    }
}

fn a_new_layout_does_not_unread_a_book_that_the_user_finished(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    for new_layout in NEW_LAYOUTS {
        let start = (LAST_CHAPTER, 360);
        listening_to(cx, Reads::default(), in_view(view), start, |listening| {
            turn_to_the_end(listening);
            assert_eq!(
                listening.percent(),
                100,
                "{view:?}: the user turned to the end"
            );
            let start = listening.reader.update(listening.cx, |reader, _| {
                reader.model.listen.restart_follow();
                reader.shown_ranges()[0].1.start.div_ceil(5)
            });
            listening.hear(LAST_CHAPTER, start);
            new_layout(listening);
            for word in (start + 1..LAST).step_by(20) {
                listening.hear(LAST_CHAPTER, word);
                assert!(listening.shows(LAST_CHAPTER, word), "{view:?}: {word}");
                assert_read(listening, (LAST + 1) * 5, "the voice reads on");
            }
        });
    }
}

#[gpui::test]
fn a_new_layout_does_not_unread_a_book_that_the_user_finished_before_listen_in_the_view_pages(
    cx: &mut gpui::TestAppContext,
) {
    a_new_layout_does_not_unread_a_book_that_the_user_finished(cx, ReadingView::Pages);
}

#[gpui::test]
fn a_new_layout_does_not_unread_a_book_that_the_user_finished_before_listen_in_the_view_scroll(
    cx: &mut gpui::TestAppContext,
) {
    a_new_layout_does_not_unread_a_book_that_the_user_finished(cx, ReadingView::Scroll);
}

#[gpui::test]
fn a_new_layout_does_not_unread_a_book_with_a_short_last_chapter_in_the_view_scroll(
    cx: &mut gpui::TestAppContext,
) {
    let last = 2 * WORDS - 1;
    for new_layout in NEW_LAYOUTS {
        let book = Reads {
            short: Some((LAST_CHAPTER, 2)),
            ..Reads::default()
        };
        let settings = in_view(ReadingView::Scroll);
        let start = (LAST_CHAPTER - 1, LAST - 60);
        listening_to(cx, book, settings, start, |listening| {
            turn_to_the_end(listening);
            assert_eq!(listening.percent(), 100, "the user scrolled to the end");
            listening.reader.update(listening.cx, |reader, _| {
                reader.model.listen.restart_follow();
            });
            listening.hear(LAST_CHAPTER - 1, LAST);
            new_layout(listening);
            for word in (0..=last).step_by(7) {
                listening.hear(LAST_CHAPTER, word);
                assert!(listening.shows(LAST_CHAPTER, word), "the page follows");
                assert_read(listening, (last + 1) * 5, "the voice reads on");
            }
        });
    }
}

#[gpui::test]
fn a_move_back_of_the_user_lowers_the_place_of_a_finished_book(cx: &mut gpui::TestAppContext) {
    let start = (LAST_CHAPTER, 360);
    let moves: [fn(&mut Listening<'_>); 3] = [
        |listening| listening.act(ReaderView::previous_page),
        |listening| listening.act(|reader, cx| reader.go_to(1, 0, cx)),
        |listening| listening.hear(LAST_CHAPTER, 0),
    ];
    for view in VIEWS {
        for (index, move_back) in moves.into_iter().enumerate() {
            listening_to(cx, Reads::default(), in_view(view), start, |listening| {
                listening.hear(LAST_CHAPTER, 600);
                listening.hear(LAST_CHAPTER, LAST);
                assert_eq!(listening.percent(), 100, "{view:?}");
                use_lower_window(listening);
                move_back(listening);
                assert!(listening.percent() < 100, "{view:?}: move {index}");
            });
        }
    }
}

#[gpui::test]
fn back_to_a_voice_far_before_the_end_lowers_the_place(cx: &mut gpui::TestAppContext) {
    for view in VIEWS {
        listening_to(cx, Reads::default(), in_view(view), (1, 0), |listening| {
            turn_to_the_end(listening);
            assert_eq!(listening.percent(), 100, "{view:?}");
            listening.hear(1, 10);
            assert!(
                listening.is_away() && listening.percent() == 100,
                "{view:?}"
            );
            listening.act(ReaderView::back_to_voice);
            assert!(
                listening.shows(1, 10) && listening.percent() < 50,
                "{view:?}"
            );
        });
    }
}

#[gpui::test]
fn each_animated_turn_of_the_voice_keeps_a_finished_book(cx: &mut gpui::TestAppContext) {
    let settings = ReaderSettings {
        page_turn: PageTurn::Slide,
        ..in_view(ReadingView::Pages)
    };
    let start = (LAST_CHAPTER, 360);
    listening_to(cx, Reads::default(), settings, start, |listening| {
        listening.hear(LAST_CHAPTER, 440);
        use_lower_window(listening);
        let page = |listening: &mut Listening<'_>| {
            listening.reader.read_with(listening.cx, |reader, _| {
                let next = reader.model.next_spread().map(|next| next.page);
                (reader.model.place.spread.page, next)
            })
        };
        let mut turns = 0;
        for word in (441..LAST).step_by(5) {
            let (_, next) = page(listening);
            listening.hear(LAST_CHAPTER, word);
            turns += u32::from(Some(page(listening).0) == next);
            assert_read(listening, (LAST + 1) * 5, "the voice reads on");
        }
        assert!(turns > 2, "{turns} turns");
    });
}

#[gpui::test]
fn a_move_forward_of_the_user_keeps_a_finished_book(cx: &mut gpui::TestAppContext) {
    let start = (LAST_CHAPTER, 360);
    for view in VIEWS {
        for turn in [PageTurn::None, PageTurn::Slide] {
            let settings = ReaderSettings {
                page_turn: turn,
                ..in_view(view)
            };
            listening_to(cx, Reads::default(), settings, start, |listening| {
                turn_to_the_end(listening);
                listening.act(ReaderView::stop_listening);
                use_lower_window(listening);
                use_larger_text(listening);
                let what = format!("{view:?}, {turn:?}");
                assert!(!listening.shows(LAST_CHAPTER, LAST), "{what}: more pages");
                listening.act(ReaderView::next_page);
                assert!(
                    !listening.shows(LAST_CHAPTER, LAST),
                    "{what}: before the end"
                );
                assert_read(listening, (LAST + 1) * 5, &what);
            });
        }
    }
}

#[gpui::test]
fn a_new_start_of_the_sentence_keeps_a_finished_book(cx: &mut gpui::TestAppContext) {
    let sentence = LAST - 79..LAST + 1;
    let start = (LAST_CHAPTER, 360);
    for view in VIEWS {
        listening_to(cx, Reads::default(), in_view(view), start, |listening| {
            listening.hear_from_to(LAST_CHAPTER, 360, sentence.start);
            listening.hear_in(LAST_CHAPTER, sentence.clone(), LAST);
            assert_eq!(listening.percent(), 100, "{view:?}: the last word");
            use_lower_window(listening);
            use_larger_text(listening);
            let first = sentence.start;
            assert!(listening.first_shown() < (LAST_CHAPTER, first), "{view:?}");
            assert!(!listening.shows(LAST_CHAPTER, first), "{view:?}");
            listening.hear_in(LAST_CHAPTER, sentence.clone(), first);
            assert!(listening.shows(LAST_CHAPTER, first), "{view:?}");
            assert_read(listening, (LAST + 1) * 5, "the sentence starts again");
        });
    }
}

#[gpui::test]
fn back_to_a_voice_on_the_last_word_finishes_the_book(cx: &mut gpui::TestAppContext) {
    let start = (LAST_CHAPTER, 360);
    for view in VIEWS {
        listening_to(cx, Reads::default(), in_view(view), start, |listening| {
            listening.hear_from_to(LAST_CHAPTER, 360, LAST);
            listening.act(|reader, cx| reader.go_to(1, 0, cx));
            assert!(listening.percent() < 100, "{view:?}: the user moved back");
            listening.act(ReaderView::back_to_voice);
            assert_read(listening, (LAST + 1) * 5, "the voice reads the last word");
        });
    }
}

#[gpui::test]
fn only_the_word_that_finishes_the_book_settles_the_page_again(cx: &mut gpui::TestAppContext) {
    let start = (LAST_CHAPTER, 360);
    for view in VIEWS {
        listening_to(cx, Reads::default(), in_view(view), start, |listening| {
            listening.hear_from_to(LAST_CHAPTER, 360, LAST - 1);
            assert_eq!(listening.percent(), 100, "{view:?}");
            let settles = listening.reader.update(listening.cx, |reader, _| {
                reader.model.hear(LAST_CHAPTER, Some(LAST * 5));
                reader.model.settle(true)
            });
            assert!(!settles, "{view:?}");
        });
    }
}

fn finish_and_show_an_earlier_page(listening: &mut Listening<'_>) {
    turn_to_the_end(listening);
    listening.act(ReaderView::stop_listening);
    assert_eq!(listening.percent(), 100, "the user turned to the end");
    use_lower_window(listening);
    use_larger_text(listening);
}

fn read_line(listening: &mut Listening<'_>, word: u32, puts_caret: bool) {
    listening.act(|reader, cx| reader.reach(LAST_CHAPTER, word * 5, puts_caret, cx));
    assert!(listening.shows(LAST_CHAPTER, word), "the line shows");
}

/// Orca puts its caret on each line, VoiceOver does not.
const CARETS: [bool; 2] = [true, false];

#[gpui::test]
fn a_screen_reader_that_reads_on_after_a_new_layout_keeps_a_finished_book(
    cx: &mut gpui::TestAppContext,
) {
    let start = (LAST_CHAPTER, 360);
    for (view, puts_caret) in VIEWS.into_iter().flat_map(|v| CARETS.map(|c| (v, c))) {
        listening_to(cx, Reads::default(), in_view(view), start, |listening| {
            finish_and_show_an_earlier_page(listening);
            let ahead = LAST - 40;
            let reach = listening.reader.read_with(listening.cx, |reader, _| {
                let shown = reader.shown_ranges();
                reader.model.reach(LAST_CHAPTER, ahead * 5, &shown)
            });
            let what = format!("{view:?}, puts the caret: {puts_caret}");
            assert_eq!(reach, Reach::Go, "{what}: the line is far");
            read_line(listening, ahead, puts_caret);
            assert_read(listening, (LAST + 1) * 5, &what);
            read_line(listening, 0, puts_caret);
            assert!(listening.percent() < 100, "{what}: a reading back");
        });
    }
}

type Change = fn(&mut ReaderView, &mut Context<ReaderView>);

fn larger_text(reader: &mut ReaderView, cx: &mut Context<ReaderView>) {
    let mut settings = reader.model.doc.settings;
    settings.font_size = Some(30.0);
    reader.set_settings(settings, cx);
}

fn note_of_another_device(reader: &mut ReaderView, cx: &mut Context<ReaderView>) {
    let pages = &reader.model.pages;
    let read = pages.chapter_reads[&LAST_CHAPTER];
    let mut chapter = ryn_api::RenderChapter::clone(&pages.chapters[&LAST_CHAPTER]);
    chapter.highlights.push(ryn_api::PlacedHighlight {
        id: "note".into(),
        start: 30,
        end: 35,
        color: ryn_api::HighlightColor::Yellow,
        note: Some("A note".into()),
    });
    reader.keep_chapter(LAST_CHAPTER, read, chapter);
    let layouts = &reader.model.pages.layouts;
    assert!(!layouts.contains_key(&LAST_CHAPTER), "the note moves lines");
    cx.notify();
}

const CHANGES: [(&str, Change); 3] = [
    ("larger text", larger_text),
    ("a note", note_of_another_device),
    ("a note, then larger text", |reader, cx| {
        note_of_another_device(reader, cx);
        larger_text(reader, cx);
    }),
];

#[derive(Clone, Copy)]
struct Reading {
    view: ReadingView,
    change: (&'static str, Change),
    word: u32,
    puts_caret: bool,
}

fn read_before_the_new_layout(listening: &mut Listening<'_>, reading: Reading) {
    let Reading {
        view,
        change: (change, act),
        word,
        puts_caret,
    } = reading;
    assert_eq!(listening.percent(), 100, "the book is finished");
    let line = LAST - 40;
    assert!(listening.shows(LAST_CHAPTER, line), "the page of the end");
    read_line(listening, line, puts_caret);
    // The end of `act` draws the new layout: the reading must be in the same `act`.
    listening.act(|reader, cx| {
        act(reader, cx);
        reader.reach(LAST_CHAPTER, word * 5, puts_caret, cx);
    });
    let what = format!("{view:?}, {change}, puts the caret: {puts_caret}, the word {word}");
    if word > line {
        assert_read(listening, (LAST + 1) * 5, &what);
    } else {
        assert!(listening.percent() < 100, "{what}");
    }
}

fn each_reading_before_the_new_layout(mut read: impl FnMut(Reading)) {
    for view in VIEWS {
        for change in CHANGES {
            for puts_caret in CARETS {
                for word in [LAST - 39, 0] {
                    read(Reading {
                        view,
                        change,
                        word,
                        puts_caret,
                    });
                }
            }
        }
    }
}

#[gpui::test]
fn a_screen_reader_that_reads_on_before_the_new_layout_shows_keeps_a_finished_book(
    cx: &mut gpui::TestAppContext,
) {
    let start = (LAST_CHAPTER, 360);
    each_reading_before_the_new_layout(|reading| {
        let settings = in_view(reading.view);
        listening_to(cx, Reads::default(), settings, start, |listening| {
            turn_to_the_end(listening);
            listening.act(ReaderView::stop_listening);
            read_before_the_new_layout(listening, reading);
        });
    });
}

fn finished_book_that_opens_again(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
    test: impl FnOnce(&mut Listening<'_>),
) {
    let end = (LAST_CHAPTER, (LAST + 1) * 5);
    book_that_opens_at(cx, Reads::default(), view, end, test);
}

fn book_that_opens_at(
    cx: &mut gpui::TestAppContext,
    book: Reads,
    view: ReadingView,
    (chapter, offset): (u32, u32),
    test: impl FnOnce(&mut Listening<'_>),
) {
    let place = ryn_api::ReadingPosition {
        chapter: path_of(chapter),
        offset,
    };
    let backend = Arc::new(book);
    *backend.stored.lock().unwrap() = Some(place.clone());
    let (screen, cx) = opened_at(cx, backend.clone(), in_view(view), Some(place));
    let reader = screen.read_with(cx, |screen, _| screen.reader.clone());
    test(&mut Listening {
        backend,
        reader,
        cx,
    });
}

#[gpui::test]
fn a_screen_reader_that_reads_on_before_the_new_layout_shows_keeps_a_finished_book_that_opens_again(
    cx: &mut gpui::TestAppContext,
) {
    each_reading_before_the_new_layout(|reading| {
        finished_book_that_opens_again(cx, reading.view, |listening| {
            read_before_the_new_layout(listening, reading);
        });
    });
}

#[derive(Clone, Copy)]
struct OldLine {
    view: ReadingView,
    turn: PageTurn,
    new_layout: fn(&mut Listening<'_>),
    puts_caret: bool,
}

const VOICE_OVER_IN_SCROLL: OldLine = OldLine {
    view: ReadingView::Scroll,
    turn: PageTurn::None,
    new_layout: use_lower_window,
    puts_caret: false,
};

const ORCA_IN_PAGES: OldLine = OldLine {
    view: ReadingView::Pages,
    turn: PageTurn::Slide,
    new_layout: use_larger_text,
    puts_caret: true,
};

fn after_a_new_layout(
    cx: &mut gpui::TestAppContext,
    old: OldLine,
    test: impl FnOnce(&mut Listening<'_>, u32),
) {
    finished_book_that_opens_again(cx, old.view, |listening| {
        listening.set(|settings| settings.page_turn = old.turn);
        let (chapter, first) = listening.first_shown();
        assert_eq!(chapter, LAST_CHAPTER);
        let line = first + 2;
        read_line(listening, line, old.puts_caret);
        (old.new_layout)(listening);
        assert!(listening.first_shown() > (LAST_CHAPTER, line + 1));
        assert_eq!(listening.percent(), 100, "no move");
        test(listening, line);
    });
}

fn end_turn(listening: &mut Listening<'_>) {
    listening.act(ReaderView::finish_turn);
}

fn read_word(listening: &mut Listening<'_>, word: u32, puts_caret: bool) {
    listening.act(|reader, cx| reader.reach(LAST_CHAPTER, word * 5, puts_caret, cx));
}

fn a_reading_on_keeps_a_finished_book(cx: &mut gpui::TestAppContext, old: OldLine) {
    after_a_new_layout(cx, old, |listening, line| {
        for word in line + 1..line + 4 {
            read_word(listening, word, old.puts_caret);
        }
        end_turn(listening);
        assert!(listening.shows(LAST_CHAPTER, line + 3));
        assert_read(listening, (LAST + 1) * 5, "the reading goes on");
        listening.act(ReaderView::previous_page);
        end_turn(listening);
        assert!(listening.percent() < 100, "a move back of the user");
    });
}

#[gpui::test]
fn a_reading_on_from_a_line_that_a_lower_window_moved_away_keeps_a_finished_book(
    cx: &mut gpui::TestAppContext,
) {
    a_reading_on_keeps_a_finished_book(cx, VOICE_OVER_IN_SCROLL);
}

#[gpui::test]
fn a_reading_on_from_a_line_that_a_larger_text_moved_away_keeps_a_finished_book(
    cx: &mut gpui::TestAppContext,
) {
    a_reading_on_keeps_a_finished_book(cx, ORCA_IN_PAGES);
}

#[gpui::test]
fn a_reading_back_from_a_line_that_a_new_layout_moved_away_lowers_a_finished_book(
    cx: &mut gpui::TestAppContext,
) {
    after_a_new_layout(cx, ORCA_IN_PAGES, |listening, line| {
        read_word(listening, line - 1, true);
        end_turn(listening);
        assert!(listening.percent() < 100);
    });
}

fn a_reading_from_the_old_line_lowers_a_finished_book(
    cx: &mut gpui::TestAppContext,
    old: OldLine,
    user_moves: Change,
) {
    after_a_new_layout(cx, old, |listening, line| {
        listening.act(user_moves);
        assert!(listening.first_shown() > (LAST_CHAPTER, line + 1));
        read_word(listening, line + 1, old.puts_caret);
        end_turn(listening);
        assert!(listening.percent() < 100);
    });
}

#[gpui::test]
fn a_reading_from_an_old_line_after_two_turns_lowers_a_finished_book(
    cx: &mut gpui::TestAppContext,
) {
    a_reading_from_the_old_line_lowers_a_finished_book(cx, ORCA_IN_PAGES, |reader, cx| {
        reader.previous_page(cx);
        reader.finish_turn(cx);
        reader.next_page(cx);
        reader.finish_turn(cx);
    });
}

#[gpui::test]
fn a_reading_from_an_old_line_after_a_jump_lowers_a_finished_book(cx: &mut gpui::TestAppContext) {
    a_reading_from_the_old_line_lowers_a_finished_book(cx, VOICE_OVER_IN_SCROLL, |reader, cx| {
        reader.go_to(LAST_CHAPTER, LAST * 5, cx);
    });
}

#[gpui::test]
fn a_reading_from_an_old_line_after_a_key_moved_the_caret_lowers_a_finished_book(
    cx: &mut gpui::TestAppContext,
) {
    a_reading_from_the_old_line_lowers_a_finished_book(cx, ORCA_IN_PAGES, |reader, _| {
        let caret = reader.model.move_caret(KeyStep::LineEnd);
        assert_eq!(caret, CaretMove::Moved);
    });
}

/// The app can end without a quit: the place must be stored while the page shows 100 %.
#[gpui::test]
fn a_scroll_up_and_down_at_the_end_stores_the_end(cx: &mut gpui::TestAppContext) {
    let start = (LAST_CHAPTER, 360);
    let settings = in_view(ReadingView::Scroll);
    listening_to(cx, Reads::default(), settings, start, |listening| {
        listening.act(ReaderView::stop_listening);
        listening.act(|reader, cx| reader.go_to_end_of_book(true, cx));
        let end = Some((path_of(LAST_CHAPTER), (LAST + 1) * 5));
        assert_ne!(listening.stored(), end, "a jump does not read the book");
        listening.act(|reader, cx| {
            reader.scroll_by(-100.0, cx);
            reader.scroll_by(200.0, cx);
        });
        assert_end_is_stored(listening, (LAST + 1) * 5);
    });
}

#[gpui::test]
fn a_scroll_back_on_the_page_that_settled_stores_the_lower_place(cx: &mut gpui::TestAppContext) {
    let start = (LAST_CHAPTER, 1800);
    book_that_opens_at(
        cx,
        Reads::default(),
        ReadingView::Pages,
        start,
        |listening| {
            turn_to_the_end(listening);
            use_lower_window(listening);
            listening.set(|settings| settings.view = ReadingView::Scroll);
            assert_eq!(listening.percent(), 100, "no move");
            listening.act(|reader, cx| {
                reader.scroll_by(-60.0, cx);
            });
            assert!(listening.percent() < 100);
            let end = (path_of(LAST_CHAPTER), (LAST + 1) * 5);
            assert!(listening.stored() < Some(end));
        },
    );
}

#[gpui::test]
fn a_scroll_up_and_down_in_a_last_chapter_that_is_a_picture_stores_the_end(
    cx: &mut gpui::TestAppContext,
) {
    let only_a_picture = Reads {
        short: Some((LAST_CHAPTER, 0)),
        ..Reads::default()
    };
    let start = (LAST_CHAPTER - 1, 3060);
    book_that_opens_at(
        cx,
        only_a_picture,
        ReadingView::Scroll,
        start,
        |listening| {
            listening.act(|reader, cx| reader.go_to_end_of_book(true, cx));
            use_lower_window(listening);
            listening.act(|reader, cx| {
                reader.scroll_by(-100.0, cx);
                reader.scroll_by(200.0, cx);
            });
            assert_end_is_stored(listening, 0);
        },
    );
}

#[gpui::test]
fn page_up_and_page_down_before_two_tall_pictures_at_the_end_store_the_end(
    cx: &mut gpui::TestAppContext,
) {
    let two_pictures = Reads {
        pictures: Some((LAST_CHAPTER, PARAGRAPHS, 2)),
        ..Reads::default()
    };
    let end = (LAST + 1) * 5;
    let start = (LAST_CHAPTER, end - 1);
    book_that_opens_at(cx, two_pictures, ReadingView::Scroll, start, |listening| {
        listening.act(|reader, cx| reader.go_to_end_of_book(true, cx));
        listening.act(|reader, cx| {
            reader.previous_page(cx);
            reader.next_page(cx);
        });
        assert_end_is_stored(listening, end);
    });
}

fn assert_end_is_stored(listening: &mut Listening<'_>, end: u32) {
    listening.act(|_, cx| cx.notify());
    assert_eq!(listening.percent(), 100);
    assert_eq!(listening.stored(), Some((path_of(LAST_CHAPTER), end)));
}

#[gpui::test]
fn a_voice_that_starts_far_before_the_end_reads_a_finished_book_again(
    cx: &mut gpui::TestAppContext,
) {
    for view in VIEWS {
        finished_book_that_opens_again(cx, view, |listening| {
            speak(&listening.backend, 1, 100);
            let voice = listening.backend.voice.lock().unwrap().clone();
            listening.act(|reader, cx| {
                reader.model.listen.begin_open();
                reader.model.listen.state = voice;
                reader.poll_listening(cx);
            });
            assert!(listening.shows(1, 100), "{view:?}: the page follows");
            let stored = listening.stored().map(|(path, _)| path);
            assert_eq!(stored, Some(path_of(1)), "{view:?}");
        });
    }
}

#[gpui::test]
fn a_reading_that_ends_a_turn_back_lowers_the_place_of_a_finished_book(
    cx: &mut gpui::TestAppContext,
) {
    let settings = ReaderSettings {
        page_turn: PageTurn::Slide,
        ..in_view(ReadingView::Pages)
    };
    let start = (LAST_CHAPTER, 360);
    listening_to(cx, Reads::default(), settings, start, |listening| {
        finish_and_show_an_earlier_page(listening);
        listening.act(|reader, cx| {
            reader.previous_page(cx);
            assert!(reader.is_turning());
            reader.reach(LAST_CHAPTER, (LAST - 40) * 5, true, cx);
        });
        assert!(listening.percent() < 100);
    });
}

/// The last spread is text and a picture, and a new layout shows only its text.
fn finish_before_a_picture(listening: &mut Listening<'_>, view: ReadingView) {
    for size in 14..24 {
        listening.set(|settings| settings.font_size = Some(size as f32));
        turn_to_the_end(listening);
        let start = listening.reader.read_with(listening.cx, |reader, _| {
            reader.model.current_offset().expect("a page")
        });
        if start <= LAST * 5 {
            assert_eq!(listening.percent(), 100, "the user turned to the end");
            listening.set(|settings| *settings = in_view(view));
            use_lower_window(listening);
            return use_larger_text(listening);
        }
    }
    panic!("each last spread starts with the picture");
}

#[gpui::test]
fn a_screen_reader_that_goes_on_to_a_picture_keeps_a_finished_book(cx: &mut gpui::TestAppContext) {
    let start = (LAST_CHAPTER, 360);
    for view in VIEWS {
        let book = Reads {
            pictures: Some((LAST_CHAPTER, PARAGRAPHS, 1)),
            ..Reads::default()
        };
        let settings = in_view(ReadingView::Pages);
        listening_to(cx, book, settings, start, |listening| {
            listening.act(ReaderView::stop_listening);
            finish_before_a_picture(listening, view);
            let pages = |listening: &mut Listening<'_>| {
                listening.reader.read_with(listening.cx, |reader, _| {
                    let page = reader.model.place.spread.page;
                    (page, reader.layout(LAST_CHAPTER).unwrap().pages.len())
                })
            };
            let (page, count) = pages(listening);
            let picture = PicturePlace {
                page: count - 1,
                number: 0,
            };
            listening.act(|reader, cx| {
                let reach = reader.model.reach_picture(LAST_CHAPTER, picture);
                assert_eq!(reach, Reach::Go, "{view:?}: the picture is far");
                reader.reach_picture(LAST_CHAPTER, picture, cx);
            });
            assert!(pages(listening).0 > page, "{view:?}: the picture shows");
            assert_read(listening, (LAST + 1) * 5, &format!("{view:?}"));
        });
    }
}
