use super::finished_book_tests::{place_stored_at_quit, use_larger_text, use_lower_window};
use super::page_follows_tests::{LAST_CHAPTER, Listening, in_each_view, in_view};
use super::without_frames_tests::{PARAGRAPHS, Reads, WORDS, opened_with, pass, path_of};
use super::*;
use ryn_api::{ListenState, ListenVoice};

pub(super) type Act = fn(&mut ReaderView, &mut Context<ReaderView>);

/// The voice of a start that the user asked to play the narration.
pub(super) const NARRATION_ONLY: &str = "narration";

const RETRY: Duration = Duration::from_secs(7);

pub(super) fn finished_book<'a>(
    cx: &'a mut gpui::TestAppContext,
    book: Reads,
    view: ReadingView,
    before_a_frame: impl FnOnce(&mut ReaderView, &mut Context<ReaderView>),
) -> Listening<'a> {
    let end = ryn_api::ReadingPosition {
        chapter: path_of(LAST_CHAPTER),
        offset: end_of(&book),
    };
    *book.stored.lock().unwrap() = Some(end.clone());
    let backend = Arc::new(book);
    let (screen, cx) = opened_with(
        cx,
        backend.clone(),
        in_view(view),
        Some(end),
        before_a_frame,
    );
    let reader = screen.read_with(cx, |screen, _| screen.reader.clone());
    pass(cx, Duration::from_secs(1));
    Listening {
        backend,
        reader,
        cx,
    }
}

pub(super) fn end_of(book: &Reads) -> u32 {
    book.short.map_or(PARAGRAPHS, |(_, count)| count) * WORDS * 5
}

pub(super) fn answers(book: &Reads) {
    *book.voice.lock().unwrap() = ListenState {
        status: ListenStatus::Preparing,
        ..ListenState::default()
    };
}

pub(super) fn starts(listening: &Listening<'_>) -> Vec<((String, u32), Option<String>)> {
    let starts = listening.backend.starts.lock().unwrap();
    let start = |asked: &ryn_api::ListenRequest| {
        let from = (asked.from.chapter.clone(), asked.from.offset);
        let voice = match &asked.voice {
            ListenVoice::OfBook => None,
            ListenVoice::Voice(id) => Some(id.clone()),
            ListenVoice::Narration => Some(NARRATION_ONLY.to_owned()),
        };
        (from, voice)
    };
    starts.iter().map(start).collect()
}

fn top(listening: &mut Listening<'_>) -> (u32, u32) {
    listening.reader.read_with(listening.cx, |reader, _| {
        assert!(reader.model.at_last_spread(), "the last page shows");
        if reader.scrolls() {
            reader.model.first_line_in_view().expect("a line")
        } else {
            let chapter = reader.model.place.spread.chapter;
            (chapter, reader.model.current_offset().expect("a page"))
        }
    })
}

fn starts_once_at_the_top(listening: &mut Listening<'_>, voice: Option<String>) {
    let (chapter, offset) = top(listening);
    let start = ((path_of(chapter), offset), voice);
    assert_eq!(starts(listening), [start]);
}

fn listen_of_a_finished_book_starts_at_the_top_of_its_last_page(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    for (short, voice) in [
        (None, None),
        (Some((LAST_CHAPTER, 2)), Some("natural-heart".to_owned())),
    ] {
        let book = Reads {
            short,
            ..Reads::default()
        };
        answers(&book);
        let end = Some((path_of(LAST_CHAPTER), end_of(&book)));
        let chosen = voice.clone();
        let mut listening = finished_book(cx, book, view, |reader, cx| {
            reader.model.listen.voice = voice_of(chosen);
            reader.toggle_listen(cx);
        });
        let listening = &mut listening;
        starts_once_at_the_top(listening, voice);

        let (chapter, offset) = top(listening);
        listening.hear(chapter, offset.div_ceil(5) + 10);
        assert_eq!(listening.percent(), 100, "{short:?}: the voice reads");
        listening.act(ReaderView::toggle_listen);
        listening.act(ReaderView::close_book);
        assert_eq!(listening.stored(), end, "{short:?}: the close");
        assert_eq!(listening.percent(), 100, "{short:?}: the close");
        assert_eq!(starts(listening).len(), 1, "{short:?}");
    }
}

in_each_view!(listen_of_a_finished_book_starts_at_the_top_of_its_last_page);

#[gpui::test]
fn a_press_or_a_close_before_the_first_page_starts_no_voice(cx: &mut gpui::TestAppContext) {
    let cases: [(&str, Act, usize); 3] = [
        ("a press", ReaderView::toggle_listen, 0),
        ("a close", ReaderView::close_book, 0),
        (
            "two presses",
            |reader, cx| {
                reader.toggle_listen(cx);
                reader.toggle_listen(cx);
            },
            1,
        ),
    ];
    for (what, act, count) in cases {
        let book = Reads::default();
        answers(&book);
        let listening = finished_book(cx, book, ReadingView::Pages, |reader, cx| {
            reader.model.listen.voice = voice_of(heart());
            reader.toggle_listen(cx);
            act(reader, cx);
        });
        let voices: Vec<_> = starts(&listening).into_iter().map(|(_, v)| v).collect();
        assert_eq!(voices, vec![None; count], "{what}");
        let open = |reader: &ReaderView, _: &gpui::App| reader.model.listen.open;
        let is_open = listening.reader.read_with(listening.cx, open);
        assert_eq!(is_open, count == 1, "{what}");
    }
}

pub(super) fn state(listening: &mut Listening<'_>) -> (ListenStatus, f32) {
    listening.reader.read_with(listening.cx, |reader, _| {
        let state = &reader.model.listen.state;
        (state.status.clone(), state.speed)
    })
}

fn the_voice_waits_for_a_last_chapter_that_fails_to_load(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    let book = Reads::default();
    *book.failing.lock().unwrap() = Some(LAST_CHAPTER);
    let mut listening = finished_book(cx, book, view, ReaderView::toggle_listen);
    let listening = &mut listening;
    let controls: [Act; 3] = [
        |reader, cx| reader.listen_control(ListenControl::Back, cx),
        |reader, cx| reader.listen_control(ListenControl::Forward, cx),
        |reader, cx| reader.listen_control(ListenControl::Speed(1.5), cx),
    ];
    for control in controls {
        listening.act(control);
        assert_eq!(state(listening).0, ListenStatus::Preparing);
    }
    assert_eq!(state(listening).1, 1.5, "the speed that the player shows");
    assert_eq!(starts(listening), [], "no page shows");

    answers(&listening.backend);
    *listening.backend.failing.lock().unwrap() = None;
    pass(listening.cx, RETRY);
    starts_once_at_the_top(listening, None);
}

in_each_view!(the_voice_waits_for_a_last_chapter_that_fails_to_load);

#[gpui::test]
fn a_press_while_the_last_chapter_fails_to_load_stops_the_wait(cx: &mut gpui::TestAppContext) {
    let book = Reads::default();
    *book.failing.lock().unwrap() = Some(LAST_CHAPTER);
    let view = ReadingView::Pages;
    let mut listening = finished_book(cx, book, view, ReaderView::toggle_listen);
    listening.act(ReaderView::toggle_listen);
    *listening.backend.failing.lock().unwrap() = None;
    pass(listening.cx, RETRY);
    top(&mut listening);
    assert_eq!(starts(&listening), []);
}

#[gpui::test]
fn the_wait_reads_no_state_from_before_the_start(cx: &mut gpui::TestAppContext) {
    let book = Reads::default();
    answers(&book);
    let listening = finished_book(cx, book, ReadingView::Pages, |_, _| {});
    listening.reader.update(listening.cx, |reader, cx| {
        reader.model.listen.await_page();
        assert!(!reader.listen_tick(cx), "the poll of the wait ends");
    });
}

#[gpui::test]
fn a_start_that_fails_after_the_wait_prepares_no_voice(cx: &mut gpui::TestAppContext) {
    let book = Reads::default();
    *book.refuses.lock().unwrap() = true;
    let view = ReadingView::Pages;
    let mut listening = finished_book(cx, book, view, ReaderView::toggle_listen);
    assert_eq!(state(&mut listening).0, ListenStatus::Off);
    let says = |reader: &ReaderView, _: &gpui::App| reader.model.doc.notices.shown().is_some();
    assert!(listening.reader.read_with(listening.cx, says));
}

#[gpui::test]
fn listen_just_after_a_jump_starts_at_the_place_of_the_jump(cx: &mut gpui::TestAppContext) {
    let book = Reads {
        short: Some((LAST_CHAPTER, 2)),
        ..Reads::default()
    };
    answers(&book);
    let mut listening = finished_book(cx, book, ReadingView::Scroll, |_, _| {});
    listening.act(|reader, cx| {
        reader.go_to(LAST_CHAPTER, 300, cx);
        reader.toggle_listen(cx);
    });
    assert_eq!(starts(&listening), [((path_of(LAST_CHAPTER), 300), None)]);
}

fn a_new_layout_before_the_first_word_keeps_a_finished_book(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
    new_layout: fn(&mut Listening<'_>),
) {
    for from_the_book_page in [true, false] {
        let book = Reads::default();
        answers(&book);
        let end = (path_of(LAST_CHAPTER), end_of(&book));
        let mut listening = finished_book(cx, book, view, |reader, cx| {
            if from_the_book_page {
                reader.toggle_listen(cx);
            }
        });
        let listening = &mut listening;
        if !from_the_book_page {
            listening.act(ReaderView::toggle_listen);
        }
        let from = starts(listening)[0].0.1.div_ceil(5);
        new_layout(listening);
        for word in [from, from + 30] {
            listening.hear(LAST_CHAPTER, word);
            assert!(listening.shows(LAST_CHAPTER, word), "the page follows");
            assert_eq!(listening.percent(), 100, "{from_the_book_page}: {word}");
        }
        let stored = place_stored_at_quit(listening);
        assert_eq!(stored, Some(end), "{from_the_book_page}");
        listening.act(ReaderView::previous_page);
        assert!(listening.percent() < 100, "the user goes back");
    }
}

fn a_larger_text_before_the_first_word_keeps_a_finished_book(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    a_new_layout_before_the_first_word_keeps_a_finished_book(cx, view, use_larger_text);
}

in_each_view!(a_larger_text_before_the_first_word_keeps_a_finished_book);

fn a_lower_window_before_the_first_word_keeps_a_finished_book(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    a_new_layout_before_the_first_word_keeps_a_finished_book(cx, view, use_lower_window);
}

in_each_view!(a_lower_window_before_the_first_word_keeps_a_finished_book);

fn a_voice_that_comes_back_to_the_last_page_keeps_a_finished_book(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    let book = Reads::default();
    answers(&book);
    let mut listening = finished_book(cx, book, view, |_, _| {});
    let listening = &mut listening;
    let (chapter, offset) = top(listening);
    listening.act(|reader, cx| reader.jump_to(1, 300, cx));
    listening.act(|reader, cx| reader.listen_from(1, 300, cx));
    listening.act(ReaderView::go_back);
    assert_eq!(top(listening), (chapter, offset));
    listening.act(|reader, cx| reader.listen_from(chapter, offset, cx));
    use_larger_text(listening);
    listening.hear(chapter, offset.div_ceil(5));
    assert_eq!(listening.percent(), 100);
}

in_each_view!(a_voice_that_comes_back_to_the_last_page_keeps_a_finished_book);

fn in_the_wait<'a>(cx: &'a mut gpui::TestAppContext, view: ReadingView) -> Listening<'a> {
    let book = Reads::default();
    answers(&book);
    *book.failing.lock().unwrap() = Some(LAST_CHAPTER);
    finished_book(cx, book, view, |reader, cx| {
        reader.model.listen.voice = voice_of(heart());
        reader.toggle_listen(cx);
    })
}

pub(super) fn the_page_loads(listening: &mut Listening<'_>) {
    *listening.backend.failing.lock().unwrap() = None;
    pass(listening.cx, RETRY);
}

pub(super) fn emma() -> ryn_api::VoiceOption {
    ryn_api::VoiceOption {
        id: "natural-emma".into(),
        name: "Emma".into(),
        tag: "en-GB".into(),
        accent: "British".into(),
        quality: ryn_api::VoiceQuality::Natural,
        pack: "natural".into(),
        ready: true,
        prepares_ahead: false,
        min_words: 0,
    }
}

/// As the page of the book gives it.
pub(super) fn voice_of(chosen: Option<String>) -> ListenVoice {
    chosen.map_or(ListenVoice::OfBook, ListenVoice::Voice)
}

pub(super) fn heart() -> Option<String> {
    Some("natural-heart".to_owned())
}

fn a_pause_in_the_wait_holds_until_play(cx: &mut gpui::TestAppContext, view: ReadingView) {
    let mut listening = in_the_wait(cx, view);
    let listening = &mut listening;
    listening.act(ReaderView::play_pause);
    assert_eq!(state(listening).0, ListenStatus::Paused);
    the_page_loads(listening);
    assert_eq!(state(listening).0, ListenStatus::Paused);
    assert_eq!(
        starts(listening),
        [],
        "the page shows, and the voice is paused"
    );

    listening.act(ReaderView::play_pause);
    pass(listening.cx, Duration::from_secs(1));
    starts_once_at_the_top(listening, heart());
}

in_each_view!(a_pause_in_the_wait_holds_until_play);

#[gpui::test]
fn play_after_a_pause_in_the_wait_waits_again(cx: &mut gpui::TestAppContext) {
    let mut listening = in_the_wait(cx, ReadingView::Pages);
    for status in [ListenStatus::Paused, ListenStatus::Preparing] {
        listening.act(ReaderView::play_pause);
        assert_eq!(state(&mut listening).0, status);
    }
    assert_eq!(starts(&listening), []);
    the_page_loads(&mut listening);
    starts_once_at_the_top(&mut listening, heart());
}

#[gpui::test]
fn listen_after_a_pause_in_the_wait_ends_the_wait(cx: &mut gpui::TestAppContext) {
    let mut listening = in_the_wait(cx, ReadingView::Pages);
    listening.act(ReaderView::play_pause);
    assert_eq!(state(&mut listening).0, ListenStatus::Paused);
    listening.act(ReaderView::toggle_listen);
    assert_eq!(state(&mut listening).0, ListenStatus::Off);
    the_page_loads(&mut listening);
    assert_eq!(starts(&listening), []);
}

#[gpui::test]
fn listen_from_a_word_in_a_paused_wait_starts_there(cx: &mut gpui::TestAppContext) {
    for refuses in [false, true] {
        let mut listening = in_the_wait(cx, ReadingView::Pages);
        listening.act(ReaderView::play_pause);
        the_page_loads(&mut listening);
        let (chapter, offset) = top(&mut listening);
        *listening.backend.refuses.lock().unwrap() = refuses;
        listening.act(|reader, cx| {
            reader.listen_from(chapter, offset + 50, cx);
            assert!(reader.tasks.listen_poll.is_none(), "the poll of the wait");
        });
        if refuses {
            assert_eq!(state(&mut listening).0, ListenStatus::Off);
        } else {
            let start = ((path_of(chapter), offset + 50), heart());
            assert_eq!(starts(&listening), [start]);
            assert_eq!(state(&mut listening).0, ListenStatus::Preparing);
        }
    }
}

#[gpui::test]
fn the_start_takes_the_voice_that_the_user_picks_in_the_wait(cx: &mut gpui::TestAppContext) {
    for read_only in [false, true] {
        let mut listening = in_the_wait(cx, ReadingView::Pages);
        listening.act(|reader, cx| {
            reader.model.listen.read_only = read_only;
            reader.model.listen.voices = vec![emma()];
            assert_eq!(reader.voice_sets_book(), !read_only);
            reader.listen_in_voice("natural-emma".into(), cx);
        });
        the_page_loads(&mut listening);
        starts_once_at_the_top(&mut listening, Some("natural-emma".to_owned()));
    }
}
