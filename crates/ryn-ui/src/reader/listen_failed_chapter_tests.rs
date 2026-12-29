use gpui::Entity;
use ryn_api::ReadingPosition;

use super::without_frames_tests::{
    CHAPTERS, PARAGRAPHS, Reads, WORDS, hear, opened_at, path_of, speak,
};
use super::*;

const LAST_WORD: u32 = PARAGRAPHS * WORDS - 1;

struct Listening<'a> {
    backend: Arc<Reads>,
    reader: Entity<ReaderView>,
    cx: &'a mut gpui::VisualTestContext,
}

impl Listening<'_> {
    fn stored(&self) -> Option<(String, u32)> {
        let stored = self.backend.stored.lock().unwrap().clone();
        stored.map(|place| (place.chapter, place.offset))
    }

    fn quit(&mut self) {
        let last = self
            .reader
            .update(self.cx, |reader, _| reader.model.place_at_end());
        if let Some(last) = last {
            last.store(&*self.backend).unwrap();
        }
    }

    fn load(&mut self, chapter: u32) {
        *self.backend.failing.lock().unwrap() = None;
        for _ in 0..200 {
            hear(&self.reader, self.cx);
            let loaded = self.reader.read_with(self.cx, |reader, _| {
                reader.model.pages.layouts.contains_key(&chapter)
            });
            if loaded {
                self.cx.executor().advance_clock(Duration::from_secs(1));
                self.cx.run_until_parked();
                return;
            }
        }
        panic!("chapter {chapter} does not load");
    }
}

/// The book opens at a chapter whose load fails, and the voice reads on in it to `word`.
fn heard_during_a_failed_load(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
    (chapter, from, word): (u32, u32, u32),
    test: impl FnOnce(&mut Listening<'_>),
) {
    let settings = ReaderSettings {
        view,
        page_turn: PageTurn::None,
        ..ReaderSettings::default()
    };
    let backend = Arc::new(Reads::default());
    *backend.failing.lock().unwrap() = Some(chapter);
    let position = ReadingPosition {
        chapter: path_of(chapter),
        offset: from * 5,
    };
    let (screen, cx) = opened_at(cx, backend.clone(), settings, Some(position));
    let reader = screen.read_with(cx, |screen, _| screen.reader.clone());
    speak(&backend, chapter, from);
    reader.update(cx, |reader, cx| {
        reader.model.listen.begin_open();
        reader.model.listen.state = backend.voice.lock().unwrap().clone();
        reader.poll_listening(cx);
    });
    hear(&reader, cx);
    for heard in (from..word).step_by(10).chain([word]) {
        speak(&backend, chapter, heard);
        hear(&reader, cx);
    }
    let mut listening = Listening {
        backend,
        reader,
        cx,
    };
    assert_eq!(listening.stored(), None, "{view:?}: no page shows yet");
    test(&mut listening);
}

const IN_THE_MIDDLE: (u32, u32, u32) = (1, 100, 560);
const TO_THE_LAST_WORD: (u32, u32, u32) = (CHAPTERS - 1, 200, LAST_WORD);

fn a_quit_stores_the_word(cx: &mut gpui::TestAppContext, heard: (u32, u32, u32)) {
    for view in [ReadingView::Pages, ReadingView::Scroll] {
        heard_during_a_failed_load(cx, view, heard, |listening| {
            listening.quit();
            let word = (path_of(heard.0), heard.2 * 5);
            assert_eq!(listening.stored(), Some(word), "{view:?}");
        });
    }
}

#[gpui::test]
fn a_quit_stores_the_place_of_the_voice_in_a_chapter_that_does_not_load(
    cx: &mut gpui::TestAppContext,
) {
    a_quit_stores_the_word(cx, IN_THE_MIDDLE);
}

#[gpui::test]
fn a_quit_stores_the_last_word_of_the_book_in_a_chapter_that_does_not_load(
    cx: &mut gpui::TestAppContext,
) {
    a_quit_stores_the_word(cx, TO_THE_LAST_WORD);
}

fn the_load_stores_the_page_of_the_voice(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
    heard: (u32, u32, u32),
) {
    heard_during_a_failed_load(cx, view, heard, |listening| {
        let (chapter, from, word) = heard;
        listening.load(chapter);
        let (percent, top) = listening.reader.read_with(listening.cx, |reader, _| {
            assert!(
                reader.shows_sentence(chapter, &(word * 5..word * 5 + 4)),
                "{view:?}: the page of the voice"
            );
            (reader.percent(), reader.model.current_offset().unwrap())
        });
        assert!(top > from * 5, "{view:?}: the page starts at {top}");
        let (place, share) = if heard == TO_THE_LAST_WORD {
            (LAST_WORD * 5 + 4, 100)
        } else {
            let share = |reader: &ReaderView, _: &gpui::App| reader.model.percent_at(chapter, top);
            (top, listening.reader.read_with(listening.cx, share))
        };
        let page = Some((path_of(chapter), place));
        assert_eq!(listening.stored(), page, "{view:?}: after the load");
        assert_eq!(percent, share, "{view:?}: the percent");
        listening.quit();
        assert_eq!(listening.stored(), page, "{view:?}: after the quit");
    });
}

#[gpui::test]
fn the_load_stores_the_page_of_the_voice_in_the_view_pages(cx: &mut gpui::TestAppContext) {
    the_load_stores_the_page_of_the_voice(cx, ReadingView::Pages, IN_THE_MIDDLE);
}

#[gpui::test]
fn the_load_stores_the_line_of_the_voice_in_the_view_scroll(cx: &mut gpui::TestAppContext) {
    the_load_stores_the_page_of_the_voice(cx, ReadingView::Scroll, IN_THE_MIDDLE);
}

#[gpui::test]
fn the_load_stores_the_last_page_of_the_voice_in_the_view_pages(cx: &mut gpui::TestAppContext) {
    the_load_stores_the_page_of_the_voice(cx, ReadingView::Pages, TO_THE_LAST_WORD);
}

#[gpui::test]
fn the_load_stores_the_last_screen_of_the_voice_in_the_view_scroll(cx: &mut gpui::TestAppContext) {
    the_load_stores_the_page_of_the_voice(cx, ReadingView::Scroll, TO_THE_LAST_WORD);
}
