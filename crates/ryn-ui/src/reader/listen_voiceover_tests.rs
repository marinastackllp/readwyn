use gpui::accesskit::{
    Action, ActionData, ActionRequest, Node, NodeId, Role, TextPosition, TextSelection, TreeId,
};
use gpui::{Entity, Focusable, VisualTestContext};
use ryn_view::reader::continuous::CursorAt;
use ryn_view::reader::keyselect::KeyStep;
use std::collections::HashMap;

use super::without_frames_tests::{CHAPTERS, PARAGRAPHS, Reads, WORDS, hear, opened_at, path_of};
use super::*;

/// VoiceOver at the open reader. It starts a new reading where the document asks for its cursor,
/// else at the first line of the document.
struct VoiceOver<'a> {
    reader: Entity<ReaderView>,
    backend: Arc<Reads>,
    cx: &'a mut VisualTestContext,
}

impl VoiceOver<'_> {
    fn act(&mut self, act: impl FnOnce(&mut ReaderView, &mut Context<ReaderView>)) {
        self.reader.update(self.cx, act);
        self.rest();
    }

    fn rest(&mut self) {
        hear(&self.reader, self.cx);
        self.cx.executor().advance_clock(Duration::from_secs(1));
        self.cx.run_until_parked();
        self.cx.simulate_next_frame();
        self.cx.run_until_parked();
    }

    fn document(&mut self) -> (HashMap<NodeId, Node>, Node) {
        let (nodes, focus) = self
            .cx
            .update(|window, _| (window.a11y_nodes(), window.a11y_focus()));
        let nodes: HashMap<_, _> = nodes.into_iter().collect();
        let document = nodes[&focus.expect("a focus")].clone();
        assert_eq!(document.role(), Role::Document);
        (nodes, document)
    }

    fn asked(&mut self) -> Option<NodeId> {
        self.document().1.details().first().copied()
    }

    fn start(&mut self) -> NodeId {
        let (nodes, document) = self.document();
        if let Some(asked) = document.details().first() {
            return *asked;
        }
        let mut node = document.children()[0];
        while let Some(child) = nodes[&node].children().first() {
            node = *child;
        }
        node
    }

    fn lines(&mut self) -> Vec<NodeId> {
        self.nodes(&[Role::TextRun])
    }

    /// In the order of the reading, also of the page of a chapter under the document.
    fn nodes(&mut self, roles: &[Role]) -> Vec<NodeId> {
        let nodes = self.cx.update(|window, _| window.a11y_nodes());
        let root = nodes[0].0;
        let nodes: HashMap<_, _> = nodes.into_iter().collect();
        let mut found = Vec::new();
        let mut open = vec![(root, false)];
        while let Some((id, in_document)) = open.pop() {
            let node = &nodes[&id];
            if in_document && roles.contains(&node.role()) {
                found.push(id);
            }
            let in_document = in_document || node.role() == Role::Document;
            let children = node.children().iter().rev();
            open.extend(children.map(|child| (*child, in_document)));
        }
        found
    }

    fn percent(&mut self) -> u64 {
        let percent = |reader: &ReaderView, _: &gpui::App| reader.model.percent();
        self.reader.read_with(self.cx, percent)
    }

    /// A caret stops on no picture.
    fn caret_to_the_end(&mut self) {
        let start = self.start();
        let nodes = self.nodes(&[Role::TextRun, Role::Image]);
        let lines = self.lines();
        let mut nodes = nodes.into_iter().skip_while(|node| *node != start);
        let mut next = nodes.find(|node| lines.contains(node));
        while let Some(node) = next {
            self.put_caret(node, 0);
            let lines = self.lines();
            let read = lines.iter().position(|of| *of == node).expect("the line");
            next = lines.get(read + 1).copied();
        }
    }

    fn read_to_the_end(&mut self) {
        let mut next = Some(self.start());
        while let Some(node) = next {
            self.read(node);
            let nodes = self.nodes(&[Role::TextRun, Role::Image]);
            let read = nodes.iter().position(|of| *of == node).expect("the node");
            next = nodes.get(read + 1).copied();
        }
    }

    fn read(&mut self, line: NodeId) {
        self.ask(line, Action::ScrollIntoView, None);
    }

    fn put_caret(&mut self, line: NodeId, character_index: usize) {
        let at = TextPosition {
            node: line,
            character_index,
        };
        let caret = TextSelection {
            anchor: at,
            focus: at,
        };
        let data = ActionData::SetTextSelection(caret);
        self.ask(line, Action::SetTextSelection, Some(data));
    }

    fn ask(&mut self, line: NodeId, action: Action, data: Option<ActionData>) {
        let request = ActionRequest {
            action,
            target_tree: TreeId::ROOT,
            target_node: line,
            data,
        };
        self.cx
            .update(|window, cx| window.a11y_perform(request, cx));
        self.rest();
    }

    fn stored(&mut self) -> (String, u32) {
        let stored = self.backend.stored.lock().unwrap().clone();
        stored
            .map(|place| (place.chapter, place.offset))
            .expect("a stored place")
    }

    fn view(&mut self) -> (ryn_view::reader::model::SpreadRef, f32) {
        self.reader.read_with(self.cx, |reader, _| {
            (reader.model.place.spread, reader.model.place.scroll_y)
        })
    }

    fn assert_a_new_reading_stays(&mut self) {
        let (stored, view) = (self.stored(), self.view());
        let start = self.start();
        self.read(start);
        assert_eq!(self.stored(), stored);
        assert_eq!(self.view(), view);
        assert_eq!(self.start(), start, "the cursor stays");
    }
}

fn voiceover_at(
    cx: &mut gpui::TestAppContext,
    book: Reads,
    view: ReadingView,
    (chapter, offset): (u32, u32),
    test: impl FnOnce(&mut VoiceOver<'_>),
) {
    let place = ryn_api::ReadingPosition::new(path_of(chapter), offset);
    let backend = Arc::new(book);
    *backend.stored.lock().unwrap() = Some(place.clone());
    let settings = ReaderSettings {
        view,
        page_turn: PageTurn::None,
        ..ReaderSettings::default()
    };
    let (screen, cx) = opened_at(cx, backend.clone(), settings, Some(place));
    let reader = screen.read_with(cx, |screen, _| screen.reader.clone());
    cx.simulate_resize(gpui::size(px(700.), px(700.)));
    let focus = reader.read_with(cx, |reader, cx| reader.focus_handle(cx));
    cx.update(|window, _| {
        window.set_a11y_forced(true);
        window.focus(&focus);
    });
    let mut voiceover = VoiceOver {
        reader,
        backend,
        cx,
    };
    voiceover.rest();
    test(&mut voiceover);
}

/// The run of the line is gone with the old layout, and its element with it.
fn keeps_the_place_after(
    cx: &mut gpui::TestAppContext,
    view: ReadingView,
    new_layout: impl FnOnce(&mut VoiceOver<'_>),
) {
    voiceover_at(cx, Reads::default(), view, (1, 1500), |vo| {
        let line = vo.start();
        vo.read(line);
        new_layout(vo);
        assert!(vo.asked().is_some());
        vo.assert_a_new_reading_stays();
    });
}

#[gpui::test]
fn a_new_reading_of_voiceover_keeps_the_place_after_contents_opens(cx: &mut gpui::TestAppContext) {
    keeps_the_place_after(cx, ReadingView::Pages, |vo| {
        vo.act(|reader, cx| reader.toggle_panel(ReaderPanel::Contents, cx));
    });
}

#[gpui::test]
fn a_new_reading_of_voiceover_keeps_the_place_after_a_new_text_size(cx: &mut gpui::TestAppContext) {
    keeps_the_place_after(cx, ReadingView::Scroll, |vo| set_text_size(vo, 30.0));
}

fn set_text_size(vo: &mut VoiceOver<'_>, size: f32) {
    vo.act(|reader, cx| {
        let settings = ReaderSettings {
            font_size: Some(size),
            ..reader.model.doc.settings
        };
        reader.set_settings(settings, cx);
    });
}

fn select_word(vo: &mut VoiceOver<'_>) {
    vo.act(|reader, cx| reader.select_by_key(KeyStep::NextWord, cx));
}

#[gpui::test]
fn a_new_reading_of_voiceover_keeps_the_place_with_selected_text(cx: &mut gpui::TestAppContext) {
    voiceover_at(cx, Reads::default(), ReadingView::Pages, (1, 1500), |vo| {
        let line = vo.start();
        vo.read(line);
        select_word(vo);
        assert_eq!(vo.asked(), Some(line));
        vo.assert_a_new_reading_stays();
        let selection = |vo: &mut VoiceOver<'_>| {
            let of = |reader: &ReaderView, _: &gpui::App| reader.model.marks.selection.clone();
            vo.reader.read_with(vo.cx, of)
        };
        let one = selection(vo).expect("the word stays selected");
        select_word(vo);
        assert!(selection(vo).is_some_and(|two| two.start == one.start && two.end > one.end));
    });
}

#[gpui::test]
fn a_new_reading_of_voiceover_keeps_the_place_after_a_new_layout_of_selected_text(
    cx: &mut gpui::TestAppContext,
) {
    keeps_the_place_after(cx, ReadingView::Pages, |vo| {
        select_word(vo);
        set_text_size(vo, 30.0);
        let selected = |reader: &ReaderView, _: &gpui::App| reader.model.marks.selection.is_some();
        assert!(vo.reader.read_with(vo.cx, selected));
    });
}

/// The run of the broken word is on the page before. After a new layout, the cursor can be at any
/// character of the word.
#[gpui::test]
fn the_cursor_of_voiceover_stays_on_a_page_that_starts_in_a_broken_word(
    cx: &mut gpui::TestAppContext,
) {
    let book = Reads {
        long_words: true,
        ..Reads::default()
    };
    voiceover_at(cx, book, ReadingView::Pages, (1, 1500), |vo| {
        set_text_size(vo, 17.0);
        let start = vo.reader.read_with(vo.cx, |reader, _| {
            let mut pages = reader.model.pages.layouts[&1].pages.iter();
            let broken = pages.find(|page| page.start % 15 > 0);
            broken.expect("a page that starts in a word").start
        });
        vo.act(|reader, cx| {
            reader.go_to(1, start, cx);
            reader.model.reach_cursor(1, CursorAt::Line(start + 1));
        });
        vo.assert_a_new_reading_stays();
        let cursor = |reader: &ReaderView, _: &gpui::App| reader.model.place.a11y_cursor;
        let cursor = vo.reader.read_with(vo.cx, cursor);
        let on_page = |at: &CursorAt| matches!(at, CursorAt::Line(line) if *line >= start);
        assert!(cursor.is_some_and(|(_, at)| on_page(&at)), "{cursor:?}");
    });
}

/// The page after a new layout starts after the line that VoiceOver read. VoiceOver comes to the page,
/// and a reading that goes on from the old line is no reading back.
#[gpui::test]
fn a_reading_from_the_old_line_after_the_cursor_moved_keeps_a_finished_book(
    cx: &mut gpui::TestAppContext,
) {
    let last = CHAPTERS - 1;
    let end = PARAGRAPHS * WORDS * 5;
    let (book, view) = (Reads::default(), ReadingView::Scroll);
    voiceover_at(cx, book, view, (last, end), |vo| {
        let first = |reader: &ReaderView, _: &gpui::App| reader.shown_ranges()[0].1.start;
        let line = vo.reader.read_with(vo.cx, first) + 10;
        vo.act(|reader, cx| reader.reach(last, line, false, cx));
        vo.cx.simulate_resize(gpui::size(px(700.), px(400.)));
        vo.rest();
        assert!(vo.reader.read_with(vo.cx, first) > line + 5);
        let asked = vo.asked().expect("a line that shows");
        vo.read(asked);
        let cursor = |reader: &ReaderView, _: &gpui::App| reader.model.place.a11y_cursor;
        let cursor = vo.reader.read_with(vo.cx, cursor);
        let is_later = |at: CursorAt| matches!(at, CursorAt::Line(at) if at > line + 5);
        assert!(cursor.is_some_and(|(_, at)| is_later(at)), "{cursor:?}");
        vo.act(|reader, cx| reader.reach(last, line + 5, false, cx));
        assert_eq!(vo.stored(), (path_of(last), end));
        vo.act(|reader, cx| reader.reach(last, 0, false, cx));
        assert!(vo.stored().1 < end, "a reading back");
    });
}

/// VoiceOver went to the line that the document named, and it read nothing yet.
#[gpui::test]
fn the_cursor_of_voiceover_goes_to_the_start_of_a_chapter_after_a_jump(
    cx: &mut gpui::TestAppContext,
) {
    let (book, view) = (Reads::default(), ReadingView::Pages);
    voiceover_at(cx, book, view, (1, 1500), |vo| {
        let opened_at = vo.asked().expect("a line in the chapter");
        vo.act(|reader, cx| reader.go_to(1, 0, cx));
        assert!(vo.asked().is_some_and(|line| line != opened_at));
        vo.assert_a_new_reading_stays();
        assert_eq!(vo.stored(), (path_of(1), 0));
    });
}

/// The last line of the chapter is above the view, and no line of the chapter is in it.
#[gpui::test]
fn a_new_reading_of_voiceover_keeps_the_place_at_the_blank_end_of_a_chapter(
    cx: &mut gpui::TestAppContext,
) {
    let (book, view) = (Reads::default(), ReadingView::Scroll);
    voiceover_at(cx, book, view, (1, 2900), |vo| {
        vo.act(|reader, cx| {
            let shows = |reader: &ReaderView| {
                let shown = reader.shown_ranges();
                shown.iter().any(|(chapter, _)| *chapter == 1)
            };
            let mut steps = 0..200;
            while steps.next().is_some() && shows(reader) {
                reader.scroll_by(10.0, cx);
            }
            let end = reader.model.chapter_end(1).map(|end| (1, end));
            assert_eq!(reader.model.first_line_in_view(), end);
        });
        vo.assert_a_new_reading_stays();
    });
}

/// Each frame of a scroll would move the cursor.
#[gpui::test]
fn the_cursor_of_voiceover_waits_for_the_end_of_a_scroll(cx: &mut gpui::TestAppContext) {
    let (book, view) = (Reads::default(), ReadingView::Scroll);
    voiceover_at(cx, book, view, (1, 1500), |vo| {
        let before = vo.asked();
        let scroll = |reader: &mut ReaderView, cx: &mut Context<ReaderView>| {
            reader.scroll_by(900.0, cx);
        };
        vo.reader.update(vo.cx, scroll);
        vo.cx.run_until_parked();
        vo.cx.simulate_next_frame();
        assert_eq!(vo.asked(), None);
        vo.rest();
        assert!(vo.asked().is_some_and(|line| Some(line) != before));
    });
}

fn with_pictures(before: u32) -> Reads {
    Reads {
        pictures: Some((1, before, 2)),
        ..Reads::default()
    }
}

#[gpui::test]
fn a_new_reading_of_voiceover_starts_at_the_picture_that_it_read(cx: &mut gpui::TestAppContext) {
    let view = ReadingView::Pages;
    voiceover_at(cx, with_pictures(5), view, (1, 0), |vo| {
        let (nodes, _) = vo.document();
        let mut pictures = nodes.iter().filter(|(_, node)| node.role() == Role::Image);
        let picture = *pictures.next().expect("a picture").0;
        vo.read(picture);
        assert_eq!(vo.asked(), Some(picture));
        vo.assert_a_new_reading_stays();
    });
}

#[gpui::test]
fn the_cursor_of_voiceover_goes_to_the_picture_of_a_page_without_text(
    cx: &mut gpui::TestAppContext,
) {
    let view = ReadingView::Pages;
    voiceover_at(cx, with_pictures(0), view, (1, 1500), |vo| {
        vo.act(|reader, cx| reader.go_to(1, 0, cx));
        let (nodes, _) = vo.document();
        let asked = vo.asked().map(|asked| nodes[&asked].role());
        assert_eq!(asked, Some(Role::Image));
        vo.assert_a_new_reading_stays();
    });
}

const LAST_CHAPTER: u32 = CHAPTERS - 1;

fn read_on_into_a_short_last_chapter(
    cx: &mut gpui::TestAppContext,
    before_the_end: u32,
    shows_all: bool,
) {
    let book = Reads {
        short: Some((LAST_CHAPTER, 2)),
        ..Reads::default()
    };
    let start = PARAGRAPHS * WORDS * 5 - before_the_end;
    let view = ReadingView::Scroll;
    voiceover_at(cx, book, view, (LAST_CHAPTER - 1, start), |vo| {
        let at_end = |reader: &ReaderView, _: &gpui::App| reader.model.at_last_spread();
        assert_eq!(vo.reader.read_with(vo.cx, at_end), shows_all);
        let mut line = vo.start();
        loop {
            let percent = vo
                .reader
                .read_with(vo.cx, |reader, _| reader.model.percent());
            assert!(percent < 100 || !shows_all, "before the last line");
            vo.read(line);
            let lines = vo.lines();
            let read = lines.iter().position(|of| *of == line).expect("the line");
            let Some(next) = lines.get(read + 1) else {
                break;
            };
            line = *next;
        }
        assert_eq!(vo.stored(), (path_of(LAST_CHAPTER), 2 * WORDS * 5));
    });
}

#[gpui::test]
fn voiceover_reads_on_into_a_last_chapter_that_shows_with_the_chapter_before(
    cx: &mut gpui::TestAppContext,
) {
    read_on_into_a_short_last_chapter(cx, 5, true);
}

#[gpui::test]
fn voiceover_reads_on_into_a_last_chapter_that_goes_on_under_the_view(
    cx: &mut gpui::TestAppContext,
) {
    read_on_into_a_short_last_chapter(cx, 300, false);
}

#[gpui::test]
fn the_place_goes_with_voiceover_into_a_short_last_chapter(cx: &mut gpui::TestAppContext) {
    let book = Reads {
        short: Some((LAST_CHAPTER, 2)),
        ..Reads::default()
    };
    let (view, end) = (ReadingView::Scroll, PARAGRAPHS * WORDS * 5);
    voiceover_at(cx, book, view, (LAST_CHAPTER - 1, end - 5), |vo| {
        let view = vo.view();
        let lines = vo.lines();
        vo.read(lines[lines.len() - 3]);
        assert_eq!(vo.view(), view);
        let (chapter, offset) = vo.stored();
        assert_eq!(chapter, path_of(LAST_CHAPTER));
        assert!((1..2 * WORDS * 5).contains(&offset), "{offset}");
    });
}

fn reach_the_last_line_again(cx: &mut gpui::TestAppContext, view: ReadingView) {
    let book = Reads {
        short: Some((LAST_CHAPTER, 12)),
        ..Reads::default()
    };
    voiceover_at(cx, book, view, (LAST_CHAPTER, 0), |vo| {
        let end = vo.backend.end(LAST_CHAPTER);
        vo.act(|reader, cx| reader.go_to(LAST_CHAPTER, end, cx));
        for character in [None, Some(0), Some(5)] {
            let last = *vo.lines().last().expect("a line");
            match character {
                Some(character) => vo.put_caret(last, character),
                None => vo.read(last),
            }
            let model = |reader: &ReaderView, _: &gpui::App| {
                (reader.model.at_last_spread(), reader.model.percent() < 100)
            };
            assert_eq!(vo.reader.read_with(vo.cx, model), (true, true));
            assert!(vo.stored().1 < end);
        }
    });
}

#[gpui::test]
fn the_last_line_reached_again_after_a_jump_does_not_finish_the_book_in_pages(
    cx: &mut gpui::TestAppContext,
) {
    reach_the_last_line_again(cx, ReadingView::Pages);
}

#[gpui::test]
fn the_last_line_reached_again_after_a_jump_does_not_finish_the_book_in_scroll(
    cx: &mut gpui::TestAppContext,
) {
    reach_the_last_line_again(cx, ReadingView::Scroll);
}

/// All pages of the last chapter start at the same offset.
#[gpui::test]
fn the_caret_stays_on_the_blank_page_where_a_screen_reader_put_it(cx: &mut gpui::TestAppContext) {
    let book = Reads {
        short: Some((LAST_CHAPTER, 0)),
        ending: Some((80, 0)),
        ..Reads::default()
    };
    voiceover_at(cx, book, ReadingView::Pages, (LAST_CHAPTER, 0), |vo| {
        vo.cx.simulate_resize(gpui::size(px(1300.), px(900.)));
        vo.rest();
        let lines = vo.lines();
        assert!(lines.len() > 1, "{lines:?}");
        for line in lines {
            vo.put_caret(line, 0);
            let caret = vo
                .document()
                .1
                .text_selection()
                .map(|caret| caret.focus.node);
            assert_eq!(caret, Some(line));
        }
    });
}

fn jump_over_unread_nodes_in_scroll(
    cx: &mut gpui::TestAppContext,
    paragraphs: u32,
    ending: Option<(usize, u32)>,
) {
    for from in [LAST_CHAPTER - 1, LAST_CHAPTER] {
        let book = Reads {
            short: Some((LAST_CHAPTER, paragraphs)),
            ending,
            ..Reads::default()
        };
        let start = match from {
            LAST_CHAPTER => 0,
            _ => book.end(from) - 300,
        };
        voiceover_at(cx, book, ReadingView::Scroll, (from, start), |vo| {
            vo.cx.simulate_resize(gpui::size(px(700.), px(700.)));
            vo.rest();
            let first = vo.start();
            vo.read(first);
            let nodes = vo.nodes(&[Role::TextRun, Role::Image]);
            let read = nodes.iter().position(|node| *node == first);
            assert!(read.expect("the node") + 2 < nodes.len(), "from {from}");
            vo.read(nodes[nodes.len() - 1]);
            assert!(vo.percent() < 100, "from {from}");
        });
    }
}

#[gpui::test]
fn a_jump_to_the_last_line_in_scroll_does_not_finish_the_book(cx: &mut gpui::TestAppContext) {
    jump_over_unread_nodes_in_scroll(cx, 4, None);
}

#[gpui::test]
fn a_jump_to_the_last_blank_page_in_scroll_does_not_finish_the_book(cx: &mut gpui::TestAppContext) {
    jump_over_unread_nodes_in_scroll(cx, 2, Some((25, 0)));
}

#[gpui::test]
fn a_jump_to_the_last_picture_in_scroll_does_not_finish_the_book(cx: &mut gpui::TestAppContext) {
    jump_over_unread_nodes_in_scroll(cx, 2, Some((0, 1)));
}

fn ends_with_line(paragraphs: u32, lines: usize, pictures: u32) -> Reads {
    Reads {
        short: Some((LAST_CHAPTER, paragraphs)),
        ending: Some((lines, pictures)),
        ends_with_line: true,
        ..Reads::default()
    }
}

fn before_the_last_chapter() -> (u32, u32) {
    (LAST_CHAPTER - 1, Reads::default().end(LAST_CHAPTER - 1) - 5)
}

#[gpui::test]
fn a_reading_in_scroll_of_a_picture_and_a_line_finishes_the_book(cx: &mut gpui::TestAppContext) {
    for caret in [true, false] {
        let book = ends_with_line(0, 0, 1);
        voiceover_at(
            cx,
            book,
            ReadingView::Scroll,
            before_the_last_chapter(),
            |vo| {
                vo.cx.simulate_resize(gpui::size(px(700.), px(700.)));
                vo.rest();
                assert!(vo.percent() < 100);
                if caret {
                    vo.caret_to_the_end();
                } else {
                    vo.read_to_the_end();
                }
                assert_eq!(vo.percent(), 100, "caret: {caret}");
            },
        );
    }
}

fn read_the_line_after_empty_pages(cx: &mut gpui::TestAppContext, view: ReadingView, page: usize) {
    for caret in [true, false] {
        let book = ends_with_line(0, 40, 0);
        voiceover_at(cx, book, view, before_the_last_chapter(), |vo| {
            vo.cx.simulate_resize(gpui::size(px(700.), px(700.)));
            vo.rest();
            vo.act(|reader, cx| reader.next_page(cx));
            assert!(vo.percent() < 100);
            vo.act(|reader, cx| reader.reach(LAST_CHAPTER, 0, caret, cx));
            let shown = |reader: &ReaderView, _: &gpui::App| reader.model.place.spread.page;
            assert_eq!(vo.reader.read_with(vo.cx, shown), page);
            assert_eq!(vo.percent(), 100, "caret: {caret}");
        });
    }
}

#[gpui::test]
fn a_reading_in_scroll_of_empty_lines_and_a_line_finishes_the_book(cx: &mut gpui::TestAppContext) {
    read_the_line_after_empty_pages(cx, ReadingView::Scroll, 1);
}

#[gpui::test]
fn a_reading_in_pages_of_empty_lines_and_a_line_finishes_the_book(cx: &mut gpui::TestAppContext) {
    read_the_line_after_empty_pages(cx, ReadingView::Pages, 2);
}

#[gpui::test]
fn a_reading_in_scroll_by_paragraph_finishes_the_book(cx: &mut gpui::TestAppContext) {
    for caret in [true, false] {
        let book = ends_with_line(4, 0, 0);
        voiceover_at(cx, book, ReadingView::Scroll, (LAST_CHAPTER, 0), |vo| {
            vo.cx.simulate_resize(gpui::size(px(700.), px(700.)));
            vo.rest();
            assert!(vo.percent() < 100, "caret: {caret}");
            for paragraph in 0..=4 {
                let start = paragraph * WORDS * 5;
                vo.act(|reader, cx| reader.reach(LAST_CHAPTER, start, caret, cx));
            }
            assert_eq!(vo.percent(), 100, "caret: {caret}");
        });
    }
}

#[gpui::test]
fn a_caret_that_goes_by_word_ends_into_a_short_last_line_finishes_the_book(
    cx: &mut gpui::TestAppContext,
) {
    for view in [ReadingView::Scroll, ReadingView::Pages] {
        for ends in [&[2, 9][..], &[9]] {
            let book = ends_with_line(4, 40, 0);
            let line = book.start_of_line(LAST_CHAPTER);
            voiceover_at(cx, book, view, (LAST_CHAPTER, line - 100), |vo| {
                vo.cx.simulate_resize(gpui::size(px(700.), px(700.)));
                vo.rest();
                vo.act(|reader, cx| reader.reach(LAST_CHAPTER, line - 1, true, cx));
                assert!(vo.percent() < 100, "{view:?}");
                for end in ends {
                    vo.act(|reader, cx| reader.reach(LAST_CHAPTER, line + end, true, cx));
                }
                assert_eq!(vo.percent(), 100, "{view:?}, {ends:?}");
            });
        }
    }
}

#[gpui::test]
fn a_first_jump_in_scroll_to_the_last_picture_does_not_finish_the_book(
    cx: &mut gpui::TestAppContext,
) {
    let book = Reads {
        short: Some((LAST_CHAPTER, 3)),
        ending: Some((0, 1)),
        ..Reads::default()
    };
    voiceover_at(
        cx,
        book,
        ReadingView::Scroll,
        before_the_last_chapter(),
        |vo| {
            vo.cx.simulate_resize(gpui::size(px(1300.), px(900.)));
            vo.rest();
            let picture = *vo.nodes(&[Role::Image]).last().expect("the picture");
            vo.read(picture);
            assert!(vo.percent() < 100);
        },
    );
}

#[derive(Debug, Clone, Copy)]
enum Start {
    Open,
    Contents,
    PageBeforeTheLast,
    EndThenBack,
}

fn read_to_an_end_without_text(
    cx: &mut gpui::TestAppContext,
    (paragraphs, lines, pictures): (u32, usize, u32),
    start: Start,
    view: ReadingView,
) {
    let pages = ReadingView::Pages;
    let sizes = [(700., 700.), (1300., 900.)];
    let count = if view == pages { 2 } else { 1 };
    for (width, height) in sizes.into_iter().take(count) {
        let book = Reads {
            short: Some((LAST_CHAPTER, paragraphs)),
            ending: Some((lines, pictures)),
            ..Reads::default()
        };
        let chapter = match start {
            Start::Contents => 0,
            _ => LAST_CHAPTER,
        };
        voiceover_at(cx, book, view, (chapter, 0), |vo| {
            vo.cx.simulate_resize(gpui::size(px(width), px(height)));
            vo.rest();
            match start {
                Start::Open => vo.read_to_the_end(),
                Start::Contents => {
                    vo.act(|reader, cx| reader.go_to(LAST_CHAPTER, 0, cx));
                    vo.read_to_the_end();
                }
                Start::PageBeforeTheLast => {
                    let is_before = |reader: &ReaderView, _: &gpui::App| {
                        let pages = &reader.model.pages;
                        let per = pages.pages_per_spread();
                        let count = pages.layouts[&LAST_CHAPTER].pages.len();
                        reader.model.place.spread.page + per < pages.spread_start(count - 1)
                    };
                    while view == pages && vo.reader.read_with(vo.cx, is_before) {
                        vo.act(|reader, cx| reader.next_page(cx));
                    }
                    vo.read_to_the_end();
                }
                Start::EndThenBack => {
                    let end = vo.backend.end(LAST_CHAPTER);
                    vo.act(|reader, cx| reader.go_to(LAST_CHAPTER, end, cx));
                    for back in 1..=2 {
                        let nodes = vo.nodes(&[Role::TextRun, Role::Image]);
                        vo.read(nodes[nodes.len() - back]);
                    }
                }
            }
            let finishes = !matches!(start, Start::EndThenBack);
            assert_eq!(
                vo.percent() == 100,
                finishes,
                "{view:?}, {width} x {height}"
            );
        });
    }
}

macro_rules! for_each_end_without_text {
    ($view:expr; $($name:ident: $shape:expr,)*) => {
        $(mod $name {
            use super::*;

            #[gpui::test]
            fn from_the_open(cx: &mut gpui::TestAppContext) {
                read_to_an_end_without_text(cx, $shape, Start::Open, $view);
            }

            #[gpui::test]
            fn from_a_contents_jump(cx: &mut gpui::TestAppContext) {
                read_to_an_end_without_text(cx, $shape, Start::Contents, $view);
            }

            #[gpui::test]
            fn from_the_page_before_the_last(cx: &mut gpui::TestAppContext) {
                read_to_an_end_without_text(cx, $shape, Start::PageBeforeTheLast, $view);
            }

            #[gpui::test]
            fn not_with_a_step_back_from_the_end(cx: &mut gpui::TestAppContext) {
                read_to_an_end_without_text(cx, $shape, Start::EndThenBack, $view);
            }
        })*
    };
}

macro_rules! for_each_view_and_end_without_text {
    ($($ends:tt)*) => {
        mod in_pages {
            use super::*;

            for_each_end_without_text! { ReadingView::Pages; $($ends)* }
        }

        mod in_scroll {
            use super::*;

            for_each_end_without_text! { ReadingView::Scroll; $($ends)* }
        }
    };
}

mod voiceover_finishes_a_book_that_ends_with {
    use super::*;

    for_each_view_and_end_without_text! {
        a_picture: (0, 0, 1),
        two_pictures: (0, 0, 2),
        three_empty_lines_and_a_picture: (0, 3, 1),
        forty_empty_lines_and_a_picture: (0, 40, 1),
        eighty_empty_lines_and_a_picture: (0, 80, 1),
        text_and_forty_empty_lines_and_a_picture: (1, 40, 1),
        forty_empty_lines: (0, 40, 0),
        eighty_empty_lines: (0, 80, 0),
    }
}
