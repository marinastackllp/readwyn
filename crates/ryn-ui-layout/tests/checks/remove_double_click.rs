use crate::common;

use common::*;
use gpui::{Entity, TestAppContext, VisualTestContext, point, px};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_view::state::{NotebookView, Screen};

const WORDS: [&str; 3] = ["forlorn", "melancholy", "sanguine"];

fn open_words(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let book = WordBook {
        library: LibraryId("home".into()),
        book: BookId(1),
    };
    let group = |word: &str| WordGroup {
        headword: word.into(),
        entry: Some(Entry {
            headword: word.into(),
            source: "WordNet".into(),
            ..Entry::default()
        }),
        terms: vec![SavedWord {
            term: word.into(),
            book: Some(book.clone()),
            book_title: Some("Middlemarch".into()),
            saved_at: Timestamp(0),
        }],
    };
    fake.words = MyWords {
        groups: WORDS.map(group).into(),
        books: Vec::new(),
        total: 3,
    };
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.go(Screen::Notebook, cx);
        v.set_notebook_view(NotebookView::Words, cx);
    });
    settle(vcx);
    (view, vcx)
}

fn words(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> (Vec<String>, Vec<String>) {
    view.read_with(vcx, |v, _| {
        let notebook = &v.state.notebook;
        let groups = &notebook.words.as_ref().expect("the words").groups;
        let shown: Vec<_> = groups.iter().map(|g| g.headword.clone()).collect();
        let open = shown.iter().filter(|w| notebook.word_group_open(w));
        (shown.clone(), open.cloned().collect())
    })
}

fn first_remove(vcx: &mut VisualTestContext) -> gpui::Point<gpui::Pixels> {
    let head = bounds(vcx, "word-head 0");
    point(head.right() - px(45.), head.center().y)
}

#[test]
fn a_double_click_on_remove_removes_only_the_word_that_was_there() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_words(&mut cx);
    let at = first_remove(vcx);
    double_click_at(vcx, at);
    let (shown, open) = words(&view, vcx);
    assert_eq!(shown, WORDS[1..], "the words that stay");
    assert!(open.is_empty(), "the second click opens no entry: {open:?}");
}

#[test]
fn a_new_click_on_remove_removes_the_next_word() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_words(&mut cx);
    let at = first_remove(vcx);
    for step in 0..2 {
        let at = at + point(px(step as f32), px(0.));
        vcx.simulate_mouse_move(at, None, gpui::Modifiers::none());
        settle(vcx);
        vcx.simulate_click(at, gpui::Modifiers::none());
        settle(vcx);
    }
    assert_eq!(words(&view, vcx).0, WORDS[2..]);
}
