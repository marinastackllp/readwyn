use super::page_follows_tests::{
    LAST, LAST_CHAPTER, Listening, VIEWS, in_each_view, in_view, listening_to,
};
use super::without_frames_tests::{PARAGRAPHS, Reads, WORDS, hear, opened_at, path_of, speak};
use super::*;
use ryn_view::reader::continuous::{CursorAt, PicturePlace};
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

pub(super) fn turn_to_the_end(listening: &mut Listening<'_>) {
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

fn a_new_layout_does_not_unread_a_book_that_the_voice_turned_to_its_end(
    cx: &mut gpui::TestAppContext,
    turn: PageTurn,
) {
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
            for word in [601, LAST - 1] {
                listening.hear(LAST_CHAPTER, word);
                assert!(listening.shows(LAST_CHAPTER, word), "the page follows");
                assert_read(listening, (LAST + 1) * 5, "the voice reads on");
            }
        });
    }
}

#[gpui::test]
fn a_new_layout_does_not_unread_a_book_that_the_voice_turned_to_its_end_without_an_animation(
    cx: &mut gpui::TestAppContext,
) {
    a_new_layout_does_not_unread_a_book_that_the_voice_turned_to_its_end(cx, PageTurn::None);
}

#[gpui::test]
fn a_new_layout_does_not_unread_a_book_that_the_voice_turned_to_its_end_with_an_animation(
    cx: &mut gpui::TestAppContext,
) {
    a_new_layout_does_not_unread_a_book_that_the_voice_turned_to_its_end(cx, PageTurn::Slide);
}

fn a_voice_reads_a_book_that_the_user_finished(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
    new_layout: fn(&mut Listening<'_>),
) {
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
        for word in [start + 1, (start + LAST) / 2, LAST - 1] {
            listening.hear(LAST_CHAPTER, word);
            assert!(listening.shows(LAST_CHAPTER, word), "{view:?}: {word}");
            assert_read(listening, (LAST + 1) * 5, "the voice reads on");
        }
    });
}

fn a_lower_window_does_not_unread_a_book_that_the_user_finished_before_listen(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    a_voice_reads_a_book_that_the_user_finished(cx, view, use_lower_window);
}

in_each_view!(a_lower_window_does_not_unread_a_book_that_the_user_finished_before_listen);

fn a_larger_text_does_not_unread_a_book_that_the_user_finished_before_listen(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    a_voice_reads_a_book_that_the_user_finished(cx, view, use_larger_text);
}

in_each_view!(a_larger_text_does_not_unread_a_book_that_the_user_finished_before_listen);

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
            for word in [0, last / 2, last] {
                listening.hear(LAST_CHAPTER, word);
                assert!(listening.shows(LAST_CHAPTER, word), "the page follows");
                assert_read(listening, (last + 1) * 5, "the voice reads on");
            }
        });
    }
}

fn a_move_back_lowers_the_place_of_a_finished_book(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
    moves: &[fn(&mut Listening<'_>)],
) {
    let start = (LAST_CHAPTER, 360);
    for (index, move_back) in moves.iter().enumerate() {
        listening_to(cx, Reads::default(), in_view(view), start, |listening| {
            listening.hear(LAST_CHAPTER, LAST);
            assert_eq!(listening.percent(), 100, "{view:?}");
            use_lower_window(listening);
            move_back(listening);
            assert!(listening.percent() < 100, "{view:?}: move {index}");
        });
    }
}

fn a_move_back_of_the_user_lowers_the_place_of_a_finished_book(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    let moves: [fn(&mut Listening<'_>); 2] = [
        |listening| listening.act(ReaderView::previous_page),
        |listening| listening.act(|reader, cx| reader.go_to(1, 0, cx)),
    ];
    a_move_back_lowers_the_place_of_a_finished_book(cx, view, &moves);
}

in_each_view!(a_move_back_of_the_user_lowers_the_place_of_a_finished_book);

fn a_voice_that_goes_back_lowers_the_place_of_a_finished_book(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    let goes_back = |listening: &mut Listening<'_>| listening.hear(LAST_CHAPTER, 0);
    a_move_back_lowers_the_place_of_a_finished_book(cx, view, &[goes_back]);
}

in_each_view!(a_voice_that_goes_back_lowers_the_place_of_a_finished_book);

fn back_to_a_voice_far_before_the_end_lowers_the_place(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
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

in_each_view!(back_to_a_voice_far_before_the_end_lowers_the_place);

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
        for word in (441..LAST).step_by(15) {
            let (_, next) = page(listening);
            listening.hear(LAST_CHAPTER, word);
            turns += u32::from(Some(page(listening).0) == next);
            assert_read(listening, (LAST + 1) * 5, "the voice reads on");
        }
        assert!(turns > 2, "{turns} turns");
    });
}

fn a_move_forward_keeps_a_finished_book(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
    turn: PageTurn,
) {
    let start = (LAST_CHAPTER, 360);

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

fn a_move_forward_of_the_user_keeps_a_finished_book(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    a_move_forward_keeps_a_finished_book(cx, view, PageTurn::None);
}

in_each_view!(a_move_forward_of_the_user_keeps_a_finished_book);

fn an_animated_move_forward_of_the_user_keeps_a_finished_book(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    a_move_forward_keeps_a_finished_book(cx, view, PageTurn::Slide);
}

in_each_view!(an_animated_move_forward_of_the_user_keeps_a_finished_book);

fn a_new_start_of_the_sentence_keeps_a_finished_book(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    let sentence = LAST - 79..LAST + 1;
    let start = (LAST_CHAPTER, 360);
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

in_each_view!(a_new_start_of_the_sentence_keeps_a_finished_book);

fn back_to_a_voice_on_the_last_word_finishes_the_book(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    let start = (LAST_CHAPTER, 360);
    listening_to(cx, Reads::default(), in_view(view), start, |listening| {
        listening.hear_from_to(LAST_CHAPTER, 360, LAST);
        listening.act(|reader, cx| reader.go_to(1, 0, cx));
        assert!(listening.percent() < 100, "{view:?}: the user moved back");
        listening.act(ReaderView::back_to_voice);
        assert_read(listening, (LAST + 1) * 5, "the voice reads the last word");
    });
}

in_each_view!(back_to_a_voice_on_the_last_word_finishes_the_book);

#[gpui::test]
fn only_the_word_that_finishes_the_book_settles_the_page_again(cx: &mut gpui::TestAppContext) {
    let start = (LAST_CHAPTER, 360);
    for view in VIEWS {
        listening_to(cx, Reads::default(), in_view(view), start, |listening| {
            listening.hear_from_to(LAST_CHAPTER, 360, LAST - 1);
            assert_end_is_stored(listening, (LAST + 1) * 5);
            let settles = listening.reader.update(listening.cx, |reader, _| {
                reader
                    .model
                    .hear(LAST_CHAPTER, LAST * 5 - 4, Some(LAST * 5));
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

/// Orca puts its caret on each line, VoiceOver does not.
fn read_line(listening: &mut Listening<'_>, word: u32, puts_caret: bool) {
    listening.act(|reader, cx| reader.reach(LAST_CHAPTER, word * 5, puts_caret, cx));
    assert!(listening.shows(LAST_CHAPTER, word), "the line shows");
}

fn a_screen_reader_that_reads_on_after_a_new_layout_keeps_a_finished_book(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    let start = (LAST_CHAPTER, 360);
    // `read_on_and_back` has the opposite caret for each view.
    let puts_caret = view == ReadingView::Scroll;
    listening_to(cx, Reads::default(), in_view(view), start, |listening| {
        finish_and_show_an_earlier_page(listening);
        let ahead = LAST - 40;
        let reach = listening.reader.read_with(listening.cx, |reader, _| {
            let shown = reader.shown_ranges();
            let by = ReadBy::ScreenReader;
            reader.model.reach(LAST_CHAPTER, ahead * 5, &shown, by)
        });
        let what = format!("{view:?}, puts the caret: {puts_caret}");
        assert_eq!(reach, Reach::Go, "{what}: the line is far");
        read_line(listening, ahead, puts_caret);
        assert_read(listening, (LAST + 1) * 5, &what);
        read_line(listening, 0, !puts_caret);
        assert!(listening.percent() < 100, "{what}: a reading back");
    });
}

in_each_view!(a_screen_reader_that_reads_on_after_a_new_layout_keeps_a_finished_book);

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
    let start = 30 + 50 * chapter.highlights.len() as u32;
    chapter.highlights.push(ryn_api::PlacedHighlight {
        id: format!("note {start}"),
        start,
        end: start + 5,
        color: ryn_api::HighlightColor::Yellow,
        note: Some("A note".into()),
    });
    reader.keep_chapter(LAST_CHAPTER, read, chapter);
    let layouts = &reader.model.pages.layouts;
    assert!(!layouts.contains_key(&LAST_CHAPTER), "the note moves lines");
    cx.notify();
}

fn note_and_larger_text(reader: &mut ReaderView, cx: &mut Context<ReaderView>) {
    note_of_another_device(reader, cx);
    larger_text(reader, cx);
}

const LINE_AT_THE_CHANGE: u32 = LAST - 40;
const READS_ON: u32 = LINE_AT_THE_CHANGE + 1;
const READS_BACK: u32 = 0;

fn read_before_the_new_layout(
    listening: &mut Listening<'_>,
    change: Change,
    word: u32,
    puts_caret: bool,
) {
    assert_eq!(listening.percent(), 100, "the book is finished");
    assert!(
        listening.shows(LAST_CHAPTER, LINE_AT_THE_CHANGE),
        "the page of the end"
    );
    read_line(listening, LINE_AT_THE_CHANGE, puts_caret);
    // The end of `act` draws the new layout: the reading must be in the same `act`.
    listening.act(|reader, cx| {
        change(reader, cx);
        reader.reach(LAST_CHAPTER, word * 5, puts_caret, cx);
    });
    let what = format!("puts the caret: {puts_caret}, the word {word}");
    if word > LINE_AT_THE_CHANGE {
        assert_read(listening, (LAST + 1) * 5, &what);
    } else {
        assert!(listening.percent() < 100, "{what}");
    }
}

fn finished_book_that_opens_again(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
    test: impl FnOnce(&mut Listening<'_>),
) {
    let end = (LAST_CHAPTER, (LAST + 1) * 5);
    book_that_opens_at(cx, Reads::default(), view, end, test);
}

pub(super) fn book_that_opens_at(
    cx: &mut gpui::TestAppContext,
    book: Reads,
    view: ReadingView,
    (chapter, offset): (u32, u32),
    test: impl FnOnce(&mut Listening<'_>),
) {
    let place = ryn_api::ReadingPosition::new(path_of(chapter), offset);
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

fn read_on_and_back(listening: &mut Listening<'_>, view: ReadingView, change: Change) {
    let puts_caret = view == ReadingView::Pages;
    read_before_the_new_layout(listening, change, READS_ON, puts_caret);
    listening.set(|settings| settings.font_size = None);
    read_before_the_new_layout(listening, change, READS_BACK, !puts_caret);
}

fn read_a_book_that_the_user_finished(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
    change: Change,
) {
    let start = (LAST_CHAPTER, 360);
    listening_to(cx, Reads::default(), in_view(view), start, |listening| {
        turn_to_the_end(listening);
        listening.act(ReaderView::stop_listening);
        read_on_and_back(listening, view, change);
    });
}

fn read_a_finished_book_that_opens_again(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
    change: Change,
) {
    finished_book_that_opens_again(cx, view, |listening| {
        read_on_and_back(listening, view, change);
    });
}

fn a_reading_on_before_a_larger_text_shows_keeps_a_finished_book(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    read_a_book_that_the_user_finished(cx, view, larger_text);
}

in_each_view!(a_reading_on_before_a_larger_text_shows_keeps_a_finished_book);

fn a_reading_on_before_a_note_shows_keeps_a_finished_book(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    read_a_book_that_the_user_finished(cx, view, note_of_another_device);
}

in_each_view!(a_reading_on_before_a_note_shows_keeps_a_finished_book);

fn a_reading_on_before_a_note_and_a_larger_text_show_keeps_a_finished_book(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    read_a_book_that_the_user_finished(cx, view, note_and_larger_text);
}

in_each_view!(a_reading_on_before_a_note_and_a_larger_text_show_keeps_a_finished_book);

fn a_reading_on_before_a_larger_text_shows_keeps_a_finished_book_that_opens_again(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    read_a_finished_book_that_opens_again(cx, view, larger_text);
}

in_each_view!(a_reading_on_before_a_larger_text_shows_keeps_a_finished_book_that_opens_again);

fn a_reading_on_before_a_note_shows_keeps_a_finished_book_that_opens_again(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    read_a_finished_book_that_opens_again(cx, view, note_of_another_device);
}

in_each_view!(a_reading_on_before_a_note_shows_keeps_a_finished_book_that_opens_again);

fn a_reading_on_before_a_note_and_a_larger_text_show_keeps_a_finished_book_that_opens_again(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    read_a_finished_book_that_opens_again(cx, view, note_and_larger_text);
}

in_each_view!(
    a_reading_on_before_a_note_and_a_larger_text_show_keeps_a_finished_book_that_opens_again
);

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
    let end = only_a_picture.end(LAST_CHAPTER);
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
            assert_end_is_stored(listening, end);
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
    let end = two_pictures.end(LAST_CHAPTER);
    let start = (LAST_CHAPTER, LAST * 5);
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
        listening.act(|reader, cx| reader.go_to_end_of_book(true, cx));
        let start = listening.reader.read_with(listening.cx, |reader, _| {
            reader.model.current_offset().expect("a page")
        });
        if start <= LAST * 5 {
            turn_to_the_end(listening);
            assert_eq!(listening.percent(), 100, "the user turned to the end");
            listening.set(|settings| *settings = in_view(view));
            use_lower_window(listening);
            return use_larger_text(listening);
        }
    }
    panic!("each last spread starts with the picture");
}

fn a_screen_reader_that_goes_on_to_a_picture_keeps_a_finished_book(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    let start = (LAST_CHAPTER, 360);
    let book = Reads {
        pictures: Some((LAST_CHAPTER, PARAGRAPHS, 1)),
        ..Reads::default()
    };
    let end = book.end(LAST_CHAPTER);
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
        let picture = CursorAt::Picture(PicturePlace {
            page: count - 1,
            number: 0,
        });
        listening.act(|reader, cx| {
            let reach = reader.model.reach_at(LAST_CHAPTER, picture, &[]);
            assert_eq!(reach, Reach::Go, "{view:?}: the picture is far");
            reader.reach_at(LAST_CHAPTER, picture, false, cx);
        });
        assert!(pages(listening).0 > page, "{view:?}: the picture shows");
        assert_read(listening, end, &format!("{view:?}"));
    });
}

in_each_view!(a_screen_reader_that_goes_on_to_a_picture_keeps_a_finished_book);
