use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use gpui::Entity;
use ryn_api::{Inline, ListenState, ListenStatus, ReadingPosition, RenderBlock, StyledRun};

use super::*;

pub(super) const CHAPTERS: u32 = 4;
pub(super) const PARAGRAPHS: u32 = 12;
pub(super) const WORDS: u32 = 60;
pub(super) const PARAGRAPH_STEP: usize = WORDS as usize;
const PARAGRAPH: u32 = WORDS * 5;
const LENGTH: u32 = PARAGRAPHS * PARAGRAPH;

pub(super) fn path_of(chapter: u32) -> String {
    format!("c{chapter}.xhtml")
}

#[derive(Default)]
pub(super) struct Reads {
    pub(super) voice: Mutex<ListenState>,
    pub(super) stored: Mutex<Option<ReadingPosition>>,
    pub(super) failing: Mutex<Option<u32>>,
    pub(super) asked: Mutex<Option<ReadingPosition>>,
    pub(super) refuses: Mutex<bool>,
    pub(super) controls: Mutex<Vec<ListenControl>>,
    pub(super) turns: Mutex<Vec<(ryn_api::ListenTurn, ListenControl)>>,
    pub(super) stores_the_voice: Mutex<bool>,
    /// The newest listening that began or ended.
    pub(super) newest: Mutex<u64>,
    pub(super) starts: Mutex<Vec<ryn_api::ListenRequest>>,
    /// A chapter with this number of paragraphs. Without one, it is only a picture.
    pub(super) short: Option<(u32, u32)>,
    /// A number of pictures of a full page, before this paragraph of the chapter.
    pub(super) pictures: Option<(u32, u32, usize)>,
    /// The number of empty lines, and of pictures after them, that end the last chapter.
    pub(super) ending: Option<(usize, u32)>,
    /// A short line after them.
    pub(super) ends_with_line: bool,
    /// The last paragraph of this chapter is on no page.
    pub(super) hides_last: Option<u32>,
    /// English words that a line can break.
    pub(super) long_words: bool,
}

impl Reads {
    /// False: a newer listening began.
    fn begins(&self, listening: u64) -> bool {
        let mut newest = self.newest.lock().unwrap();
        *newest = listening.max(*newest);
        *newest == listening
    }

    fn paragraphs(&self, chapter: u32) -> u32 {
        let short = self.short.filter(|(of, _)| *of == chapter);
        short.map_or(PARAGRAPHS, |(_, paragraphs)| paragraphs)
    }

    fn ending_of(&self, chapter: u32) -> Option<(usize, u32)> {
        self.ending.filter(|_| chapter == CHAPTERS - 1)
    }

    /// As `ryn_reader` gives them: each picture after the last text has an offset of its own.
    fn first_picture_after_text(&self, chapter: u32) -> u32 {
        match self.paragraphs(chapter) {
            0 => 0,
            paragraphs => paragraphs * PARAGRAPH + 1,
        }
    }

    pub(super) fn end(&self, chapter: u32) -> u32 {
        let has_line = self.ends_with_line && self.ending_of(chapter).is_some();
        self.start_of_line(chapter) + if has_line { LINE.len() as u32 } else { 0 }
    }

    pub(super) fn start_of_line(&self, chapter: u32) -> u32 {
        let paragraphs = self.paragraphs(chapter);
        let pictures = match self.pictures {
            _ if self.ending_of(chapter).is_some() => self.ending_of(chapter).map_or(0, |e| e.1),
            Some((of, before, count)) if (of, before) == (chapter, paragraphs) => count as u32,
            _ => u32::from(paragraphs == 0),
        };
        match pictures {
            0 if self.ends_with_line => paragraphs * PARAGRAPH,
            0 => (paragraphs * PARAGRAPH).max(1),
            pictures => self.first_picture_after_text(chapter) + pictures,
        }
    }
}

const LINE: &str = "He waits. ";

fn picture(offset: u32) -> RenderBlock {
    RenderBlock::Image(ryn_api::ImageBlock {
        path: "picture.jpg".into(),
        width: Some(600),
        height: Some(1400),
        offset,
        ..Default::default()
    })
}

impl ryn_api::PartialBackend for Reads {
    fn reader_chapter(
        &self,
        _: &LibraryId,
        _: BookId,
        index: u32,
    ) -> ApiResult<ryn_api::RenderChapter> {
        if *self.failing.lock().unwrap() == Some(index) {
            return Err(ryn_api::ApiError::other("The connection is down."));
        }
        let paragraph = |n: u32| {
            let run = StyledRun {
                text: if self.long_words {
                    "representative ".repeat(PARAGRAPH as usize / 15)
                } else {
                    "word ".repeat(WORDS as usize)
                },
                start: n * PARAGRAPH,
                ..Default::default()
            };
            RenderBlock::Text(ryn_api::TextBlock {
                scale: 1.0,
                inlines: vec![Inline::Text(run)],
                ..Default::default()
            })
        };
        let paragraphs = self.paragraphs(index);
        let mut blocks: Vec<_> = (0..paragraphs).map(paragraph).collect();
        if let Some((lines, pictures)) = self.ending_of(index) {
            let empty = Inline::Text(StyledRun {
                text: "\u{a0}".into(),
                start: paragraphs * PARAGRAPH,
                ..Default::default()
            });
            let empty = RenderBlock::Text(ryn_api::TextBlock {
                scale: 1.0,
                inlines: vec![empty],
                ..Default::default()
            });
            blocks.extend(vec![empty; lines]);
            let first = self.first_picture_after_text(index);
            blocks.extend((first..first + pictures).map(picture));
            if self.ends_with_line {
                let run = StyledRun {
                    text: LINE.into(),
                    start: self.start_of_line(index),
                    ..Default::default()
                };
                blocks.push(RenderBlock::Text(ryn_api::TextBlock {
                    scale: 1.0,
                    inlines: vec![Inline::Text(run)],
                    ..Default::default()
                }));
            }
        } else if paragraphs == 0 {
            blocks.push(picture(0));
        }
        if self.hides_last == Some(index) {
            blocks.pop();
        }
        if let Some((_, before, count)) = self.pictures.filter(|(of, ..)| *of == index) {
            let at = before as usize;
            let is_after_text = before == paragraphs;
            let pictures = (0..count as u32).map(|n| match is_after_text {
                true => picture(self.first_picture_after_text(index) + n),
                false => picture(before * PARAGRAPH),
            });
            blocks.splice(at..at, pictures);
        }
        Ok(ryn_api::RenderChapter {
            index,
            path: path_of(index),
            blocks,
            length: paragraphs * PARAGRAPH,
            ..Default::default()
        })
    }

    fn listen(&self, request: &ryn_api::ListenRequest) -> ApiResult<ryn_api::ListenStart> {
        if *self.refuses.lock().unwrap() {
            return Err(ryn_api::ApiError::other("The connection is down."));
        }
        if !self.begins(request.listening) {
            return Ok(ryn_api::ListenStart::Stopped);
        }
        *self.asked.lock().unwrap() = Some(request.from.clone());
        self.starts.lock().unwrap().push(request.clone());
        Ok(ryn_api::ListenStart::Narration)
    }

    fn listen_control(&self, turn: ryn_api::ListenTurn, control: &ListenControl) -> ApiResult<()> {
        self.controls.lock().unwrap().push(control.clone());
        self.turns.lock().unwrap().push((turn, control.clone()));
        if !matches!(control, ListenControl::Speed(_)) {
            self.begins(turn.listening);
        }
        if let ListenControl::Seek(place) = control {
            *self.asked.lock().unwrap() = Some(place.clone());
        }
        Ok(())
    }

    fn edit_details(
        &self,
        _: &LibraryId,
        _: BookId,
        _: &ryn_api::BookEdit,
    ) -> ApiResult<ryn_api::EditReport> {
        if *self.stores_the_voice.lock().unwrap() {
            return Ok(ryn_api::EditReport::default());
        }
        Err(ryn_api::ApiError::other("The connection is down."))
    }

    fn listen_state(&self) -> ApiResult<ListenState> {
        Ok(ListenState {
            listening: *self.newest.lock().unwrap(),
            ..self.voice.lock().unwrap().clone()
        })
    }

    fn set_reading_position(
        &self,
        _: &LibraryId,
        _: BookId,
        position: &ReadingPosition,
    ) -> ApiResult<()> {
        *self.stored.lock().unwrap() = Some(position.clone());
        Ok(())
    }
}

pub(super) struct Screen {
    pub(super) reader: Entity<ReaderView>,
    is_covered: bool,
}

impl Screen {
    pub(super) fn cover(&mut self, is_covered: bool, cx: &mut Context<Self>) {
        self.is_covered = is_covered;
        cx.notify();
    }
}

impl Render for Screen {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let reader = (!self.is_covered).then(|| self.reader.clone());
        div().size_full().children(reader)
    }
}

pub(super) fn opened(
    cx: &mut gpui::TestAppContext,
    backend: Arc<Reads>,
    settings: ReaderSettings,
) -> (Entity<Screen>, &mut gpui::VisualTestContext) {
    opened_at(cx, backend, settings, None)
}

pub(super) fn opened_at(
    cx: &mut gpui::TestAppContext,
    backend: Arc<Reads>,
    settings: ReaderSettings,
    position: Option<ReadingPosition>,
) -> (Entity<Screen>, &mut gpui::VisualTestContext) {
    opened_with(cx, backend, settings, position, |_, _| {})
}

pub(super) fn opened_with(
    cx: &mut gpui::TestAppContext,
    backend: Arc<Reads>,
    settings: ReaderSettings,
    position: Option<ReadingPosition>,
    before_a_frame: impl FnOnce(&mut ReaderView, &mut Context<ReaderView>),
) -> (Entity<Screen>, &mut gpui::VisualTestContext) {
    let lengths = (0..CHAPTERS).map(|chapter| backend.end(chapter)).collect();
    let language = backend.long_words.then(|| "en".into());
    let book = book_of(lengths, position, language);
    opened_as(cx, backend, book, settings, before_a_frame)
}

pub(super) fn book_of(
    chapter_lengths: Vec<u32>,
    position: Option<ReadingPosition>,
    language: Option<String>,
) -> ReaderBook {
    ReaderBook {
        opened_from_device: None,
        book: BookId(7),
        title: "A book".into(),
        chapters: (0..CHAPTERS).map(path_of).collect(),
        chapter_lengths,
        toc: vec![],
        position,
        language,
        bookmarks: vec![],
    }
}

pub(super) fn opened_as(
    cx: &mut gpui::TestAppContext,
    backend: Arc<dyn Backend>,
    book: ReaderBook,
    settings: ReaderSettings,
    before_a_frame: impl FnOnce(&mut ReaderView, &mut Context<ReaderView>),
) -> (Entity<Screen>, &mut gpui::VisualTestContext) {
    cx.update(|cx| {
        crate::install(cx);
        theme::apply(ryn_api::Appearance::default(), cx);
    });
    let (screen, vcx) = cx.add_window_view(move |_, cx| Screen {
        reader: cx.new(|cx| {
            let mut reader = ReaderView::new(backend, LibraryId("a".into()), book, settings, cx);
            before_a_frame(&mut reader, cx);
            reader
        }),
        is_covered: false,
    });
    vcx.run_until_parked();
    vcx.simulate_next_frame();
    vcx.run_until_parked();
    (screen, vcx)
}

pub(super) fn speak(backend: &Reads, chapter: u32, word: u32) {
    let start = word * 5;
    *backend.voice.lock().unwrap() = ListenState {
        status: ListenStatus::Playing,
        chapter,
        start,
        end: start + 4,
        ..ListenState::default()
    };
}

/// Moves the clock. Each moment draws one frame, as on a display: `advance_clock` draws one after
/// each task of the moment.
pub(super) fn pass(cx: &mut gpui::VisualTestContext, time: Duration) {
    let has_passed = Arc::new(AtomicBool::new(false));
    let (end, ends) = (cx.executor().timer(time), has_passed.clone());
    let wait = async move {
        end.await;
        ends.store(true, Ordering::SeqCst);
    };
    cx.executor().spawn(wait).detach();
    cx.run_until_parked();
    while !has_passed.load(Ordering::SeqCst) {
        cx.dispatcher.advance_clock_to_next_delayed();
        cx.run_until_parked();
    }
}

/// A turn measures the real clock, which `pass` does not move.
pub(super) fn hear(reader: &Entity<ReaderView>, cx: &mut gpui::VisualTestContext) {
    pass(cx, POLL);
    reader.update(cx, |reader, _| {
        if let Some(turn) = &mut reader.model.place.turn {
            turn.started -= turn.duration;
        }
    });
    pass(cx, POLL);
}

fn the_place_follows_the_voice(cx: &mut gpui::TestAppContext, settings: ReaderSettings) {
    let backend = Arc::new(Reads::default());
    let (screen, cx) = opened(cx, backend.clone(), settings);
    let reader = screen.read_with(cx, |screen, _| screen.reader.clone());
    speak(&backend, 0, 0);
    reader.update(cx, |reader, cx| {
        reader.model.listen.begin_open();
        reader.model.listen.state = backend.voice.lock().unwrap().clone();
        reader.poll_listening(cx);
    });
    hear(&reader, cx);
    screen.update(cx, |screen, cx| screen.cover(true, cx));
    cx.run_until_parked();
    for chapter in 0..3 {
        for word in (50..PARAGRAPHS * WORDS).step_by(PARAGRAPH_STEP) {
            speak(&backend, chapter, word);
            hear(&reader, cx);
        }
        pass(cx, Duration::from_secs(1));
        let last = (chapter, LENGTH - 50..LENGTH - 46);
        let stored = backend.stored.lock().unwrap().clone();
        reader.read_with(cx, |reader, _| {
            assert!(
                reader.shows_sentence(last.0, &last.1),
                "{settings:?}: the page does not show the voice in chapter {chapter}"
            );
            let shows = |place: &ReadingPosition| {
                let mut shown = reader.shown_ranges().into_iter();
                shown.any(|(of, range)| {
                    path_of(of) == place.chapter
                        && (range.start..=range.end).contains(&place.offset)
                })
            };
            assert!(
                stored.as_ref().is_some_and(shows),
                "{settings:?}: the voice is in chapter {chapter}, the stored place is {stored:?}"
            );
        });
    }
}

#[gpui::test]
fn the_stored_place_follows_the_voice_in_a_covered_window(cx: &mut gpui::TestAppContext) {
    for page_turn in [PageTurn::Curl, PageTurn::Slide, PageTurn::None] {
        let settings = ReaderSettings {
            page_turn,
            ..ReaderSettings::default()
        };
        the_place_follows_the_voice(cx, settings);
    }
}

#[gpui::test]
fn the_stored_place_follows_the_voice_in_a_covered_window_that_scrolls(
    cx: &mut gpui::TestAppContext,
) {
    let settings = ReaderSettings {
        view: ReadingView::Scroll,
        ..ReaderSettings::default()
    };
    the_place_follows_the_voice(cx, settings);
}
