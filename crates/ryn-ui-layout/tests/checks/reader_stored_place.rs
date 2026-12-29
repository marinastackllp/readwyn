use std::sync::{Arc, Mutex};

use crate::common;

use common::*;
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use ryn_api::{PageTurn, ReaderSettings, ReadingPosition, ReadingView};
use ryn_ui::LibraryWindow;

struct Reading<'a> {
    view: Entity<LibraryWindow>,
    vcx: &'a mut VisualTestContext,
    positions: Arc<Mutex<Vec<ReadingPosition>>>,
}

type Act = fn(&mut Reading);

const WIDTH: f32 = 900.;

fn path(chapter: u32) -> String {
    format!("c{chapter}.xhtml")
}

impl Reading<'_> {
    fn open(
        cx: &mut TestAppContext,
        (view, font_size, height): (ReadingView, f32, f32),
        paragraphs: usize,
        chapters: u32,
        at: Option<(u32, u32)>,
    ) -> Reading<'_> {
        let mut fake = middlemarch();
        fake.reader_settings = ReaderSettings {
            view,
            font_size: Some(font_size),
            page_turn: PageTurn::None,
            ..ReaderSettings::default()
        };
        let positions = fake.positions.clone();
        let chapter = chapter(PROSE, paragraphs, vec![]);
        let mut book = reader_book("Middlemarch", &chapter, 0);
        book.chapters = (0..chapters).map(path).collect();
        book.chapter_lengths = vec![chapter.length - 1; chapters as usize];
        book.position = at.map(|(chapter, offset)| ReadingPosition {
            chapter: path(chapter),
            offset,
        });
        fake.reader = Some((book, chapter));
        let appearance = ryn_api::Appearance::default();
        let (view, vcx) = open(cx, fake, appearance, WIDTH, height);
        update(&view, vcx, |v, _, cx| v.select_book(ryn_api::BookId(1), cx));
        update(&view, vcx, |v, w, cx| v.open_reader(w, cx));
        settle(vcx);
        rest(vcx);
        Reading {
            view,
            vcx,
            positions,
        }
    }

    fn set(&mut self, change: impl Fn(&mut ReaderSettings)) {
        update_reader(&self.view, self.vcx, |r, _, cx| {
            let mut settings = r.model.doc.settings;
            change(&mut settings);
            r.set_settings(settings, cx)
        });
        settle(self.vcx);
        rest(self.vcx);
    }

    fn text(&mut self, font_size: f32) {
        self.set(|settings| settings.font_size = Some(font_size));
    }

    fn view(&mut self, view: ReadingView) {
        self.set(|settings| settings.view = view);
    }

    fn window(&mut self, width: f32, height: f32) {
        self.vcx.simulate_resize(size(px(width), px(height)));
        settle(self.vcx);
        rest(self.vcx);
    }

    fn scroll(&mut self, dy: f32) {
        update_reader(&self.view, self.vcx, |r, _, cx| r.scroll_by(dy, cx));
        settle(self.vcx);
        rest(self.vcx);
    }

    fn next_page(&mut self) {
        update_reader(&self.view, self.vcx, |r, _, cx| r.next_page(cx));
        settle(self.vcx);
    }

    fn stored(&self) -> Vec<ReadingPosition> {
        self.positions.lock().unwrap().clone()
    }

    fn percent(&mut self) -> u64 {
        read_reader(&self.view, self.vcx, |r| r.percent())
    }

    fn top(&mut self) -> (u32, Option<u32>) {
        read_reader(&self.view, self.vcx, |r| {
            let place = r.model.column_place();
            (place.chapter, r.model.column().offset(place))
        })
    }

    /// The reader can store the place of the last move late, but no other place.
    #[track_caller]
    fn assert_kept(&mut self, before: &Kept, what: &str) {
        let stored = self.stored();
        let new = &stored[before.stored.len()..];
        let other = new
            .iter()
            .find(|place| Some(*place) != before.place.as_ref());
        assert_eq!(other, None, "{what}: {:?} is the place", before.place);
        assert_eq!(self.percent(), before.percent, "{what}: the percent");
    }

    fn keep(&mut self) -> Kept {
        let (chapter, offset) = self.top();
        Kept {
            stored: self.stored(),
            place: offset.map(|offset| ReadingPosition {
                chapter: path(chapter),
                offset,
            }),
            percent: self.percent(),
        }
    }
}

struct Kept {
    stored: Vec<ReadingPosition>,
    place: Option<ReadingPosition>,
    percent: u64,
}

/// The last chapter is lower than a high view, and higher than a low one.
const SHORT: usize = 3;

fn scrolled_into_the_last_chapter(reading: &mut Reading) {
    for _ in 0..200 {
        let (chapter, offset) = reading.top();
        if chapter == 1 && offset >= Some(200) {
            let read = read_reader(&reading.view, reading.vcx, |r| r.at_last_spread());
            assert!(!read, "the end does not show");
            return;
        }
        reading.scroll(60.);
    }
    panic!("the last chapter does not come");
}

#[test]
fn a_short_last_chapter_keeps_its_stored_place_in_a_higher_window_and_a_smaller_text() {
    let changes: [(&str, (f32, f32), Act, Act); 3] = [
        (
            "a higher window",
            (19., 450.),
            |r| r.window(WIDTH, 1300.),
            |r| r.window(WIDTH, 450.),
        ),
        (
            "full screen",
            (19., 600.),
            |r| r.window(WIDTH, 1080.),
            |r| r.window(WIDTH, 600.),
        ),
        (
            "a smaller text",
            (26., 800.),
            |r| r.text(14.),
            |r| r.text(26.),
        ),
    ];
    for (what, (font_size, height), change, undo) in changes {
        let mut cx = TestAppContext::single();
        let shape = (ReadingView::Scroll, font_size, height);
        let mut reading = Reading::open(&mut cx, shape, SHORT, 2, None);
        scrolled_into_the_last_chapter(&mut reading);
        let (before, top) = (reading.keep(), reading.top());
        change(&mut reading);
        assert_eq!(reading.top().0, 0, "{what}: the view shows two chapters");
        reading.assert_kept(&before, what);
        undo(&mut reading);
        reading.assert_kept(&before, &format!("{what}, undone"));
        assert_eq!(reading.top(), top, "{what}, undone");
    }
}

#[test]
fn a_page_of_a_short_last_chapter_keeps_its_stored_place_in_the_view_scroll() {
    let mut cx = TestAppContext::single();
    let mut reading = Reading::open(&mut cx, (ReadingView::Pages, 26., 450.), SHORT, 2, None);
    reading.window(700., 450.);
    while read_reader(&reading.view, reading.vcx, |r| {
        r.model.place.spread.chapter == 0
    }) {
        reading.next_page();
    }
    reading.next_page();
    let stored = reading.stored();
    let last = stored.last().unwrap().clone();
    assert!(last.chapter == path(1) && last.offset > 0, "{last:?}");
    let before = Kept {
        stored,
        place: None,
        percent: reading.percent(),
    };
    assert!(before.percent < 100);
    let changes: [(&str, Act); 4] = [
        ("a larger window", |r| r.window(1280., 1000.)),
        ("a smaller text", |r| r.text(16.)),
        ("the view Scroll", |r| r.view(ReadingView::Scroll)),
        ("the view Pages", |r| r.view(ReadingView::Pages)),
    ];
    for (what, change) in changes {
        change(&mut reading);
        reading.assert_kept(&before, what);
    }
}

#[test]
fn a_book_that_opens_inside_a_page_stores_no_place_before_a_move() {
    opens_store_nothing(ReadingView::Pages);
}

#[test]
fn a_book_that_opens_in_its_last_screen_of_the_view_scroll_stores_no_place_before_a_move() {
    opens_store_nothing(ReadingView::Scroll);
}

fn opens_store_nothing(view: ReadingView) {
    let changes: [(&str, Act); 5] = [
        ("the open", |_| {}),
        ("a larger text", |r| r.text(26.)),
        ("a smaller text", |r| r.text(14.)),
        ("a narrower window", |r| r.window(700., 600.)),
        ("the other view", |r| {
            r.set(|settings| {
                settings.view = match settings.view {
                    ReadingView::Pages => ReadingView::Scroll,
                    ReadingView::Scroll => ReadingView::Pages,
                }
            })
        }),
    ];
    for at in [4000, 12600] {
        let mut cx = TestAppContext::single();
        let shape = (view, 19., 800.);
        let mut reading = Reading::open(&mut cx, shape, 40, 1, Some((0, at)));
        let percent = reading.percent();
        assert_eq!(percent, u64::from(at) * 100 / 12799, "{view:?}, {at}");
        let before = Kept {
            stored: vec![],
            place: None,
            percent,
        };
        for (what, change) in changes {
            change(&mut reading);
            reading.assert_kept(&before, &format!("{view:?}, {at}, {what}"));
        }
    }
}
