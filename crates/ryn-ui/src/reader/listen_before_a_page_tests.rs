use super::page_follows_tests::{LAST_CHAPTER, Listening, in_each_view, in_view};
use super::without_frames_tests::{PARAGRAPHS, Reads, WORDS, opened_with, pass, path_of};
use super::*;
use ryn_api::ListenState;

type Act = fn(&mut ReaderView, &mut Context<ReaderView>);

const RETRY: Duration = Duration::from_secs(7);

fn finished_book<'a>(
    cx: &'a mut gpui::TestAppContext,
    book: Reads,
    view: ReadingView,
    before_a_frame: impl FnOnce(&mut ReaderView, &mut Context<ReaderView>),
) -> Listening<'a> {
    let end = ryn_api::ReadingPosition {
        chapter: path_of(LAST_CHAPTER),
        offset: end_of(&book),
    };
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

fn end_of(book: &Reads) -> u32 {
    book.short.map_or(PARAGRAPHS, |(_, count)| count) * WORDS * 5
}

fn answers(book: &Reads) {
    *book.voice.lock().unwrap() = ListenState {
        status: ListenStatus::Preparing,
        ..ListenState::default()
    };
}

/// The starts that the backend got: the place and the voice.
fn starts(listening: &Listening<'_>) -> Vec<((String, u32), Option<String>)> {
    let starts = listening.backend.starts.lock().unwrap();
    let start = |asked: &ryn_api::ListenRequest| {
        let from = (asked.from.chapter.clone(), asked.from.offset);
        (from, asked.voice.clone())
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
            reader.model.listen.next_start_voice = chosen;
            reader.toggle_listen(cx);
        });
        let listening = &mut listening;
        starts_once_at_the_top(listening, voice);

        let (chapter, offset) = top(listening);
        listening.hear(chapter, offset.div_ceil(5) + 10);
        assert_eq!(listening.percent(), 100, "{short:?}: the voice reads");
        listening.act(ReaderView::toggle_listen);
        listening.act(ReaderView::close_book);
        assert!(listening.stored().is_none_or(|at| Some(at) == end));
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
            reader.toggle_listen(cx);
            act(reader, cx);
        });
        assert_eq!(starts(&listening).len(), count, "{what}");
        let open = |reader: &ReaderView, _: &gpui::App| reader.model.listen.open;
        let is_open = listening.reader.read_with(listening.cx, open);
        assert_eq!(is_open, count == 1, "{what}");
    }
}

fn the_voice_waits_for_a_last_chapter_that_fails_to_load(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    let book = Reads::default();
    *book.failing.lock().unwrap() = Some(LAST_CHAPTER);
    let mut listening = finished_book(cx, book, view, ReaderView::toggle_listen);
    let listening = &mut listening;
    listening.act(ReaderView::play_pause);
    listening.act(|reader, cx| reader.listen_control(ListenControl::Speed(1.5), cx));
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
