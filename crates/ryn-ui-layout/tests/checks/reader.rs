//! The reader: its chrome, popovers, and panels stay in the window and take their own
//! input.

use crate::common;

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use common::*;
use gpui::{
    Bounds, Modifiers, Pixels, ScrollDelta, ScrollWheelEvent, TestAppContext, TouchPhase,
    VisualTestContext, point, px,
};
use ryn_api::*;
use ryn_ui::reader::canvas::GpuiMeasure;
use ryn_ui::reader::text::TextRow;
use ryn_ui::reader::{ReaderPanel, ReaderView};
use ryn_view::reader::geometry::{FOOTER_HEIGHT, TOOLBAR_HEIGHT};
use ryn_view::reader::layout::{LayoutConfig, paginate};
use ryn_view::reader::model::HighlightPopover;

fn book(title: &str) -> (ReaderBook, RenderChapter) {
    let chapter = chapter(PROSE, 40, vec![]);
    (reader_book(title, &chapter, 3), chapter)
}

fn centre(b: Bounds<Pixels>) -> gpui::Point<Pixels> {
    point(
        b.origin.x + b.size.width / 2.,
        b.origin.y + b.size.height / 2.,
    )
}

/// Three notches of a mouse wheel at `at`: enough to turn a page.
fn wheel(vcx: &mut VisualTestContext, at: gpui::Point<Pixels>) {
    vcx.simulate_event(ScrollWheelEvent {
        position: at,
        delta: ScrollDelta::Lines(point(0., -3.)),
        modifiers: Modifiers::none(),
        touch_phase: TouchPhase::Moved,
    });
    settle(vcx);
}

#[test]
fn the_reader_opens_headless() {
    let mut cx = TestAppContext::single();
    let (book, chapter) = book("Middlemarch");
    let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 1280., 800.);
    // The first frame lays out the pages that show; the counting lays out the rest.
    count_until(&view, vcx, "the chapter", |r| r.page_count(0).is_some());
    let pages = read_reader(&view, vcx, |r| r.layout(0).unwrap().pages.len());
    assert!(pages > 4, "{pages} pages");
    let spread = bounds(vcx, "reader-spread");
    wheel(vcx, centre(spread));
    let page = read_reader(&view, vcx, |r| r.turn_target().map(|s| s.page));
    assert_eq!(page, Some(2), "the wheel turns to the next spread");
}

#[test]
fn a_long_footnote_stays_in_the_window_and_scrolls() {
    let mut cx = TestAppContext::single();
    let (book, chapter) = book("Middlemarch");
    let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 960., 640.);
    let note = "This note is long. ".repeat(160);
    assert!(note.len() >= 3000);
    update_reader(&view, vcx, move |r, _, cx| {
        r.popovers.footnote = Some(note);
        cx.notify();
    });
    let card = bounds(vcx, "footnote-card");
    assert!(f(card.top()) >= TOOLBAR_HEIGHT, "{card:?}");
    assert!(f(card.bottom()) <= 640. - FOOTER_HEIGHT, "{card:?}");
    let overflow = read_reader(&view, vcx, |r| r.footnote_overflow());
    assert!(overflow > 100., "the note scrolls: {overflow}");
}

/// The link of a footnote takes the width of its words, at the left of the popover
/// (`ReaderLight`).
#[test]
fn the_link_of_a_footnote_stays_at_the_left_of_the_popover() {
    let mut cx = TestAppContext::single();
    let mut chapter = chapter(PROSE, 40, vec![]);
    if let RenderBlock::Text(block) = &mut chapter.blocks[0] {
        block.inlines.push(Inline::Text(StyledRun {
            text: "1".into(),
            start: 0,
            style: RunStyle {
                scale: 1.0,
                superscript: true,
                ..RunStyle::default()
            },
            link: Some(std::sync::Arc::new(LinkTarget {
                chapter: 0,
                offset: 0,
                footnote: Some("The Via Sistina runs from the top of the Spanish Steps.".into()),
                web: None,
            })),
            ..Default::default()
        }));
    }
    let book = reader_book("Middlemarch", &chapter, 3);
    let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 1280., 800.);
    update_reader(&view, vcx, |r, _, cx| {
        assert!(r.open_first_footnote(cx));
    });
    settle(vcx);
    let card = bounds(vcx, "footnote-card");
    let link = bounds(vcx, "footnote-go");
    assert!(
        f(link.size.width) < f(card.size.width) / 2.,
        "the link fills the popover: {link:?} in {card:?}"
    );
    assert!(
        f(link.left()) - f(card.left()) < 16.,
        "{link:?} in {card:?}"
    );
}

#[test]
fn a_wheel_over_a_panel_or_a_popover_does_not_turn_the_page() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(
        PROSE,
        40,
        vec![PlacedHighlight {
            id: "h".into(),
            start: 10,
            end: 40,
            color: HighlightColor::Yellow,
            note: Some("A note of many lines. ".repeat(30)),
        }],
    );
    let book = reader_book("Middlemarch", &chapter, 60);
    let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 1280., 800.);
    let unturned = |view: &gpui::Entity<ryn_ui::LibraryWindow>, vcx: &mut VisualTestContext| {
        read_reader(view, vcx, |r| {
            r.turn_target().is_none() && r.model.place.spread.page == 0
        })
    };
    update_reader(&view, vcx, |r, _, cx| {
        r.toggle_panel(ReaderPanel::Contents, cx)
    });
    let panel = bounds(vcx, "reader-panel");
    wheel(vcx, centre(panel));
    assert!(
        unturned(&view, vcx),
        "a wheel over the contents turned the page"
    );

    update_reader(&view, vcx, |r, _, cx| {
        r.panels.panel = None;
        r.popovers.footnote = Some("A footnote. ".repeat(300));
        cx.notify();
    });
    let card = bounds(vcx, "footnote-card");
    wheel(vcx, centre(card));
    assert!(
        unturned(&view, vcx),
        "a wheel over the footnote turned the page"
    );

    update_reader(&view, vcx, |r, _, cx| {
        r.popovers.footnote = None;
        r.model.marks.popover = Some(HighlightPopover {
            id: "h".into(),
            color: HighlightColor::Yellow,
            note: Some("A note of many lines. ".repeat(30)),
            editing: false,
        });
        cx.notify();
    });
    let card = bounds(vcx, "highlight-popover");
    wheel(vcx, centre(card));
    assert!(
        unturned(&view, vcx),
        "a wheel over the highlight note turned the page"
    );
    let open = read_reader(&view, vcx, |r| r.model.marks.popover.is_some());
    assert!(open, "the popover stays open");
}

#[test]
fn a_long_note_keeps_the_note_editor_in_the_window() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(
        PROSE,
        40,
        vec![PlacedHighlight {
            id: "h".into(),
            start: 400,
            end: 440,
            color: HighlightColor::Blue,
            note: None,
        }],
    );
    let book = reader_book("Middlemarch", &chapter, 1);
    let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 1280., 800.);
    let note = (1..=30)
        .map(|n| format!("Line {n} of a long note."))
        .collect::<Vec<_>>()
        .join("\n");
    update_reader(&view, vcx, move |r, window, cx| {
        r.model.marks.popover = Some(HighlightPopover {
            id: "h".into(),
            color: HighlightColor::Blue,
            note: Some(note),
            editing: false,
        });
        r.edit_note(window, cx);
    });
    let card = bounds(vcx, "highlight-popover");
    let save = bounds(vcx, "save-note");
    assert!(f(card.top()) >= 0., "{card:?}");
    assert!(f(card.bottom()) <= 800. - 8., "{card:?}");
    assert!(f(save.bottom()) <= f(card.bottom()), "{save:?} in {card:?}");
}

fn note_editor<'a>(
    cx: &'a mut TestAppContext,
    width: f32,
    height: f32,
    range: (u32, u32),
    note: &str,
) -> (
    gpui::Entity<ryn_ui::LibraryWindow>,
    &'a mut VisualTestContext,
) {
    let chapter = chapter(
        PROSE,
        40,
        vec![PlacedHighlight {
            id: "h".into(),
            start: range.0,
            end: range.1,
            color: HighlightColor::Blue,
            note: None,
        }],
    );
    let book = reader_book("Middlemarch", &chapter, 1);
    let (view, vcx) = open_reader(cx, middlemarch(), book, chapter, width, height);
    let note = note.to_owned();
    update_reader(&view, vcx, move |r, window, cx| {
        r.model.marks.popover = Some(HighlightPopover {
            id: "h".into(),
            color: HighlightColor::Blue,
            note: Some(note),
            editing: false,
        });
        r.edit_note(window, cx);
    });
    (view, vcx)
}

/// With a note of one line, the note field is 92 px high (`.inp.area`), with and
/// without the keyboard focus. The focus changes the colour of its 1 px edge and adds a
/// ring outside it, so the text stays where it is.
#[test]
fn a_one_line_note_has_a_field_of_92_px_and_its_text_stays_with_the_focus() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = note_editor(&mut cx, 1280., 800., (400, 440), "A note.");
    let field = bounds(vcx, "note-field");
    let save = bounds(vcx, "save-note");
    assert_eq!(f(field.size.height), 92., "{field:?}");
    assert_eq!(
        f(save.top()) - f(field.bottom()),
        10.,
        "{save:?} under {field:?}"
    );
    let caret = |vcx: &mut VisualTestContext| {
        let reader = view.read_with(vcx, |v, _| v.reader.clone().unwrap());
        reader
            .read_with(vcx, |r, cx| r.note_caret_bounds(cx))
            .expect("the caret is drawn")
    };
    let focused = caret(vcx);
    // The 1 px edge and 5 px of padding.
    assert_eq!(
        f(focused.top()) - f(field.top()),
        6.,
        "{focused:?} in {field:?}"
    );
    vcx.update(|window, _| window.blur());
    settle(vcx);
    let field = bounds(vcx, "note-field");
    assert_eq!(f(field.size.height), 92., "{field:?}");
    let blurred = caret(vcx);
    assert_eq!(
        f(blurred.top()) - f(field.top()),
        6.,
        "{blurred:?} in {field:?}"
    );
}

#[test]
fn the_note_editor_stays_in_the_window_for_a_highlight_anywhere_on_the_page() {
    let long = (1..=30)
        .map(|n| format!("Line {n} of a long note."))
        .collect::<Vec<_>>()
        .join("\n");
    for (width, height) in [(960., 640.), (1280., 800.)] {
        let pages = {
            let mut cx = TestAppContext::single();
            let (book, chapter) = book("Middlemarch");
            let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, width, height);
            read_reader(&view, vcx, |r| {
                let count = r.pages_per_spread();
                r.layout(0).unwrap().pages[..count]
                    .iter()
                    .map(|p| (p.start, p.end))
                    .collect::<Vec<_>>()
            })
        };
        for (start, end) in pages {
            for range in [(start + 2, start + 30), (end - 30, end - 2)] {
                for note in ["A note.", long.as_str()] {
                    let mut cx = TestAppContext::single();
                    let (_view, vcx) = note_editor(&mut cx, width, height, range, note);
                    let card = bounds(vcx, "highlight-popover");
                    let save = bounds(vcx, "save-note");
                    let case = format!(
                        "{width} x {height}, highlight {range:?}, {} chars",
                        note.len()
                    );
                    assert!(f(card.top()) >= TOOLBAR_HEIGHT, "{case}: {card:?}");
                    assert!(f(card.bottom()) <= height - 8., "{case}: {card:?}");
                    assert!(
                        save.bottom() <= card.bottom() && save.top() >= card.top(),
                        "{case}: {save:?} in {card:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_page_turn_closes_the_lookup_and_stops_its_speech() {
    let mut cx = TestAppContext::single();
    let (book, chapter) = book("Middlemarch");
    let mut fake = middlemarch();
    fake.lookup = Some(lookup("macOS Dictionary", vec!["macOS Dictionary".into()]));
    let stops = fake.stops.clone();
    let (view, vcx) = open_reader(&mut cx, fake, book, chapter, 1280., 800.);
    for jump in [false, true] {
        update_reader(&view, vcx, |r, _, cx| r.look_up_at(1, cx));
        // The fake speech ends at once: the popover speaks until a stop.
        update_reader(&view, vcx, |r, _, _| {
            r.model.marks.lookup.as_mut().unwrap().speaking = true
        });
        let before = *stops.lock().unwrap();
        update_reader(&view, vcx, move |r, _, cx| {
            if jump {
                r.go_to(0, 2000, cx)
            } else {
                r.next_page(cx)
            }
        });
        let (open, bounds) = read_reader(&view, vcx, |r| {
            (r.model.marks.lookup.is_some(), r.lookup_bounds())
        });
        assert!(!open, "the lookup closes (jump: {jump})");
        assert_eq!(bounds, (None, None));
        assert_eq!(*stops.lock().unwrap(), before + 1, "the speech stops");
    }
}

#[test]
fn a_long_running_head_stays_in_the_text_column() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 40, vec![]);
    let mut book = reader_book("Middlemarch", &chapter, 1);
    book.toc[0].title =
        "Book II · Chapter 20 · In which Dorothea, newly married, finds Rome a city of history"
            .into();
    let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 1280., 800.);
    // The second page of the first spread has the running head.
    let head = bounds(vcx, "running-head 1");
    let spread = bounds(vcx, "reader-spread");
    let (left, top) = read_reader(&view, vcx, |r| r.text_origin(1280., 1).unwrap());
    let width = read_reader(&view, vcx, |r| r.geometry().unwrap().text_width());
    assert!(
        f(head.left()) >= left - 0.5,
        "{head:?} starts left of {left}"
    );
    assert!(
        f(head.right()) <= left + width + 0.5,
        "{head:?} ends right of the column"
    );
    assert!(head.top() >= spread.top() && f(head.bottom()) < top);
}

/// The shortcut of Find opens the find bar with the focus in its field, so the words that
/// the user types go into the field.
#[test]
fn the_shortcut_of_find_puts_the_focus_in_the_field() {
    let mut cx = TestAppContext::single();
    let (book, chapter) = book("Great Expectations");
    let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 1280., 800.);
    let page = bounds(vcx, "reader-spread");
    vcx.simulate_click(centre(page), Modifiers::none());
    settle(vcx);
    let shortcut = if cfg!(target_os = "macos") {
        "cmd-f"
    } else {
        "ctrl-f"
    };
    vcx.simulate_keystrokes(shortcut);
    settle(vcx);
    assert!(
        vcx.debug_bounds("find-field").is_some(),
        "the find bar opens"
    );
    let focused = update_reader(&view, vcx, |r, w, cx| r.find_field_focused(w, cx));
    assert!(focused, "the field has the focus");
}

/// The find bar takes the middle of the top bar and never goes over the buttons of the
/// right part, also with the caption buttons of Windows at the end of the bar.
#[test]
fn the_find_bar_stays_clear_of_the_buttons_of_the_top_bar() {
    for windows in [false, true] {
        for width in [960., 1100., 1216., 1280., 1600.] {
            let mut cx = TestAppContext::single();
            if windows {
                cx.update(ryn_ui::chrome::simulate_windows);
            }
            let (book, chapter) = book("Pride and Prejudice");
            let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, width, 800.);
            update_reader(&view, vcx, |r, w, cx| r.open_find(w, cx));
            settle(vcx);
            let done = bounds(vcx, "find-done");
            let contents = bounds(vcx, "reader-contents");
            let title = bounds(vcx, "reader-title");
            assert!(
                f(done.right()) + 4. <= f(contents.left()),
                "windows {windows}, {width} px: {done:?} reaches {contents:?}"
            );
            let field = bounds(vcx, "find-field");
            assert!(
                f(title.right()) <= f(field.left()),
                "windows {windows}, {width} px: {title:?} reaches {field:?}"
            );
        }
    }
}

#[test]
fn a_long_book_title_stays_on_one_toolbar_line() {
    let mut cx = TestAppContext::single();
    let title = "Middlemarch: A Study of Provincial Life, in Eight Books, with an Introduction, Notes, and Appendices by the Editors of the Edition";
    let (book, chapter) = book(title);
    let (_view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 960., 640.);
    let shown = bounds(vcx, "reader-title");
    let contents = bounds(vcx, "reader-contents");
    let settings = bounds(vcx, "reader-settings");
    // One line of 13 px text.
    assert!(f(shown.size.height) < 2. * 13., "{shown:?}");
    assert!(f(shown.bottom()) <= TOOLBAR_HEIGHT, "{shown:?}");
    assert!(
        shown.right() <= contents.left(),
        "{shown:?} reaches {contents:?}"
    );
    // Contents and Text stay in the window, before the 16 px padding of the top bar.
    assert!(
        contents.right() <= settings.left(),
        "{contents:?}, {settings:?}"
    );
    assert!(f(settings.right()) <= 960. - 16., "{settings:?}");
}

/// The buttons of the right part keep their width (`ReaderFind.dc.html`,
/// `ReaderBars.dc.html`): the find bar and a long chapter path take only the room that is
/// left, and never go under Contents.
#[test]
fn the_middle_of_the_top_bar_never_goes_under_its_buttons() {
    for width in [960., 1024., 1216., 1280.] {
        let mut cx = TestAppContext::single();
        let chapter = chapter(PROSE, 40, vec![]);
        let mut book = reader_book("Relativity: The Special and General Theory", &chapter, 1);
        book.toc[0].title = "Part III. Considerations on the Universe as a Whole · XXXII. The Structure of Space According to the General Theory of Relativity".into();
        let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, width, 800.);
        let contents = bounds(vcx, "reader-contents");
        let listen = bounds(vcx, "reader-listen");
        assert!(f(listen.right()) <= width, "{width}: {listen:?}");
        if let Some(path) = vcx.debug_bounds("reader-chapter") {
            assert!(
                f(path.right()) <= f(contents.left()),
                "{width}: the chapter path {path:?} reaches {contents:?}"
            );
        }
        update_reader(&view, vcx, |r, w, cx| r.open_find(w, cx));
        settle(vcx);
        let contents = bounds(vcx, "reader-contents");
        let done = bounds(vcx, "find-done");
        let field = bounds(vcx, "find-field");
        assert!(
            f(done.right()) <= f(contents.left()),
            "{width}: Done {done:?} reaches {contents:?}"
        );
        assert!(f(field.size.width) >= 120. - 0.5, "{width}: {field:?}");
    }
}

fn click(vcx: &mut VisualTestContext, selector: String) {
    let at = centre(bounds(vcx, leak(selector)));
    vcx.simulate_click(at, Modifiers::none());
    settle(vcx);
}

fn text_panel(
    cx: &mut TestAppContext,
) -> (gpui::Entity<ryn_ui::LibraryWindow>, &mut VisualTestContext) {
    let (book, chapter) = book("Middlemarch");
    let (view, vcx) = open_reader(cx, middlemarch(), book, chapter, 1280., 800.);
    update_reader(&view, vcx, |r, _, cx| {
        r.toggle_panel(ReaderPanel::Settings, cx)
    });
    (view, vcx)
}

#[test]
fn the_first_level_of_the_text_panel_shows_only_the_basic_choices() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = text_panel(&mut cx);
    let panel = bounds(vcx, "reader-panel");
    // Five page colours (`ReaderHighContrast.dc.html`): the panel is 360 px wide.
    assert_eq!(f(panel.size.width), 360.);
    for (group, count) in [("Page", 5), ("Style", 4)] {
        let tiles: Vec<_> = (0..count)
            .map(|n| bounds(vcx, leak(format!("reader-choice {group} {n}"))))
            .collect();
        for tile in &tiles {
            assert!(tile.left() >= panel.left() && tile.right() <= panel.right());
            assert_eq!(
                tile.top(),
                tiles[0].top(),
                "the tiles of {group} are in one row"
            );
        }
        let gap = f(tiles[1].left()) - f(tiles[0].right());
        assert!((gap - 6.).abs() < 0.5, "{group}: {gap}");
    }
    assert_eq!(f(bounds(vcx, "reader-choice Style 0").size.height), 58.);
    let row = bounds(vcx, "reader-customize");
    let summary = bounds(vcx, "reader-customize-summary");
    assert!(summary.left() > row.left() && summary.right() < row.right());
    assert!(!drawn(vcx, "reader-choice Font 0".into()));
    assert!(!drawn(vcx, "reader-choice Line 0".into()));
    assert!(!drawn(vcx, "reader-choice Margins 0".into()));
    assert!(!drawn(vcx, "reader-turn".into()));
    assert!(!drawn(vcx, "reader-reset".into()));
}

#[test]
fn only_one_row_of_customize_is_open_at_a_time() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = text_panel(&mut cx);
    click(vcx, "reader-customize".into());
    let panel = bounds(vcx, "reader-panel");
    assert!(drawn(vcx, "reader-reset".into()));
    let tiles: Vec<_> = (0..ReaderFont::ALL.len())
        .map(|n| bounds(vcx, leak(format!("reader-choice Font {n}"))))
        .collect();
    for tile in &tiles {
        assert!(tile.left() >= panel.left() && tile.right() <= panel.right());
        assert_eq!(f(tile.size.height), 52.);
    }
    assert_eq!(tiles[0].top(), tiles[2].top());
    assert!(tiles[3].top() > tiles[0].top());
    let add = bounds(vcx, "reader-font-add");
    assert_eq!(add.top(), tiles[7].top(), "the third tile of the third row");
    assert!(drawn(vcx, "reader-font-help".into()));

    click(vcx, "reader-row Spacing".into());
    // `debug_bounds` keeps the bounds of a row that closed: the view state tells.
    assert_eq!(
        read_reader(&view, vcx, |r| r.panels.text_row),
        Some(TextRow::Spacing)
    );
    for row in ["Line", "Letters", "Words"] {
        let label = bounds(vcx, leak(format!("reader-label {row}")));
        for n in 0..3 {
            let choice = bounds(vcx, leak(format!("reader-choice {row} {n}")));
            assert!(
                choice.left() >= label.right() && choice.right() <= panel.right(),
                "{row} choice {n} at {choice:?} is under the label {label:?}"
            );
        }
    }

    click(vcx, "reader-row Layout".into());
    assert_eq!(
        read_reader(&view, vcx, |r| r.panels.text_row),
        Some(TextRow::Layout)
    );
    assert!(drawn(vcx, "reader-choice Margins 0".into()));
    assert!(drawn(vcx, "reader-turn".into()));

    click(vcx, "reader-row Layout".into());
    assert_eq!(read_reader(&view, vcx, |r| r.panels.text_row), None);

    click(vcx, "reader-back".into());
    assert!(!read_reader(&view, vcx, |r| r.panels.customize));
    assert!(drawn(vcx, "reader-customize".into()));
}

#[test]
fn a_change_in_customize_clears_the_style_and_reset_goes_back_to_it() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = text_panel(&mut cx);
    click(vcx, "reader-choice Style 2".into());
    let settings = read_reader(&view, vcx, |r| r.model.doc.settings);
    assert_eq!(settings.selected_style(), Some(ReaderStyle::Easy));
    assert_eq!(settings.font, ReaderFont::Atkinson);

    click(vcx, "reader-customize".into());
    click(vcx, "reader-row Spacing".into());
    click(vcx, "reader-choice Letters 2".into());
    let settings = read_reader(&view, vcx, |r| r.model.doc.settings);
    assert_eq!(settings.letter_spacing, TextSpacing::Wider);
    assert_eq!(settings.selected_style(), None);
    assert_eq!(
        settings.style,
        ReaderStyle::Easy,
        "the style stays for Reset"
    );

    click(vcx, "reader-reset".into());
    let settings = read_reader(&view, vcx, |r| r.model.doc.settings);
    assert_eq!(settings.selected_style(), Some(ReaderStyle::Easy));
    assert_eq!(settings.letter_spacing, TextSpacing::Wide);
}

#[test]
fn sepia_colours_the_reader() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = text_panel(&mut cx);
    click(vcx, "reader-choice Page 2".into());
    let (page, theme) = read_reader(&view, vcx, |r| (r.model.doc.settings.page_theme, r.theme()));
    assert_eq!(page, Some(PageTheme::Sepia));
    assert_eq!(theme.colors.panel, 0xfbf6eaff);
}

/// The page follows Stronger contrast until the user chooses a page colour.
#[test]
fn stronger_contrast_makes_the_page_high_contrast_until_a_colour_is_chosen() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = text_panel(&mut cx);
    let app = read_reader(&view, vcx, |r| r.theme());
    let contrast = |on: bool, vcx: &mut VisualTestContext| {
        update(&view, vcx, |_, _, cx| {
            ryn_ui::a11y::change(cx, |a| a.stronger_contrast = Some(on))
        });
        settle(vcx);
    };
    contrast(true, vcx);
    assert_eq!(
        read_reader(&view, vcx, |r| r.theme()),
        ryn_ui::theme::Theme::high_contrast(app.dark, app.accent)
    );
    contrast(false, vcx);
    assert_eq!(read_reader(&view, vcx, |r| r.theme()), app);
    click(vcx, "reader-choice Page 2".into());
    let sepia = read_reader(&view, vcx, |r| r.theme());
    contrast(true, vcx);
    assert_eq!(read_reader(&view, vcx, |r| r.theme()), sepia);
}

#[test]
fn spacing_lays_the_book_out_again_and_keeps_the_place_and_fresh_page_counts() {
    let mut cx = TestAppContext::single();
    let (book, chapter) = book("Middlemarch");
    let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 1280., 800.);
    let done = |r: &ReaderView| r.page_count(0).is_some();
    count_until(&view, vcx, "the first count", done);
    let plain = read_reader(&view, vcx, |r| r.page_count(0).unwrap());
    update_reader(&view, vcx, |r, _, cx| r.go_to(0, 5000, cx));
    // After a jump, a new layout shows the spread that holds the offset of the jump
    // (`ReaderModel::kept_offset`), not the start of the page before it.
    let before = 5000;

    update_reader(&view, vcx, |r, _, cx| {
        let settings = ReaderSettings {
            letter_spacing: TextSpacing::Wider,
            word_spacing: TextSpacing::Wider,
            ..r.model.doc.settings
        };
        r.set_settings(settings, cx)
    });
    count_until(&view, vcx, "the count of the wide text", done);
    let wide = read_reader(&view, vcx, |r| r.page_count(0).unwrap());
    assert!(wide > plain, "{wide} pages are not more than {plain}");
    let (start, end) = read_reader(&view, vcx, |r| {
        let layout = r.layout(0).unwrap();
        let spread = r.model.place.spread.page;
        let last = (spread + 1).min(layout.pages.len() - 1);
        (layout.pages[spread].start, layout.pages[last].end)
    });
    assert!(
        start <= before && before <= end,
        "{before} is not in {start}..{end}"
    );

    update_reader(&view, vcx, |r, _, cx| {
        let settings = ReaderSettings {
            letter_spacing: TextSpacing::Normal,
            word_spacing: TextSpacing::Normal,
            ..r.model.doc.settings
        };
        r.set_settings(settings, cx)
    });
    count_until(&view, vcx, "the count of the plain text", done);
    assert_eq!(read_reader(&view, vcx, |r| r.page_count(0).unwrap()), plain);
}

fn sense(n: u32, text: &str) -> Sense {
    Sense {
        number: Some(n),
        text: text.into(),
        example: Some("an example of the sense in a sentence".into()),
        ..Sense::default()
    }
}

fn lookup(source: &str, sources: Vec<String>) -> Lookup {
    let entry = |headword: &str| Entry {
        headword: headword.into(),
        pronunciation: Some("ɡɪv".into()),
        parts: vec![PartOfSpeech {
            name: "verb".into(),
            label: None,
            senses: (1..=12)
                .map(|n| sense(n, "hand something to someone to keep or to use for a time"))
                .collect(),
        }],
        origin: Some("Old English giefan, of Germanic origin.".into()),
        source: source.into(),
        ..Entry::default()
    };
    Lookup {
        source: source.into(),
        sources,
        readings: vec![
            Reading {
                text: "Some discouragement".into(),
                start: 0,
                end: 19,
                entry: Some(entry("some discouragement")),
                saved: false,
            },
            Reading {
                text: "Some".into(),
                start: 0,
                end: 4,
                entry: Some(entry("some")),
                saved: false,
            },
        ],
    }
}

#[test]
fn another_lookup_tab_opens_at_the_top() {
    let mut cx = TestAppContext::single();
    let (book, chapter) = book("Middlemarch");
    let mut fake = middlemarch();
    fake.lookup = Some(lookup("macOS Dictionary", vec!["macOS Dictionary".into()]));
    let (view, vcx) = open_reader(&mut cx, fake, book, chapter, 1280., 800.);
    update_reader(&view, vcx, |r, _, cx| r.look_up_at(1, cx));
    update_reader(&view, vcx, |r, _, cx| {
        r.scroll_lookup_to_end();
        cx.notify();
    });
    let scrolled = read_reader(&view, vcx, |r| r.lookup_scroll_y());
    assert!(scrolled < -50., "the body scrolled: {scrolled}");
    update_reader(&view, vcx, |r, _, cx| r.choose_reading(1, cx));
    let top = read_reader(&view, vcx, |r| r.lookup_scroll_y());
    assert_eq!(top, 0.);
}

#[test]
fn a_long_dictionary_name_keeps_save_in_the_lookup() {
    let mut cx = TestAppContext::single();
    let (book, chapter) = book("Middlemarch");
    let long = "The New Oxford American Dictionary, Third Edition, with Thesaurus".to_owned();
    let mut fake = middlemarch();
    fake.lookup = Some(lookup(&long, vec![long.clone(), "macOS Dictionary".into()]));
    let (view, vcx) = open_reader(&mut cx, fake, book, chapter, 1280., 800.);
    update_reader(&view, vcx, |r, _, cx| r.look_up_at(1, cx));
    let card = bounds(vcx, "lookup-card");
    let save = bounds(vcx, "lookup-save");
    assert!(save.right() <= card.right(), "{save:?} in {card:?}");
    assert!(save.left() >= card.left(), "{save:?} in {card:?}");
}

/// The text at the left of the foot (the dictionary, or "Settings › Reading › Look up")
/// has all the room up to Listen but the 8 px gap of `.lk-f`
/// (`LinuxLookupDownload.dc.html`): a wider face of the UI still shows the path whole.
#[test]
fn the_text_of_the_lookup_foot_has_the_room_up_to_listen() {
    let mut cx = TestAppContext::single();
    let (book, chapter) = book("Middlemarch");
    let long = "The New Oxford American Dictionary, Third Edition, with Thesaurus".to_owned();
    let mut fake = middlemarch();
    fake.lookup = Some(lookup(&long, vec![long.clone()]));
    let (view, vcx) = open_reader(&mut cx, fake, book, chapter, 1280., 800.);
    update_reader(&view, vcx, |r, _, cx| r.look_up_at(1, cx));
    let source = bounds(vcx, "lookup-foot-source");
    let listen = bounds(vcx, "lookup-listen");
    let gap = f(listen.left()) - f(source.right());
    assert!((gap - 8.).abs() < 0.5, "{source:?} then {listen:?}");
}

/// Without a ready dictionary (Linux before the download of Open English WordNet), the lookup shows
/// the word, the offer of the download, and Save, and no tabs
/// (`LinuxReaderLookup.dc.html`).
#[test]
fn without_a_ready_dictionary_the_lookup_offers_the_download() {
    let mut cx = TestAppContext::single();
    let (book, chapter) = book("Middlemarch");
    let mut fake = middlemarch();
    fake.lookup = Some(Lookup {
        source: String::new(),
        sources: Vec::new(),
        readings: vec![Reading {
            text: "Some".into(),
            start: 0,
            end: 4,
            entry: None,
            saved: false,
        }],
    });
    fake.dictionaries = vec![DictionaryInfo {
        name: "Open English WordNet".into(),
        state: DictionaryState::NotDownloaded,
        downloadable: true,
        download_size: Some(11_400_000),
        disk_size: Some(900_000_000),
        kept: 0,
        installed_at: None,
        language: Some("English".into()),
        attribution: None,
    }];
    let (view, vcx) = open_reader(&mut cx, fake, book, chapter, 1280., 800.);
    update_reader(&view, vcx, |r, _, cx| r.look_up_at(1, cx));
    let open = read_reader(&view, vcx, |r| {
        r.model
            .marks
            .lookup
            .as_ref()
            .map(|l| l.lookup.no_dictionary())
    });
    assert_eq!(open, Some(true), "the popover opens without a dictionary");
    let card = bounds(vcx, "lookup-card");
    let offer = bounds(vcx, "lookup-no-dictionary");
    let download = bounds(vcx, "lookup-download");
    let save = bounds(vcx, "lookup-save");
    for part in [offer, download, save] {
        assert!(
            part.left() >= card.left() && part.right() <= card.right(),
            "{part:?} in {card:?}"
        );
    }
    assert!(
        download.bottom() <= save.top(),
        "{download:?} over {save:?}"
    );
    assert!(vcx.debug_bounds("lookup-credit").is_none());
}

/// A step that stopped shows its whole message in the toast of the reader, over the
/// footer: the message says what to do, so no part of it is cut (`ReaderError.dc.html`).
#[test]
fn a_long_failure_shows_whole_in_the_toast_over_the_footer() {
    for (width, height) in [(960., 640.), (1280., 800.)] {
        let mut cx = TestAppContext::single();
        let (book, chapter) = book("Middlemarch");
        let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, width, height);
        update_reader(&view, vcx, |r, _, cx| {
            r.model
                .doc
                .notices
                .show(ryn_view::reader::source::Notice::failure(
                    "The book could not be read: ".to_owned() + &"a long reason ".repeat(22),
                ));
            cx.notify();
        });
        let toast = bounds(vcx, "reader-toast");
        // The message wraps: more than one line of 20 px, and the toast stays in the
        // window, over the footer.
        assert!(f(toast.size.height) > 40., "at {width}: {toast:?}");
        assert!(f(toast.top()) >= 0., "at {width}: {toast:?}");
        assert!(
            f(toast.bottom()) <= height - FOOTER_HEIGHT,
            "at {width}: {toast:?}"
        );
        assert!(
            f(toast.left()) >= 0. && f(toast.right()) <= width,
            "at {width}: {toast:?}"
        );
        assert!(vcx.debug_bounds("reader-toast-dismiss").is_some());
    }
}

/// The footer spans the window, 40 px from each edge (`.rfoot`).
#[test]
fn the_footer_spans_the_window() {
    let mut cx = TestAppContext::single();
    for width in [960., 1280., 1920.] {
        let (book, chapter) = book("Middlemarch");
        let (_view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, width, 900.);
        let footer = bounds(vcx, "reader-footer");
        let track = bounds(vcx, "reader-track");
        for b in [footer, track] {
            assert!(
                (f(b.left()) - 40.).abs() < 1. && (f(b.right()) - (width - 40.)).abs() < 1.,
                "at {width}: {b:?}"
            );
        }
        assert!(track.bottom() <= footer.top(), "{track:?} over {footer:?}");
    }
}

/// The footer of `Reader.dc.html` is 62 px high: the line under the track holds the small
/// button of the page (28 px), and 16 px of padding stay under it. The sheet ends 4 px
/// over the footer.
#[test]
fn the_page_button_fits_the_line_of_the_footer() {
    let mut cx = TestAppContext::single();
    let (book, chapter) = book("Middlemarch");
    let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 1280., 800.);
    count_until(&view, vcx, "the chapter", |r| {
        r.model.page_total().is_some()
    });
    settle(vcx);
    assert_eq!(FOOTER_HEIGHT, 62.);
    let button = bounds(vcx, "reader-go-to-page");
    let track = bounds(vcx, "reader-track");
    let spread = bounds(vcx, "reader-spread");
    assert_eq!(f(button.size.height), 28.);
    assert!(
        f(track.bottom()) <= f(button.top()),
        "{track:?} over {button:?}"
    );
    assert_eq!(f(button.top()), 800. - FOOTER_HEIGHT + 18.);
    assert_eq!(f(button.bottom()), 800. - 16.);
    assert_eq!(f(spread.bottom()), 800. - FOOTER_HEIGHT - 4.);
}

/// The percent of the footer stays midway between the page and the end of the line, with
/// a `.grow` on each side (`Reader.dc.html`). The page is a button 10 px past the start
/// of the line; it takes its room in the line. Without an end, the percent stays in the
/// middle of the line (`ReaderListening.dc.html`).
#[test]
fn the_percent_of_the_footer_stays_between_the_page_and_the_end() {
    let mut cx = TestAppContext::single();
    let (book, chapter) = book("Middlemarch");
    let length = chapter.length;
    let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 1280., 800.);
    count_until(&view, vcx, "the chapter", |r| {
        r.model.page_total().is_some()
    });
    // A private book always ends the footer with its saved place (the address of a link
    // goes when the pointer moves).
    update_reader(&view, vcx, |r, _, cx| {
        r.model.doc.private = true;
        cx.notify();
    });
    let button = bounds(vcx, "reader-go-to-page");
    let percent = bounds(vcx, "reader-percent");
    let end = bounds(vcx, "reader-time-left");
    assert!((f(button.left()) - 30.).abs() < 1., "{button:?}");
    let middle = (f(button.right()) + f(end.left())) / 2.;
    assert!(
        (f(centre(percent).x) - middle).abs() < 1.,
        "{percent:?} between {button:?} and {end:?}"
    );
    // On the last spread the footer has no time left.
    update_reader(&view, vcx, |r, _, cx| {
        r.model.doc.private = false;
        r.go_to(0, length - 1, cx);
    });
    count_until(&view, vcx, "the last spread", |r| {
        r.model.footer_end_text(false).is_none()
    });
    settle(vcx);
    let percent = bounds(vcx, "reader-percent");
    let line = bounds(vcx, "reader-footer");
    assert!(
        (f(centre(percent).x) - f(centre(line).x)).abs() < 1.,
        "{percent:?} in {line:?}"
    );
}

#[test]
fn a_click_on_a_note_mark_opens_the_highlight() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(
        PROSE,
        40,
        vec![PlacedHighlight {
            id: "h".into(),
            // "deeply moved" on the first page.
            start: 166,
            end: 178,
            color: HighlightColor::Blue,
            note: Some("A note.".into()),
        }],
    );
    let book = reader_book("Middlemarch", &chapter, 1);
    let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 1280., 800.);
    let mark = bounds(vcx, "note-mark 0 0");
    // The top-right part of the mark, above the line of the word.
    let at = point(mark.right() - px(3.), mark.top() + px(3.));
    vcx.simulate_click(at, Modifiers::none());
    settle(vcx);
    let (popover, page, turning) = read_reader(&view, vcx, |r| {
        (
            r.model.marks.popover.as_ref().map(|p| p.id.clone()),
            r.model.place.spread.page,
            r.turn_target().is_some(),
        )
    });
    assert_eq!(popover.as_deref(), Some("h"));
    assert_eq!((page, turning), (0, false));
}

/// The loads of a chapter after a change of its highlights can end in another order
/// than their reads of the backend. The reader keeps the chapter of the latest read: a
/// note saved last keeps its note mark (the window test `reader_checks` waited in vain
/// for one).
#[test]
fn the_reader_keeps_the_chapter_of_the_latest_read() {
    let mut cx = TestAppContext::single();
    let highlight = |id: &str, start: u32, end: u32, note: Option<&str>| PlacedHighlight {
        id: id.into(),
        start,
        end,
        color: HighlightColor::Blue,
        note: note.map(Into::into),
    };
    let noted = |notes: [Option<&str>; 2]| {
        chapter(
            PROSE,
            40,
            vec![
                highlight("a", 166, 178, notes[0]),
                highlight("b", 300, 320, notes[1]),
            ],
        )
    };
    let first = noted([None, None]);
    let book = reader_book("Middlemarch", &first, 1);
    let (view, vcx) = open_reader(&mut cx, middlemarch(), book, first, 1280., 800.);
    let (older, newer) = (
        noted([Some("One."), None]),
        noted([Some("One."), Some("Two.")]),
    );
    update_reader(&view, vcx, move |r, _, cx| {
        r.keep_chapter(0, 2, newer);
        r.keep_chapter(0, 1, older);
        cx.notify();
    });
    let marks = read_reader(&view, vcx, |r| r.visible_note_marks());
    assert_eq!(marks, ["a", "b"]);
}

/// An entry of Open English WordNet shows the credit of its licence in the foot of the lookup,
/// over Save. While the term is spoken, a line beside the speak button says so
/// ("Speaking, English (UK)": `lookup::speaking_text`).
#[test]
fn a_wordnet_entry_shows_its_credit_and_the_speech_a_line() {
    let mut cx = TestAppContext::single();
    let (book, chapter) = book("Middlemarch");
    let mut fake = middlemarch();
    fake.lookup = Some(lookup(
        "Open English WordNet",
        vec!["Open English WordNet".into()],
    ));
    fake.voice = BookVoice {
        automatic: Some("en-GB".into()),
        ..BookVoice::default()
    };
    fake.dictionaries = vec![DictionaryInfo {
        name: "Open English WordNet".into(),
        state: DictionaryState::Ready,
        downloadable: true,
        download_size: None,
        disk_size: None,
        kept: 0,
        installed_at: None,
        language: Some("English".into()),
        attribution: Some(Attribution {
            text: "Definitions from Open English WordNet, by the Open English WordNet team, under CC BY 4.0.".into(),
            ..Attribution::default()
        }),
    }];
    let (view, vcx) = open_reader(&mut cx, fake, book, chapter, 1280., 800.);
    update_reader(&view, vcx, |r, _, cx| r.look_up_at(1, cx));
    let card = bounds(vcx, "lookup-card");
    let credit = bounds(vcx, "lookup-credit");
    let save = bounds(vcx, "lookup-save");
    assert!(
        credit.left() >= card.left() && credit.right() <= card.right(),
        "{credit:?} in {card:?}"
    );
    assert!(credit.bottom() <= save.top(), "{credit:?} over {save:?}");
    // The fake speech ends at once: the popover speaks until a stop.
    update_reader(&view, vcx, |r, _, cx| r.toggle_speech(cx));
    update_reader(&view, vcx, |r, _, cx| {
        r.model.marks.lookup.as_mut().unwrap().speaking = true;
        cx.notify();
    });
    let text = vcx.debug_bounds("lookup-speaking").map(|_| {
        read_reader(&view, vcx, |r| {
            r.model.marks.lookup.as_ref().map(|l| l.speaking)
        })
    });
    assert_eq!(text, Some(Some(true)), "the speaking line shows");
}

/// An entry without a pronunciation (a phrase) has its speak button on the line of the
/// headword, 6 px after it (`ReaderLookup.dc.html`). The button stood under the headword and
/// touched it (2026-12-22). A headword as wide as the popover keeps the button inside it.
#[test]
fn the_speak_button_of_a_phrase_follows_the_headword_on_its_line() {
    for (headword, long) in [
        ("give up", false),
        (
            "as sure as eggs is eggs and as sure as the sun rises in the east",
            true,
        ),
    ] {
        let mut cx = TestAppContext::single();
        let (book, chapter) = book("Middlemarch");
        let mut fake = middlemarch();
        let mut found = lookup("macOS Dictionary", vec!["macOS Dictionary".into()]);
        let entry = found.readings[0].entry.as_mut().unwrap();
        entry.headword = headword.into();
        entry.pronunciation = None;
        fake.lookup = Some(found);
        let (view, vcx) = open_reader(&mut cx, fake, book, chapter, 1280., 800.);
        update_reader(&view, vcx, |r, _, cx| r.look_up_at(1, cx));
        update_reader(&view, vcx, |r, _, cx| {
            r.model.marks.lookup.as_mut().unwrap().speaking = true;
            cx.notify();
        });
        let card = bounds(vcx, "lookup-card");
        let word = bounds(vcx, "lookup-word");
        let say = bounds(vcx, "lookup-say");
        let speaking = bounds(vcx, "lookup-speaking");
        assert_eq!(f(say.left() - word.right()), 6., "{word:?} {say:?}");
        let middle = f(say.center().y - word.center().y);
        assert!(middle.abs() <= 1., "{word:?} {say:?}");
        assert!(say.right() <= card.right() - px(18.), "{say:?} in {card:?}");
        assert!(speaking.right() <= card.right(), "{speaking:?} in {card:?}");
        if long {
            assert!(f(word.size.height) > 30., "a long headword wraps: {word:?}");
        } else {
            assert_eq!(f(speaking.left() - say.right()), 6., "{say:?} {speaking:?}");
        }
    }
}

fn book_of_chapters(chapter: &RenderChapter, count: usize) -> ReaderBook {
    let mut book = reader_book("Middlemarch", chapter, 3);
    book.chapters = (0..count).map(|i| format!("c{i}.xhtml")).collect();
    book.chapter_lengths = vec![chapter.length; count];
    book
}

fn full_count(
    view: &gpui::Entity<ryn_ui::LibraryWindow>,
    vcx: &mut VisualTestContext,
    chapter: &RenderChapter,
) -> (usize, f32) {
    let reader = view.read_with(vcx, |v, _| v.reader.clone().expect("the reader is open"));
    reader.update_in(vcx, |r, window, _| {
        let geometry = r.geometry().expect("the reader drew");
        let config = LayoutConfig {
            width: geometry.text_width(),
            height: geometry.text_height(),
            font_size: r.font_size(),
            line_spacing: r.line_spacing(),
            hyphenate: false,
        };
        let measure = GpuiMeasure::new(window, r.family());
        (
            paginate(chapter, &config, &measure).pages.len(),
            geometry.text_width(),
        )
    })
}

/// Moves the clock on in steps of 4 ms, without a frame, until `done`.
fn count_until(
    view: &gpui::Entity<ryn_ui::LibraryWindow>,
    vcx: &mut VisualTestContext,
    what: &str,
    done: impl Fn(&ReaderView) -> bool,
) {
    for _ in 0..20_000 {
        if read_reader(view, vcx, |r| done(r)) {
            return;
        }
        vcx.executor().advance_clock(Duration::from_millis(4));
        vcx.run_until_parked();
    }
    panic!("{what}: the counting did not end without frames");
}

fn counted(r: &ReaderView, chapters: u32) -> usize {
    (0..chapters).filter(|&c| r.page_count(c).is_some()).count()
}

/// The page counts of the whole book come in the background, without a frame for each
/// slice of the counting: the reader draws again only when the page numbers that it
/// shows change. The counts are those of a layout of each chapter at once, and a new
/// size during the counting counts again for the new size.
#[test]
fn the_page_counts_come_without_a_frame_for_each_slice() {
    const CHAPTERS: u32 = 30;
    let mut cx = TestAppContext::single();
    // Each chapter needs many slices of 6 ms.
    let chapter = chapter(PROSE, 300, vec![]);
    let book = book_of_chapters(&chapter, CHAPTERS as usize);
    let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter.clone(), 1280., 800.);
    let (expected, wide) = full_count(&view, vcx, &chapter);
    assert!(expected > 20, "{expected} pages in a chapter");

    let reader = view.read_with(vcx, |v, _| v.reader.clone().expect("the reader is open"));
    let notified = Rc::new(Cell::new(0usize));
    let count = notified.clone();
    let _observe = vcx.update(|_, cx| cx.observe(&reader, move |_, _| count.set(count.get() + 1)));

    count_until(&view, vcx, "the whole book", |r| {
        counted(r, CHAPTERS) == CHAPTERS as usize
    });
    let counts = read_reader(&view, vcx, |r| {
        (0..CHAPTERS).map(|c| r.page_count(c)).collect::<Vec<_>>()
    });
    assert_eq!(counts, vec![Some(expected); CHAPTERS as usize]);
    let line = read_reader(&view, vcx, |r| r.page_line());
    assert_eq!(
        line,
        Some(format!("p. 1 of {}", expected * CHAPTERS as usize))
    );
    assert!(
        notified.get() <= 6,
        "the reader drew {} times while it counted",
        notified.get()
    );

    update_reader(&view, vcx, |r, _, cx| {
        r.set_settings(
            ReaderSettings {
                font_size: Some(22.0),
                ..r.model.doc.settings
            },
            cx,
        )
    });
    count_until(&view, vcx, "a part of the book", |r| {
        counted(r, CHAPTERS) >= 4
    });
    let partly = read_reader(&view, vcx, |r| counted(r, CHAPTERS));
    assert!(partly < CHAPTERS as usize, "the counting ended at once");
    vcx.simulate_resize(gpui::size(px(900.), px(700.)));
    settle(vcx);
    let (expected, narrow) = full_count(&view, vcx, &chapter);
    assert_ne!(wide, narrow, "the text column changed");
    count_until(&view, vcx, "the book at the new size", |r| {
        counted(r, CHAPTERS) == CHAPTERS as usize
    });
    let counts = read_reader(&view, vcx, |r| {
        (0..CHAPTERS).map(|c| r.page_count(c)).collect::<Vec<_>>()
    });
    assert_eq!(counts, vec![Some(expected); CHAPTERS as usize]);
}

#[test]
fn a_chapter_that_fails_to_load_shows_its_error_while_the_book_is_counted() {
    const CHAPTERS: u32 = 12;
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 60, vec![]);
    let book = book_of_chapters(&chapter, CHAPTERS as usize);
    let mut fake = middlemarch();
    fake.failing_chapters = vec![7];
    let (view, vcx) = open_reader(&mut cx, fake, book, chapter, 1280., 800.);
    count_until(&view, vcx, "the chapters that load", |r| {
        counted(r, CHAPTERS) == CHAPTERS as usize - 1
    });
    let (missing, notice) = read_reader(&view, vcx, |r| {
        (r.page_count(7), r.model.doc.notices.shown().cloned())
    });
    assert_eq!(missing, None);
    assert_eq!(
        notice,
        Some(ryn_view::reader::source::Notice::failure(
            "The chapter could not be read."
        ))
    );
    assert!(
        vcx.debug_bounds("reader-toast").is_some(),
        "the toast shows the error"
    );
}

/// A book that closes counts no more, also while something still holds the view.
#[test]
fn a_closed_book_counts_no_more() {
    const CHAPTERS: u32 = 30;
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 300, vec![]);
    let book = book_of_chapters(&chapter, CHAPTERS as usize);
    let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 1280., 800.);
    let reader = view.read_with(vcx, |v, _| v.reader.clone().expect("the reader is open"));
    count_until(&view, vcx, "the first chapters", |r| {
        counted(r, CHAPTERS) >= 2
    });
    update_reader(&view, vcx, |r, _, cx| r.close(cx));
    assert!(view.read_with(vcx, |v, _| v.reader.is_none()));
    let at_close = reader.read_with(vcx, |r, _| counted(r, CHAPTERS));
    assert!(at_close < CHAPTERS as usize, "the book was counted at once");
    for _ in 0..2_000 {
        vcx.executor().advance_clock(Duration::from_millis(4));
        vcx.run_until_parked();
    }
    assert_eq!(reader.read_with(vcx, |r, _| counted(r, CHAPTERS)), at_close);
}

/// The offer of a voice (`ReaderListenOffer.dc.html`) is taller than the player bar: its
/// note takes two lines. In English it does not cover the text of the page: its top is at
/// the bottom of the text or under it, and it stays in the window. For a taller offer the
/// pages keep more room under their text (`in_german_w24.rs`).
#[test]
fn the_offer_of_a_voice_leaves_the_text_of_the_page_clear() {
    use ryn_view::listen::reader::ListenOffer;
    for width in [1000., 1280.] {
        let mut cx = TestAppContext::single();
        let (book, chapter) = book("Middlemarch");
        let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, width, 800.);
        update_reader(&view, vcx, |r, _, cx| {
            let listen = &mut r.model.listen;
            listen.open = true;
            listen.language = "en".into();
            listen.offer = Some(ListenOffer::Download(VoicePack {
                id: "natural".into(),
                quality: VoiceQuality::Natural,
                languages: ["en", "es", "fr", "pt", "it"].map(String::from).to_vec(),
                size: 100_000_000,
                state: DictionaryState::NotDownloaded,
                kept: 0,
            }));
            cx.notify();
        });
        settle(vcx);
        let spread = bounds(vcx, "reader-spread");
        let g = read_reader(&view, vcx, |r| {
            r.model.pages.geometry.expect("the geometry")
        });
        let text_bottom = f(spread.top()) + g.page_height - g.margin_bottom;
        let offer = bounds(vcx, "reader-player");
        assert!(
            f(offer.top()) + 0.5 >= text_bottom,
            "{width} px: the offer {offer:?} covers the text, which ends at {text_bottom}"
        );
        assert!(f(offer.bottom()) <= 800., "{width} px: {offer:?}");
    }
}

/// Without window controls at the end of the bar, the find bar (the field, the arrows,
/// and Done) is in the middle of the window, as on `ReaderFind.dc.html`: the right part
/// of the bar keeps only the room of its buttons.
#[test]
fn the_find_bar_is_in_the_middle_of_the_window() {
    let mut cx = TestAppContext::single();
    let (book, chapter) = book("Middlemarch");
    let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 1280., 800.);
    update_reader(&view, vcx, |r, w, cx| r.open_find(w, cx));
    settle(vcx);
    let field = bounds(vcx, "find-field");
    let done = bounds(vcx, "find-done");
    let middle = (f(field.left()) + f(done.right())) / 2.;
    assert!((middle - 640.).abs() <= 1., "{field:?} … {done:?}");
}

/// The speed chip and the voice chip of the player bar stand 4 px apart: the gap of
/// `.plr`, with nothing between them (`ReaderListening.dc.html`). In the Linux captures
/// of 2026-12-02 a spacer of 4 px stood between them, and the gap was 12 px.
#[test]
fn the_speed_and_the_voice_of_the_player_stand_4_px_apart() {
    let mut cx = TestAppContext::single();
    let (book, chapter) = book("Middlemarch");
    let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 1280., 800.);
    update_reader(&view, vcx, |r, _, cx| {
        r.model.listen.open = true;
        r.model.listen.language = "en".into();
        cx.notify();
    });
    settle(vcx);
    let speed = bounds(vcx, "listen-speed");
    let voice = bounds(vcx, "listen-voice");
    assert_eq!(
        f(voice.left()) - f(speed.right()),
        4.,
        "{speed:?} {voice:?}"
    );
    // The thin lines of the bar (`.vsep`): 18 px high, with 4 px at each side besides the
    // gap of 4 px. The last one stands after the voice.
    let line = bounds(vcx, "vsep");
    let left = bounds(vcx, "listen-left");
    assert_eq!((f(line.size.width), f(line.size.height)), (1., 18.));
    assert_eq!(f(line.left()) - f(voice.right()), 8., "{voice:?} {line:?}");
    assert_eq!(f(left.left()) - f(line.right()), 8., "{line:?} {left:?}");
}

/// The bar over marked text in private reading (`ReaderPrivate.dc.html`): the thin line
/// stands 8 px after the text of 12.5 px. Before, it stood 14 px after a text of 12 px.
#[test]
fn the_line_of_the_private_bar_stands_8_px_after_its_text() {
    let mut cx = TestAppContext::single();
    let (book, chapter) = book("Middlemarch");
    let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 1280., 800.);
    update_reader(&view, vcx, |r, _, cx| {
        r.model.doc.private = true;
        r.model.marks.selection = Some(4..8);
        r.popovers.selection_open = true;
        cx.notify();
    });
    settle(vcx);
    let card = bounds(vcx, "selection-popover");
    let text = bounds(vcx, "selection-private");
    let line = bounds(vcx, "vsep");
    assert_eq!(f(text.size.height), 17., "{text:?}");
    assert_eq!(f(line.left()) - f(text.right()), 8., "{text:?} {line:?}");
    // The text starts 12 px in the bar: 5 px of the bar, and 7 px of its own.
    assert_eq!(f(text.left()) - f(card.left()), 5., "{text:?} in {card:?}");
}

/// The selection toolbar stays over the text column of its page, 6 px past its edges at
/// most (`ReaderSelect.dc.html`): its place takes the width that it draws. A selection at
/// the end of the right page puts the toolbar against the right edge of the column. In
/// the Linux captures of 2026-12-02 the toolbar placed itself with 310 px and drew about
/// 354 px, so it ran 12 px past the column.
#[test]
fn the_selection_toolbar_stays_over_the_text_column() {
    let mut cx = TestAppContext::single();
    let (book, chapter) = book("Middlemarch");
    let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 1280., 800.);
    let end = read_reader(&view, vcx, |r| r.layout(0).unwrap().pages[1].end);
    update_reader(&view, vcx, move |r, _, cx| {
        r.model.marks.selection = Some(end - 6..end - 2);
        r.popovers.selection_open = true;
        cx.notify();
    });
    settle(vcx);
    let card = bounds(vcx, "selection-popover");
    let (left, _) = read_reader(&view, vcx, |r| r.text_origin(1280., 1).unwrap());
    let width = read_reader(&view, vcx, |r| r.geometry().unwrap().text_width());
    assert!(
        f(card.right()) <= left + width + 6. + 0.5,
        "{card:?} past the column that ends at {}",
        left + width
    );
}

/// The popover of a highlight stands at the left edge of the text column and under the
/// paragraph of its highlight (`Reader.dc.html`), so it covers no more of the paragraph.
#[test]
fn the_highlight_popover_stands_under_its_paragraph_at_the_column() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(
        PROSE,
        40,
        vec![PlacedHighlight {
            id: "h".into(),
            // "deeply moved" on the first page.
            start: 166,
            end: 178,
            color: HighlightColor::Pink,
            note: None,
        }],
    );
    let book = reader_book("Middlemarch", &chapter, 1);
    let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 1280., 800.);
    update_reader(&view, vcx, |r, _, cx| {
        r.model.marks.popover = Some(HighlightPopover {
            id: "h".into(),
            color: HighlightColor::Pink,
            note: None,
            editing: false,
        });
        cx.notify();
    });
    settle(vcx);
    let card = bounds(vcx, "highlight-popover");
    let (left, _) = read_reader(&view, vcx, |r| r.text_origin(1280., 0).unwrap());
    assert!((f(card.left()) - left).abs() < 0.5, "{card:?} at {left}");
}

/// Each row of the result list fills the list, and its place ends at the right edge of
/// the row (`ReaderFind.dc.html`: `<span class="grow">` before the place). In the Linux
/// captures of 2026-12-02 a row with one short line of context took the width of its
/// text, and its place ("p. 202", "32%") stood just after the chapter.
#[test]
fn the_place_of_a_short_match_ends_at_the_right_edge_of_its_row() {
    let mut cx = TestAppContext::single();
    let (book, chapter) = book("Middlemarch");
    let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 1280., 800.);
    update_reader(&view, vcx, |r, w, cx| r.open_find(w, cx));
    update_reader(&view, vcx, |r, _, cx| {
        let find = r.model.find.as_mut().expect("the find bar is open");
        find.query = "heart".into();
        find.matches = vec![BookMatch {
            chapter: 0,
            start: 10,
            end: 15,
        }];
        find.contexts.insert(
            0,
            MatchContext {
                before: "…a sweet".into(),
                text: "heart".into(),
                after: "’s letter…".into(),
                chapter_title: Some("XXI".into()),
                percent: 32.,
            },
        );
        find.asked.insert(0);
        find.current = Some(0);
        find.list_open = true;
        cx.notify();
    });
    settle(vcx);
    let list = bounds(vcx, "find-list");
    let row = bounds(vcx, "find-row 0");
    let place = bounds(vcx, "find-place 0");
    assert_eq!(
        f(row.size.width),
        f(list.size.width) - 12.,
        "{row:?} in {list:?}"
    );
    assert_eq!(
        f(place.right()),
        f(row.right()) - 10.,
        "{place:?} in {row:?}"
    );
}

/// Opens the find bar on `contexts`, one match for each, the first one current, with the
/// result list open.
fn find_list(
    contexts: Vec<MatchContext>,
) -> impl FnOnce(&mut ReaderView, &mut gpui::Window, &mut gpui::Context<ReaderView>) {
    move |r, _, cx| {
        let find = r.model.find.as_mut().expect("the find bar is open");
        find.query = "heart".into();
        find.matches = (0..contexts.len() as u32)
            .map(|i| BookMatch {
                chapter: 0,
                start: 10 * i,
                end: 10 * i + 5,
            })
            .collect();
        find.asked.extend(0..contexts.len().div_ceil(32));
        find.contexts.extend(contexts.into_iter().enumerate());
        find.current = Some(0);
        find.list_open = true;
        cx.notify();
    }
}

fn match_context(before: &str, after: &str) -> MatchContext {
    MatchContext {
        before: before.into(),
        text: "heart".into(),
        after: after.into(),
        chapter_title: Some("Book II · Chapter XXI".into()),
        percent: 32.,
    }
}

/// Each row of the result list is as high as its one or two lines of context
/// (`ReaderFind.dc.html`: `.frw` fits its text): 8 px of padding, the 20 px chapter line
/// (12 px text in the line of `.rd-win`), 2 px, 21 px for each line, and 8 px. The list ends 6 px after its last row. In the
/// Linux captures of 2026-12-02 each row was 76 px, and a row of one line had an empty
/// line under it.
#[test]
fn a_row_of_the_result_list_is_as_high_as_its_lines() {
    let mut cx = TestAppContext::single();
    let (book, chapter) = book("Middlemarch");
    let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 1280., 800.);
    update_reader(&view, vcx, |r, w, cx| r.open_find(w, cx));
    let long = "the grass grow and the squirrel’s ";
    update_reader(
        &view,
        vcx,
        find_list(vec![
            match_context("…a sweet", "’s letter that he had kept…"),
            match_context(long, " beat, and we should die of that roar which lies…"),
        ]),
    );
    settle(vcx);
    let one = bounds(vcx, "find-row 0");
    let two = bounds(vcx, "find-row 1");
    let list = bounds(vcx, "find-list");
    assert_eq!(f(one.size.height), 59., "{one:?}");
    assert_eq!(f(two.size.height), 80., "{two:?}");
    assert_eq!(f(two.top()), f(one.bottom()), "{two:?} after {one:?}");
    assert_eq!(
        f(list.bottom()),
        f(two.bottom()) + 6.,
        "{list:?} after {two:?}"
    );
}

/// The result list shows whole rows: a long list of one-line rows ends after the last row
/// that fits in 470 px with the count line and the padding, not in the middle of a row.
#[test]
fn a_long_result_list_ends_after_a_whole_row() {
    let mut cx = TestAppContext::single();
    let (book, chapter) = book("Middlemarch");
    let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 1280., 800.);
    update_reader(&view, vcx, |r, w, cx| r.open_find(w, cx));
    let contexts = (0..20)
        .map(|_| match_context("…a sweet", "’s letter…"))
        .collect();
    update_reader(&view, vcx, find_list(contexts));
    settle(vcx);
    let list = bounds(vcx, "find-list");
    let first = bounds(vcx, "find-row 0");
    // 7 rows of 59 px fit in 470 px with 38 px of the count line and the padding.
    assert_eq!(f(list.bottom()) - 6., f(first.top()) + 7. * 59., "{list:?}");
    assert!(f(list.size.height) <= 470., "{list:?}");
}

/// The result list opens on the current match: its row shows whole in the list, also far
/// down a long list.
#[test]
fn the_result_list_opens_on_the_row_of_the_current_match() {
    let mut cx = TestAppContext::single();
    let (book, chapter) = book("Middlemarch");
    let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 1280., 800.);
    update_reader(&view, vcx, |r, w, cx| r.open_find(w, cx));
    let contexts = (0..40)
        .map(|i| {
            if i % 3 == 0 {
                match_context(
                    "the grass grow and the squirrel’s ",
                    " beat, and we should die of that roar which lies…",
                )
            } else {
                match_context("…a sweet", "’s letter…")
            }
        })
        .collect();
    update_reader(&view, vcx, find_list(contexts));
    settle(vcx);
    update_reader(&view, vcx, |r, _, cx| {
        r.show_match(30, cx);
        if let Some(find) = r.model.find.as_mut() {
            find.list_open = true;
        }
        cx.notify();
    });
    settle(vcx);
    let list = bounds(vcx, "find-list");
    let row = bounds(vcx, "find-row 30");
    assert!(
        row.top() >= list.top() && row.bottom() <= list.bottom(),
        "{row:?} in {list:?}"
    );
}

/// The note editor stands 6 px under the paragraph of its highlight
/// (`ReaderNote.dc.html`: `margin-top: 6px`), where the popover of the highlight stands
/// 8 px under it (`Reader.dc.html`). In the Linux captures of 2026-12-02 the editor stood
/// 8 px under it.
#[test]
fn the_note_editor_stands_6_px_under_the_paragraph() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(
        PROSE,
        40,
        vec![PlacedHighlight {
            id: "h".into(),
            start: 40,
            end: 80,
            color: HighlightColor::Blue,
            note: None,
        }],
    );
    let book = reader_book("Middlemarch", &chapter, 1);
    let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 1280., 800.);
    update_reader(&view, vcx, |r, _, cx| {
        r.model.marks.popover = Some(HighlightPopover {
            id: "h".into(),
            color: HighlightColor::Blue,
            note: None,
            editing: false,
        });
        cx.notify();
    });
    let popover = bounds(vcx, "highlight-popover");
    update_reader(&view, vcx, |r, window, cx| r.edit_note(window, cx));
    let editor = bounds(vcx, "highlight-popover");
    assert_eq!(
        f(editor.top()),
        f(popover.top()) - 2.,
        "{editor:?}, the popover {popover:?}"
    );
}

/// A link inside the book keeps the place before it, as a search does:
/// the footer offers "Back to", and Back (⌘[, Alt+←) shows the place again and does
/// not close the book. Before, a link kept no place, and Back closed the book (finding M17
/// of the manual).
#[test]
fn a_link_inside_the_book_keeps_the_place_to_go_back_to() {
    let mut cx = TestAppContext::single();
    let (book, chapter) = book("Middlemarch");
    let end = chapter.length - 1;
    let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 1280., 800.);
    count_until(&view, vcx, "the chapter", |r| r.page_count(0).is_some());
    let link = LinkTarget {
        chapter: 0,
        offset: end,
        footnote: None,
        web: None,
    };
    update_reader(&view, vcx, move |r, _, cx| r.follow_link(&link, cx));
    assert!(
        read_reader(&view, vcx, |r| r.model.place.spread.page) > 0,
        "the link shows its target"
    );
    assert_eq!(read_reader(&view, vcx, |r| r.back_place()), Some((0, 0)));
    update_reader(&view, vcx, |r, _, cx| r.back(cx));
    assert!(
        view.read_with(vcx, |v, _| v.reader.is_some()),
        "Back keeps the book open"
    );
    assert_eq!(read_reader(&view, vcx, |r| r.model.place.spread.page), 0);
    assert_eq!(read_reader(&view, vcx, |r| r.back_place()), None);
}

/// The test platform has no fonts of the system: the tiles of Georgia, Palatino, Charter,
/// Avenir, and Helvetica say "Not on this computer" in place of "Aa", inside the tile and
/// at its height (`LinuxReaderFonts.dc.html`). The fonts of the app have their "Aa".
#[test]
fn the_tile_of_a_font_that_the_computer_lacks_says_so() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = text_panel(&mut cx);
    click(vcx, "reader-customize".into());
    for (n, font) in ReaderFont::ALL.into_iter().enumerate() {
        let lacks = !matches!(
            font,
            ReaderFont::Literata | ReaderFont::Atkinson | ReaderFont::Lexend
        );
        let line = vcx.debug_bounds(leak(format!("reader-font-missing {n}")));
        assert_eq!(line.is_some(), lacks, "{font:?}");
        let tile = bounds(vcx, leak(format!("reader-choice Font {n}")));
        assert_eq!(f(tile.size.height), 52., "{font:?}");
        if let Some(line) = line {
            assert!(
                line.left() >= tile.left()
                    && line.right() <= tile.right()
                    && line.top() >= tile.top()
                    && line.bottom() <= tile.bottom(),
                "{font:?}: the line {line:?} leaves the tile {tile:?}"
            );
        }
    }
}

/// The menu of a right click on the page is 270 px wide (`ReaderMenu.dc.html`). Before, it
/// was 300 px.
#[test]
fn the_menu_of_a_right_click_is_270_px_wide() {
    let mut cx = TestAppContext::single();
    let (book, chapter) = book("Middlemarch");
    let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 1280., 800.);
    update_reader(&view, vcx, |r, _, cx| {
        r.open_word_menu_at(4, (300., 200.), cx)
    });
    settle(vcx);
    let menu = bounds(vcx, "word-menu");
    assert_eq!(f(menu.size.width), 270., "{menu:?}");
}
