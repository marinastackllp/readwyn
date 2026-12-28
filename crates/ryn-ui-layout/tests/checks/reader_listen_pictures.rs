use crate::common;

use std::ops::Range;
use std::sync::Mutex;

use common::*;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;

fn picture(offset: u32) -> RenderBlock {
    RenderBlock::Image(ImageBlock {
        path: "plate.jpg".into(),
        width: Some(1000),
        height: Some(1600),
        offset,
        ..ImageBlock::default()
    })
}

fn text() -> RenderChapter {
    chapter(
        "I was born in the north, a long way from the sea.",
        2,
        vec![],
    )
}

type Voice = std::sync::Arc<Mutex<Option<ListenState>>>;

fn listen(
    cx: &mut TestAppContext,
    chapter: RenderChapter,
) -> (Entity<LibraryWindow>, &mut VisualTestContext, Voice) {
    let mut book = reader_book("Plates", &chapter, 0);
    book.chapters = vec!["c0.xhtml".into(), "c1.xhtml".into()];
    book.chapter_lengths = vec![chapter.length; 2];
    let mut fake = middlemarch();
    fake.reader_settings.page_turn = PageTurn::None;
    let voice = fake.listening.clone();
    let (view, vcx) = open_reader(cx, fake, book, chapter, 700., 440.);
    let_the_voice_go_on(vcx);
    let pages = read_reader(&view, vcx, |r| r.model.pages.pages_per_spread());
    assert_eq!(pages, 1, "one page shows");
    reads(&voice, 0, 0..1);
    update_reader(&view, vcx, |r, _, cx| r.toggle_listen(cx));
    let_the_voice_go_on(vcx);
    (view, vcx, voice)
}

fn reads(voice: &Mutex<Option<ListenState>>, chapter: u32, word: Range<u32>) {
    let sentence = word.start / 50 * 50;
    reads_in(voice, chapter, sentence..sentence + 49, word);
}

fn reads_in(
    voice: &Mutex<Option<ListenState>>,
    chapter: u32,
    sentence: Range<u32>,
    word: Range<u32>,
) {
    *voice.lock().unwrap() = Some(ListenState {
        status: ListenStatus::Playing,
        chapter,
        start: sentence.start,
        end: sentence.end,
        word: Some(word),
        ..ListenState::default()
    });
}

fn shown(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> (u32, Range<u32>) {
    read_reader(view, vcx, |r| {
        let spread = r.model.place.spread;
        let page = &r.layout(spread.chapter).unwrap().pages[spread.page];
        (spread.chapter, page.start..page.end)
    })
}

fn picture_pages(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Vec<bool> {
    read_reader(view, vcx, |r| {
        let layout = r.layout(0).unwrap();
        let pages = layout.pages.iter();
        pages
            .map(|p| p.lines.is_empty() && !p.images.is_empty())
            .collect()
    })
}

#[test]
fn the_page_follows_the_voice_past_two_picture_pages_of_a_chapter() {
    let mut cx = TestAppContext::single();
    let mut chapter = text();
    chapter.blocks.splice(1..1, [picture(50), picture(50)]);
    let (view, vcx, voice) = listen(&mut cx, chapter);
    assert_eq!(picture_pages(&view, vcx), [false, true, true, false]);
    assert_eq!(shown(&view, vcx), (0, 0..49));
    for word in [50..51, 52..55] {
        reads(&voice, 0, word);
        let_the_voice_go_on(vcx);
        assert_eq!(shown(&view, vcx), (0, 50..99));
    }
}

#[test]
fn the_page_follows_the_voice_past_a_picture_page_at_the_end_of_a_chapter() {
    let mut cx = TestAppContext::single();
    let mut chapter = text();
    chapter.blocks.push(picture(100));
    let (view, vcx, voice) = listen(&mut cx, chapter);
    assert_eq!(picture_pages(&view, vcx), [false, true]);
    for word in [0..1, 2..5] {
        reads(&voice, 1, word);
        let_the_voice_go_on(vcx);
        assert_eq!(shown(&view, vcx), (1, 0..99));
    }
}

#[test]
fn the_page_follows_the_voice_past_a_picture_page_at_the_start_of_a_chapter() {
    let mut cx = TestAppContext::single();
    let mut chapter = text();
    chapter.blocks.insert(0, picture(0));
    let (view, vcx, voice) = listen(&mut cx, chapter);
    assert_eq!(picture_pages(&view, vcx), [true, false]);
    assert_eq!(shown(&view, vcx), (0, 0..99));
    for word in [0..1, 2..5] {
        reads(&voice, 1, word);
        let_the_voice_go_on(vcx);
        assert_eq!(shown(&view, vcx), (1, 0..99));
    }
    update_reader(&view, vcx, |r, _, cx| r.previous_page(cx));
    let_the_voice_go_on(vcx);
    assert_eq!(shown(&view, vcx), (1, 0..0));
    reads(&voice, 1, 0..1);
    let_the_voice_go_on(vcx);
    click_on(vcx, "listen-back-to-voice");
    let_the_voice_go_on(vcx);
    assert_eq!(shown(&view, vcx), (1, 0..99));
}

#[test]
fn the_page_follows_the_voice_past_a_picture_page_with_no_space_around_the_picture() {
    let mut cx = TestAppContext::single();
    let RenderChapter { mut blocks, .. } = text();
    blocks.truncate(1);
    blocks.push(picture(49));
    blocks.push(paragraph("Then we went to the sea.", 49));
    let chapter = RenderChapter {
        blocks,
        length: 74,
        ..text()
    };
    let (view, vcx, voice) = listen(&mut cx, chapter);
    assert_eq!(picture_pages(&view, vcx), [false, true, false]);
    for word in [49..53, 54..56] {
        reads_in(&voice, 0, 49..73, word);
        let_the_voice_go_on(vcx);
        assert_eq!(shown(&view, vcx), (0, 49..73));
    }
}

#[test]
fn the_page_follows_a_narrated_sentence_that_starts_with_the_space_between_two_pages() {
    let mut cx = TestAppContext::single();
    let (view, vcx, voice) = listen(&mut cx, chapter(&PROSE.repeat(4), 1, vec![]));
    let (first, second) = read_reader(&view, vcx, |r| {
        let pages = &r.layout(0).unwrap().pages;
        (pages[0].start..pages[0].end, pages[1].start..pages[1].end)
    });
    assert_eq!(second.start, first.end + 1, "a space is between the pages");
    for sentence in [first.end..second.start + 9, second.start + 9..second.end] {
        reads_in(&voice, 0, sentence.clone(), sentence);
        let_the_voice_go_on(vcx);
        assert_eq!(shown(&view, vcx), (0, second.clone()));
    }
}
