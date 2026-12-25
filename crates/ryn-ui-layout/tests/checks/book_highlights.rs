use crate::common;

use std::collections::HashMap;
use std::time::Duration;

use common::*;
use gpui::accesskit::{NodeId, Role, Toggled};
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::window::Menu;
use ryn_view::reader::model::{CountedChapter, remembered};
use ryn_view::state::{BookTab, Screen};

fn open_tab(
    cx: &mut TestAppContext,
    annotations: Vec<Annotation>,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open(
        cx,
        annotated_middlemarch(annotations),
        Appearance::default(),
        1280.,
        800.,
    );
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, window, cx| {
        v.set_book_tab(BookTab::Highlights, window, cx)
    });
    settle(vcx);
    (view, vcx)
}

#[test]
fn the_highlights_tab_of_a_book_has_an_export_menu() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_tab(&mut cx, two_highlights());
    assert!(key_to(vcx, "tab", "Export", 40), "Tab reaches Export");
    let button = focused_node(vcx).expect("the focus");
    assert_eq!(button.role(), Role::Button);
    assert_eq!(button.is_expanded(), Some(false));
    press(vcx, "enter");
    view.read_with(vcx, |v, _| {
        assert_eq!(v.desk.menu, Some(Menu::NotebookExport))
    });
    assert!(
        find_node(vcx, Role::Menu, "Export 2 highlights").is_some(),
        "the menu says the count"
    );
    let item = focused(vcx).expect("the focus");
    assert_eq!(item.0, Role::MenuItem);
    assert!(item.1.starts_with("Markdown…"), "{item:?}");
    assert!(item.1.contains("Middlemarch - Highlights.md"), "{item:?}");
    press(vcx, "down");
    let item = focused(vcx).expect("the focus");
    assert!(item.1.starts_with("Plain text…"), "{item:?}");
    assert!(item.1.contains("Middlemarch - Highlights.txt"), "{item:?}");
    press(vcx, "escape");
    view.read_with(vcx, |v, _| assert_eq!(v.desk.menu, None));
    assert!(
        focused(vcx).is_some_and(|(r, n)| r == Role::Button && n.starts_with("Export")),
        "{:?}",
        focused(vcx)
    );
}

#[test]
fn a_highlight_row_changes_its_colour_from_its_menu() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_tab(&mut cx, two_highlights());
    assert!(
        key_to(vcx, "tab", "Colour: Yellow", 40),
        "Tab reaches the colour of the first highlight"
    );
    assert_eq!(focused_node(vcx).and_then(|n| n.is_expanded()), Some(false));
    press(vcx, "enter");
    view.read_with(vcx, |v, _| {
        assert_eq!(v.desk.menu, Some(Menu::HighlightColour(0)))
    });
    assert!(
        find_node(vcx, Role::Menu, "Colour").is_some(),
        "the menu has a name"
    );
    let on = focused_node(vcx).expect("the focus");
    assert_eq!(on.role(), Role::MenuItemRadio);
    assert_eq!(
        on.toggled(),
        Some(Toggled::True),
        "the menu opens on Yellow"
    );
    press(vcx, "escape");
    view.read_with(vcx, |v, _| assert_eq!(v.desk.menu, None));
    assert!(
        focused(vcx).is_some_and(|(_, n)| n.starts_with("Colour: Yellow")),
        "{:?}",
        focused(vcx)
    );
    press(vcx, "enter");
    press(vcx, "down");
    assert!(
        focused(vcx).is_some_and(|(r, n)| r == Role::MenuItemRadio && n.starts_with("Pink")),
        "{:?}",
        focused(vcx)
    );
    press(vcx, "enter");
    let colour = view.read_with(vcx, |v, _| {
        v.state
            .book
            .highlights
            .as_ref()
            .and_then(|shown| shown.annotations.iter().find(|a| a.id == "tea"))
            .map(|a| a.color)
    });
    assert_eq!(colour, Some(HighlightColor::Pink));
    let now = said(vcx);
    assert!(
        now.iter().any(|s| s == "The highlight is now Pink"),
        "{now:?}"
    );
    assert!(
        focused(vcx).is_some_and(|(_, n)| n.starts_with("Colour: Pink")),
        "{:?}",
        focused(vcx)
    );
}

#[test]
fn the_open_colour_menu_follows_its_highlight_when_the_list_loads_again() {
    let mut cx = TestAppContext::single();
    let backend = annotated_middlemarch(two_highlights());
    let details = backend.details.clone();
    let (view, vcx) = open(&mut cx, backend, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    go_to_highlights(&view, vcx, Screen::Book);
    let reload = |vcx: &mut VisualTestContext, change: &dyn Fn(&mut Vec<Annotation>)| {
        change(&mut details.lock().unwrap()[0].annotations);
        update(&view, vcx, |v, _, cx| v.refresh(cx));
        view.read_with(vcx, |v, _| v.desk.menu)
    };
    assert!(key_to(vcx, "tab", "Colour: Pink", 60));
    press(vcx, "enter");
    let first = anchored("rain", 100, 140, HighlightColor::Yellow);
    assert_eq!(
        reload(vcx, &|list| list.insert(0, first.clone())),
        Some(Menu::HighlightColour(2))
    );
    assert!(key_to(vcx, "down", "Green", 8), "{:?}", focused(vcx));
    press(vcx, "enter");
    let colours: Vec<_> = details.lock().unwrap()[0]
        .annotations
        .iter()
        .map(|a| (a.id.clone(), a.color))
        .collect();
    assert_eq!(
        colours,
        [
            ("rain".to_owned(), HighlightColor::Yellow),
            ("tea".to_owned(), HighlightColor::Yellow),
            ("gulls".to_owned(), HighlightColor::Green),
        ]
    );

    update(&view, vcx, |v, _, cx| {
        v.toggle_menu(Menu::HighlightColour(1), cx)
    });
    assert_eq!(
        reload(vcx, &|list| list.retain(|a| a.id != "tea")),
        None,
        "the menu of a deleted highlight closes"
    );
}

fn keeper(count: usize) -> Fake {
    let mut row = row(3, "The Keeper's Almanac", &["Wren Ashdown"]);
    row.highlights = count as u32;
    let mut detail = detail(row);
    let mut tea = highlight("tea", "The Lamp Room");
    tea.text = "The log book lay open on the table beside a cold cup of tea.".into();
    tea.page = Some(PageNumber::Print("1".into()));
    tea.chapter_progress = 0.1;
    let mut gulls = highlight("gulls", "The Lamp Room");
    gulls.text = "Gulls settled on the gallery rail and watched the water.".into();
    gulls.color = HighlightColor::Green;
    gulls.page = Some(PageNumber::Print("2".into()));
    gulls.chapter_progress = 0.5;
    detail.annotations = [tea, gulls].into_iter().take(count).collect();
    Fake::new(vec![detail])
}

fn open_keeper_highlights(
    cx: &mut TestAppContext,
    books: Fake,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_with(cx, books);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(3), cx));
    update(&view, vcx, |v, w, cx| {
        v.set_book_tab(BookTab::Highlights, w, cx)
    });
    settle(vcx);
    (view, vcx)
}

#[test]
fn the_rows_of_the_highlights_are_a_list_of_their_own() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_keeper_highlights(&mut cx, keeper(2));
    let nodes = tree(vcx);
    let parents: HashMap<NodeId, NodeId> = nodes
        .iter()
        .flat_map(|(id, n)| n.children().iter().map(move |c| (*c, *id)))
        .collect();
    let rows: Vec<(NodeId, String)> = nodes
        .iter()
        .filter(|(_, n)| n.role() == Role::ListItem)
        .map(|(id, n)| (*id, name(&nodes, n)))
        .collect();
    assert_eq!(rows.len(), 2, "{rows:?}");
    for (row, words) in &rows {
        let parent = parents
            .get(row)
            .and_then(|p| nodes.get(p))
            .expect("a parent");
        assert_eq!(parent.role(), Role::List, "the parent of {words:?}");
        let children = parent.children();
        assert!(
            children
                .iter()
                .all(|c| nodes.get(c).is_some_and(|n| n.role() == Role::ListItem)),
            "the list of {words:?} holds other nodes"
        );
        let place = children.iter().position(|c| c == row).expect("in its list") + 1;
        let expected = if words.starts_with("The log book") {
            1
        } else {
            2
        };
        assert_eq!((place, children.len()), (expected, 2), "{words:?}");
    }
}

#[test]
fn the_only_highlight_says_that_return_goes_to_its_actions() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_keeper_highlights(&mut cx, keeper(1));
    let nodes = tree(vcx);
    let row = nodes
        .values()
        .find(|n| n.role() == Role::ListItem)
        .expect("the row of the highlight");
    assert_eq!(
        row.description(),
        Some(
            "Yellow highlight, page 1. Return goes to its actions. Shift+Tab goes to Open in \
             Notebook, Export, and Copy all."
        )
    );
}

fn gulls_fake() -> Fake {
    let mut row = row(3, "The Keeper's Almanac", &["Wren Ashdown"]);
    row.highlights = 1;
    let mut detail = detail(row);
    let mut gulls = highlight("gulls", "The Lamp Room");
    gulls.text = "Gulls settled on the gallery rail and watched the water.".into();
    gulls.chapter_index = Some(1);
    gulls.anchor = Some(AnnotationAnchor {
        chapter: "c1.xhtml".into(),
        start: 650,
        end: 706,
        ..AnnotationAnchor::default()
    });
    gulls.page = Some(PageNumber::Estimated { page: 2, of: 32 });
    detail.annotations = vec![gulls];
    Fake::new(vec![detail])
}

fn remember_reader_layout() {
    let counted: HashMap<u32, CountedChapter> = [
        (
            0,
            CountedChapter {
                starts: vec![0],
                notes: vec![],
            },
        ),
        (
            1,
            CountedChapter {
                starts: vec![0, 300, 600, 900],
                notes: vec![],
            },
        ),
    ]
    .into_iter()
    .collect();
    remembered::put(
        remembered::Key {
            source: "home".into(),
            book: 3,
            paths: vec!["c0.xhtml".into(), "c1.xhtml".into()],
            lengths: vec![100, 1000],
            sizes: [0; 6],
            family: "Literata",
            hyphenate: false,
            fonts: 0,
            private: false,
            scroll: false,
        },
        &counted,
    );
}

fn open_book_highlights(
    cx: &mut TestAppContext,
    fake: Fake,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(3), cx));
    update(&view, vcx, |v, w, cx| {
        v.set_book_tab(BookTab::Highlights, w, cx)
    });
    settle(vcx);
    (view, vcx)
}

fn gulls_description(vcx: &mut VisualTestContext) -> Option<String> {
    tree(vcx)
        .values()
        .find(|n| n.role() == Role::ListItem && n.label().is_some_and(|l| l.starts_with("Gulls")))
        .and_then(|n| n.description().map(str::to_owned))
}

#[test]
fn the_highlights_tab_says_the_page_of_the_last_layout_of_the_reader() {
    let mut cx = TestAppContext::single();
    remember_reader_layout();
    let (_view, vcx) = open_book_highlights(&mut cx, gulls_fake());
    assert_eq!(
        gulls_description(vcx).as_deref(),
        Some(
            "Yellow highlight, about page 4. Return goes to its actions. Shift+Tab goes to \
             Open in Notebook, Export, and Copy all."
        )
    );
}

#[test]
fn before_the_reader_showed_the_book_the_highlights_tab_says_the_estimate() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_book_highlights(&mut cx, gulls_fake());
    assert_eq!(
        gulls_description(vcx).as_deref(),
        Some(
            "Yellow highlight, about page 2. Return goes to its actions. Shift+Tab goes to \
             Open in Notebook, Export, and Copy all."
        )
    );
}

fn read_and_close(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, private: bool) {
    update(view, vcx, |v, _, cx| v.open_reader_as(private, cx));
    rest(vcx);
    assert!(
        read_reader(view, vcx, |r| !r.model.counts_missing()),
        "the reader counted the whole book"
    );
    update_reader(view, vcx, |r, _, cx| r.close_book(cx));
    settle(vcx);
}

#[test]
fn the_page_of_a_book_read_privately_keeps_no_pages_after_a_normal_reading_of_another_book() {
    let mut cx = TestAppContext::single();
    let read = BookId(3);
    let other = BookId(4);
    let mut fake = Fake::new(vec![
        detail(row(3, "The Keeper's Almanac", &["Wren Ashdown"])),
        detail(row(4, "The Lamp Room", &["Wren Ashdown"])),
    ]);
    let chapter = chapter(PROSE, 4, Vec::new());
    fake.reader = Some((reader_book("The Keeper's Almanac", &chapter, 1), chapter));
    let kept = fake.kept_page_starts.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);

    update(&view, vcx, |v, _, cx| v.select_book(read, cx));
    read_and_close(&view, vcx, true);
    update(&view, vcx, |v, _, cx| v.select_book(other, cx));
    read_and_close(&view, vcx, false);
    update(&view, vcx, |v, _, cx| v.select_book(read, cx));
    settle(vcx);

    let kept = kept.lock().unwrap().clone();
    assert!(kept.contains(&other), "the normal reading keeps its pages");
    assert!(!kept.contains(&read), "the private reading keeps none");
}

fn open_book_page(
    cx: &mut TestAppContext,
    fake: Fake,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(3), cx));
    settle(vcx);
    (view, vcx)
}

#[test]
fn the_key_of_a_context_menu_on_a_highlight_goes_to_its_actions_not_to_the_menu_of_the_book() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book_highlights(&mut cx, highlights_fake());
    tab_to_highlight(vcx, "The log book");
    press(vcx, "shift-f10");
    settle(vcx);
    assert!(
        view.read_with(vcx, |v, _| v.desk.menu.is_none()),
        "the menu of the book opened"
    );
    let nodes = tree(vcx);
    assert!(
        !nodes.values().any(|n| n.role() == Role::Menu),
        "a menu opened"
    );
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Copy: “The log book lay open on…”".to_owned()))
    );
}

#[test]
fn open_in_notebook_gives_the_focus_to_the_view_highlights() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book_highlights(&mut cx, highlights_fake());
    assert!(
        press_until(vcx, "tab", 80, |r, n| r == Role::Button
            && n == "Open in Notebook"),
        "Tab reaches Open in Notebook"
    );
    press(vcx, "enter");
    settle(vcx);
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Notebook);
    let now = focused_with_selection(vcx);
    assert!(
        now.as_ref().is_some_and(|(r, n, s)| *r == Role::Tab
            && n.starts_with("Highlights")
            && *s == Some(true)),
        "the focus is on the view Highlights: {now:?}"
    );
}

#[test]
fn return_on_the_tab_highlights_gives_the_focus_to_the_first_highlight() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book_page(&mut cx, highlights_fake());
    assert!(
        press_until(vcx, "tab", 80, |r, n| r == Role::Tab
            && n.starts_with("Overview")),
        "Tab reaches the tab Overview"
    );
    press(vcx, "right");
    let tab = focused(vcx);
    assert!(
        tab.as_ref()
            .is_some_and(|(r, n)| *r == Role::Tab && n.starts_with("Highlights")),
        "→ shows the tab Highlights and keeps the focus on it: {tab:?}"
    );
    press(vcx, "enter");
    settle(vcx);
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.book.book_tab),
        BookTab::Highlights
    );
    let now = focused(vcx);
    assert!(
        now.as_ref()
            .is_some_and(|(r, n)| *r == Role::ListItem && n.starts_with("The log book")),
        "the focus is on the first highlight: {now:?}"
    );
}

#[test]
fn return_on_the_tab_highlights_of_a_book_without_highlights_says_that_it_has_none() {
    let mut cx = TestAppContext::single();
    let fake = highlights_fake();
    for detail in fake.details.lock().unwrap().iter_mut() {
        detail.annotations.clear();
        detail.row.highlights = 0;
        detail.row.notes = 0;
    }
    let (_view, vcx) = open_book_page(&mut cx, fake);
    assert!(
        press_until(vcx, "tab", 80, |r, n| r == Role::Tab
            && n.starts_with("Overview")),
        "Tab reaches the tab Overview"
    );
    press(vcx, "right");
    press(vcx, "enter");
    settle(vcx);
    let now = focused(vcx);
    assert!(
        now.as_ref()
            .is_some_and(|(r, n)| *r == Role::Tab && n.starts_with("Highlights")),
        "the focus stays on the tab: {now:?}"
    );
    let said = live_statuses(vcx);
    assert!(
        said.iter().any(|s| s.starts_with("No highlights yet")),
        "{said:?}"
    );
}

#[test]
fn the_drawn_page_of_a_highlight_is_hidden_and_the_row_says_the_page_in_words() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_book_highlights(&mut cx, highlights_fake());
    let nodes = tree(vcx);
    let drawn: Vec<String> = nodes
        .values()
        .filter(|n| n.role() == Role::Label)
        .map(|n| name(&nodes, n))
        .filter(|n| n == "p. 1" || n == "p. 2")
        .collect();
    assert!(
        drawn.is_empty(),
        "the drawn pages are in the tree: {drawn:?}"
    );
    let gulls = nodes
        .values()
        .find(|n| n.role() == Role::ListItem && name(&nodes, n).starts_with("Gulls"))
        .expect("the highlight Gulls");
    assert_eq!(gulls.description(), Some("Green highlight, page 2"));
}

#[test]
fn the_highlights_tab_of_a_book_has_an_export_button() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_book_highlights(&mut cx, highlights_fake());
    let nodes = tree(vcx);
    assert!(
        nodes
            .values()
            .any(|n| n.role() == Role::Button && name(&nodes, n).starts_with("Export")),
        "the tab Highlights of a book has a button Export"
    );
    let button = nodes
        .values()
        .find(|n| n.role() == Role::Button && name(&nodes, n) == "Open in Notebook")
        .expect("the button Open in Notebook");
    assert_eq!(button.description(), None);
}

#[test]
fn an_arrow_onto_an_empty_highlights_tab_says_only_the_tab() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_page_on(
        &mut cx,
        Fake::new(vec![middlemarch_with_genres()]),
        BookTab::Overview,
    );
    assert!(key_to(vcx, "tab", "Overview", 40), "Tab reaches the tabs");
    press(vcx, "right");
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.shown_book_tab()),
        BookTab::Highlights
    );
    let empty = ryn_text::text!("book-no-highlights");
    let now = said(vcx);
    assert!(!now.iter().any(|s| s == empty), "{now:?}");
    assert!(
        focused(vcx).is_some_and(|(r, n)| r == Role::Tab && n.starts_with("Highlights")),
        "the focus stays on the tab"
    );
    press(vcx, "enter");
    let now = said(vcx);
    assert!(now.iter().any(|s| s == empty), "{now:?}");
}

#[test]
fn the_end_of_the_status_of_an_empty_highlights_tab_draws_no_frame() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_page_on(
        &mut cx,
        Fake::new(vec![middlemarch_with_genres()]),
        BookTab::Overview,
    );
    assert!(key_to(vcx, "tab", "Overview", 40), "Tab reaches the tabs");
    press(vcx, "right");
    press(vcx, "enter");
    settle(vcx);
    let empty = ryn_text::text!("book-no-highlights");
    assert!(said(vcx).iter().any(|s| s == empty), "{:?}", said(vcx));
    let frames = std::rc::Rc::new(std::cell::Cell::new(0));
    let counted = frames.clone();
    let _watch = vcx.update(|_, cx| cx.observe(&view, move |_, _| counted.set(counted.get() + 1)));
    vcx.executor()
        .advance_clock(std::time::Duration::from_secs(10));
    settle(vcx);
    assert_eq!(frames.get(), 0, "the window asked for a frame while idle");
}

#[test]
fn the_first_highlight_of_the_tab_says_open_in_notebook() {
    let mut cx = TestAppContext::single();
    let mut book = middlemarch_with_genres();
    book.row.highlights = 2;
    let mut tea = highlight("tea", "The Lamp Room");
    tea.text = "The log book lay open on the table.".into();
    tea.page = Some(PageNumber::Print("1".into()));
    let mut gulls = highlight("gulls", "The Lamp Room");
    gulls.text = "Gulls settled on the gallery rail.".into();
    gulls.page = Some(PageNumber::Print("2".into()));
    gulls.chapter_progress = 0.5;
    book.annotations = vec![tea, gulls];
    let (_view, vcx) = open_page_on(&mut cx, Fake::new(vec![book]), BookTab::Overview);
    assert!(key_to(vcx, "tab", "Overview", 40), "Tab reaches the tabs");
    press(vcx, "right");
    press(vcx, "enter");
    let row = focused_node(vcx).expect("the focus");
    assert_eq!(row.role(), Role::ListItem);
    assert!(
        row.description()
            .is_some_and(|d| d.contains("Open in Notebook")),
        "{row:?}"
    );
}

#[test]
fn a_double_click_on_delete_deletes_only_that_highlight_and_undo_restores_it() {
    let mut cx = TestAppContext::single();
    let mut first = anchored("rain", 100, 140, HighlightColor::Yellow);
    first.note = Some("Read it again".into());
    let mut list = vec![first];
    list.extend(two_highlights());
    let (view, vcx) = open_tab(&mut cx, list);
    let shown = |vcx: &mut VisualTestContext| {
        view.read_with(vcx, |v, _| {
            let detail = v.state.book.detail.as_ref().expect("the book");
            let of = |a: &Annotation| (a.id.clone(), a.note.clone());
            detail.annotations.iter().map(of).collect::<Vec<_>>()
        })
    };
    let at = bounds(vcx, "delete-annotation 0").center();
    double_click_at(vcx, at);
    let others = [("tea".to_owned(), None), ("gulls".to_owned(), None)];
    assert_eq!(shown(vcx), others);
    update(&view, vcx, |v, _, cx| v.undo_delete(cx));
    settle(vcx);
    let back = ("rain".to_owned(), Some("Read it again".to_owned()));
    assert!(shown(vcx).contains(&back), "{:?}", shown(vcx));
}

#[test]
fn the_undo_of_a_delete_shows_while_add_books_runs() {
    let mut cx = TestAppContext::single();
    let tea = anchored("tea", 5, 19, HighlightColor::Pink);
    let backend = annotated_middlemarch(vec![tea.clone()]);
    *backend.add_answer.lock().unwrap() = Some(Ok(AddReport {
        duplicates: vec![("/books/walden.epub".into(), BookId(1))],
        ..Default::default()
    }));
    let details = backend.details.clone();
    let (view, vcx) = open(&mut cx, backend, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    go_to_highlights(&view, vcx, Screen::Book);
    let toast = |vcx: &mut VisualTestContext| {
        let toast = view.read_with(vcx, |v, _| v.state.toast());
        toast.map(|t| t.text).unwrap_or_default()
    };
    let home = LibraryId("home".into());
    let adding = Some(ryn_text::text!("import-adding-books"));
    update(&view, vcx, |v, _, _| {
        v.state.begin_call(adding);
        v.state.begin_add(&home);
    });
    update(&view, vcx, |v, _, cx| v.delete_annotation(0, cx));
    assert_eq!(toast(vcx), "Highlight deleted.");
    update(&view, vcx, |v, _, cx| {
        v.add_files(home.clone(), vec!["/books/walden.epub".into()], cx)
    });
    click_on(vcx, "undo-delete");
    assert_eq!(details.lock().unwrap()[0].annotations, vec![tea]);
    assert_eq!(toast(vcx), "Adding books…");

    update(&view, vcx, |v, _, cx| {
        v.state.end_add();
        v.state.end_call(adding);
        v.refresh(cx);
    });
    assert!(toast(vcx).starts_with("No books added."), "{}", toast(vcx));
}

fn deleted_on_an_old_page(
    screen: Screen,
    change: fn(&mut BookDetail),
) -> (String, Vec<Annotation>) {
    let mut cx = TestAppContext::single();
    let backend = annotated_middlemarch(vec![anchored("tea", 5, 19, HighlightColor::Pink)]);
    let details = backend.details.clone();
    let (view, vcx) = open(&mut cx, backend, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    go_to_highlights(&view, vcx, screen);
    change(&mut details.lock().unwrap()[0]);
    update(&view, vcx, |v, window, cx| {
        v.delete_annotation_in(0, window, cx)
    });
    assert!(details.lock().unwrap()[0].annotations.is_empty());
    let said = view.read_with(vcx, |v, _| v.state.notices.message.clone());
    click_on(vcx, "undo-delete");
    let stored = details.lock().unwrap()[0].annotations.clone();
    (said.unwrap_or_default(), stored)
}

#[test]
fn the_undo_of_a_delete_brings_back_the_note_of_another_computer() {
    for screen in [Screen::Notebook, Screen::Book] {
        let (said, stored) = deleted_on_an_old_page(screen, |detail| {
            detail.annotations[0].note = Some("Written on the iMac".into());
            detail.annotations[0].color = HighlightColor::Green;
        });
        let mut newer = anchored("tea", 5, 19, HighlightColor::Green);
        newer.note = Some("Written on the iMac".into());
        assert_eq!(stored, vec![newer], "{screen:?}");
        assert_eq!(said, "Highlight and its note deleted.", "{screen:?}");
    }
}

#[test]
fn a_highlight_that_another_computer_deleted_first_keeps_its_undo() {
    for screen in [Screen::Notebook, Screen::Book] {
        let (said, stored) = deleted_on_an_old_page(screen, |detail| detail.annotations.clear());
        assert_eq!(said, "Highlight deleted.", "{screen:?}");
        let shown = anchored("tea", 5, 19, HighlightColor::Pink);
        assert_eq!(stored, vec![shown], "{screen:?}");
    }
}

#[test]
fn a_book_that_does_not_read_loses_no_highlight() {
    let mut cx = TestAppContext::single();
    let backend = annotated_middlemarch(two_highlights());
    let (details, fails) = (backend.details.clone(), backend.book_fails.clone());
    let (view, vcx) = open(&mut cx, backend, Appearance::default(), 1280., 800.);
    go_to_highlights(&view, vcx, Screen::Book);
    *fails.lock().unwrap() = true;
    update(&view, vcx, |v, window, cx| {
        v.delete_annotation_in(0, window, cx)
    });
    assert_eq!(details.lock().unwrap()[0].annotations, two_highlights());
    view.read_with(vcx, |v, _| assert!(v.state.notices.is_error));
}

#[test]
fn an_undo_that_fails_stays_in_the_toast_of_the_window() {
    for screen in [Screen::Notebook, Screen::Book] {
        let mut cx = TestAppContext::single();
        let mut noted = anchored("tea", 5, 19, HighlightColor::Pink);
        noted.note = Some("Ask about the tea".into());
        let backend = annotated_middlemarch(vec![noted.clone()]);
        let (details, fails) = (backend.details.clone(), backend.restore_fails.clone());
        let stored = || details.lock().unwrap()[0].annotations.clone();
        let (view, vcx) = open(&mut cx, backend, Appearance::default(), 1280., 800.);
        vcx.update(|window, _| window.set_a11y_forced(true));
        go_to_highlights(&view, vcx, screen);
        update(&view, vcx, |v, _, cx| v.delete_annotation(0, cx));
        assert!(stored().is_empty(), "{screen:?}: the delete");

        *fails.lock().unwrap() = true;
        for attempt in 1..=2 {
            click_on(vcx, "undo-delete");
            vcx.executor().advance_clock(Duration::from_secs(20));
            settle(vcx);
            view.read_with(vcx, |v, _| {
                let notices = &v.state.notices;
                assert_eq!(
                    (notices.message.as_deref(), notices.is_error),
                    (Some("The other computer is offline."), true),
                    "{screen:?}, attempt {attempt}"
                );
            });
            assert!(
                find_node(vcx, Role::Button, "Undo").is_some(),
                "{screen:?}, attempt {attempt}: the toast keeps Undo"
            );
        }

        *fails.lock().unwrap() = false;
        click_on(vcx, "undo-delete");
        assert_eq!(stored(), vec![noted], "{screen:?}: the same highlight");
        view.read_with(vcx, |v, _| {
            assert_eq!(v.state.notices.message, None, "{screen:?}")
        });
        assert!(find_node(vcx, Role::Button, "Undo").is_none(), "{screen:?}");
    }
}

fn go_to_highlights(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, screen: Screen) {
    if screen == Screen::Notebook {
        update(view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
    } else {
        update(view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
        update(view, vcx, |v, window, cx| {
            v.set_book_tab(BookTab::Highlights, window, cx)
        });
    }
    settle(vcx);
    view.read_with(vcx, |v, _| assert_eq!(v.state.screen, screen));
}

#[test]
fn a_failed_undo_keeps_the_undo_of_a_newer_delete() {
    for screen in [Screen::Notebook, Screen::Book] {
        let mut cx = TestAppContext::single();
        let mut highlights = two_highlights();
        highlights[1].note = Some("Ask about the gulls".into());
        let backend = annotated_middlemarch(highlights);
        let (details, fails) = (backend.details.clone(), backend.restore_fails.clone());
        let (slow_delete, slow_restore) =
            (backend.slow_delete.clone(), backend.slow_restore.clone());
        let stored = || {
            let mut stored = details.lock().unwrap()[0].annotations.clone();
            stored.sort_by(|a, b| a.id.cmp(&b.id));
            stored
        };
        let (view, vcx) = open(&mut cx, backend, Appearance::default(), 1280., 800.);
        vcx.update(|window, _| window.set_a11y_forced(true));
        go_to_highlights(&view, vcx, screen);
        let before = stored();
        for failed_last in [false, true, false] {
            let at = format!("{screen:?}, the failure came last: {failed_last}");
            update(&view, vcx, |v, _, cx| v.delete_annotation(0, cx));
            *fails.lock().unwrap() = true;
            let slow = if failed_last {
                &slow_restore
            } else {
                &slow_delete
            };
            *slow.lock().unwrap() = Some(vcx.executor());
            view.update_in(vcx, |v, _, cx| {
                v.undo_delete(cx);
                v.delete_annotation(0, cx);
            });
            settle(vcx);
            assert!(stored().is_empty(), "{at}");
            let error_shows = view.read_with(vcx, |v, _| v.state.notices.is_error);
            assert_eq!(error_shows, failed_last, "{at}");
            if failed_last {
                vcx.executor().advance_clock(Duration::from_secs(20));
                settle(vcx);
            }

            *fails.lock().unwrap() = false;
            for undo in 1..=2 {
                assert!(
                    find_node(vcx, Role::Button, "Undo").is_some(),
                    "{at}: Undo {undo} of 2 shows"
                );
                click_on(vcx, "undo-delete");
            }
            assert_eq!(stored(), before, "{at}");
            view.read_with(vcx, |v, _| {
                assert_eq!(v.state.notices.message, None, "{at}")
            });
        }
    }
}

#[test]
fn an_undo_that_failed_shows_again_after_the_toast_over_it() {
    let mut cx = TestAppContext::single();
    let backend = annotated_middlemarch(two_highlights());
    let fails = backend.restore_fails.clone();
    let (view, vcx) = open(&mut cx, backend, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    go_to_highlights(&view, vcx, Screen::Notebook);
    let toast = |vcx: &mut VisualTestContext| {
        let undo = find_node(vcx, Role::Button, "Undo").is_some();
        let text = view.read_with(vcx, |v, _| v.state.notices.message.clone());
        (text, undo)
    };
    let failed = (Some("The other computer is offline.".to_owned()), true);

    *fails.lock().unwrap() = true;
    update(&view, vcx, |v, _, cx| v.delete_annotation(0, cx));
    // No click: the pointer or the focus on the toast would keep the next toast too.
    update(&view, vcx, |v, _, cx| v.undo_delete(cx));
    assert_eq!(toast(vcx), failed);
    update(&view, vcx, |v, _, cx| v.delete_annotation(0, cx));
    assert_eq!(toast(vcx), (Some("Highlight deleted.".to_owned()), true));
    vcx.executor().advance_clock(Duration::from_secs(6));
    settle(vcx);
    assert_eq!(toast(vcx), failed, "after the time of the newer toast");

    click_on(vcx, "toast-dismiss");
    assert_eq!(toast(vcx), (None, false), "the user gave up the Undo");
}

#[test]
fn the_undo_of_a_delete_ends_after_its_time_under_a_reader() {
    for screen in [Screen::Notebook, Screen::Book] {
        let mut cx = TestAppContext::single();
        let mut backend = annotated_middlemarch(two_highlights());
        let chapter = chapter(PROSE, 40, Vec::new());
        backend.reader = Some((reader_book("Middlemarch", &chapter, 1), chapter));
        let (view, vcx) = open(&mut cx, backend, Appearance::default(), 1280., 800.);
        update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
        go_to_highlights(&view, vcx, screen);
        update(&view, vcx, |v, _, cx| v.delete_annotation(0, cx));
        let toast = |vcx: &mut VisualTestContext| {
            view.read_with(vcx, |v, _| v.state.notices.message.clone())
        };
        assert_eq!(toast(vcx).as_deref(), Some("Highlight deleted."));
        update(&view, vcx, |v, window, cx| v.open_reader(window, cx));
        assert!(view.read_with(vcx, |v, _| v.reader.is_some()), "{screen:?}");
        vcx.executor().advance_clock(Duration::from_secs(6));
        settle(vcx);
        update_reader(&view, vcx, |r, _, cx| r.close_book(cx));
        assert_eq!(toast(vcx), None, "{screen:?}");
        assert!(view.read_with(vcx, |v, _| v.state.book.pending_undos.is_empty()));
    }
}
