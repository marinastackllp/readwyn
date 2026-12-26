use crate::common;

use std::collections::HashMap;

use common::*;
use gpui::accesskit::{Node, NodeId, Role, Toggled};
use gpui::{
    Bounds, Entity, Modifiers, MouseButton, Pixels, ScrollDelta, ScrollWheelEvent, TestAppContext,
    TouchPhase, VisualTestContext, point, px,
};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::window::Menu;
use ryn_view::state::{BookTab, NotebookView, Screen};

const LONG_TITLE: &str =
    "The Remains of the Day and Other Stories of Service, Memory, and Regret (Annotated)";

fn fake_with_highlights() -> Fake {
    let mut row = row(1, LONG_TITLE, &["Kazuo Ishiguro"]);
    row.highlights = 2;
    let mut detail = detail(row);
    detail.annotations = vec![
        highlight("a", &"A chapter title that goes on and on, ".repeat(4)),
        highlight("b", "Short"),
    ]
    .into_iter()
    .map(|mut a| {
        a.page = Some(PageNumber::Print("3".into()));
        a
    })
    .collect();
    Fake::new(vec![detail])
}

#[test]
fn a_long_book_title_stays_in_the_book_list_and_the_header_in_the_column() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        fake_with_highlights(),
        Appearance::default(),
        960.,
        640.,
    );
    update(&view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
    let books = bounds(vcx, "notebook-books");
    let item = bounds(vcx, "notebook-book 1");
    assert!(item.right() <= books.right(), "{item:?} in {books:?}");
    let column = bounds(vcx, "notebook-column");
    let head = bounds(vcx, "notebook-head");
    let chips = bounds(vcx, "highlight-chips");
    assert!(head.right() <= column.right(), "{head:?} in {column:?}");
    assert!(chips.right() <= column.right(), "{chips:?} in {column:?}");
    let label = bounds(vcx, "chapter-label 0");
    assert!(label.right() <= column.right(), "{label:?} in {column:?}");
}

#[test]
fn a_long_book_list_builds_only_the_rows_in_view() {
    let mut cx = TestAppContext::single();
    let details: Vec<BookDetail> = (1..=600u64)
        .map(|id| {
            let mut row = row(id, &format!("Noted book {id}"), &["An Author"]);
            row.highlights = 2;
            row.notes = 1;
            let mut detail = detail(row);
            detail.annotations = vec![highlight("a", "One")];
            detail
        })
        .collect();
    let (view, vcx) = open(
        &mut cx,
        Fake::new(details),
        Appearance::default(),
        960.,
        640.,
    );
    update(&view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
    update(&view, vcx, |v, _, _| {
        assert_eq!(v.state.notebook.books.len(), 600);
    });
    let books = bounds(vcx, "notebook-books");
    let first = bounds(vcx, "notebook-book 1");
    let second = bounds(vcx, "notebook-book 2");
    assert!(
        first.left() >= books.left()
            && first.right() <= books.right()
            && first.top() >= books.top()
            && first.bottom() <= books.bottom(),
        "{first:?} in {books:?}"
    );
    assert!(
        (f(first.size.width) - (f(books.size.width) - 25.)).abs() < 0.5,
        "{first:?} in {books:?}"
    );
    assert!((f(first.left()) - (f(books.left()) + 12.)).abs() < 0.5);
    assert!((f(first.top()) - (f(books.top()) + 12.)).abs() < 0.5);
    assert!((f(first.size.height) - 61.).abs() < 0.5, "{first:?}");
    assert!(
        (f(second.top()) - f(first.top()) - 63.).abs() < 0.5,
        "{first:?} then {second:?}"
    );
    assert!(
        vcx.debug_bounds("notebook-book 600").is_none(),
        "the list built the row of the 600th book"
    );

    let top = f(books.top());
    scroll_books(vcx, books, 69.);
    let first = bounds(vcx, "notebook-book 1");
    assert!(
        (f(first.top()) - (top + 12. - 69.)).abs() < 0.5,
        "{first:?}"
    );

    scroll_books(vcx, books, 63. * 600.);
    let last = bounds(vcx, "notebook-book 600");
    assert!(
        (f(last.bottom()) - (f(books.bottom()) - 12.)).abs() < 0.5,
        "{last:?} in {books:?}"
    );
}

fn scroll_books(vcx: &mut VisualTestContext, books: Bounds<Pixels>, distance: f32) {
    vcx.simulate_event(ScrollWheelEvent {
        position: books.center(),
        delta: ScrollDelta::Pixels(point(px(0.), px(-distance))),
        modifiers: Modifiers::none(),
        touch_phase: TouchPhase::Moved,
    });
    settle(vcx);
}

#[test]
fn the_context_card_and_the_note_editor_stay_in_the_column() {
    let mut cx = TestAppContext::single();
    let fake = fake_with_highlights();
    for detail in fake.details.lock().unwrap().iter_mut() {
        detail.annotations[0].context = Some(AnnotationContext {
            before: "Some discouragement, some faintness of heart. ".repeat(6),
            after: " However, Dorothea was crying.".repeat(6),
            notes: vec![Footnote {
                label: "1".into(),
                text: "“wadded”: padded, as clothes are with cotton wool. ".repeat(4),
                place: None,
            }],
        });
    }
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 960., 640.);
    update(&view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
    update(&view, vcx, |v, w, cx| {
        v.toggle_context(0, cx);
        v.edit_annotation(1, w, cx);
    });
    let column = bounds(vcx, "notebook-column");
    let card = bounds(vcx, "highlight-context");
    let editor = bounds(vcx, "note-editor 1");
    assert!(card.right() <= column.right(), "{card:?} in {column:?}");
    assert!(editor.right() <= column.right(), "{editor:?} in {column:?}");
}

#[test]
fn a_long_chapter_title_wraps_in_the_column_of_the_book_screen() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        fake_with_highlights(),
        Appearance::default(),
        1280.,
        800.,
    );
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, w, cx| {
        v.set_book_tab(BookTab::Highlights, w, cx)
    });
    let main = bounds(vcx, "book-main");
    let label = bounds(vcx, "chapter-label 0");
    assert!(label.right() <= main.right(), "{label:?} in {main:?}");
    assert!(f(label.size.height) > 20., "{label:?}");
}

fn words_fake(headword: &str, term: &str) -> Fake {
    let mut fake = fake_with_highlights();
    let book = WordBook {
        library: LibraryId("home".into()),
        book: BookId(1),
    };
    fake.words = MyWords {
        groups: vec![WordGroup {
            headword: headword.into(),
            entry: Some(Entry {
                headword: headword.into(),
                pronunciation: Some("teɪk ˈsʌmθɪŋ wɪð ə pɪntʃ əv sɔːlt".into()),
                source: "macOS Dictionary".into(),
                ..Entry::default()
            }),
            terms: vec![SavedWord {
                term: term.into(),
                book: Some(book.clone()),
                book_title: Some(LONG_TITLE.into()),
                saved_at: Timestamp::parse_rfc3339("2026-10-09T10:00:00Z").unwrap(),
            }],
        }],
        books: vec![WordBookInfo {
            book,
            title: LONG_TITLE.repeat(2),
            thumb_path: None,
            words: 1,
        }],
        total: 1,
    };
    fake
}

#[test]
fn a_long_headword_and_term_stay_in_the_words_column_with_the_date_visible() {
    let mut cx = TestAppContext::single();
    let phrase = "take something with a pinch of salt and then some more salt on the side";
    let (view, vcx) = open(
        &mut cx,
        words_fake(phrase, phrase),
        Appearance::default(),
        960.,
        640.,
    );
    update(&view, vcx, |v, _, cx| {
        v.go(Screen::Notebook, cx);
        v.set_notebook_view(NotebookView::Words, cx);
    });
    let column = bounds(vcx, "notebook-column");
    let head = bounds(vcx, "word-head 0");
    let headword = bounds(vcx, "word-headword 0");
    let date = vcx
        .debug_bounds(Box::leak(format!("word-date {phrase}").into_boxed_str()))
        .expect("the date is drawn");
    let count = bounds(vcx, "words-count");
    assert!(head.right() <= column.right(), "{head:?} in {column:?}");
    assert!(
        f(headword.right()) <= f(head.right()) - 20.,
        "{headword:?} in {head:?}"
    );
    assert!(date.right() <= column.right(), "{date:?} in {column:?}");
    assert!(count.right() <= column.right(), "{count:?} in {column:?}");
}

#[test]
fn after_a_delete_the_note_editor_keeps_the_width_of_the_column() {
    let mut cx = TestAppContext::single();
    let fake = fake_with_highlights();
    for detail in fake.details.lock().unwrap().iter_mut() {
        for id in ["c", "d"] {
            let mut lost = highlight(id, "");
            lost.chapter_title = None;
            lost.chapter_index = None;
            detail.annotations.push(lost);
        }
    }
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
    update(&view, vcx, |v, _, cx| v.delete_annotation(2, cx));
    update(&view, vcx, |v, _, _| {
        assert!(v.state.notices.message.is_some(), "the Undo toast shows");
    });
    update(&view, vcx, |v, w, cx| {
        v.edit_annotation(0, w, cx);
        let editor = v.annotation_editor(0).unwrap();
        editor.update(cx, |input, cx| {
            input.set_text("The joke lands harder on the second read.", cx)
        });
        v.hover_highlight(Some(1), cx);
    });
    let column = bounds(vcx, "notebook-column");
    let item = bounds(vcx, "highlight 0");
    let editor = bounds(vcx, "note-editor 0");
    for quote in ["quote 0", "quote 1", "quote 3"] {
        let quote = bounds(vcx, quote);
        assert!(quote.right() <= column.right(), "{quote:?} in {column:?}");
        assert!(f(quote.size.width) > 300., "{quote:?} in {column:?}");
    }
    assert!(
        f(item.size.width) > f(column.size.width) - 80.,
        "{item:?} in {column:?}"
    );
    assert!(
        f(editor.size.width) > f(column.size.width) - 80.,
        "{editor:?} in {column:?}"
    );
}

#[test]
fn the_toast_of_a_delete_keeps_its_undo_after_the_reload_and_another_editor() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        fake_with_highlights(),
        Appearance::default(),
        1280.,
        800.,
    );
    update(&view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
    update(&view, vcx, |v, _, cx| v.delete_annotation(1, cx));
    update(&view, vcx, |v, _, _| {
        assert!(v.state.notices.message.is_some(), "the toast shows");
        assert!(
            v.state.undo_offered(v.desk.message_seq),
            "the toast offers Undo after the reload"
        );
    });
    update(&view, vcx, |v, w, cx| v.edit_annotation(0, w, cx));
    update(&view, vcx, |v, _, _| {
        assert!(
            v.state.undo_offered(v.desk.message_seq),
            "the toast offers Undo with the editor of another note open"
        );
    });
}

#[test]
fn building_the_highlights_again_keeps_the_open_note_editor_the_context_and_the_hover() {
    let mut cx = TestAppContext::single();
    let fake = fake_with_highlights();
    for detail in fake.details.lock().unwrap().iter_mut() {
        detail.annotations[0].context = Some(AnnotationContext {
            before: "Some discouragement, some faintness of heart. ".into(),
            after: " However, Dorothea was crying.".into(),
            notes: Vec::new(),
        });
    }
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, w, cx| {
        v.set_book_tab(BookTab::Highlights, w, cx)
    });
    update(&view, vcx, |v, w, cx| {
        v.toggle_context(0, cx);
        v.edit_annotation(1, w, cx);
        let editor = v.annotation_editor(1).expect("the note editor opens");
        editor.update(cx, |input, cx| input.set_text("Not saved yet.", cx));
        v.hover_highlight(Some(1), cx);
    });
    update(&view, vcx, |v, w, cx| {
        v.set_book_tab(BookTab::Highlights, w, cx)
    });
    update(&view, vcx, |v, _, cx| {
        let editor = v.annotation_editor(1).expect("the note editor stays open");
        assert_eq!(editor.read(cx).text(), "Not saved yet.");
        assert_eq!(v.desk.hovered_highlight, Some(1));
    });
    bounds(vcx, "highlight-context");
}

#[test]
fn an_empty_my_words_has_no_books_column() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        fake_with_highlights(),
        Appearance::default(),
        960.,
        640.,
    );
    update(&view, vcx, |v, _, cx| {
        v.go(Screen::Notebook, cx);
        v.set_notebook_view(NotebookView::Words, cx);
    });
    let page = bounds(vcx, "notebook-page");
    let empty = view.read_with(vcx, |v, _| {
        v.state
            .notebook
            .words
            .as_ref()
            .is_some_and(|words| words.total == 0)
    });
    assert!(empty, "set-up: My Words has no word");
    update(&view, vcx, |v, _, cx| {
        v.set_notebook_view(NotebookView::Highlights, cx)
    });
    let books = bounds(vcx, "notebook-books");
    assert!(
        page.left() <= books.left(),
        "an empty My Words has no books column: its page starts where the books column \
         starts: {page:?}, {books:?}"
    );
}

#[test]
fn an_empty_my_words_points_to_the_sync_page() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_devices(&mut cx, Devices::new(vec![kobo_with_id()]));
    update(&view, vcx, |v, window, cx| {
        v.open_place(Screen::Notebook, window, cx);
        v.set_notebook_view(NotebookView::Words, cx);
    });
    let nodes = tree(vcx);
    let help = nodes
        .values()
        .map(|n| name(&nodes, n))
        .find(|said| said.contains("Words saved on a Kobo or a Kindle come in with a sync"));
    assert!(help.is_some(), "the text names the sync");
    assert!(
        focused(vcx).is_none_or(|(_, said)| said != "Go to Sync"),
        "the focus stays"
    );
    let go = find_node(vcx, Role::Button, "Go to Sync");
    assert!(go.is_some(), "{:?}", names_of_role(vcx, Role::Button));
    assert!(press_to(vcx, "tab", 12, Role::Button, "Go to Sync"));
    press(vcx, "enter");
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Sync);
}

pub fn two_saved_words() -> Fake {
    let mut fake = Fake::new(vec![
        detail(row(1, "Great Expectations", &["Charles Dickens"])),
        detail(row(2, "Walden", &["Henry David Thoreau"])),
    ]);
    let book = |id: u64| WordBook {
        library: LibraryId("home".into()),
        book: BookId(id),
    };
    let group = |headword: &str, id: u64, title: &str| WordGroup {
        headword: headword.into(),
        entry: None,
        terms: vec![SavedWord {
            term: headword.into(),
            book: Some(book(id)),
            book_title: Some(title.into()),
            saved_at: Timestamp(0),
        }],
    };
    let info = |id: u64, title: &str| WordBookInfo {
        book: book(id),
        title: title.into(),
        thumb_path: None,
        words: 1,
    };
    fake.words = MyWords {
        groups: vec![
            group("forlorn", 1, "Great Expectations"),
            group("melancholy", 2, "Walden"),
        ],
        books: vec![info(1, "Great Expectations"), info(2, "Walden")],
        total: 2,
    };
    fake
}

#[test]
fn a_drag_over_a_note_selects_its_words_and_a_click_opens_its_editor() {
    let mut cx = TestAppContext::single();
    let mut noted = highlight("a", "One");
    noted.note = Some("Ask the book club about this sentence".into());
    let (view, vcx) = open(
        &mut cx,
        annotated_middlemarch(vec![noted]),
        Appearance::default(),
        1280.,
        800.,
    );
    update(&view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
    let (button, none) = (MouseButton::Left, Modifiers::none());
    let row = bounds(vcx, "highlight 0").center();
    vcx.simulate_mouse_move(row, None, none);
    settle(vcx);
    let text = view.read_with(vcx, |v, cx| {
        let note = v.note_input(0).expect("the note");
        note.read(cx).text_bounds().expect("the note is drawn")
    });
    let from = text.origin + point(px(1.), px(8.));
    let to = from + point(px(60.), px(0.));
    vcx.simulate_mouse_down(from, button, none);
    vcx.simulate_mouse_move(to, button, none);
    vcx.simulate_mouse_up(to, button, none);
    settle(vcx);
    let selected = view.read_with(vcx, |v, cx| {
        assert!(
            v.annotation_editor(0).is_none(),
            "the drag opened the editor"
        );
        v.note_input(0).expect("the note").read(cx).selected_text()
    });
    assert!(
        selected.as_deref().is_some_and(|s| s.starts_with("Ask")),
        "{selected:?}"
    );

    vcx.simulate_click(to, none);
    settle(vcx);
    view.read_with(vcx, |v, _| {
        assert!(v.annotation_editor(0).is_some(), "a click opens the editor")
    });
}

fn open_notebook(
    cx: &mut TestAppContext,
    words: bool,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open(cx, two_saved_words(), Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| {
        v.go(Screen::Notebook, cx);
        if words {
            v.set_notebook_view(NotebookView::Words, cx);
        }
    });
    settle(vcx);
    (view, vcx)
}

fn open_highlights(
    cx: &mut TestAppContext,
    fake: Fake,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
    settle(vcx);
    (view, vcx)
}

fn open_tea_editor(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    tab_to_highlight(vcx, "The log book");
    assert!(
        press_until(vcx, "tab", 3, |r, n| r == Role::Button
            && n.starts_with("Edit note")),
        "Tab reaches Edit note"
    );
    press(vcx, "enter");
    assert!(
        view.read_with(vcx, |v, _| v.annotation_editor(0).is_some()),
        "Return on Edit note opens the editor"
    );
}

#[test]
fn the_views_of_the_notebook_are_one_tab_stop_that_the_arrows_move() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_notebook(&mut cx, false);
    assert!(
        press_until(vcx, "tab", 60, |r, n| r == Role::Tab
            && n.starts_with("Highlights")),
        "Tab reaches the view Highlights"
    );
    let highlights = focused_with_selection(vcx);
    assert!(
        highlights
            .as_ref()
            .is_some_and(|(_, _, s)| *s == Some(true)),
        "the tab with the focus is selected: {highlights:?}"
    );
    press(vcx, "right");
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.notebook.view),
        NotebookView::Words,
        "→ shows My Words"
    );
    let words = focused_with_selection(vcx);
    assert!(
        words.as_ref().is_some_and(|(r, n, s)| *r == Role::Tab
            && n.starts_with("My Words")
            && *s == Some(true)),
        "the focus goes with the view: {words:?}"
    );
    press(vcx, "tab");
    let after = focused(vcx);
    assert!(
        after.as_ref().is_some_and(|(r, _)| *r != Role::Tab),
        "Tab leaves the views: {after:?}"
    );
    press(vcx, "shift-tab");
    let back = focused(vcx);
    assert!(
        back.as_ref()
            .is_some_and(|(r, n)| *r == Role::Tab && n.starts_with("My Words")),
        "Shift-Tab comes back to the view that shows, not to Highlights: {back:?}"
    );
    press(vcx, "left");
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.notebook.view),
        NotebookView::Highlights,
        "← shows Highlights again"
    );
}

#[test]
fn a_word_says_its_headword_and_its_remove_says_which_word() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_notebook(&mut cx, true);
    assert!(
        press_until(vcx, "tab", 60, |_, n| n.starts_with("forlorn")),
        "Tab reaches the word forlorn"
    );
    assert_eq!(focused(vcx), Some((Role::ListItem, "forlorn".to_owned())));
    press(vcx, "tab");
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Remove forlorn".to_owned()))
    );
    press(vcx, "tab");
    assert_eq!(
        focused(vcx),
        Some((Role::ListItem, "melancholy".to_owned()))
    );
}

#[test]
fn shift_tab_from_a_word_reaches_the_remove_of_the_word_before() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_notebook(&mut cx, true);
    assert!(
        press_until(vcx, "tab", 60, |_, n| n.starts_with("melancholy")),
        "Tab reaches the word melancholy"
    );
    press(vcx, "shift-tab");
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Remove forlorn".to_owned()))
    );
}

#[test]
fn after_remove_the_focus_goes_to_a_word_and_a_live_status_says_which_word_went() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_notebook(&mut cx, true);
    assert!(
        press_until(vcx, "tab", 60, |r, n| r == Role::Button
            && n.starts_with("Remove")),
        "Tab reaches the first Remove"
    );
    press(vcx, "enter");
    settle(vcx);
    assert_eq!(
        focused(vcx),
        Some((Role::ListItem, "melancholy".to_owned())),
        "the focus is on the word in the place of the removed one"
    );
    let said = live_statuses(vcx);
    assert!(
        said.iter()
            .any(|s| s.contains("forlorn") && s.contains("My Words")),
        "{said:?}"
    );
}

#[test]
fn a_guest_sees_the_words_and_no_remove() {
    let removes = |level: Level| {
        let mut cx = TestAppContext::single();
        let mut fake = two_saved_words();
        fake.connection = Connection {
            target: ryn_api::server::Target::AnotherMac {
                address: "192.168.1.20:7313".into(),
            },
            level: Some(level),
            ..Connection::this_mac("Sid’s iMac")
        };
        let removed = fake.removed_words.clone();
        let (view, vcx) = open_with(&mut cx, fake);
        update(&view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
        settle(vcx);
        let tabs = with_role(&tree(vcx), Role::Tab).len();
        assert_eq!(tabs, if level.can_save() { 2 } else { 1 });
        if level.can_save() {
            update(&view, vcx, |v, _, cx| {
                v.set_notebook_view(NotebookView::Words, cx)
            });
            settle(vcx);
        }
        assert!(key_to(vcx, "tab", "forlorn", 60), "Tab reaches forlorn");
        let said = focused_node(vcx).and_then(|n| n.description().map(str::to_owned));
        let nodes = tree(vcx);
        let buttons = nodes
            .values()
            .filter(|n| n.role() == Role::Button && name(&nodes, n).starts_with("Remove"))
            .count();
        update(&view, vcx, |v, _, cx| v.remove_word_group(0, cx));
        settle(vcx);
        let removed = removed.lock().unwrap().len();
        (buttons, said, removed)
    };
    assert_eq!(removes(Level::Guest), (0, None, 0));
    let said = Some("Tab goes to Remove.".to_owned());
    assert_eq!(removes(Level::Reading), (2, said, 1));
}

#[test]
fn the_tab_my_words_counts_the_words_that_show() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_notebook(&mut cx, true);
    let nodes = tree(vcx);
    let tab = nodes
        .values()
        .filter(|n| n.role() == Role::Tab)
        .map(|n| name(&nodes, n))
        .find(|n| n.starts_with("My Words"));
    assert_eq!(tab.as_deref(), Some("My Words 2"));
}

#[test]
fn a_highlight_says_its_colour_its_page_its_note_and_its_place_in_the_list() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_highlights(&mut cx, highlights_fake());
    tab_to_highlight(vcx, "The log book");
    let node = focused_node(vcx).expect("a focused node");
    assert_eq!(
        node.description(),
        Some(
            "Yellow highlight, page 1. Note: Ask about the tea. Up and Down arrows go from \
             highlight to highlight, and Return goes to its actions."
        )
    );
    assert_eq!(
        (node.position_in_set(), node.size_of_set()),
        (Some(0), Some(2))
    );
    tab_to_highlight(vcx, "Gulls");
    let node = focused_node(vcx).expect("a focused node");
    assert_eq!(node.description(), Some("Green highlight, page 2"));
    assert_eq!(
        (node.position_in_set(), node.size_of_set()),
        (Some(1), Some(2))
    );
}

#[test]
fn the_actions_of_a_highlight_say_which_highlight_and_the_delete_says_its_note() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_highlights(&mut cx, highlights_fake());
    tab_to_highlight(vcx, "The log book");
    press(vcx, "tab");
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Copy: “The log book lay open on…”".to_owned()))
    );
    press(vcx, "tab");
    assert_eq!(
        focused(vcx),
        Some((
            Role::Button,
            "Edit note: “The log book lay open on…”".to_owned()
        ))
    );
    assert!(
        press_until(vcx, "tab", 4, |r, n| r == Role::Button
            && n.starts_with("Delete")),
        "Tab reaches the delete"
    );
    assert_eq!(
        focused(vcx),
        Some((
            Role::Button,
            "Delete highlight and its note: “The log book lay open on…”".to_owned()
        ))
    );
}

fn press_deletes(row: &str, pick: &dyn Fn(&str) -> bool) -> Option<bool> {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_highlights(&mut cx, highlights_fake());
    let nodes = tree(vcx);
    let row = nodes
        .iter()
        .find(|(_, n)| n.role() == Role::ListItem && name(&nodes, n).starts_with(row))
        .map(|(id, _)| *id)
        .expect("the row");
    let id = std::iter::once(row)
        .chain(inside(&nodes, row))
        .find(|id| pick(&name(&nodes, &nodes[id])))?;
    a11y_press(vcx, id);
    let said = view.read_with(vcx, |v, _| v.state.notices.message.clone());
    Some(said.is_some_and(|m| m.contains("deleted")))
}

#[test]
fn a_press_of_delete_on_a_row_at_rest_deletes_the_highlight_and_other_presses_do_not() {
    for row in ["Gulls", "The log book"] {
        assert_eq!(
            press_deletes(row, &|n| n.starts_with("Delete highlight")),
            Some(true),
            "the press of Delete highlight of {row:?} deletes it"
        );
    }
    for (row, part) in [
        (
            "Gulls",
            "Gulls settled on the gallery rail and watched the water.",
        ),
        (
            "The log book",
            "The log book lay open on the table beside a cold cup of tea.",
        ),
        ("The log book", "Ask about the tea"),
    ] {
        assert_eq!(
            press_deletes(row, &|n| n == part),
            Some(false),
            "a press of {part:?} deletes nothing"
        );
    }
}

#[test]
fn shift_tab_from_after_the_list_reaches_the_actions_of_the_last_highlight() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_highlights(&mut cx, highlights_fake());
    tab_to_highlight(vcx, "Gulls");
    assert!(
        press_until(vcx, "tab", 8, |_, n| !n.contains("Gulls settled on")),
        "Tab leaves the actions of the last highlight"
    );
    press(vcx, "shift-tab");
    assert_eq!(
        focused(vcx),
        Some((
            Role::Button,
            "Delete highlight: “Gulls settled on the gallery rail…”".to_owned()
        ))
    );
}

#[test]
fn escape_closes_the_note_editor_and_the_focus_goes_back_to_the_highlight() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_highlights(&mut cx, highlights_fake());
    open_tea_editor(&view, vcx);
    press(vcx, "escape");
    assert!(
        view.read_with(vcx, |v, _| v.annotation_editor(0).is_none()),
        "Escape closes the editor"
    );
    let now = focused(vcx);
    assert!(
        now.as_ref()
            .is_some_and(|(r, n)| *r == Role::ListItem && n.starts_with("The log book")),
        "the focus is on the highlight: {now:?}"
    );
}

#[test]
fn cancel_gives_the_focus_back_to_the_highlight() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_highlights(&mut cx, highlights_fake());
    open_tea_editor(&view, vcx);
    assert!(
        press_until(vcx, "tab", 3, |r, n| r == Role::Button && n == "Cancel"),
        "Tab reaches Cancel"
    );
    press(vcx, "enter");
    assert!(view.read_with(vcx, |v, _| v.annotation_editor(0).is_none()));
    let now = focused(vcx);
    assert!(
        now.as_ref()
            .is_some_and(|(r, n)| *r == Role::ListItem && n.starts_with("The log book")),
        "the focus is on the highlight: {now:?}"
    );
}

#[test]
fn save_note_gives_the_focus_back_to_the_highlight_and_says_that_the_note_is_saved() {
    let mut cx = TestAppContext::single();
    let mut fake = highlights_fake();
    fake.stored_highlights = true;
    let (view, vcx) = open_highlights(&mut cx, fake);
    open_tea_editor(&view, vcx);
    update(&view, vcx, |v, _, cx| {
        let editor = v.annotation_editor(0).expect("the editor");
        editor.update(cx, |input, cx| {
            input.set_text("Ask the keeper about the tea", cx)
        });
    });
    press(vcx, "enter");
    settle(vcx);
    assert!(view.read_with(vcx, |v, _| v.annotation_editor(0).is_none()));
    let node = focused_node(vcx).expect("a focused node");
    assert_eq!(node.role(), Role::ListItem);
    assert!(
        node.description().is_some_and(
            |d| d.starts_with("Yellow highlight, page 1. Note: Ask the keeper about the tea.")
        ),
        "the highlight says its new note: {:?}",
        node.description()
    );
    let said = live_statuses(vcx);
    assert!(said.iter().any(|s| s == "Note saved."), "{said:?}");
}

#[test]
fn after_a_delete_the_focus_goes_to_the_next_highlight_and_the_toast_says_the_note() {
    let mut cx = TestAppContext::single();
    let fake = highlights_fake();
    let (view, vcx) = open_highlights(&mut cx, fake);
    tab_to_highlight(vcx, "The log book");
    assert!(
        press_until(vcx, "tab", 6, |r, n| r == Role::Button
            && n.starts_with("Delete")),
        "Tab reaches the delete"
    );
    press(vcx, "enter");
    settle(vcx);
    let now = focused(vcx);
    assert!(
        now.as_ref()
            .is_some_and(|(r, n)| *r == Role::ListItem && n.starts_with("Gulls")),
        "the focus is on the next highlight: {now:?}"
    );
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.notices.message.clone()),
        Some("Highlight and its note deleted.".to_owned())
    );
}

#[test]
fn the_arrow_keys_move_between_the_highlights() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_highlights(&mut cx, highlights_fake());
    tab_to_highlight(vcx, "The log book");
    press(vcx, "down");
    let now = focused(vcx);
    assert!(
        now.as_ref()
            .is_some_and(|(r, n)| *r == Role::ListItem && n.starts_with("Gulls")),
        "↓ goes to the next highlight: {now:?}"
    );
    press(vcx, "down");
    let now = focused(vcx);
    assert!(
        now.as_ref()
            .is_some_and(|(r, n)| *r == Role::ListItem && n.starts_with("Gulls")),
        "↓ on the last highlight stays: {now:?}"
    );
    press(vcx, "up");
    let now = focused(vcx);
    assert!(
        now.as_ref()
            .is_some_and(|(r, n)| *r == Role::ListItem && n.starts_with("The log book")),
        "↑ goes to the highlight before: {now:?}"
    );
}

#[test]
fn return_on_a_highlight_gives_the_focus_to_its_first_action() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_highlights(&mut cx, highlights_fake());
    tab_to_highlight(vcx, "Gulls");
    press(vcx, "enter");
    assert_eq!(
        focused(vcx),
        Some((
            Role::Button,
            "Copy: “Gulls settled on the gallery rail…”".to_owned()
        ))
    );
}

fn open_words(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_with(cx, two_saved_words());
    update(&view, vcx, |v, _, cx| {
        v.go(Screen::Notebook, cx);
        v.set_notebook_view(NotebookView::Words, cx);
    });
    settle(vcx);
    (view, vcx)
}

#[test]
fn a_word_that_a_command_removes_leaves_the_open_list() {
    let mut cx = TestAppContext::single();
    let fake = two_saved_words();
    let removed = fake.removed_words.clone();
    let term = fake.words.groups[0].terms[0].term.clone();
    let (view, vcx) = open_with(&mut cx, fake);
    update(&view, vcx, |v, _, cx| {
        v.go(Screen::Notebook, cx);
        v.set_notebook_view(NotebookView::Words, cx);
    });
    let listed = |vcx: &mut VisualTestContext| {
        view.read_with(vcx, |v, _| {
            let words = v.state.notebook.words.as_ref().expect("the words show");
            words
                .groups
                .iter()
                .any(|g| g.terms.iter().any(|t| t.term == term))
        })
    };
    assert!(listed(vcx));
    removed.lock().unwrap().push(term.clone());
    update(&view, vcx, |v, _, cx| v.reload_libraries(cx));
    assert!(!listed(vcx));
}

#[test]
fn the_words_are_a_list_and_each_says_its_place() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_words(&mut cx);
    assert!(
        key_to(vcx, "tab", "melancholy", 60),
        "Tab reaches melancholy"
    );
    let node = focused_node(vcx).expect("the focus");
    assert_eq!(node.role(), Role::ListItem);
    assert_eq!(
        (node.position_in_set(), node.size_of_set()),
        (Some(1), Some(2))
    );
    let nodes = tree(vcx);
    let parents: HashMap<NodeId, NodeId> = nodes
        .iter()
        .flat_map(|(id, n)| n.children().iter().map(move |c| (*c, *id)))
        .collect();
    let focus = vcx
        .update(|window, _| window.a11y_focus())
        .expect("the focus");
    let parent = parents.get(&focus).and_then(|p| nodes.get(p));
    assert_eq!(parent.map(Node::role), Some(Role::List));
    assert_eq!(parent.map(|p| p.children().len()), Some(2));
}

#[test]
fn the_arrow_keys_move_between_the_words() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_words(&mut cx);
    assert!(key_to(vcx, "tab", "forlorn", 60), "Tab reaches forlorn");
    press(vcx, "down");
    assert_eq!(
        focused(vcx),
        Some((Role::ListItem, "melancholy".to_owned()))
    );
    press(vcx, "down");
    assert_eq!(
        focused(vcx),
        Some((Role::ListItem, "melancholy".to_owned())),
        "the last word stays"
    );
    press(vcx, "up");
    assert_eq!(focused(vcx), Some((Role::ListItem, "forlorn".to_owned())));
}

#[test]
fn the_book_rows_of_the_notebook_say_which_one_is_chosen() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_words(&mut cx);
    let nodes = tree(vcx);
    let state = |start: &str| {
        nodes
            .values()
            .find(|n| n.role() == Role::Button && name(&nodes, n).starts_with(start))
            .and_then(Node::toggled)
    };
    assert_eq!(state("All books"), Some(Toggled::True));
    assert_eq!(state("Walden"), Some(Toggled::False));
}

#[test]
fn the_export_menu_of_the_notebook_has_a_name() {
    let mut cx = TestAppContext::single();
    let mut book = detail(row(3, "The Keeper's Almanac", &["Wren Ashdown"]));
    book.row.highlights = 1;
    let mut tea = highlight("tea", "The Lamp Room");
    tea.page = Some(PageNumber::Print("1".into()));
    book.annotations = vec![tea];
    let (view, vcx) = open_with(&mut cx, Fake::new(vec![book]));
    update(&view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
    update(&view, vcx, |v, _, cx| v.select_notebook_book(BookId(3), cx));
    update(&view, vcx, |v, _, cx| {
        v.toggle_menu(Menu::NotebookExport, cx)
    });
    let nodes = tree(vcx);
    let menus: Vec<Option<&str>> = nodes
        .values()
        .filter(|n| n.role() == Role::Menu)
        .map(Node::label)
        .collect();
    assert_eq!(menus, [Some(ryn_text::text!("notebook-export"))]);
}

#[test]
fn export_of_the_notebook_says_that_its_menu_is_open() {
    let mut cx = TestAppContext::single();
    let mut book = detail(row(3, "The Keeper's Almanac", &["Wren Ashdown"]));
    book.row.highlights = 1;
    book.annotations = vec![highlight("tea", "The Lamp Room")];
    let (view, vcx) = open_with(&mut cx, Fake::new(vec![book]));
    update(&view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
    update(&view, vcx, |v, _, cx| v.select_notebook_book(BookId(3), cx));
    let button = ryn_text::text!("notebook-export");
    assert_eq!(button_expanded(vcx, button), Some(false));
    update(&view, vcx, |v, _, cx| {
        v.toggle_menu(Menu::NotebookExport, cx)
    });
    assert_eq!(button_expanded(vcx, button), Some(true));
}

#[test]
fn a_word_says_that_tab_goes_to_its_remove_button() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two_saved_words());
    update(&view, vcx, |v, _, cx| {
        v.go(Screen::Notebook, cx);
        v.set_notebook_view(NotebookView::Words, cx);
    });
    settle(vcx);
    assert!(key_to(vcx, "tab", "forlorn", 60), "Tab reaches forlorn");
    let node = focused_node(vcx).expect("the focus");
    assert_eq!(node.role(), Role::ListItem);
    assert_eq!(node.description(), Some("Tab goes to Remove."));
    press(vcx, "tab");
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Remove forlorn".to_owned()))
    );
}

#[test]
fn f1_in_the_notebook_says_the_keys_of_the_notebook() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, eliot_books());
    update(&view, vcx, |v, window, cx| {
        v.open_place(Screen::Notebook, window, cx)
    });
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Notebook);
    let said = f1_words(vcx);
    assert!(said.contains("My Words"), "{said:?}");
    assert!(said.contains("Tab goes to Remove"), "{said:?}");
    assert!(!said.contains("opens the page of a book"), "{said:?}");
}

#[test]
fn return_on_notebook_of_the_sidebar_gives_the_focus_to_its_views() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_two_books(&mut cx);
    press_place(&view, vcx, "Notebook");
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Notebook);
    let now = focused(vcx);
    assert!(
        now.as_ref()
            .is_some_and(|(role, n)| *role == Role::Tab && n.starts_with("Highlights")),
        "the focus is on {now:?}"
    );
}

#[test]
fn escape_on_the_notebook_shows_the_library() {
    escape_on_place_shows_the_library("Notebook");
}

#[test]
fn a_press_of_a_control_of_a_highlight_at_rest_does_only_its_action() {
    let pressed = |control: &str| -> (Vec<String>, Vec<String>) {
        let mut cx = TestAppContext::single();
        cx.update(|cx| {
            ryn_ui::install(cx);
            ryn_ui::theme::apply(Appearance::default(), cx);
        });
        let store = std::sync::Arc::new(highlights_fake());
        let backend = store.clone();
        let (view, vcx) =
            cx.add_window_view(move |window, cx| LibraryWindow::new(backend, window, cx));
        vcx.simulate_resize(gpui::size(px(1280.), px(800.)));
        vcx.update(|window, _| window.set_a11y_forced(true));
        update(&view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
        settle(vcx);
        let nodes = tree(vcx);
        let id = find_with_id(&nodes, Role::Button, control)
            .map(|(id, _)| id)
            .unwrap_or_else(|| {
                panic!(
                    "no button {control:?} in {:?}",
                    names_of(&nodes, Role::Button)
                )
            });
        vcx.update(|window, cx| {
            window.a11y_perform(
                gpui::accesskit::ActionRequest {
                    action: gpui::accesskit::Action::Click,
                    target_tree: gpui::accesskit::TreeId::ROOT,
                    target_node: id,
                    data: None,
                },
                cx,
            )
        });
        settle(vcx);
        let kept = store.details.lock().unwrap()[0]
            .annotations
            .iter()
            .map(|a| a.id.clone())
            .collect();
        let editing = (0..2)
            .filter(|i| view.read_with(vcx, |v, _| v.annotation_editor(*i).is_some()))
            .map(|i| i.to_string())
            .collect();
        (kept, editing)
    };
    let both = vec!["tea".to_owned(), "gulls".to_owned()];
    let presses = [
        pressed("p. 2"),
        pressed("Add note: “Gulls"),
        pressed("Edit note: “The log book"),
        pressed("Show in book: “Gulls"),
        pressed("Delete highlight: “Gulls"),
    ];
    assert_eq!(
        presses,
        [
            (both.clone(), vec![]),
            (both.clone(), vec!["1".to_owned()]),
            (both.clone(), vec!["0".to_owned()]),
            (both, vec![]),
            (vec!["tea".to_owned()], vec![]),
        ],
        "the highlights in the store and the open note editors after each press: the page \
         link, Add note, Edit note, Show in book, and Delete highlight"
    );
}

#[test]
fn the_line_of_a_word_and_the_numbers_of_its_senses_are_those_of_the_board() {
    let mut cx = TestAppContext::single();
    let mut fake = words_fake("forlorn", "forlorn");
    let entry = fake.words.groups[0].entry.as_mut().unwrap();
    entry.parts = vec![PartOfSpeech {
        name: "adjective".into(),
        label: None,
        senses: vec![Sense {
            number: Some(1),
            text: "Sad and lonely".into(),
            ..Sense::default()
        }],
    }];
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.go(Screen::Notebook, cx);
        v.set_notebook_view(NotebookView::Words, cx);
    });
    let line = bounds(vcx, "word-term forlorn");
    assert_eq!(f(line.size.height), 20., "{line:?}");
    let head = bounds(vcx, "word-head 0");
    vcx.simulate_click(head.center(), gpui::Modifiers::none());
    settle(vcx);
    let number = bounds(vcx, "sense-number");
    let text = bounds(vcx, "sense-text");
    assert_eq!(f(number.size.width), 12., "{number:?}");
    assert_eq!(
        f(text.left()) - f(number.right()),
        8.,
        "{number:?} {text:?}"
    );
}

fn book_lines(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Vec<String> {
    view.read_with(vcx, |v, _| {
        let notebook = &v.state.notebook;
        (0..notebook.book_row_count())
            .map(|at| notebook.book_row(at).unwrap().line)
            .collect()
    })
}

fn delete_in_the_reader<'a>(
    cx: &'a mut TestAppContext,
    annotations: Vec<Annotation>,
    before: &str,
) -> (Entity<LibraryWindow>, &'a mut VisualTestContext) {
    let mut fake = annotated_middlemarch(annotations);
    fake.counted_highlights = true;
    let first = PlacedHighlight {
        id: "a".into(),
        start: 5,
        end: 19,
        color: HighlightColor::Yellow,
        note: None,
    };
    let chapter = chapter(PROSE, 40, vec![first.clone()]);
    fake.reader = Some((reader_book("Middlemarch", &chapter, 1), chapter));
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
    assert_eq!(book_lines(&view, vcx), [before]);
    update(&view, vcx, |v, _, cx| v.open_book_at(BookId(1), None, cx));
    update_reader(&view, vcx, |r, _, cx| {
        r.open_highlight(&first, cx);
        r.delete_highlight(cx);
    });
    update_reader(&view, vcx, |r, _, cx| r.close_book(cx));
    assert!(view.read_with(vcx, |v, _| v.reader.is_none()));
    (view, vcx)
}

#[test]
fn the_book_list_counts_a_highlight_deleted_in_the_reader_no_more() {
    let mut cx = TestAppContext::single();
    let mut noted = anchored("b", 40, 50, HighlightColor::Pink);
    noted.note = Some("Ask about the tea".into());
    let first = anchored("a", 5, 19, HighlightColor::Yellow);
    let (view, vcx) = delete_in_the_reader(&mut cx, vec![first, noted], "2 highlights · 1 note");
    assert_eq!(book_lines(&view, vcx), ["1 highlight · 1 note"]);
}

#[test]
fn a_book_whose_last_highlight_goes_in_the_reader_leaves_the_book_list() {
    let mut cx = TestAppContext::single();
    let first = anchored("a", 5, 19, HighlightColor::Yellow);
    let (view, vcx) = delete_in_the_reader(&mut cx, vec![first], "1 highlight");
    assert!(book_lines(&view, vcx).is_empty());
    update(&view, vcx, |v, _, cx| v.undo_delete(cx));
    assert_eq!(book_lines(&view, vcx), ["1 highlight"]);
    assert!(vcx.debug_bounds("highlight 0").is_some());
}

#[test]
fn my_words_follow_a_dictionary_that_gets_ready_while_they_show() {
    let mut cx = TestAppContext::single();
    let wordnet = |state| DictionaryInfo {
        name: "Open English WordNet".into(),
        state,
        downloadable: true,
        download_size: Some(11_400_000),
        disk_size: Some(900_000_000),
        kept: 0,
        installed_at: None,
        language: Some("English".into()),
        attribution: None,
    };
    let mut fake = two_saved_words();
    fake.dictionaries = vec![wordnet(DictionaryState::NotDownloaded)];
    let next = fake.next_dictionaries.clone();
    let (view, vcx) = open_with(&mut cx, fake);
    update(&view, vcx, |v, _, cx| {
        v.go(Screen::Notebook, cx);
        v.set_notebook_view(NotebookView::Words, cx);
    });
    settle(vcx);
    assert!(shows_words(vcx, "No dictionary is ready"));

    *next.lock().unwrap() = Some(vec![wordnet(DictionaryState::Ready)]);
    vcx.executor()
        .advance_clock(std::time::Duration::from_secs(3));
    settle(vcx);
    assert!(!shows_words(vcx, "No dictionary is ready"));

    *next.lock().unwrap() = Some(vec![wordnet(DictionaryState::NotDownloaded)]);
    vcx.executor()
        .advance_clock(std::time::Duration::from_secs(3));
    settle(vcx);
    assert!(shows_words(vcx, "No dictionary is ready"));
}

#[test]
fn highlights_that_do_not_load_say_so_and_load_with_try_again() {
    let mut cx = TestAppContext::single();
    let mut fake = fake_with_highlights();
    fake.libraries = vec![library("home", "Home"), library("work", "Work")];
    let fails = fake.lists_fail.clone();
    let (view, vcx) = open_with(&mut cx, fake);
    *fails.lock().unwrap() = true;
    update(&view, vcx, |v, _, cx| {
        v.select_library(LibraryId("work".into()), cx);
        v.go(Screen::Notebook, cx);
    });
    settle(vcx);
    assert!(!shows_words(vcx, "No highlights yet"));
    assert!(shows_words(vcx, "The highlights did not load"));

    *fails.lock().unwrap() = false;
    press_button(vcx, "Try again");
    settle(vcx);
    assert!(vcx.debug_bounds("notebook-book 1").is_some());
    assert!(!shows_words(vcx, "The highlights did not load"));
}

#[test]
fn words_that_do_not_load_say_so_and_load_with_try_again() {
    let mut cx = TestAppContext::single();
    let fake = two_saved_words();
    let fails = fake.words_fail.clone();
    *fails.lock().unwrap() = true;
    let (view, vcx) = open_with(&mut cx, fake);
    update(&view, vcx, |v, _, cx| {
        v.go(Screen::Notebook, cx);
        v.set_notebook_view(NotebookView::Words, cx);
    });
    settle(vcx);
    assert!(!shows_words(vcx, "Loading…"));
    assert!(shows_words(vcx, "The words did not load"));

    *fails.lock().unwrap() = false;
    press_button(vcx, "Try again");
    settle(vcx);
    assert!(shows_words(vcx, "forlorn"));
    assert!(!shows_words(vcx, "The words did not load"));
}

#[test]
fn words_that_do_not_load_again_give_no_toast_over_the_library() {
    let mut cx = TestAppContext::single();
    let fake = two_saved_words();
    let fails = fake.words_fail.clone();
    *fails.lock().unwrap() = true;
    let (view, vcx) = open_with(&mut cx, fake);
    update(&view, vcx, |v, _, cx| {
        v.go(Screen::Notebook, cx);
        v.set_notebook_view(NotebookView::Words, cx);
    });
    let message =
        |vcx: &VisualTestContext| view.read_with(vcx, |v, _| v.state.notices.message.clone());
    assert!(message(vcx).is_some(), "the visit says why");
    update(&view, vcx, |v, _, cx| v.go(Screen::Library, cx));
    update(&view, vcx, |v, _, cx| v.dismiss_message(cx));

    update(&view, vcx, |v, _, cx| v.reload_libraries(cx));
    assert_eq!(message(vcx), None);
    let reason = view.read_with(vcx, |v, _| v.state.notebook.words_failed.clone());
    assert!(reason.is_some(), "My Words still says why");
}

#[test]
fn words_that_did_not_load_come_when_the_other_computer_is_back() {
    let mut cx = TestAppContext::single();
    let mut fake = two_saved_words();
    let away = |state| Connection {
        target: ryn_api::server::Target::AnotherMac {
            address: "192.168.1.20:7313".into(),
        },
        state,
        ..Connection::this_mac("Sid’s iMac")
    };
    fake.connection = away(LinkState::Unreachable);
    let (fails, next) = (fake.words_fail.clone(), fake.next_connection.clone());
    *fails.lock().unwrap() = true;
    let (view, vcx) = open_with(&mut cx, fake);
    update(&view, vcx, |v, _, cx| {
        v.go(Screen::Notebook, cx);
        v.set_notebook_view(NotebookView::Words, cx);
    });
    settle(vcx);
    assert!(!shows_words(vcx, "forlorn"));

    *fails.lock().unwrap() = false;
    *next.lock().unwrap() = Some(away(LinkState::Connected));
    vcx.executor()
        .advance_clock(std::time::Duration::from_secs(60));
    settle(vcx);
    assert!(shows_words(vcx, "forlorn"));
}
