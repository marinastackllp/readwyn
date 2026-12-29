use gpui::Entity;

use super::without_frames_tests::{
    CHAPTERS, PARAGRAPH_STEP, PARAGRAPHS, Reads, WORDS, hear, opened, path_of, speak,
};
use super::*;

const CHAPTER_WORDS: u32 = PARAGRAPHS * WORDS;
const LAST: u32 = CHAPTER_WORDS - 1;

struct Listening<'a> {
    backend: Arc<Reads>,
    reader: Entity<ReaderView>,
    cx: &'a mut gpui::VisualTestContext,
}

impl Listening<'_> {
    fn hear(&mut self, chapter: u32, word: u32) {
        speak(&self.backend, chapter, word);
        hear(&self.reader, self.cx);
    }

    fn start_load(&mut self, chapter: u32) {
        self.reader.update(self.cx, |reader, _| {
            let pages = &mut reader.model.pages;
            pages.chapters.remove(&chapter);
            pages.layouts.remove(&chapter);
            pages.paginators.remove(&chapter);
            pages.loading.insert(chapter);
        });
    }

    fn end_load(&mut self, chapter: u32) {
        self.reader.update(self.cx, |reader, _| {
            reader.model.pages.loading.remove(&chapter);
        });
        hear(&self.reader, self.cx);
    }

    fn shows(&mut self, chapter: u32, word: u32) -> bool {
        self.reader.read_with(self.cx, |reader, _| {
            reader.shows_sentence(chapter, &(word * 5..word * 5 + 4))
        })
    }

    fn stored_place_shows(&mut self) -> bool {
        self.cx.executor().advance_clock(Duration::from_secs(1));
        self.cx.run_until_parked();
        let stored = self.backend.stored.lock().unwrap().clone();
        self.reader.read_with(self.cx, |reader, _| {
            stored.is_some_and(|place| {
                reader.shown_ranges().into_iter().any(|(chapter, range)| {
                    path_of(chapter) == place.chapter
                        && (range.start..=range.end).contains(&place.offset)
                })
            })
        })
    }

    fn act(&mut self, act: impl FnOnce(&mut ReaderView, &mut Context<ReaderView>)) {
        self.reader.update(self.cx, act);
        hear(&self.reader, self.cx);
    }
}

fn listening(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
    test: impl FnOnce(&mut Listening<'_>),
) {
    let settings = ReaderSettings {
        view,
        page_turn: PageTurn::None,
        ..ReaderSettings::default()
    };
    let backend = Arc::new(Reads::default());
    let (screen, cx) = opened(cx, backend.clone(), settings);
    let reader = screen.read_with(cx, |screen, _| screen.reader.clone());
    speak(&backend, 0, 0);
    reader.update(cx, |reader, cx| {
        reader.model.listen.begin_open();
        reader.model.listen.state = backend.voice.lock().unwrap().clone();
        reader.poll_listening(cx);
    });
    let mut listening = Listening {
        backend,
        reader,
        cx,
    };
    for word in (0..CHAPTER_WORDS).step_by(PARAGRAPH_STEP) {
        listening.hear(0, word);
    }
    listening.hear(0, LAST);
    assert!(listening.shows(0, LAST), "{view:?}: the voice starts");
    test(&mut listening);
}

fn the_page_follows_after_a_slow_load(cx: &mut gpui::TestAppContext, view: ReadingView) {
    listening(cx, view, |listening| {
        listening.start_load(1);
        let heard = CHAPTER_WORDS * 3 / 4;
        for word in (0..=heard).step_by(PARAGRAPH_STEP) {
            listening.hear(1, word);
        }
        listening.end_load(1);
        assert!(listening.shows(1, heard), "{view:?}: the page of the load");
        assert!(!listening.shows(1, 0), "{view:?}: more than one page");
        assert!(listening.stored_place_shows(), "{view:?}: the stored place");
        for (chapter, from) in [(1, heard), (2, 0)] {
            for word in (from..CHAPTER_WORDS).step_by(PARAGRAPH_STEP) {
                listening.hear(chapter, word);
                assert!(
                    listening.shows(chapter, word),
                    "{view:?}: chapter {chapter}, word {word}"
                );
            }
        }
        assert!(listening.stored_place_shows(), "{view:?}: the stored place");
    });
}

#[gpui::test]
fn the_page_follows_the_voice_after_a_chapter_that_loads_slowly(cx: &mut gpui::TestAppContext) {
    the_page_follows_after_a_slow_load(cx, ReadingView::Pages);
}

#[gpui::test]
fn the_column_follows_the_voice_after_a_chapter_that_loads_slowly(cx: &mut gpui::TestAppContext) {
    the_page_follows_after_a_slow_load(cx, ReadingView::Scroll);
}

#[gpui::test]
fn the_page_follows_the_voice_through_a_chapter_that_never_loads(cx: &mut gpui::TestAppContext) {
    listening(cx, ReadingView::Pages, |listening| {
        listening.start_load(1);
        for word in (0..CHAPTER_WORDS).step_by(PARAGRAPH_STEP) {
            listening.hear(1, word);
        }
        for word in (0..CHAPTER_WORDS).step_by(PARAGRAPH_STEP) {
            listening.hear(2, word);
            assert!(listening.shows(2, word), "word {word}");
        }
        assert!(listening.stored_place_shows());
    });
}

#[gpui::test]
fn a_voice_that_reads_on_closes_no_panel_while_the_chapter_loads(cx: &mut gpui::TestAppContext) {
    listening(cx, ReadingView::Pages, |listening| {
        listening.start_load(1);
        listening.hear(1, 0);
        listening.act(|reader, cx| reader.toggle_panel(ReaderPanel::Settings, cx));
        listening.hear(1, 10);
        listening.reader.read_with(listening.cx, |reader, _| {
            assert_eq!(reader.panels.panel, Some(ReaderPanel::Settings));
        });
    });
}

fn the_page_stays(
    cx: &mut gpui::TestAppContext,
    turn_away: impl FnOnce(&mut Listening<'_>),
    (chapter, word): (u32, u32),
) {
    listening(cx, ReadingView::Pages, |listening| {
        listening.start_load(1);
        listening.hear(1, 0);
        listening.hear(1, 10);
        turn_away(listening);
        for word in (CHAPTER_WORDS / 2..CHAPTER_WORDS).step_by(PARAGRAPH_STEP) {
            listening.hear(1, word);
        }
        listening.end_load(1);
        listening.hear(1, LAST);
        assert!(listening.shows(chapter, word), "the page left the user");
        assert!(!listening.shows(1, LAST));
        assert!(listening.stored_place_shows());
    });
}

#[gpui::test]
fn the_page_stays_where_the_user_turned_back_to_during_the_load(cx: &mut gpui::TestAppContext) {
    let back = |listening: &mut Listening<'_>| listening.act(ReaderView::previous_page);
    the_page_stays(cx, back, (0, LAST));
}

#[gpui::test]
fn the_page_stays_where_the_user_jumped_to_during_the_load(cx: &mut gpui::TestAppContext) {
    let last = CHAPTERS - 1;
    let jump =
        |listening: &mut Listening<'_>| listening.act(|reader, cx| reader.go_to(last, 0, cx));
    the_page_stays(cx, jump, (last, 0));
}

#[gpui::test]
fn the_page_stays_where_the_user_jumped_to_in_the_chapter_that_loads(
    cx: &mut gpui::TestAppContext,
) {
    let jump = |listening: &mut Listening<'_>| listening.act(|reader, cx| reader.go_to(1, 0, cx));
    the_page_stays(cx, jump, (1, 0));
}

#[gpui::test]
fn the_page_stays_at_a_slow_chapter_that_the_user_opened(cx: &mut gpui::TestAppContext) {
    listening(cx, ReadingView::Pages, |listening| {
        listening.hear(1, 0);
        listening.start_load(3);
        listening.act(|reader, cx| reader.go_to(3, 0, cx));
        for word in (10..CHAPTER_WORDS).step_by(PARAGRAPH_STEP) {
            listening.hear(1, word);
        }
        listening.end_load(3);
        listening.hear(1, LAST);
        assert!(listening.shows(3, 0));
        assert!(listening.stored_place_shows());
    });
}
