//! The way back in the view Scroll (`docs/reading/search.md`, "Behavior"): a match or a row
//! of the contents puts its line at the top of the view, so each move of the column keeps
//! the place before it, also if the page of the line shows in part already.

use std::sync::Mutex;

use crate::common;

use common::*;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_view::reader::find::Find;
use ryn_view::reader::geometry::{FOOTER_HEIGHT, TOOLBAR_HEIGHT};

const VIEW: f32 = HEIGHT - TOOLBAR_HEIGHT - FOOTER_HEIGHT;

fn open_book(
    cx: &mut TestAppContext,
    fake: Fake,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 1);
    let (view, vcx) = open_reader(cx, fake, book, chapter, WIDTH, HEIGHT);
    rest(vcx);
    (view, vcx)
}

fn fake() -> Fake {
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.reader_settings = scroll_settings();
    fake
}

/// Moves the column down the book by `dy` pixels, with a trackpad.
fn scroll(vcx: &mut VisualTestContext, dy: f32) {
    swipe(vcx, -dy);
    rest(vcx);
}

/// The lines of the pages that show in part or in full: the offset of each line, and its
/// top under the top of the view.
fn lines(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Vec<(u32, f32)> {
    read_reader(view, vcx, |r| {
        let mut lines = Vec::new();
        for (chapter, page, top) in r.column_pages() {
            for line in &r.layout(chapter).unwrap().pages[page].lines {
                lines.push((line.fragments[0].start, top - TOOLBAR_HEIGHT + line.top));
            }
        }
        lines
    })
}

fn offset(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> u32 {
    read_reader(view, vcx, |r| r.current_offset().unwrap())
}

fn back_place(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Option<(u32, u32)> {
    read_reader(view, vcx, |r| r.back_place())
}

/// Opens the find bar on matches at `starts`, with the first of them as the current match.
fn find(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, starts: &[u32]) {
    let mut find = Find::new();
    find.query = "some".into();
    find.matches = starts
        .iter()
        .map(|&start| BookMatch {
            chapter: 0,
            start,
            end: start + 4,
        })
        .collect();
    find.current = Some(0);
    update_reader(view, vcx, |r, _, cx| {
        r.model.find = Some(find);
        cx.notify();
    });
}

/// Return in the find bar (`forward`), or ⇧⌘G.
fn step(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, forward: bool) {
    update_reader(view, vcx, |r, _, cx| r.step_match(forward, cx));
    rest(vcx);
}

/// The last line of the page that shows only its first lines: it is under the view.
fn line_under_the_view(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> u32 {
    let (offset, top) = *lines(view, vcx).last().unwrap();
    assert!(top > VIEW, "the line is under the view: {top}");
    offset
}

#[test]
fn a_match_under_the_view_keeps_the_place_and_its_stored_position() {
    let mut cx = TestAppContext::single();
    let fake = fake();
    let positions = fake.positions.clone();
    let (view, vcx) = open_book(&mut cx, fake);
    let before = positions.lock().unwrap().clone();
    let target = line_under_the_view(&view, vcx);
    find(&view, vcx, &[target]);
    step(&view, vcx, true);
    assert_eq!(offset(&view, vcx), target, "the column moves to the match");
    assert_eq!(back_place(&view, vcx), Some((0, 0)));
    update_reader(&view, vcx, |r, _, cx| r.close_book(cx));
    assert_eq!(*positions.lock().unwrap(), before);
}

/// Each step moves the column by less than the view.
#[test]
fn a_walk_through_near_matches_keeps_the_place_before_the_first_of_them() {
    let mut cx = TestAppContext::single();
    let fake = fake();
    let positions = fake.positions.clone();
    let (view, vcx) = open_book(&mut cx, fake);
    scroll(vcx, 2_000.);
    let place = offset(&view, vcx);
    let before = positions.lock().unwrap().clone();
    let length = PROSE.chars().count() as u32 + 1;
    let first = place / length + 1;
    let starts: Vec<u32> = (first..first + 8).map(|i| i * length).collect();
    find(&view, vcx, &starts);
    for start in starts {
        step(&view, vcx, true);
        assert_eq!(offset(&view, vcx), start);
        assert_eq!(back_place(&view, vcx), Some((0, place)), "at {start}");
    }
    assert_eq!(*positions.lock().unwrap(), before);
}

/// The start of page `index` of the chapter.
fn page_start(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, index: usize) -> u32 {
    read_reader(view, vcx, |r| r.layout(0).unwrap().pages[index].start)
}

/// Puts the place at the last line of page 3, and searches up to the start of page 2. Page 3
/// then shows only its first lines. Gives the place and the start of page 4.
fn search_up_from_the_end_of_a_page(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
) -> (u32, u32) {
    lay_out(view, vcx);
    let place = read_reader(view, vcx, |r| {
        let lines = &r.layout(0).unwrap().pages[3].lines;
        lines.last().unwrap().fragments[0].start
    });
    update_reader(view, vcx, |r, _, cx| r.go_to(0, place, cx));
    rest(vcx);
    let (above, below) = (page_start(view, vcx, 2), page_start(view, vcx, 4));
    find(view, vcx, &[above]);
    step(view, vcx, false);
    assert_eq!(offset(view, vcx), above);
    assert_eq!(back_place(view, vcx), Some((0, place)));
    let shown = lines(view, vcx);
    let top = shown.iter().find(|(start, _)| *start == place).unwrap().1;
    assert!(top > VIEW, "the line of the place is under the view: {top}");
    (place, below)
}

/// Searches up by a few lines: the line of the place is still in the view. Gives the place.
fn search_up_by_a_few_lines(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> u32 {
    scroll(vcx, 2_000.);
    let place = offset(view, vcx);
    let above = lines(view, vcx)
        .iter()
        .rfind(|(_, top)| *top < -60.)
        .unwrap()
        .0;
    find(view, vcx, &[above]);
    step(view, vcx, false);
    assert_eq!(offset(view, vcx), above);
    assert_eq!(back_place(view, vcx), Some((0, place)));
    place
}

#[test]
fn a_kept_place_ends_when_the_user_scrolls_its_line_into_the_view() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx, fake());
    let (place, _) = search_up_from_the_end_of_a_page(&view, vcx);
    scroll(vcx, 100.);
    assert_eq!(
        back_place(&view, vcx),
        Some((0, place)),
        "the line of the place is under the view"
    );
    scroll(vcx, 600.);
    assert_eq!(back_place(&view, vcx), None, "the view shows the place");
}

/// The view shows the match and the place: a scroll goes on from both, also a scroll that
/// takes the line of the place out of the view.
#[test]
fn a_scroll_past_a_kept_place_in_the_view_ends_it() {
    let mut cx = TestAppContext::single();
    let fake = fake();
    let positions = fake.positions.clone();
    let (view, vcx) = open_book(&mut cx, fake);
    search_up_by_a_few_lines(&view, vcx);
    scroll(vcx, 1_000.);
    assert_eq!(back_place(&view, vcx), None);
    let here = offset(&view, vcx);
    assert_eq!(positions.lock().unwrap().last().unwrap().offset, here);
}

/// "Go to page" and the progress track.
#[test]
fn a_kept_place_ends_when_another_jump_shows_its_line() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx, fake());
    let (place, _) = search_up_from_the_end_of_a_page(&view, vcx);
    let page = page_start(&view, vcx, 3);
    update_reader(&view, vcx, |r, _, cx| r.go_to(0, page, cx));
    rest(vcx);
    assert!(place > page);
    assert_eq!(back_place(&view, vcx), None);
}

/// A screen reader reads each page that shows in part to its end, also the lines under the
/// view. Its next move then takes the column past the place.
#[test]
fn a_kept_place_ends_when_a_screen_reader_reads_past_it() {
    let mut cx = TestAppContext::single();
    let fake = fake();
    let positions = fake.positions.clone();
    let (view, vcx) = open_book(&mut cx, fake);
    let (_, below) = search_up_from_the_end_of_a_page(&view, vcx);
    update_reader(&view, vcx, |r, _, cx| r.reach(0, below, false, cx));
    rest(vcx);
    assert_eq!(offset(&view, vcx), below);
    assert_eq!(back_place(&view, vcx), None);
    assert_eq!(positions.lock().unwrap().last().unwrap().offset, below);
}

/// The voice reads the four characters at `start` of the first chapter from now on.
fn voice_reads(listening: &Mutex<Option<ListenState>>, start: u32) {
    *listening.lock().unwrap() = Some(ListenState {
        status: ListenStatus::Playing,
        start,
        end: start + 4,
        ..ListenState::default()
    });
}

/// The user listens from the top of a page, and the voice goes on to a line in the middle of
/// it. Gives the line at the top of the view, the line of the voice, and the start of the
/// next page.
fn listen_down_a_page(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    listening: &Mutex<Option<ListenState>>,
) -> (u32, u32, u32) {
    lay_out(view, vcx);
    let place = page_start(view, vcx, 3);
    update_reader(view, vcx, |r, _, cx| r.go_to(0, place, cx));
    rest(vcx);
    voice_reads(listening, place);
    update_reader(view, vcx, |r, _, cx| r.play_pause(cx));
    rest(vcx);
    let voice = read_reader(view, vcx, |r| {
        let lines = &r.layout(0).unwrap().pages[3].lines;
        lines[lines.len() / 2].fragments[0].start
    });
    voice_reads(listening, voice);
    rest(vcx);
    assert_eq!(offset(view, vcx), place, "the line of the voice shows");
    (place, voice, page_start(view, vcx, 4))
}

/// The line of the place is just above the view that shows the voice again.
#[test]
fn back_to_voice_ends_a_kept_place_that_the_voice_read() {
    let mut cx = TestAppContext::single();
    let fake = fake();
    let positions = fake.positions.clone();
    let listening = fake.listening.clone();
    let (view, vcx) = open_book(&mut cx, fake);
    let (place, voice, below) = listen_down_a_page(&view, vcx, &listening);
    let far = page_start(&view, vcx, 9);
    find(&view, vcx, &[far]);
    step(&view, vcx, true);
    assert_eq!(back_place(&view, vcx), Some((0, place)));
    click_on(vcx, "listen-back-to-voice");
    rest(vcx);
    assert_eq!(offset(&view, vcx), voice);
    assert_eq!(back_place(&view, vcx), None);
    let next = page_start(&view, vcx, 5);
    for start in [below, next] {
        voice_reads(&listening, start);
        rest(vcx);
    }
    assert_eq!(offset(&view, vcx), next, "the column follows the voice");
    assert_eq!(positions.lock().unwrap().last().unwrap().offset, next);
}

/// The voice reads on over some pages while the page shows the match.
#[test]
fn back_to_voice_ends_a_kept_place_some_pages_before_the_voice() {
    let mut cx = TestAppContext::single();
    let fake = fake();
    let positions = fake.positions.clone();
    let listening = fake.listening.clone();
    let (view, vcx) = open_book(&mut cx, fake);
    let (place, _, _) = listen_down_a_page(&view, vcx, &listening);
    let (voice, far) = (page_start(&view, vcx, 6), page_start(&view, vcx, 9));
    find(&view, vcx, &[far]);
    step(&view, vcx, true);
    voice_reads(&listening, voice);
    rest(vcx);
    assert_eq!(offset(&view, vcx), far, "the page stays at the match");
    assert_eq!(back_place(&view, vcx), Some((0, place)));
    click_on(vcx, "listen-back-to-voice");
    rest(vcx);
    assert_eq!(back_place(&view, vcx), None);
    assert_eq!(positions.lock().unwrap().last().unwrap().offset, voice);
}

/// The match is below the place on the page that the voice reads.
#[test]
fn a_kept_place_above_a_near_match_ends_when_the_voice_reads_on() {
    let mut cx = TestAppContext::single();
    let fake = fake();
    let positions = fake.positions.clone();
    let listening = fake.listening.clone();
    let (view, vcx) = open_book(&mut cx, fake);
    let (place, voice, _) = listen_down_a_page(&view, vcx, &listening);
    find(&view, vcx, &[voice]);
    step(&view, vcx, true);
    assert_eq!(offset(&view, vcx), voice);
    assert_eq!(back_place(&view, vcx), Some((0, place)));
    let next = page_start(&view, vcx, 5);
    voice_reads(&listening, next);
    rest(vcx);
    assert_eq!(offset(&view, vcx), next, "the column follows the voice");
    assert_eq!(back_place(&view, vcx), None);
    assert_eq!(positions.lock().unwrap().last().unwrap().offset, next);
}

/// The match is below the place on the same page, and no voice reads.
#[test]
fn a_kept_place_above_a_near_match_ends_when_a_screen_reader_reads_on() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx, fake());
    let shown = lines(&view, vcx);
    let near = shown[shown.len() / 4].0;
    find(&view, vcx, &[near]);
    step(&view, vcx, true);
    assert_eq!(offset(&view, vcx), near);
    assert_eq!(back_place(&view, vcx), Some((0, 0)));
    lay_out(&view, vcx);
    let below = page_start(&view, vcx, 3);
    update_reader(&view, vcx, |r, _, cx| r.reach(0, below, false, cx));
    rest(vcx);
    assert_eq!(offset(&view, vcx), below);
    assert_eq!(back_place(&view, vcx), None);
}

/// "Listen here" at the match: the voice starts at another place, so the place before the
/// search stays through "Back to voice".
#[test]
fn back_to_voice_keeps_a_place_that_the_voice_did_not_read() {
    let mut cx = TestAppContext::single();
    let fake = fake();
    let listening = fake.listening.clone();
    let (view, vcx) = open_book(&mut cx, fake);
    let (place, _, _) = listen_down_a_page(&view, vcx, &listening);
    let (far, further) = (page_start(&view, vcx, 9), page_start(&view, vcx, 13));
    find(&view, vcx, &[far, further]);
    step(&view, vcx, true);
    voice_reads(&listening, far);
    click_on(vcx, "listen-from-page");
    rest(vcx);
    step(&view, vcx, true);
    assert_eq!(offset(&view, vcx), further);
    click_on(vcx, "listen-back-to-voice");
    rest(vcx);
    assert_eq!(offset(&view, vcx), far);
    assert_eq!(back_place(&view, vcx), Some((0, place)));
}

#[test]
fn a_kept_place_ends_when_the_voice_reads_past_it() {
    let mut cx = TestAppContext::single();
    let fake = fake();
    let positions = fake.positions.clone();
    let listening = fake.listening.clone();
    let (view, vcx) = open_book(&mut cx, fake);
    let (place, below) = search_up_from_the_end_of_a_page(&view, vcx);
    let reads = |start| voice_reads(&listening, start);
    reads(offset(&view, vcx));
    update_reader(&view, vcx, |r, _, cx| r.play_pause(cx));
    rest(vcx);
    assert_eq!(back_place(&view, vcx), Some((0, place)));
    reads(below);
    rest(vcx);
    assert_eq!(offset(&view, vcx), below, "the column follows the voice");
    assert_eq!(back_place(&view, vcx), None);
    assert_eq!(positions.lock().unwrap().last().unwrap().offset, below);
}

/// A match on the line of the place moves nothing: there is no way back to offer.
#[test]
fn a_match_on_the_first_line_of_the_view_keeps_no_place() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx, fake());
    find(&view, vcx, &[5]);
    step(&view, vcx, true);
    assert_eq!(back_place(&view, vcx), None);
    let target = line_under_the_view(&view, vcx);
    update_reader(&view, vcx, |r, _, cx| r.go_to(0, target, cx));
    rest(vcx);
    find(&view, vcx, &[target + 3]);
    step(&view, vcx, true);
    assert_eq!(back_place(&view, vcx), None);
}

#[test]
fn a_row_of_the_contents_under_the_view_offers_the_way_back() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx, fake());
    let target = line_under_the_view(&view, vcx);
    update_reader(&view, vcx, |r, _, cx| {
        r.model.doc.book.toc[0].offset = target;
        r.open_entry(0, cx);
    });
    rest(vcx);
    assert_eq!(offset(&view, vcx), target);
    assert_eq!(back_place(&view, vcx), Some((0, 0)));
    update_reader(&view, vcx, |r, _, cx| r.go_back(cx));
    rest(vcx);
    assert_eq!(offset(&view, vcx), 0);
    assert_eq!(back_place(&view, vcx), None);
}
