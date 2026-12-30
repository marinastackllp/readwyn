use gpui::Entity;
use ryn_api::ReadingPosition;

use super::finished_book_tests::use_larger_text;
use super::without_frames_tests::{
    CHAPTERS, PARAGRAPH_STEP, PARAGRAPHS, Reads, Screen, WORDS, hear, opened_at, pass, path_of,
    speak,
};
use super::*;

pub(super) const CHAPTER_WORDS: u32 = PARAGRAPHS * WORDS;
pub(super) const LAST: u32 = CHAPTER_WORDS - 1;
pub(super) const LAST_CHAPTER: u32 = CHAPTERS - 1;
pub(super) const VIEWS: [ReadingView; 2] = [ReadingView::Pages, ReadingView::Scroll];

/// Makes one test for each view from `$test(cx, view)`.
macro_rules! in_each_view {
    ($test:ident) => {
        mod $test {
            use ryn_api::ReadingView;

            #[gpui::test]
            fn in_the_view_pages(cx: &mut gpui::TestAppContext) {
                super::$test(cx, ReadingView::Pages);
            }

            #[gpui::test]
            fn in_the_view_scroll(cx: &mut gpui::TestAppContext) {
                super::$test(cx, ReadingView::Scroll);
            }
        }
    };
}
pub(super) use in_each_view;

pub(super) struct Listening<'a> {
    pub(super) backend: Arc<Reads>,
    pub(super) reader: Entity<ReaderView>,
    pub(super) cx: &'a mut gpui::VisualTestContext,
}

impl Listening<'_> {
    pub(super) fn hear(&mut self, chapter: u32, word: u32) {
        speak(&self.backend, chapter, word);
        hear(&self.reader, self.cx);
    }

    pub(super) fn hear_in(&mut self, chapter: u32, sentence: std::ops::Range<u32>, word: u32) {
        speak(&self.backend, chapter, word);
        let mut voice = self.backend.voice.lock().unwrap();
        voice.word = Some(voice.start..voice.end);
        (voice.start, voice.end) = (sentence.start * 5, sentence.end * 5 - 1);
        drop(voice);
        hear(&self.reader, self.cx);
    }

    pub(super) fn hear_passage(&mut self, chapter: u32, words: std::ops::Range<u32>) {
        speak(&self.backend, chapter, words.start);
        let mut voice = self.backend.voice.lock().unwrap();
        voice.end = words.end * 5 - 1;
        voice.word = Some(voice.start..voice.end);
        voice.passage = true;
        drop(voice);
        hear(&self.reader, self.cx);
    }

    pub(super) fn voice_is(&mut self, status: ListenStatus) {
        self.backend.voice.lock().unwrap().status = status;
        hear(&self.reader, self.cx);
    }

    pub(super) fn scroll_place(&mut self) -> (u32, usize, f32) {
        self.reader.read_with(self.cx, |reader, _| {
            let place = reader.model.column_place();
            (place.chapter, place.page, place.y)
        })
    }

    pub(super) fn first_shown(&mut self) -> (u32, u32) {
        self.reader.read_with(self.cx, |reader, _| {
            let (chapter, range) = reader.shown_ranges()[0].clone();
            (chapter, range.start.div_ceil(5))
        })
    }

    pub(super) fn hear_from_to(&mut self, chapter: u32, from: u32, to: u32) {
        for word in (from..to).step_by(PARAGRAPH_STEP).chain([to]) {
            self.hear(chapter, word);
        }
    }

    pub(super) fn act(&mut self, act: impl FnOnce(&mut ReaderView, &mut Context<ReaderView>)) {
        self.reader.update(self.cx, act);
        hear(&self.reader, self.cx);
    }

    pub(super) fn set(&mut self, change: impl FnOnce(&mut ReaderSettings)) {
        self.act(|reader, cx| {
            let mut settings = reader.model.doc.settings;
            change(&mut settings);
            reader.set_settings(settings, cx);
        });
    }

    /// Runs `test` with the window covered. The page follows the voice there too, and a table of
    /// cases needs no frame for each step.
    pub(super) fn without_frames(&mut self, test: impl FnOnce(&mut Self)) {
        self.cover(true);
        test(self);
        self.cover(false);
        self.cx.run_until_parked();
    }

    fn cover(&mut self, is_covered: bool) {
        self.cx.update(|window, cx| {
            let screen = window.root::<Screen>().flatten().expect("a screen");
            screen.update(cx, |screen, cx| screen.cover(is_covered, cx));
        });
    }

    pub(super) fn start_load(&mut self, chapter: u32) {
        self.reader.update(self.cx, |reader, _| {
            let pages = &mut reader.model.pages;
            pages.chapters.remove(&chapter);
            pages.layouts.remove(&chapter);
            pages.paginators.remove(&chapter);
            pages.loading.insert(chapter);
        });
    }

    pub(super) fn end_load(&mut self, chapter: u32) {
        self.reader.update(self.cx, |reader, cx| {
            reader.model.pages.loading.remove(&chapter);
            cx.notify();
        });
        hear(&self.reader, self.cx);
        hear(&self.reader, self.cx);
    }

    pub(super) fn shows(&mut self, chapter: u32, word: u32) -> bool {
        self.reader.read_with(self.cx, |reader, _| {
            reader.shows_sentence(chapter, &(word * 5..word * 5 + 4))
        })
    }

    pub(super) fn is_away(&mut self) -> bool {
        self.reader
            .read_with(self.cx, |reader, _| reader.away_from_voice())
    }

    pub(super) fn percent(&mut self) -> u64 {
        self.reader.read_with(self.cx, |reader, _| reader.percent())
    }

    pub(super) fn stored(&mut self) -> Option<(String, u32)> {
        pass(self.cx, Duration::from_secs(1));
        let stored = self.backend.stored.lock().unwrap().clone();
        stored.map(|place| (place.chapter, place.offset))
    }

    fn stored_place_shows(&mut self) -> bool {
        let stored = self.stored();
        self.reader.read_with(self.cx, |reader, _| {
            stored.is_some_and(|(path, offset)| {
                reader.shown_ranges().into_iter().any(|(chapter, range)| {
                    path_of(chapter) == path && (range.start..=range.end).contains(&offset)
                })
            })
        })
    }

    fn is_read_to_its_end(&mut self) -> bool {
        // The layout ends before the space after the last word, and 100 % is after it.
        let end = (path_of(LAST_CHAPTER), CHAPTER_WORDS * 5);
        self.percent() == 100 && self.stored() == Some(end)
    }
}

pub(super) fn listening(
    cx: &mut gpui::TestAppContext,
    settings: ReaderSettings,
    start: (u32, u32),
    test: impl FnOnce(&mut Listening<'_>),
) {
    listening_to(cx, Reads::default(), settings, start, test);
}

pub(super) fn listening_to(
    cx: &mut gpui::TestAppContext,
    book: Reads,
    settings: ReaderSettings,
    (chapter, word): (u32, u32),
    test: impl FnOnce(&mut Listening<'_>),
) {
    let backend = Arc::new(book);
    let position = ReadingPosition {
        chapter: path_of(chapter),
        offset: word * 5,
    };
    let (screen, cx) = opened_at(cx, backend.clone(), settings, Some(position));
    let reader = screen.read_with(cx, |screen, _| screen.reader.clone());
    speak(&backend, chapter, word);
    reader.update(cx, |reader, cx| {
        reader.model.listen.begin_open();
        reader.model.listen.state = backend.voice.lock().unwrap().clone();
        reader.poll_listening(cx);
    });
    hear(&reader, cx);
    let mut listening = Listening {
        backend,
        reader,
        cx,
    };
    assert!(listening.shows(chapter, word), "the voice starts");
    test(&mut listening);
    // An open reader polls in each later case too.
    drop(screen);
    let Listening { reader, cx, .. } = listening;
    drop(reader);
    cx.update(|window, _| window.remove_window());
    cx.run_until_parked();
}

pub(super) fn in_view(view: ReadingView) -> ReaderSettings {
    ReaderSettings {
        view,
        page_turn: PageTurn::None,
        ..ReaderSettings::default()
    }
}

fn the_voice_reads_a_slow_last_chapter_to_its_end(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
    then: impl FnOnce(&mut Listening<'_>),
) {
    let start = (LAST_CHAPTER - 1, LAST - 60);
    listening(cx, in_view(view), start, |listening| {
        listening.hear(start.0, LAST);
        listening.start_load(LAST_CHAPTER);
        listening.hear_from_to(LAST_CHAPTER, 0, LAST);
        then(listening);
        listening.end_load(LAST_CHAPTER);
        assert!(listening.shows(LAST_CHAPTER, LAST), "{view:?}");
        assert!(listening.is_read_to_its_end(), "{view:?}");
    });
}

fn the_voice_finishes_a_book_whose_last_chapter_loads_after_the_last_word(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    the_voice_reads_a_slow_last_chapter_to_its_end(cx, view, |_| {});
}

in_each_view!(the_voice_finishes_a_book_whose_last_chapter_loads_after_the_last_word);

fn the_voice_finishes_a_book_whose_last_chapter_loads_after_the_user_stops_it(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    the_voice_reads_a_slow_last_chapter_to_its_end(cx, view, |listening| {
        listening.act(ReaderView::stop_listening);
    });
}

in_each_view!(the_voice_finishes_a_book_whose_last_chapter_loads_after_the_user_stops_it);

fn the_voice_finishes_a_book_whose_last_page_the_user_jumped_to(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    listening(cx, in_view(view), (LAST_CHAPTER, 300), |listening| {
        listening.act(|reader, cx| reader.go_to_end_of_book(true, cx));
        assert!(listening.shows(LAST_CHAPTER, LAST), "{view:?}: the jump");
        listening.hear_from_to(LAST_CHAPTER, 300, LAST - 60);
        assert!(!listening.is_read_to_its_end(), "{view:?}: only a jump");
        listening.hear_from_to(LAST_CHAPTER, LAST - 60, LAST);
        assert!(listening.is_read_to_its_end(), "{view:?}: the last word");
    });
}

in_each_view!(the_voice_finishes_a_book_whose_last_page_the_user_jumped_to);

fn a_jump_to_the_last_page_away_from_the_voice_does_not_finish_the_book(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    listening(cx, in_view(view), (1, 0), |listening| {
        listening.act(|reader, cx| reader.go_to_end_of_book(true, cx));
        listening.hear_from_to(1, 0, LAST);
        assert!(listening.shows(LAST_CHAPTER, LAST), "{view:?}: it stays");
        assert!(listening.is_away(), "{view:?}");
        assert!(listening.percent() < 100, "{view:?}");
    });
}

in_each_view!(a_jump_to_the_last_page_away_from_the_voice_does_not_finish_the_book);

fn the_page_follows_into_a_slow_chapter(
    cx: &mut gpui::TestAppContext,
    heard_before: u32,
    turns: &[fn(&mut ReaderView, &mut Context<ReaderView>)],
) {
    let settings = in_view(ReadingView::Pages);
    listening(cx, settings, (0, LAST - 60), |listening| {
        listening.hear(0, LAST);
        listening.start_load(1);
        for word in (0..heard_before).step_by(10) {
            listening.hear(1, word);
        }
        for turn in turns {
            listening.act(turn);
        }
        let heard = CHAPTER_WORDS * 3 / 4;
        listening.hear_from_to(1, heard_before, heard);
        listening.end_load(1);
        assert!(!listening.shows(1, 0), "more than one page");
        assert!(listening.shows(1, heard), "the page of the voice");
        assert!(!listening.is_away());
        listening.hear_from_to(1, heard, LAST);
        assert!(listening.shows(1, LAST), "the voice reads on");
        assert!(listening.stored_place_shows());
    });
}

#[gpui::test]
fn the_page_follows_the_voice_into_a_slow_chapter_that_the_user_turned_to_first(
    cx: &mut gpui::TestAppContext,
) {
    the_page_follows_into_a_slow_chapter(cx, 0, &[ReaderView::next_page]);
}

#[gpui::test]
fn the_page_follows_the_voice_after_a_turn_back_and_forward_during_the_load(
    cx: &mut gpui::TestAppContext,
) {
    let turns = [ReaderView::previous_page, ReaderView::next_page];
    the_page_follows_into_a_slow_chapter(cx, 30, &turns);
}

#[gpui::test]
fn the_page_follows_a_voice_that_leaves_the_new_page_during_the_turn(
    cx: &mut gpui::TestAppContext,
) {
    let settings = ReaderSettings {
        page_turn: PageTurn::Slide,
        font_size: Some(30.0),
        ..in_view(ReadingView::Pages)
    };
    listening(cx, settings, (0, 0), |listening| {
        let end = listening.reader.read_with(listening.cx, |reader, _| {
            let shown = reader.shown_ranges();
            shown.last().unwrap().1.end / 5
        });
        listening.hear(0, end - 1);
        let poll = |listening: &mut Listening<'_>, word| {
            speak(&listening.backend, 0, word);
            pass(listening.cx, POLL);
        };
        poll(listening, end + 1);
        let turns = |listening: &mut Listening<'_>| {
            listening
                .reader
                .read_with(listening.cx, |reader, _| reader.is_turning())
        };
        assert!(turns(listening), "the page of the voice turns");
        poll(listening, LAST);
        assert!(turns(listening), "the voice is faster than the turn");
        for _ in 0..3 {
            hear(&listening.reader, listening.cx);
        }
        assert!(listening.shows(0, LAST), "the page of the voice");
        listening.hear_from_to(1, 0, LAST);
        assert!(listening.shows(1, LAST), "the voice reads on");
        assert!(listening.stored_place_shows());
    });
}

#[gpui::test]
fn the_voice_starts_at_the_new_page_of_a_turn_that_runs(cx: &mut gpui::TestAppContext) {
    let settings = ReaderSettings {
        page_turn: PageTurn::Slide,
        ..in_view(ReadingView::Pages)
    };
    listening(cx, settings, (0, 0), |listening| {
        listening.act(ReaderView::stop_listening);
        let start_in_a_turn = |listening: &mut Listening<'_>| {
            listening.reader.update(listening.cx, |reader, cx| {
                reader.next_page(cx);
                assert!(reader.is_turning());
                reader.start_listening(cx);
                reader.model.current_offset().unwrap()
            })
        };
        let page = start_in_a_turn(listening);
        listening.cx.run_until_parked();
        assert!(page > 0);
        let asked = listening.backend.asked.lock().unwrap().clone().unwrap();
        assert_eq!((asked.chapter, asked.offset), (path_of(0), page));
        listening.reader.update(listening.cx, |reader, cx| {
            reader.next_page(cx);
            assert!(reader.is_turning());
            reader.listen_from_page(cx);
            assert!(!reader.is_turning(), "Listen here");
        });
    });
}

fn the_page_follows_after_a_new_layout(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
    new_layout: impl FnOnce(&mut Listening<'_>),
) {
    listening(cx, in_view(view), (1, 100), |listening| {
        let last_shown = listening.reader.read_with(listening.cx, |reader, _| {
            let shown = reader.shown_ranges();
            shown.last().unwrap().1.end / 5 - 2
        });
        listening.hear(1, last_shown);
        new_layout(listening);
        assert!(!listening.shows(1, last_shown), "{view:?}: a smaller page");
        assert!(!listening.is_away(), "{view:?}: the user did not turn");
        for (chapter, from, to) in [(1, last_shown + 1, LAST), (2, 0, 360)] {
            listening.hear_from_to(chapter, from, to);
            assert!(listening.shows(chapter, to), "{view:?}: chapter {chapter}");
            assert!(listening.stored_place_shows(), "{view:?}: {chapter}");
        }
    });
}

fn the_page_follows_the_voice_after_a_larger_text(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    the_page_follows_after_a_new_layout(cx, view, use_larger_text);
}

in_each_view!(the_page_follows_the_voice_after_a_larger_text);

fn the_page_follows_the_voice_after_a_smaller_window(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    the_page_follows_after_a_new_layout(cx, view, |listening| {
        listening
            .cx
            .simulate_resize(gpui::size(px(700.0), px(420.0)));
        hear(&listening.reader, listening.cx);
    });
}

in_each_view!(the_page_follows_the_voice_after_a_smaller_window);

fn a_larger_text_never_takes_the_page_back_to_a_voice_before_the_place_of_the_user(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    let ahead = 360;
    listening(cx, in_view(view), (1, 0), |listening| {
        listening.act(|reader, cx| reader.go_to(1, ahead * 5, cx));
        listening.hear(1, 1);
        let before = listening.stored();
        listening.set(|settings| settings.font_size = Some(30.0));
        listening.hear_from_to(1, 2, 60);
        assert!(listening.shows(1, ahead), "{view:?}: the place of the user");
        assert_eq!(listening.stored(), before, "{view:?}");
        assert!(listening.is_away(), "{view:?}");
        listening.hear_from_to(1, 60, LAST);
        assert!(listening.shows(1, LAST), "{view:?}: the voice came there");
    });
}

in_each_view!(a_larger_text_never_takes_the_page_back_to_a_voice_before_the_place_of_the_user);

#[gpui::test]
fn a_page_that_loads_after_a_larger_text_never_goes_back_to_a_voice_before_it(
    cx: &mut gpui::TestAppContext,
) {
    let settings = in_view(ReadingView::Scroll);
    listening(cx, settings, (1, LAST - 60), |listening| {
        listening.act(|reader, cx| reader.go_to(2, 0, cx));
        listening.reader.update(listening.cx, |reader, _| {
            reader.model.listen.page_follows();
        });
        let before = listening.stored();
        listening.start_load(2);
        listening.set(|settings| settings.font_size = Some(30.0));
        listening.hear(1, LAST - 50);
        assert_eq!(listening.stored(), before);
        listening.end_load(2);
        assert!(listening.shows(2, 0), "the place of the user");
    });
}

fn the_page_of_a_user_who_turned_away_stays_after_a_larger_text(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
) {
    listening(cx, in_view(view), (1, 100), |listening| {
        listening.act(|reader, cx| reader.go_to(3, 0, cx));
        listening.set(|settings| settings.font_size = Some(30.0));
        listening.hear_from_to(1, 100, LAST);
        assert!(listening.shows(3, 0), "{view:?}");
        assert!(listening.is_away(), "{view:?}");
    });
}

in_each_view!(the_page_of_a_user_who_turned_away_stays_after_a_larger_text);

#[gpui::test]
fn the_player_bar_offers_no_way_back_to_the_voice_while_its_chapter_loads(
    cx: &mut gpui::TestAppContext,
) {
    for view in VIEWS {
        listening(cx, in_view(view), (0, LAST - 60), |listening| {
            listening.hear(0, LAST);
            listening.start_load(1);
            listening.hear_from_to(1, 0, 60);
            assert!(!listening.is_away(), "{view:?}: the page waits");
            listening.act(|reader, cx| reader.go_to(3, 0, cx));
            assert!(listening.is_away(), "{view:?}: the user turned away");
        });
    }
}

#[gpui::test]
fn the_player_bar_waits_for_a_slow_chapter_that_the_user_turned_to(cx: &mut gpui::TestAppContext) {
    let settings = in_view(ReadingView::Pages);
    listening(cx, settings, (0, LAST - 60), |listening| {
        listening.hear(0, LAST);
        listening.start_load(1);
        listening.act(ReaderView::next_page);
        listening.hear_from_to(1, 0, 60);
        assert!(!listening.is_away(), "the load can show the voice");
        listening.reader.update(listening.cx, |reader, _| {
            reader.model.pages.failed.insert(1);
        });
        assert!(listening.is_away(), "no load ends the wait");
    });
}

#[gpui::test]
fn a_poll_of_the_voice_draws_a_frame_only_for_a_change(cx: &mut gpui::TestAppContext) {
    listening(cx, in_view(ReadingView::Scroll), (1, 100), |listening| {
        let frames = std::rc::Rc::new(std::cell::Cell::new(0));
        let (reader, count) = (listening.reader.clone(), frames.clone());
        listening.cx.update(|_, cx| {
            let drawn = move |_: Entity<ReaderView>, _: &mut App| count.set(count.get() + 1);
            cx.observe(&reader, drawn).detach();
        });
        hear(&listening.reader, listening.cx);
        assert_eq!(frames.take(), 0, "the same word");
        listening.hear(1, 101);
        assert_eq!(frames.take(), 1, "the next word");
        listening.act(|reader, cx| reader.go_to(1, 360 * 5, cx));
        // A turn that runs holds the answer to the word back.
        speak(&listening.backend, 1, 102);
        let voice = listening.backend.voice.lock().unwrap().clone();
        listening.reader.update(listening.cx, |reader, _| {
            reader.model.listen.page_follows();
            reader.model.listen.apply_state(voice);
        });
        assert!(!listening.is_away());
        frames.take();
        hear(&listening.reader, listening.cx);
        assert!(listening.is_away(), "the page is ahead of the word");
        assert_eq!(frames.take(), 1, "the way back to the voice");
    });
}
