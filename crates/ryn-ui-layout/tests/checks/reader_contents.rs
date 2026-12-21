//! The contents panel of the reader: its tabs, its filter field, its rows and their pages,
//! its close button, and the focus after a jump to a chapter.

use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{TestAppContext, VisualTestContext};
use ryn_api::*;

/// Presses Shift+Tab until the focus is on a node of `role` whose name starts with `start`,
/// at most `most` times. It returns true if the focus got there.
fn back_tab_to(vcx: &mut VisualTestContext, role: Role, start: &str, most: usize) -> bool {
    for _ in 0..most {
        press(vcx, "shift-tab");
        if focused_label(vcx).is_some_and(|(r, name)| r == role && name.starts_with(start)) {
            return true;
        }
    }
    false
}

/// Opens the contents panel from its button with the keyboard, as a screen reader user
/// does: the focus goes into "Find a chapter".
fn open_contents_by_keyboard(vcx: &mut VisualTestContext) {
    assert!(
        back_tab_to(vcx, Role::Button, "Contents", 12),
        "the button Contents"
    );
    press(vcx, "enter");
}

/// In the contents panel, ↓ in the field goes to the first row, the arrow keys go from row
/// to row, and the filter says what it finds.
#[test]
fn the_contents_take_the_arrow_keys_and_say_what_the_filter_finds() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch_with(&mut cx, PageTurn::None, Vec::new());
    open_contents_by_keyboard(vcx);
    let caret = read_reader(&view, vcx, |r| r.model.place.a11y_caret);
    press(vcx, "down");
    let first = focused_label(vcx);
    assert!(
        first
            .as_ref()
            .is_some_and(|(role, name)| *role == Role::Button && name.starts_with("Chapter 1")),
        "{first:?}"
    );
    press(vcx, "down");
    let second = focused_label(vcx);
    assert!(
        second
            .as_ref()
            .is_some_and(|(role, name)| *role == Role::Button && name.starts_with("Chapter 2")),
        "{second:?}"
    );
    press(vcx, "up");
    assert_eq!(focused_label(vcx), first);
    assert_eq!(
        read_reader(&view, vcx, |r| r.model.place.a11y_caret),
        caret,
        "the arrow keys of the panel do not move the caret of the page"
    );
    // Back in the field, the filter says what it finds.
    press(vcx, "up");
    vcx.simulate_input("2");
    settle(vcx);
    assert!(
        live_statuses(vcx)
            .iter()
            .any(|s| s == "1 chapter: Chapter 2. Down goes to it."),
        "{:?}",
        live_statuses(vcx)
    );
}

/// Return on Contents opens the panel, and the focus goes into it: the focus does not stay
/// on the button.
#[test]
fn contents_from_the_keyboard_takes_the_focus_into_the_panel() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_middlemarch(&mut cx);
    assert!(tab_to_node(vcx, (Role::Button, "Contents"), 40));
    let nodes = tree(vcx);
    let button = labeled(&nodes, Role::Button, "Contents").map(|n| n.is_expanded());
    assert_eq!(
        button,
        Some(Some(false)),
        "the button says that it is closed"
    );
    press(vcx, "enter");
    assert_eq!(
        focused(vcx),
        Some((Role::TextInput, "Find a chapter".to_owned()))
    );
    let nodes = tree(vcx);
    let focus = vcx
        .update(|window, _| window.a11y_focus())
        .expect("a focus");
    let in_panel = ancestors(&nodes, focus).into_iter().any(|id| {
        nodes.get(&id).is_some_and(|n| {
            n.role() == Role::Group && n.label() == Some("Contents, bookmarks, and highlights")
        })
    });
    assert!(in_panel, "the field is in the panel Contents");
    let button = labeled(&nodes, Role::Button, "Contents").map(|n| n.is_expanded());
    assert_eq!(button, Some(Some(true)), "the button says that it is open");
}

/// A row of the contents says its page with its word, not a bare number.
#[test]
fn a_row_of_the_contents_says_its_page() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch(&mut cx);
    // At 1280 px the page beside the panel keeps the column, so the layout stays: each
    // row shows its page once the pages are counted, between frames.
    update_reader(&view, vcx, |r, _, cx| r.toggle_contents(cx));
    let rows = |vcx: &mut VisualTestContext| -> Vec<String> {
        let nodes = tree(vcx);
        nodes
            .values()
            .filter(|n| n.role() == Role::Button)
            .map(|n| name(&nodes, n))
            .filter(|n| n.starts_with("Chapter "))
            .collect()
    };
    for _ in 0..20_000 {
        if rows(vcx).iter().all(|row| row.contains(", page ")) {
            break;
        }
        vcx.executor()
            .advance_clock(std::time::Duration::from_millis(4));
        vcx.run_until_parked();
    }
    let rows = rows(vcx);
    assert_eq!(rows.len(), 3, "{rows:?}");
    for row in &rows {
        assert!(row.contains(", page 1"), "{rows:?}");
    }
}

/// → on the tab "Contents" of the panel chooses a tab and does not turn the page.
#[test]
fn the_arrow_keys_choose_the_tab_of_the_contents_and_keep_the_page() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch(&mut cx);
    update_reader(&view, vcx, |r, _, cx| r.toggle_contents(cx));
    assert!(tab_to_node(vcx, (Role::Tab, "Contents"), 60));
    let spread = update_reader(&view, vcx, |r, _, _| r.model.place.spread);
    press(vcx, "right");
    assert_eq!(focused(vcx), Some((Role::Tab, "Bookmarks".to_owned())));
    let after = update_reader(&view, vcx, |r, _, _| r.model.place.spread);
    assert_eq!(after, spread, "the arrow key did not turn the page");
    // The tabs are one Tab stop.
    let stops = tab_stops(vcx, 80);
    assert_eq!(
        stops.iter().filter(|(role, _)| *role == Role::Tab).count(),
        1,
        "{stops:?}"
    );
}

/// The Close button of the Contents panel was named only "Close". On Windows the window
/// has its own Close button, so a screen reader heard two buttons "Close" and could not
/// tell which one closes the panel. The button of the panel says what it closes; its
/// tooltip stays "Close".
#[test]
fn the_close_button_of_the_contents_says_that_it_closes_the_panel() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch(&mut cx);
    update_reader(&view, vcx, |r, _, cx| r.toggle_contents(cx));
    let nodes = tree(vcx);
    let buttons: Vec<String> = nodes
        .values()
        .filter(|n| n.role() == Role::Button)
        .map(|n| name(&nodes, n))
        .collect();
    let spoken = ryn_text::text!("reader-contents-close-spoken");
    assert!(
        buttons.iter().any(|b| b == spoken),
        "the panel has the button {spoken:?}: {buttons:?}"
    );
    // Only the Close button of the window (Windows draws it) is named "Close".
    let window_close = usize::from(window_controls_drawn(vcx) > 0);
    assert_eq!(
        buttons.iter().filter(|b| *b == "Close").count(),
        window_close,
        "only the window has a button named \"Close\": {buttons:?}"
    );
}

/// The contents panel says its name and then its description, which says where its tabs
/// are. The rows say their title and their page as their names: the drawn texts are hidden.
#[test]
fn the_contents_panel_holds_no_loose_text_before_its_description() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch_in(&mut cx, ReaderSettings::default());
    update_reader(&view, vcx, |r, _, cx| r.toggle_contents(cx));
    let nodes = tree(vcx);
    let panel = nodes
        .iter()
        .find(|(_, n)| {
            n.role() == Role::Group && n.label() == Some("Contents, bookmarks, and highlights")
        })
        .map(|(id, _)| *id)
        .expect("the contents panel");
    assert!(
        nodes
            .get(&panel)
            .and_then(|n| n.description())
            .is_some_and(|d| d.contains("Bookmarks"))
    );
    let rows = nodes
        .values()
        .filter(|n| n.role() == Role::Button && n.label().is_some_and(|l| l.starts_with("Chapter")))
        .count();
    assert_eq!(rows, 3, "the rows say their titles");
    let loose: Vec<String> = loose_texts_in(&nodes, panel)
        .into_iter()
        .filter(|w| w.contains("Chapter") || w.contains("you are here"))
        .collect();
    assert!(loose.is_empty(), "{loose:?}");
}

/// Presses Tab until the focus is on the node of `role` named `name`, at most `most` times.
/// It returns true if the focus got there.
fn tab_to_label(vcx: &mut VisualTestContext, role: Role, name: &str, most: usize) -> bool {
    for _ in 0..most {
        press(vcx, "tab");
        if focused_label_described(vcx).is_some_and(|(r, n, _)| r == role && n == name) {
            return true;
        }
    }
    false
}

/// Return on Contents gives the focus to the field, and the field says where the tabs
/// Contents and Bookmarks are. Orca says no description of a panel.
#[test]
fn the_field_of_the_contents_says_where_the_tabs_are() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_laid_out(&mut cx);
    assert!(tab_to_label(vcx, Role::Button, "Contents", 40));
    press(vcx, "enter");
    assert_eq!(
        focused_label_described(vcx),
        Some((
            Role::TextInput,
            "Find a chapter".to_owned(),
            Some(
                "The tabs Contents, Bookmarks, and Highlights are at the top of the panel."
                    .to_owned()
            ),
        ))
    );
}

/// Return on a chapter of the contents says the new place once. The page takes the focus in
/// the frame of the jump, so the focus does not stay a frame on the row that goes, and the
/// footer is no news on Linux.
#[test]
fn a_chapter_of_the_contents_gives_the_focus_to_the_page_in_the_frame_of_the_jump() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch_marked(&mut cx, Vec::new());
    assert!(
        press_to_node(vcx, "shift-tab", Role::Button, "Contents", 12),
        "the button Contents"
    );
    press(vcx, "enter");
    lay_out(&view, vcx);
    assert!(
        press_to_node(vcx, "down", Role::Button, "Chapter 2", 4),
        "the row of Chapter 2"
    );
    let reader = view.read_with(vcx, |v, _| v.reader.clone().expect("the reader is open"));
    // One frame: the frame of the jump.
    vcx.update(|window, cx| {
        reader.update(cx, |r, cx| r.open_entry(1, cx));
        window.refresh();
        let _ = window.draw(cx);
    });
    assert_eq!(
        focused_label_described(vcx).map(|(role, _, _)| role),
        Some(Role::Document),
        "the page has the focus in the frame of the jump"
    );
    let (place, live) = footer_place(vcx).expect("the place of the footer");
    if FOCUS_SAYS_ITS_DESCRIPTION {
        assert!(
            !live,
            "the footer says no place that the page says: {place}"
        );
    }
}

/// Draws and moves the clock on until `done`.
fn draw_until(
    view: &gpui::Entity<ryn_ui::LibraryWindow>,
    vcx: &mut VisualTestContext,
    what: &str,
    done: impl Fn(&ryn_ui::reader::ReaderView) -> bool,
) {
    for _ in 0..20_000 {
        if read_reader(view, vcx, |r| done(r)) {
            settle(vcx);
            return;
        }
        vcx.executor()
            .advance_clock(std::time::Duration::from_millis(4));
        settle(vcx);
    }
    panic!("{what}");
}

/// The page line has the total of the pages of the book.
fn page_line_counted(r: &ryn_ui::reader::ReaderView) -> bool {
    r.page_line().is_some_and(|line| !line.ends_with('…'))
}

/// A book of 6 chapters of one long chapter each, in a window of `width` × 800 px with
/// `settings`, with its pages counted.
fn open_long_reach(
    cx: &mut TestAppContext,
    settings: ReaderSettings,
    width: f32,
) -> (gpui::Entity<ryn_ui::LibraryWindow>, &mut VisualTestContext) {
    const CHAPTERS: usize = 6;
    let chapter = chapter(PROSE, 40, vec![]);
    let mut book = reader_book("The Long Reach", &chapter, 0);
    book.chapters = (0..CHAPTERS).map(|i| format!("c{i}.xhtml")).collect();
    book.chapter_lengths = vec![chapter.length; CHAPTERS];
    book.toc = (0..CHAPTERS)
        .map(|i| TocEntry {
            title: format!("Chapter {}", i + 1),
            depth: 0,
            chapter: i as u32,
            offset: 0,
        })
        .collect();
    let mut backend = middlemarch();
    backend.reader_settings = settings;
    let (view, vcx) = open_reader(cx, backend, book, chapter, width, 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    draw_until(&view, vcx, "the pages of the book", page_line_counted);
    (view, vcx)
}

/// The name of the row of Chapter 4, once it names its page.
fn row_of_chapter_4(vcx: &mut VisualTestContext) -> Option<String> {
    let nodes = tree(vcx);
    nodes
        .values()
        .filter(|n| n.role() == Role::Button)
        .map(|n| name(&nodes, n))
        .find(|n| n.starts_with("Chapter 4, page "))
}

/// The page that a row names: "Chapter 4, page 40" gives 40.
fn page_of_row(row: &str) -> usize {
    row.trim_start_matches("Chapter 4, page ")
        .split(|c: char| !c.is_ascii_digit())
        .next()
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| panic!("a page in {row}"))
}

/// Opens the contents panel and draws until the row of Chapter 4 names its page and the
/// page line has its total. It gives the row and the page line.
fn open_contents_counted(
    view: &gpui::Entity<ryn_ui::LibraryWindow>,
    vcx: &mut VisualTestContext,
) -> (String, String) {
    update_reader(view, vcx, |r, _, cx| r.toggle_contents(cx));
    for _ in 0..20_000 {
        if row_of_chapter_4(vcx).is_some() && read_reader(view, vcx, page_line_counted) {
            break;
        }
        vcx.executor()
            .advance_clock(std::time::Duration::from_millis(4));
        settle(vcx);
    }
    let row = row_of_chapter_4(vcx).expect("the row of Chapter 4 names its page");
    let line = read_reader(view, vcx, |r| r.page_line()).expect("a page line");
    (row, line)
}

/// The total of the pages of a page line: "p. 1 of 66" gives "66".
fn total_of(line: &str) -> &str {
    line.rsplit(" of ").next().unwrap_or_default()
}

/// Where the column of the closed panel fits right of the panel, the page keeps it
/// (`docs/reading/reader.md`, "The pages and the turn buttons"). At 1100 px with one page
/// always, the room beside the panel is narrower than the page of the column, so the page
/// stands at the right of the window. The page line keeps its total when the panel opens,
/// and the page that a row names is the page that the reader shows after the choice of
/// that row.
#[test]
fn a_row_of_the_contents_names_the_page_that_shows_after_the_choice() {
    let mut cx = TestAppContext::single();
    let one = ReaderSettings {
        always_one_page: true,
        ..ReaderSettings::default()
    };
    let (view, vcx) = open_long_reach(&mut cx, one, 1100.);
    let closed = read_reader(&view, vcx, |r| r.page_line()).expect("a page line");
    assert!(closed.starts_with("p. 1 of "), "{closed}");

    let (row, open) = open_contents_counted(&view, vcx);
    assert_eq!(open, closed, "the contents panel changed the page numbers");
    let page = page_of_row(&row);

    update_reader(&view, vcx, |r, _, cx| r.open_entry(3, cx));
    draw_until(&view, vcx, "the pages after the choice", page_line_counted);
    assert_eq!(
        read_reader(&view, vcx, |r| r.page_line()),
        Some(format!("p. {page} of {}", total_of(&closed))),
        "{row}"
    );
}

/// Where the column of the closed panel does not fit right of the panel (974 px, the
/// window of the macOS desktop VM, with Narrow margins), the page beside the panel has a
/// narrower column, and no text lies under the panel. While the panel is open, the page
/// line and the rows give the pages of that layout: a row names the page that the page
/// line gives for that place while the panel is open, never a page of the closed panel
/// (`docs/reading/reader.md`, "The pages and the turn buttons").
#[test]
fn a_column_that_does_not_fit_right_of_the_contents_is_narrower_and_beside_it() {
    let mut cx = TestAppContext::single();
    let narrow = ReaderSettings {
        margins: ReaderMargins::Narrow,
        ..ReaderSettings::default()
    };
    let (view, vcx) = open_long_reach(&mut cx, narrow, 974.);
    let closed = read_reader(&view, vcx, |r| r.page_line()).expect("a page line");

    let (row, open) = open_contents_counted(&view, vcx);
    // No line of the page is under the panel.
    let nodes = tree(vcx);
    let (panel_id, panel) = nodes
        .iter()
        .find(|(_, n)| {
            n.role() == Role::Group && n.label() == Some("Contents, bookmarks, and highlights")
        })
        .and_then(|(id, n)| Some((*id, n.bounds()?)))
        .expect("the contents panel and its bounds");
    let in_panel = subtree(&nodes, panel_id);
    let lines: Vec<_> = nodes
        .iter()
        .filter(|(id, n)| n.role() == Role::Document && !in_panel.contains(id))
        .flat_map(|(id, _)| placed_runs_under(&nodes, *id))
        .map(|(_, text, b)| (text, b))
        // The lines in the window: the pages outside it do not show.
        .filter(|(_, b)| b.x1 > 0. && b.x0 < 974. && b.y1 > 0. && b.y0 < 800.)
        .collect();
    assert!(!lines.is_empty(), "the page gives its lines");
    let under: Vec<_> = lines.iter().filter(|(_, b)| b.x0 < panel.x1).collect();
    assert!(under.is_empty(), "under the panel {panel:?}: {under:?}");

    // The narrower column is another layout: it has another total of pages.
    assert_ne!(total_of(&open), total_of(&closed), "{open} {closed}");
    let page = page_of_row(&row);
    // After the choice the panel closes, and the page of the closed panel shows.
    update_reader(&view, vcx, |r, _, cx| r.open_entry(3, cx));
    draw_until(&view, vcx, "the pages after the choice", page_line_counted);
    let after = read_reader(&view, vcx, |r| r.page_line()).expect("a page line");
    assert_eq!(total_of(&after), total_of(&closed), "{after}");
    // With the panel open again at that place, the page line gives the page that the row
    // named, in the same total.
    let (row_again, open_again) = open_contents_counted(&view, vcx);
    assert_eq!(page_of_row(&row_again), page, "{row_again}");
    assert_eq!(
        open_again,
        format!("p. {page} of {}", total_of(&open)),
        "{row}"
    );
}
