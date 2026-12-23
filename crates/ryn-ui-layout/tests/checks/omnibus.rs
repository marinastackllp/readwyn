//! EPUB merge and split: the "…" menu of the selection bar, the merge sheet, "Split into
//! books…" in the "…" menu of the book screen, and the split sheet
//! (`EpubMergeBar.dc.html`, `EpubMerge.dc.html`, `EpubSplitMenu.dc.html`,
//! `EpubSplit.dc.html`).
//!
//! A screen reader on the chips of the merge sheet.

use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::window::Menu;

#[test]
fn the_merge_sheet_sends_the_books_in_the_order_of_the_sheet() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(numbered_books(4));
    let merges = fake.merges.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 880.);
    update(&view, vcx, |v, _, cx| {
        v.state.selection.toggle(BookId(2));
        v.state.selection.toggle(BookId(3));
        v.toggle_menu(Menu::SelectionMore, cx);
    });
    assert!(vcx.debug_bounds("selection-more-menu").is_some());
    update(&view, vcx, |v, _, cx| v.open_merge(cx));
    let sheet = bounds(vcx, "merge-sheet");
    assert_eq!(f(sheet.size.width), 840.);
    assert!(vcx.debug_bounds("merge-book Book 2").is_some());
    view.read_with(vcx, |v, _| {
        let form = v.merge_form().expect("the sheet is open");
        assert_eq!(form.title, "Book 2 & Book 3");
        assert_eq!(form.heading(), "2 books · Anon");
        assert_eq!(form.books[0].line, "Anon · EPUB · 880 pages");
        assert!(form.cover_pages);
        assert!(!form.remove_books);
    });
    update(&view, vcx, |v, _, cx| {
        v.toggle_menu(Menu::MergeCover, cx);
    });
    assert!(vcx.debug_bounds("merge-cover-menu").is_some());
    update(&view, vcx, |v, _, cx| {
        v.close_menu(cx);
        v.merge_now(cx);
    });
    // Debug bounds can stay from an earlier frame: the view state proves that it closed.
    view.read_with(vcx, |v, _| assert!(v.merge_form().is_none()));
    let sent = merges.lock().unwrap().clone();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].books, [BookId(2), BookId(3)]);
    assert_eq!(sent[0].title, "Book 2 & Book 3");
    assert_eq!(sent[0].authors, ["Anon"]);
    assert!(sent[0].cover_pages);
    assert!(!sent[0].remove_books);
}

/// "Fetch missing details…" is the second item of the "…" menu of the selection bar
/// (`LibrarySelectFetch.dc.html`). It runs "Fetch missing details" on the selected books,
/// and the run is the run of the notice and the review of "Fetch missing details".
#[test]
fn fetch_missing_details_of_the_selection_bar_sends_the_selected_books() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(numbered_books(4));
    let fetches = fake.selection_fetches.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 880.);
    update(&view, vcx, |v, _, cx| {
        v.state.selection.toggle(BookId(2));
        v.state.selection.toggle(BookId(3));
        v.toggle_menu(Menu::SelectionMore, cx);
    });
    settle(vcx);
    let menu = bounds(vcx, "selection-more-menu");
    let item = bounds(vcx, "selection-fetch-details");
    assert!(
        f(item.top()) > f(menu.top()) + 28.,
        "{item:?} under the merge item"
    );
    assert!(f(item.bottom()) <= f(menu.bottom()), "{item:?} in {menu:?}");

    update(&view, vcx, |v, _, cx| v.start_selection_fetch(cx));
    settle(vcx);
    assert_eq!(*fetches.lock().unwrap(), vec![vec![BookId(2), BookId(3)]]);
    view.read_with(vcx, |v, _| {
        assert_eq!(v.fetch_details().job, Some(JobId(8)));
    });
}

#[test]
fn a_selection_with_a_comic_does_not_merge() {
    let mut cx = TestAppContext::single();
    let mut details = numbered_books(3);
    details[2].row.formats = vec![Format::Cbz];
    let (view, vcx) = open(
        &mut cx,
        Fake::new(details),
        Appearance::default(),
        1280.,
        800.,
    );
    update(&view, vcx, |v, _, cx| {
        v.state.selection.toggle(BookId(2));
        v.state.selection.toggle(BookId(3));
        v.open_merge(cx);
    });
    view.read_with(vcx, |v, _| assert!(v.merge_form().is_none()));
}

fn outline() -> SplitOutline {
    let e = |label: &str, depth, words_before| SplitEntry {
        label: label.into(),
        depth,
        words_before,
        splittable: true,
        front_page: false,
    };
    SplitOutline {
        entries: vec![
            e("Prelude", 0, 0),
            e("Book One", 0, 300),
            e("Chapter 1", 1, 300),
            e("Book Two", 0, 25300),
            e("Chapter 2", 1, 25300),
        ],
        words: 50300,
        words_per_page: 250,
    }
}

#[test]
fn the_split_sheet_checks_the_books_and_sends_their_titles() {
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(numbered_books(2));
    fake.outline = Some(outline());
    let splits = fake.splits.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::More, cx));
    assert!(vcx.debug_bounds("more-menu").is_some());
    update(&view, vcx, |v, _, cx| v.open_split(cx));
    let sheet = bounds(vcx, "split-sheet");
    assert_eq!(f(sheet.size.width), 720.);
    assert!(vcx.debug_bounds("split-row Book One").is_some());
    assert!(vcx.debug_bounds("split-row Chapter 1").is_none());
    view.read_with(vcx, |v, _| {
        let form = v.split_form().expect("the sheet is open");
        assert_eq!(form.heading, "Book 1 · Anon");
        // The Prelude has no entries under it: it is not checked.
        assert_eq!(form.checked_entries(), [1, 3]);
    });
    update(&view, vcx, |v, _, cx| {
        v.split_now(cx);
    });
    view.read_with(vcx, |v, _| assert!(v.split_form().is_none()));
    let sent = splits.lock().unwrap().clone();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].book, BookId(1));
    assert_eq!(
        sent[0]
            .parts
            .iter()
            .map(|p| (p.entry, p.title.as_str()))
            .collect::<Vec<_>>(),
        [(1, "Book One"), (3, "Book Two")]
    );
    assert!(!sent[0].remove_book);
}

/// The menus of the selection bar end 8 px over the bar (`.selbar .menu{bottom:52px}`
/// over a bar 44 px high, `EpubMergeBar.dc.html`, `LibrarySelect.dc.html`), and the
/// "…" menu starts at the left edge of "…".
#[test]
fn the_menus_of_the_selection_bar_end_8_px_over_the_bar() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        Fake::new(numbered_books(4)),
        Appearance::default(),
        1280.,
        880.,
    );
    for menu in [Menu::SelectionMore, Menu::SelectionStatus] {
        update(&view, vcx, |v, _, cx| {
            if v.state.selection.is_empty() {
                v.state.selection.toggle(BookId(2));
                v.state.selection.toggle(BookId(3));
            }
            v.close_menu(cx);
            v.toggle_menu(menu, cx);
        });
        settle(vcx);
        let bar = bounds(vcx, "selection-bar");
        let name = match menu {
            Menu::SelectionMore => "selection-more-menu",
            _ => "selection-status-menu",
        };
        let open = bounds(vcx, name);
        assert_eq!(f(bar.size.height), 44.);
        assert_eq!(
            f(bar.top()) - f(open.bottom()),
            8.,
            "{name}: {open:?} over {bar:?}"
        );
    }
    let more = bounds(vcx, "selection-more");
    update(&view, vcx, |v, _, cx| {
        v.close_menu(cx);
        v.toggle_menu(Menu::SelectionMore, cx);
    });
    settle(vcx);
    let open = bounds(vcx, "selection-more-menu");
    // A menu wider than its room at the right of "…" (its widest item; the text of these
    // tests is wider than Geist) moves left and keeps the margin of the window.
    assert!(
        f(open.left()) == f(more.left()) || f(open.right()) >= 1280. - 8. - 0.5,
        "{open:?} at {more:?}"
    );
}

/// The counts of the split rows have tabular figures (`.ct.tnum`, `EpubSplit.dc.html`):
/// "Book 1 · ~111 pages" and "Book 2 · ~100 pages" are as wide as each other, so the
/// title fields of the rows end at one x.
#[test]
fn the_counts_of_the_split_rows_have_one_width() {
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(numbered_books(2));
    let e = |label: &str, depth, words_before| SplitEntry {
        label: label.into(),
        depth,
        words_before,
        splittable: true,
        front_page: false,
    };
    // Each book has an entry under it, so the sheet checks both.
    fake.outline = Some(SplitOutline {
        entries: vec![
            e("Book One", 0, 0),
            e("Chapter 1", 1, 0),
            e("Book Two", 0, 27_750),
            e("Chapter 2", 1, 27_750),
        ],
        words: 52_750,
        words_per_page: 250,
    });
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, _, cx| v.open_split(cx));
    settle(vcx);
    let one = bounds(vcx, "split-count Book One");
    let two = bounds(vcx, "split-count Book Two");
    assert_eq!(f(one.left()), f(two.left()), "{one:?} and {two:?}");
    assert_eq!(f(one.size.width), f(two.size.width), "{one:?} and {two:?}");
}

/// `EpubSplit.dc.html`: the title field of a checked row is 32 px high. The board sets
/// `.toc .r .inp { height: 28px }`, but `.inp { min-height: 32px }` of `quire.css` wins.
/// Before, the app drew the field 28 px high.
#[test]
fn the_title_field_of_a_checked_split_row_is_32_px_high() {
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(numbered_books(2));
    fake.outline = Some(outline());
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, _, cx| v.open_split(cx));
    settle(vcx);
    let field = bounds(vcx, "split-title Book One");
    assert_eq!(f(field.size.height), 32., "{field:?}");
}

/// The chips of the merge sheet: the text of a chip with a remove button is no loose text
/// of the dialog.
#[test]
fn a_chip_of_the_merge_sheet_says_its_name_once_on_its_button() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = with_selection(&mut cx);
    update(&view, vcx, |v, _, cx| v.open_merge(cx));
    settle(vcx);
    let nodes = tree(vcx);
    let labels: Vec<String> = in_dialog(&nodes, &[Role::Label])
        .into_iter()
        .map(|(_, words)| words)
        .collect();
    assert!(
        !labels.iter().any(|l| l == "Anon"),
        "the chip is a loose text: {labels:?}"
    );
    assert!(
        in_dialog(&nodes, &[Role::Button])
            .iter()
            .any(|(_, n)| n == "Remove Anon"),
        "the button of the chip says the name"
    );
}

/// The merge sheet of books 2 and 3, by "Anon", with the tree for screen readers.
fn merge_sheet(
    cx: &mut TestAppContext,
    fake: Fake,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 880.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| {
        v.state.selection.toggle(BookId(2));
        v.state.selection.toggle(BookId(3));
        v.open_merge(cx);
    });
    (view, vcx)
}

fn merge_authors(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Vec<String> {
    view.read_with(vcx, |v, _| {
        v.merge_form().expect("the sheet is open").authors.clone()
    })
}

#[test]
fn a_click_on_merge_takes_the_author_that_is_still_in_the_field() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(numbered_books(4));
    let merges = fake.merges.clone();
    let (_view, vcx) = merge_sheet(&mut cx, fake);
    click_on(vcx, "merge-authors");
    vcx.simulate_input("Jane Doe");
    press_button(vcx, "Merge 2 books");
    let sent = merges.lock().unwrap().clone();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].authors, ["Anon", "Jane Doe"]);
}

/// The merge stops at the empty title: the sheet stays open, with the typed author as a
/// name of the list.
#[test]
fn return_in_the_title_takes_the_author_that_is_still_in_the_field() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(numbered_books(4));
    let merges = fake.merges.clone();
    let (view, vcx) = merge_sheet(&mut cx, fake);
    assert!(tab_to(vcx, "Remove Anon", 40));
    press(vcx, "enter");
    click_on(vcx, "merge-authors");
    vcx.simulate_input("Jane Doe");
    click_on(vcx, "omnibus-field Title");
    press(vcx, &shortcut("cmd-a"));
    press(vcx, "backspace");
    press(vcx, "enter");
    assert!(merges.lock().unwrap().is_empty());
    assert_eq!(merge_authors(&view, vcx), ["Jane Doe"]);
    vcx.simulate_input("Two Books");
    press(vcx, "enter");
    let sent = merges.lock().unwrap().clone();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].title, "Two Books");
    assert_eq!(sent[0].authors, ["Jane Doe"]);
}

#[test]
fn tab_out_of_add_author_of_the_merge_sheet_adds_the_typed_name() {
    for key in ["tab", "shift-tab"] {
        let mut cx = TestAppContext::single();
        let (view, vcx) = merge_sheet(&mut cx, Fake::new(numbered_books(4)));
        click_on(vcx, "merge-authors");
        let field = focused(vcx);
        vcx.simulate_input("Jane Doe");
        press(vcx, key);
        assert_eq!(merge_authors(&view, vcx), ["Anon", "Jane Doe"], "{key}");
        assert_ne!(focused(vcx), field, "{key} moves the focus on");
    }
}
