use gpui::{Entity, size};

use super::without_frames_tests::{
    CHAPTERS, PARAGRAPH_STEP, PARAGRAPHS, Reads, WORDS, hear, opened, path_of, speak,
};
use super::*;
use ryn_view::reader::flow::Place;
use ryn_view::reader::model::SpreadRef;

const CHAPTER: u32 = 1;
const LAST_CHAPTER: u32 = CHAPTERS - 1;
const WORD: u32 = 380;
const NEXT_WORD: u32 = 300;

#[derive(Debug, Clone, Copy)]
enum NewLayout {
    LargerText,
    NarrowerWindow,
}

struct Opened<'a> {
    backend: Arc<Reads>,
    reader: Entity<ReaderView>,
    cx: &'a mut gpui::VisualTestContext,
}

impl Opened<'_> {
    fn act(&mut self, act: impl FnOnce(&mut ReaderView, &mut Context<ReaderView>)) {
        self.reader.update(self.cx, act);
        self.settle();
    }

    fn settle(&mut self) {
        for _ in 0..4 {
            hear(&self.reader, self.cx);
            self.cx.simulate_next_frame();
            self.cx.update(|window, _| window.refresh());
        }
        self.cx.executor().advance_clock(Duration::from_secs(1));
        self.cx.run_until_parked();
    }

    fn set(&mut self, change: impl FnOnce(&mut ReaderSettings)) {
        self.act(|reader, cx| {
            let mut settings = reader.model.doc.settings;
            change(&mut settings);
            reader.set_settings(settings, cx);
        });
    }

    fn lay_out(&mut self, new: NewLayout) {
        match new {
            NewLayout::LargerText => self.set(|settings| settings.font_size = Some(26.0)),
            NewLayout::NarrowerWindow => self.resize(700.0, 800.0),
        }
    }

    fn resize(&mut self, width: f32, height: f32) {
        self.cx.simulate_resize(size(px(width), px(height)));
        self.settle();
    }

    fn shows(&mut self, chapter: u32, word: u32) -> bool {
        let sentence = word * 5..word * 5 + 4;
        self.reader.read_with(self.cx, |reader, _| {
            reader.shows_sentence(chapter, &sentence)
        })
    }

    fn spread(&mut self) -> SpreadRef {
        self.reader
            .read_with(self.cx, |reader, _| reader.model.place.spread)
    }

    fn column_place(&mut self) -> Place {
        self.reader
            .read_with(self.cx, |reader, _| reader.model.column_place())
    }

    /// `current_offset` can give a place that is not in the line at the top.
    fn is_at_the_top(&mut self, chapter: u32, word: u32) -> bool {
        self.reader.read_with(self.cx, |reader, _| {
            let line = reader.model.column().place_of(chapter, word * 5);
            line == Some(reader.model.column_place())
        })
    }
}

/// `go` shows the word in the view Pages, in the middle of a page. Then the view is Scroll.
fn from_pages_to_scroll(
    cx: &mut gpui::TestAppContext,
    chapter: u32,
    go: impl FnOnce(&mut Opened<'_>),
    test: impl FnOnce(&mut Opened<'_>),
) {
    let settings = ReaderSettings {
        view: ReadingView::Pages,
        page_turn: PageTurn::None,
        ..ReaderSettings::default()
    };
    let backend = Arc::new(Reads::default());
    let (screen, cx) = opened(cx, backend.clone(), settings);
    let reader = screen.read_with(cx, |screen, _| screen.reader.clone());
    let mut opened = Opened {
        backend,
        reader,
        cx,
    };
    go(&mut opened);
    assert_eq!(opened.spread(), SpreadRef { chapter, page: 0 });
    assert!(opened.shows(chapter, WORD));
    opened.set(|settings| settings.view = ReadingView::Scroll);
    assert!(
        opened.is_at_the_top(chapter, WORD),
        "the word is at the top"
    );
    test(&mut opened);
}

fn the_voice_stays_on_the_page(cx: &mut gpui::TestAppContext, new: NewLayout) {
    let back_to_voice = |opened: &mut Opened<'_>| {
        speak(&opened.backend, 0, 0);
        let voice = opened.backend.voice.lock().unwrap().clone();
        opened.act(|reader, cx| {
            reader.model.listen.begin_open();
            reader.model.listen.state = voice;
            reader.poll_listening(cx);
        });
        opened.act(|reader, cx| reader.go_to(LAST_CHAPTER, 0, cx));
        speak(&opened.backend, CHAPTER, WORD);
        opened.settle();
        opened.act(|reader, cx| reader.back_to_voice(cx));
    };
    from_pages_to_scroll(cx, CHAPTER, back_to_voice, |opened| {
        opened.lay_out(new);
        assert!(opened.shows(CHAPTER, WORD), "the voice");
        let rest = (WORD..PARAGRAPHS * WORDS).map(|word| (CHAPTER, word));
        let next = (0..=NEXT_WORD).map(|word| (CHAPTER + 1, word));
        let steps = rest
            .step_by(PARAGRAPH_STEP)
            .chain(next.step_by(PARAGRAPH_STEP));
        for (chapter, word) in steps {
            speak(&opened.backend, chapter, word);
            hear(&opened.reader, opened.cx);
        }
        opened.settle();
        assert!(opened.shows(CHAPTER + 1, NEXT_WORD), "the voice reads on");
        let place = opened.column_place();
        assert_eq!(place.chapter, CHAPTER + 1);
        let top = opened
            .reader
            .read_with(opened.cx, |reader, _| reader.model.column().offset(place));
        let stored = opened.backend.stored.lock().unwrap().clone().unwrap();
        let shown = (path_of(place.chapter), top);
        assert_eq!((stored.chapter, Some(stored.offset)), shown);
    });
}

#[gpui::test]
fn a_larger_text_after_back_to_voice_keeps_the_voice_on_the_page(cx: &mut gpui::TestAppContext) {
    the_voice_stays_on_the_page(cx, NewLayout::LargerText);
}

#[gpui::test]
fn a_narrower_window_after_back_to_voice_keeps_the_voice_on_the_page(
    cx: &mut gpui::TestAppContext,
) {
    the_voice_stays_on_the_page(cx, NewLayout::NarrowerWindow);
}

fn after_a_jump(cx: &mut gpui::TestAppContext, chapter: u32, test: impl FnOnce(&mut Opened<'_>)) {
    let jump = |opened: &mut Opened<'_>| {
        opened.act(|reader, cx| reader.go_to(chapter, WORD * 5, cx));
    };
    from_pages_to_scroll(cx, chapter, jump, test);
}

fn the_place_of_the_jump_stays_at_the_top(cx: &mut gpui::TestAppContext, new: NewLayout) {
    after_a_jump(cx, CHAPTER, |opened| {
        opened.lay_out(new);
        assert!(opened.is_at_the_top(CHAPTER, WORD));
    });
}

#[gpui::test]
fn a_larger_text_after_a_jump_keeps_its_place_at_the_top(cx: &mut gpui::TestAppContext) {
    the_place_of_the_jump_stays_at_the_top(cx, NewLayout::LargerText);
}

#[gpui::test]
fn a_narrower_window_after_a_jump_keeps_its_place_at_the_top(cx: &mut gpui::TestAppContext) {
    the_place_of_the_jump_stays_at_the_top(cx, NewLayout::NarrowerWindow);
}

#[gpui::test]
fn a_higher_then_a_lower_window_shows_the_place_of_the_jump_again(cx: &mut gpui::TestAppContext) {
    after_a_jump(cx, LAST_CHAPTER, |opened| {
        for _ in 0..3 {
            opened.resize(1024.0, 1500.0);
            assert!(!opened.is_at_the_top(LAST_CHAPTER, WORD), "the last screen");
            opened.resize(1024.0, 420.0);
            assert!(opened.is_at_the_top(LAST_CHAPTER, WORD));
        }
    });
}

#[gpui::test]
fn a_higher_then_a_lower_window_after_a_larger_text_shows_the_end_of_a_book_that_was_read(
    cx: &mut gpui::TestAppContext,
) {
    let last = (LAST_CHAPTER, PARAGRAPHS * WORDS - 1);
    after_a_jump(cx, last.0, |opened| {
        for _ in 0..10 {
            opened.act(ReaderView::next_page);
        }
        opened.lay_out(NewLayout::LargerText);
        opened.resize(1024.0, 1500.0);
        opened.resize(1024.0, 420.0);
        assert!(opened.shows(last.0, last.1), "the last word");
        let percent = opened
            .reader
            .read_with(opened.cx, |reader, _| reader.percent());
        assert_eq!(percent, 100);
    });
}

#[gpui::test]
fn back_shows_the_place_that_the_view_scroll_showed_before_the_look(cx: &mut gpui::TestAppContext) {
    after_a_jump(cx, CHAPTER, |opened| {
        opened.act(|reader, cx| {
            reader.keep_place(LAST_CHAPTER, 0, cx);
            reader.go_to(LAST_CHAPTER, 0, cx);
        });
        assert!(!opened.shows(CHAPTER, WORD), "the look");
        opened.act(ReaderView::go_back);
        assert!(opened.is_at_the_top(CHAPTER, WORD));
    });
}
