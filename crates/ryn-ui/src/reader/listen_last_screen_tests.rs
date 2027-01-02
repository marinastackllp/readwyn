use super::page_follows_tests::{LAST, LAST_CHAPTER, Listening, VIEWS, in_view, listening};
use super::without_frames_tests::path_of;
use super::*;

/// One screen before the last one.
const START: (u32, u32) = (LAST_CHAPTER, 300);
const LAST_SCREEN: u32 = 650;

fn stopped_on_the_last_screen(
    cx: &mut gpui::TestAppContext,
    then: impl FnOnce(&mut Listening<'_>),
) {
    listening(cx, in_view(ReadingView::Scroll), START, |listening| {
        for word in (START.1..LAST_SCREEN).step_by(30).chain([LAST_SCREEN]) {
            listening.hear(LAST_CHAPTER, word);
        }
        listening.act(ReaderView::stop_listening);
        then(listening);
    });
}

fn assert_finished(listening: &mut Listening<'_>, what: &str) {
    let end = (path_of(LAST_CHAPTER), (LAST + 1) * 5);
    assert_eq!(listening.percent(), 100, "{what}");
    assert_eq!(listening.stored(), Some(end), "{what}");
}

#[gpui::test]
fn a_scroll_after_a_stop_on_the_last_screen_finishes_the_book(cx: &mut gpui::TestAppContext) {
    stopped_on_the_last_screen(cx, |listening| {
        listening.act(|reader, cx| reader.scroll_by(300.0, cx));
        listening.act(ReaderView::next_page);
        assert_finished(listening, "a scroll and a page key");
    });
}

#[gpui::test]
fn a_screen_reader_that_reads_on_after_a_stop_finishes_the_book(cx: &mut gpui::TestAppContext) {
    for puts_caret in [true, false] {
        stopped_on_the_last_screen(cx, |listening| {
            for line in listening.lines_after(LAST_SCREEN) {
                listening.act(|reader, cx| reader.reach(LAST_CHAPTER, line, puts_caret, cx));
            }
            assert_finished(listening, &format!("puts the caret: {puts_caret}"));
        });
    }
}

#[gpui::test]
fn a_voice_that_reads_to_the_end_closes_no_panel(cx: &mut gpui::TestAppContext) {
    for view in VIEWS {
        listening(cx, in_view(view), START, |listening| {
            listening.act(|reader, cx| reader.toggle_panel(ReaderPanel::Settings, cx));
            for word in (START.1..LAST).step_by(30).chain([LAST]) {
                listening.hear(LAST_CHAPTER, word);
                listening.assert_panel_is_open(&format!("{view:?}, {word}"));
            }
            assert_finished(listening, &format!("{view:?}"));
        });
    }
}

#[gpui::test]
fn a_voice_that_skips_to_the_last_screen_scrolls_there(cx: &mut gpui::TestAppContext) {
    listening(cx, in_view(ReadingView::Scroll), START, |listening| {
        listening.act(|reader, cx| reader.toggle_panel(ReaderPanel::Settings, cx));
        listening.hear(LAST_CHAPTER, LAST_SCREEN);
        listening.assert_panel_is_open("a skip");
        assert_finished(listening, "a skip");
    });
}

impl Listening<'_> {
    fn assert_panel_is_open(&mut self, what: &str) {
        let panel = self.reader.read_with(self.cx, |r, _| r.panels.panel);
        assert_eq!(panel, Some(ReaderPanel::Settings), "{what}");
    }

    fn lines_after(&mut self, word: u32) -> Vec<u32> {
        self.reader.read_with(self.cx, |reader, _| {
            let pages = &reader.model.pages.layouts[&LAST_CHAPTER].pages;
            let lines = pages.iter().flat_map(|page| &page.lines);
            let starts = lines.filter_map(|line| Some(line.fragments.first()?.start));
            starts.filter(|start| *start > word * 5).collect()
        })
    }
}
