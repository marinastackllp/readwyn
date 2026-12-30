use crate::common;

use common::*;
use gpui::accesskit::{Node, Role};
use gpui::{
    Entity, Modifiers, ScrollDelta, ScrollWheelEvent, TestAppContext, TouchPhase, VisualTestContext,
};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::window::Menu;
use ryn_view::omnibus::MergeCover;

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
    view.read_with(vcx, |v, _| assert!(v.merge_form().is_none()));
    let sent = merges.lock().unwrap().clone();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].books, [BookId(2), BookId(3)]);
    assert_eq!(sent[0].title, "Book 2 & Book 3");
    assert_eq!(sent[0].authors, ["Anon"]);
    assert!(sent[0].cover_pages);
    assert!(!sent[0].remove_books);
}

#[test]
fn change_cover_of_the_merge_sheet_says_that_its_menu_is_open() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, Fake::new(numbered_books(4)));
    update(&view, vcx, |v, _, cx| {
        v.state.selection.toggle(BookId(2));
        v.state.selection.toggle(BookId(3));
        v.open_merge(cx)
    });
    let button = ryn_text::text!("omnibus-change-cover");
    assert_eq!(button_expanded(vcx, button), Some(false));
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::MergeCover, cx));
    assert_eq!(button_expanded(vcx, button), Some(true));
}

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
    let menu = bounds(vcx, "selection-more-menu");
    let item = bounds(vcx, "selection-fetch-details");
    assert!(
        f(item.top()) > f(menu.top()) + 28.,
        "{item:?} under the merge item"
    );
    assert!(f(item.bottom()) <= f(menu.bottom()), "{item:?} in {menu:?}");

    update(&view, vcx, |v, window, cx| {
        v.start_selection_fetch(window, cx)
    });
    assert_eq!(*fetches.lock().unwrap(), vec![vec![BookId(2), BookId(3)]]);
    view.read_with(vcx, |v, _| {
        let run = v.state.details_here();
        assert_eq!(run.and_then(|run| run.job), Some(JobId(8)));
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

pub fn outline() -> SplitOutline {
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
    let open = bounds(vcx, "selection-more-menu");
    assert!(
        f(open.left()) == f(more.left()) || f(open.right()) >= 1280. - 8. - 0.5,
        "{open:?} at {more:?}"
    );
}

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
    let one = bounds(vcx, "split-count Book One");
    let two = bounds(vcx, "split-count Book Two");
    assert_eq!(f(one.left()), f(two.left()), "{one:?} and {two:?}");
    assert_eq!(f(one.size.width), f(two.size.width), "{one:?} and {two:?}");
}

#[test]
fn the_title_field_of_a_checked_split_row_is_32_px_high() {
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(numbered_books(2));
    fake.outline = Some(outline());
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, _, cx| v.open_split(cx));
    let field = bounds(vcx, "split-title Book One");
    assert_eq!(f(field.size.height), 32., "{field:?}");
}

#[test]
fn a_chip_of_the_merge_sheet_says_its_name_once_on_its_button() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = with_selection(&mut cx);
    update(&view, vcx, |v, _, cx| v.open_merge(cx));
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

fn merge_sheet(
    cx: &mut TestAppContext,
    fake: Fake,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_a11y(cx, fake, Appearance::default(), 1280., 880.);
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
    type_text(vcx, "Ann");
    press_button(vcx, "Merge 2 books");
    let sent = merges.lock().unwrap().clone();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].authors, ["Anon", "Ann"]);
}

#[test]
fn return_in_the_title_takes_the_author_that_is_still_in_the_field() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(numbered_books(4));
    let merges = fake.merges.clone();
    let (view, vcx) = merge_sheet(&mut cx, fake);
    assert!(tab_to(vcx, "Remove Anon", 40));
    press(vcx, "enter");
    click_on(vcx, "merge-authors");
    type_text(vcx, "Ann");
    click_on(vcx, "omnibus-field Title");
    press(vcx, &shortcut("cmd-a"));
    press(vcx, "backspace");
    press(vcx, "enter");
    assert!(merges.lock().unwrap().is_empty());
    assert_eq!(merge_authors(&view, vcx), ["Ann"]);
    type_text(vcx, "Two Books");
    press(vcx, "enter");
    let sent = merges.lock().unwrap().clone();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].title, "Two Books");
    assert_eq!(sent[0].authors, ["Ann"]);
}

#[test]
fn return_in_the_empty_add_author_of_the_merge_sheet_merges() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(numbered_books(4));
    let merges = fake.merges.clone();
    let (view, vcx) = merge_sheet(&mut cx, fake);
    click_on(vcx, "merge-authors");
    type_text(vcx, "Ann");
    press(vcx, "enter");
    assert_eq!(merge_authors(&view, vcx), ["Anon", "Ann"]);
    assert!(merges.lock().unwrap().is_empty());
    press(vcx, "enter");
    let sent = merges.lock().unwrap().clone();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].authors, ["Anon", "Ann"]);
}

#[test]
fn tab_out_of_add_author_of_the_merge_sheet_adds_the_typed_name() {
    for key in ["tab", "shift-tab"] {
        let mut cx = TestAppContext::single();
        let (view, vcx) = merge_sheet(&mut cx, Fake::new(numbered_books(4)));
        click_on(vcx, "merge-authors");
        let field = focused(vcx);
        type_text(vcx, "Ann");
        press(vcx, key);
        assert_eq!(merge_authors(&view, vcx), ["Anon", "Ann"], "{key}");
        assert_ne!(focused(vcx), field, "{key} moves the focus on");
    }
}

fn split_sheet(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let mut fake = Fake::new(numbered_books(2));
    fake.outline = Some(outline());
    let (view, vcx) = open_a11y(cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, _, cx| v.open_split(cx));
    assert!(on_a_field(vcx));
    (view, vcx)
}

fn click_in_row(vcx: &mut VisualTestContext, row: &'static str, x: f32) {
    let row = bounds(vcx, row);
    let at = gpui::point(row.left() + gpui::px(x), row.center().y);
    vcx.simulate_click(at, Modifiers::none());
    settle(vcx);
}

fn checked(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Vec<usize> {
    view.read_with(vcx, |v, _| {
        v.split_form().expect("the sheet is open").checked_entries()
    })
}

#[test]
fn a_click_on_the_checkbox_of_another_entry_keeps_the_focus_in_the_title_field() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = split_sheet(&mut cx);
    let field = focused(vcx);
    click_in_row(vcx, "split-row Book Two", 44.);
    assert_eq!(checked(&view, vcx), [1]);
    assert_eq!(focused(vcx), field);
}

#[test]
fn escape_closes_the_split_sheet_after_the_parent_of_the_focused_entry_closes() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = split_sheet(&mut cx);
    click_in_row(vcx, "split-row Book One", 18.);
    click_in_row(vcx, "split-row Chapter 1", 60.);
    assert_eq!(checked(&view, vcx), [1, 2, 3]);
    click_on(vcx, "split-title Chapter 1");
    click_in_row(vcx, "split-row Book One", 18.);
    press(vcx, "escape");
    view.read_with(vcx, |v, _| assert!(v.split_form().is_none()));
}

#[test]
fn escape_closes_the_split_sheet_after_the_focused_label_of_an_entry_goes_away() {
    escape_closes_the_split_sheet_after(|_, vcx| {
        click_in_row(vcx, "split-row Book Two", 18.);
        a11y_focus_on_role(vcx, Role::Button, "Prelude");
        click_in_row(vcx, "split-row Prelude", 44.);
    });
}

#[test]
fn escape_closes_the_split_sheet_after_the_parent_of_the_focused_label_closes() {
    escape_closes_the_split_sheet_after(|_, vcx| {
        click_in_row(vcx, "split-row Book Two", 18.);
        a11y_focus_on_role(vcx, Role::Button, "Chapter 2");
        click_in_row(vcx, "split-row Book Two", 18.);
    });
}

#[test]
fn escape_closes_the_split_sheet_after_the_focused_title_of_an_unchecked_entry_goes_away() {
    escape_closes_the_split_sheet_after(|view, vcx| {
        click_in_row(vcx, "split-row Book One", 44.);
        assert_eq!(checked(view, vcx), [3]);
    });
}

fn escape_closes_the_split_sheet_after(
    take_away: fn(&Entity<LibraryWindow>, &mut VisualTestContext),
) {
    let mut cx = TestAppContext::single();
    let (view, vcx) = split_sheet(&mut cx);
    take_away(&view, vcx);
    assert_ne!(focused(vcx).map(|(role, _)| role), Some(Role::Window));
    press(vcx, "escape");
    view.read_with(vcx, |v, _| assert!(v.split_form().is_none()));
}

#[test]
fn return_on_the_label_of_an_entry_keeps_the_focus_at_its_place() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = split_sheet(&mut cx);
    a11y_focus_on_role(vcx, Role::Button, "Prelude");
    let said = live_statuses(vcx);
    press(vcx, "enter");
    assert_eq!(checked(&view, vcx), [0, 1, 3]);
    let spoken = ryn_text::text!("omnibus-part-checked-spoken");
    let place = (Role::Group, "Prelude".to_owned(), Some(spoken.to_owned()));
    assert_eq!(focused_described(vcx), Some(place));
    assert_eq!(live_statuses(vcx), said);
    press(vcx, "escape");
    view.read_with(vcx, |v, _| assert!(v.split_form().is_none()));
}

#[test]
fn a_control_that_goes_away_in_the_import_sheet_leaves_the_merge_sheet_open() {
    let mut cx = TestAppContext::single();
    let fake = Fake {
        sandboxed: true,
        ..Fake::new(numbered_books(4))
    };
    let (view, vcx) = merge_sheet(&mut cx, fake);
    update(&view, vcx, |v, _, cx| v.import_calibre(None, cx));
    let choose = ryn_text::text!("import-sandbox-button");
    assert!(tab_to_named(vcx, choose, 40));
    update(&view, vcx, |v, _, cx| {
        let form = v.import_form_mut().expect("the import sheet is open");
        form.begin_scan(Some("/calibre".into()));
        cx.notify();
    });
    assert!(
        !names_of_role(vcx, Role::Button)
            .iter()
            .any(|name| name == choose)
    );
    press(vcx, "escape");
    view.read_with(vcx, |v, _| assert!(v.merge_form().is_some()));
}

#[test]
fn escape_closes_the_merge_sheet_after_the_keyboard_removes_the_last_author() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = merge_sheet(&mut cx, Fake::new(numbered_books(4)));
    assert!(tab_to(vcx, "Remove Anon", 40));
    press(vcx, "enter");
    assert!(merge_authors(&view, vcx).is_empty());
    assert_eq!(focused(vcx).map(|(role, _)| role), Some(Role::Dialog));
    press(vcx, "escape");
    view.read_with(vcx, |v, _| assert!(v.merge_form().is_none()));
}

fn cover_menu_at_its_end(
    cx: &mut TestAppContext,
) -> (
    Entity<LibraryWindow>,
    &mut VisualTestContext,
    gpui::Bounds<gpui::Pixels>,
) {
    let (count, height) = (5, 200.);
    let fake = Fake::new(numbered_books(count));
    let (view, vcx) = open_a11y(cx, fake, Appearance::default(), 1280., height);
    update(&view, vcx, |v, _, cx| {
        for id in 1..=count {
            v.state.selection.toggle(BookId(id));
        }
        v.open_merge(cx);
    });
    press_button(vcx, "Change cover");
    let menu = bounds(vcx, "merge-cover-menu");
    assert!(
        f(menu.top()) >= 0. && f(menu.bottom()) <= height,
        "{menu:?}"
    );
    assert!(
        f(menu.size.height) < count as f32 * 28.,
        "the books do not fit"
    );
    vcx.simulate_event(ScrollWheelEvent {
        position: menu.center(),
        delta: ScrollDelta::Pixels(gpui::point(gpui::px(0.), gpui::px(-2000.))),
        modifiers: Modifiers::none(),
        touch_phase: TouchPhase::Moved,
    });
    settle(vcx);
    (view, vcx, menu)
}

#[test]
fn the_cover_menu_of_a_merge_of_many_books_scrolls_to_its_last_item() {
    let mut cx = TestAppContext::single();
    let (view, vcx, menu) = cover_menu_at_its_end(&mut cx);
    let last = gpui::point(menu.center().x, menu.bottom() - gpui::px(5. + 14.));
    vcx.simulate_click(last, Modifiers::none());
    settle(vcx);
    view.read_with(vcx, |v, _| {
        assert_eq!(v.desk.menu, None, "a choice closes the menu");
        assert_eq!(
            v.merge_form().expect("the sheet is open").cover,
            MergeCover::None
        );
    });
}

#[test]
fn the_cover_menu_of_a_merge_of_many_books_scrolls_to_its_last_book() {
    let mut cx = TestAppContext::single();
    let (view, vcx, menu) = cover_menu_at_its_end(&mut cx);
    let over = gpui::point(
        menu.center().x,
        menu.bottom() - gpui::px(5. + 28. + 9. + 14.),
    );
    vcx.simulate_click(over, Modifiers::none());
    settle(vcx);
    view.read_with(vcx, |v, _| {
        let form = v.merge_form().expect("the sheet is open");
        let book = form.books.last().expect("the books").id;
        assert_eq!(form.cover, MergeCover::Book(book));
    });
}

fn toggled_boxes(vcx: &mut VisualTestContext) -> Vec<(String, bool)> {
    let nodes = tree(vcx);
    let boxes = nodes.values().filter(|n| n.role() == Role::CheckBox);
    let on = |n: &Node| n.toggled() == Some(gpui::accesskit::Toggled::True);
    let mut boxes: Vec<_> = boxes.map(|n| (name(&nodes, n), on(n))).collect();
    boxes.sort();
    boxes
}

#[test]
fn each_tick_box_and_each_twisty_of_the_split_sheet_names_its_part() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = split_sheet(&mut cx);
    let parts: Vec<_> = toggled_boxes(vcx)
        .into_iter()
        .filter(|(name, _)| ["Prelude", "Book One", "Book Two"].contains(&name.as_str()))
        .collect();
    let expected = [("Book One", true), ("Book Two", true), ("Prelude", false)];
    assert_eq!(parts, expected.map(|(name, on)| (name.to_owned(), on)));
    let nodes = tree(vcx);
    let mut twisties: Vec<_> = nodes
        .values()
        .filter(|n| n.role() == Role::Button)
        .map(|n| (name(&nodes, n), n.is_expanded()))
        .filter(|(name, _)| name.starts_with("Parts"))
        .collect();
    twisties.sort();
    let expected = ["Parts of Book One", "Parts of Book Two"];
    assert_eq!(
        twisties,
        expected.map(|name| (name.to_owned(), Some(false)))
    );
}

#[test]
fn space_on_the_tick_box_of_a_part_says_its_new_state_once() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = split_sheet(&mut cx);
    a11y_focus_on_role(vcx, Role::CheckBox, "Prelude");
    let said = live_statuses(vcx);
    for on in [true, false] {
        press(vcx, "space");
        assert_eq!(focused(vcx), Some((Role::CheckBox, "Prelude".to_owned())));
        assert!(toggled_boxes(vcx).contains(&("Prelude".to_owned(), on)));
        assert_eq!(live_statuses(vcx), said);
    }
}
