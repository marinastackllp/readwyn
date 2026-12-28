use crate::common::*;
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_view::state::{NotebookView, Screen};

fn middlemarch_notes(highlights: u32, notes: u32) -> Fake {
    let mut row = row(1, "Middlemarch", &["George Eliot"]);
    row.highlights = highlights;
    row.notes = notes;
    let mut detail = detail(row);
    let mut mark = highlight("a", "As it is, the quickest of us walk about well wadded.");
    mark.page = Some(PageNumber::Print("196".into()));
    detail.annotations = vec![mark];
    Fake::new(vec![detail])
}

fn notebook(
    cx: &mut TestAppContext,
    fake: Fake,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    in_language("ta");
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
    settle(vcx);
    (view, vcx)
}

#[test]
fn the_buttons_of_a_note_stay_together_beside_the_hint() {
    ryn_test_rules::own_process!();
    let mut cx = TestAppContext::single();
    let (view, vcx) = notebook(&mut cx, middlemarch_notes(14, 3));
    update(&view, vcx, |v, w, cx| v.edit_annotation(0, w, cx));
    settle(vcx);
    let editor = bounds(vcx, "note-editor 0");
    let cancel = bounds(vcx, "cancel-annotation 0");
    let save = bounds(vcx, "save-annotation 0");
    assert_eq!(f(cancel.top()), f(save.top()), "{cancel:?} and {save:?}");
    assert!(
        f(cancel.right()) < f(save.left()),
        "{cancel:?} before {save:?}"
    );
    assert!(
        f(save.right()) <= f(editor.right()) + 0.5,
        "{save:?} at the right of {editor:?}"
    );
    assert!(
        f(save.top()) >= f(editor.bottom()),
        "{save:?} under {editor:?}"
    );
}

#[test]
fn the_count_line_of_a_book_shows_whole() {
    ryn_test_rules::own_process!();
    let mut cx = TestAppContext::single();
    let (_view, vcx) = notebook(&mut cx, middlemarch_notes(1234, 567));
    let words = ryn_view::notebook::book_line(1234, 567);
    let line = bounds(vcx, "book-item-line");
    let item = bounds(vcx, "notebook-book 1");
    let books = bounds(vcx, "notebook-books");
    assert!(
        f(line.size.width) >= width_of(&words, 12.) - 0.5,
        "{line:?} holds “{words}”"
    );
    assert!(is_inside(item, books), "{item:?} in {books:?}");
    assert!(
        f(line.right()) <= f(item.right()) - 8. + 0.5,
        "{line:?} in {item:?}"
    );
}

#[test]
fn the_search_field_of_the_notebook_holds_its_placeholder() {
    ryn_test_rules::own_process!();
    let mut cx = TestAppContext::single();
    let (_view, vcx) = notebook(&mut cx, middlemarch_notes(14, 3));
    let words = ryn_text::text!("notebook-search-highlights");
    let field = bounds(vcx, "notebook-search");
    assert!(
        f(field.size.width) >= width_of(words, 13.5) + 42. - 0.5,
        "{field:?} holds “{words}”"
    );
    assert!(f(field.right()) <= 1280., "{field:?} in the window");
}

#[test]
fn the_line_of_all_words_shows_whole() {
    ryn_test_rules::own_process!();
    let mut cx = TestAppContext::single();
    let mut fake = middlemarch_notes(14, 3);
    let book = WordBook {
        library: LibraryId("home".into()),
        book: BookId(1),
    };
    fake.words = MyWords {
        groups: vec![WordGroup {
            headword: "wadded".into(),
            entry: None,
            terms: vec![SavedWord {
                term: "wadded".into(),
                book: Some(book.clone()),
                book_title: Some("Middlemarch".into()),
                saved_at: Timestamp::parse_rfc3339("2026-10-09T10:00:00Z").unwrap(),
            }],
        }],
        books: vec![WordBookInfo {
            book,
            title: "Middlemarch".into(),
            thumb_path: None,
            words: 32,
        }],
        total: 32,
    };
    let (view, vcx) = notebook(&mut cx, fake);
    update(&view, vcx, |v, _, cx| {
        v.set_notebook_view(NotebookView::Words, cx)
    });
    settle(vcx);
    let words = ryn_view::notebook::all_words_line(32);
    let books = bounds(vcx, "notebook-books");
    assert!(
        f(books.size.width) >= width_of(&words, 12.) + 83. - 0.5,
        "{books:?} holds “{words}”"
    );
}

#[test]
fn the_book_title_of_the_reader_bar_keeps_its_room() {
    ryn_test_rules::own_process!();
    in_language("ta");
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 40, vec![]);
    let mut book = reader_book("Middlemarch", &chapter, 1);
    book.toc[0].title =
        "Book II · Chapter 20 · In which Dorothea, newly married, finds Rome a city of visible history"
            .into();
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let (_view, vcx) = open_reader(&mut cx, fake, book, chapter, 1280., 800.);
    for width in [1100., 1280.] {
        vcx.simulate_resize(size(px(width), px(800.)));
        settle(vcx);
        let title = bounds(vcx, "reader-title");
        let chapter = bounds(vcx, "reader-chapter");
        let contents = bounds(vcx, "reader-contents");
        assert!(
            f(title.size.width) >= width_of("Middlemarch", 13.5) - 0.5,
            "{width} px: the title {title:?} is whole"
        );
        assert!(
            f(chapter.left()) >= f(title.right()),
            "{width} px: {chapter:?} after {title:?}"
        );
        assert!(
            f(chapter.right()) <= f(contents.left()),
            "{width} px: {chapter:?} before {contents:?}"
        );
    }
}

fn update_comic<R>(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    f: impl FnOnce(&mut ryn_ui::comic::ComicView, &mut gpui::Context<ryn_ui::comic::ComicView>) -> R,
) -> R {
    let comic = view.read_with(vcx, |v, _| v.comic.clone().expect("the comic is open"));
    let r = comic.update_in(vcx, |c, _, cx| f(c, cx));
    settle(vcx);
    r
}

fn comic_reader(
    cx: &mut TestAppContext,
    width: f32,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    in_language("ta");
    let mut row = row(1, "The Lantern Keeper", &["Mira Okafor"]);
    row.formats = vec![Format::Cbz];
    let mut detail = detail(row);
    detail.page_count = Some(4);
    let mut fake = Fake::new(vec![detail]);
    fake.comic = Some(ComicBook {
        book: BookId(1),
        title: "The Lantern Keeper #1".into(),
        pages: (1..=4)
            .map(|n| ComicPage {
                name: format!("p{n:02}.jpg"),
                width: 1000,
                height: 1500,
                spread: false,
            })
            .collect(),
        direction: ReadingDirection::LeftToRight,
        position: None,
        series: Some(SeriesRef {
            name: "The Lantern Keeper".into(),
            index: 1.0,
        }),
        bookmarks: Vec::new(),
    });
    let (view, vcx) = open(cx, fake, Appearance::default(), width, 800.);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, w, cx| v.open_reader(w, cx));
    settle(vcx);
    (view, vcx)
}

#[test]
fn the_comic_title_of_the_comic_bar_keeps_its_room() {
    ryn_test_rules::own_process!();
    let mut cx = TestAppContext::single();
    let (view, vcx) = comic_reader(&mut cx, 900.);
    let mut with_series = 0;
    for (width, private) in [(900., false), (1280., true), (1280., false)] {
        vcx.simulate_resize(size(px(width), px(800.)));
        update_comic(&view, vcx, |c, cx| {
            if private != c.state.private {
                c.toggle_bookmarks(cx);
            }
            c.state.private = private;
            cx.notify();
        });
        let back = bounds(vcx, "comic-close");
        let title = bounds(vcx, "comic-title");
        let fit = bounds(vcx, "comic-fit-page");
        let least = width_of("The Lantern Keeper #1", 13.5).min(160.);
        assert!(
            f(title.size.width) >= least - 0.5,
            "{width} px, private {private}: the title {title:?} keeps {least} px"
        );
        assert!(
            f(title.right()) <= f(fit.left()),
            "{width} px: the title {title:?} before {fit:?}"
        );
        if let Some(series) = vcx.debug_bounds("comic-series") {
            with_series += 1;
            assert!(
                f(series.left()) >= f(title.right()) && f(series.right()) <= f(fit.left()),
                "{width} px: the series title {series:?} between {title:?} and {fit:?}"
            );
            assert!(
                f(series.left()) >= f(back.right()),
                "{width} px: the series title {series:?} after {back:?}"
            );
            assert!(
                f(series.size.width) >= 100. - 0.5,
                "{width} px: the series title {series:?} keeps its least room"
            );
        }
        if private {
            let pill = bounds(vcx, "comic-private");
            assert!(
                f(pill.left()) >= f(title.right()) && f(pill.right()) <= f(fit.left()),
                "{pill:?} between {title:?} and {fit:?}"
            );
        }
    }
    assert!(with_series > 0, "the title of the series shows at a width");
}
