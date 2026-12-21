//! The Notebook, the reader, and the comic reader in Tamil, round 2 of the review
//! (`docs/ui/text.md`, "The check of the screens in each language"): a Tamil text is longer
//! than English, and each screen changes its layout to hold it. The language of a process
//! is set once, before its first text, so these tests have a binary of their own.
//!
//! The text of these tests is 0.6 em a character (`common::FAKE_TEXT_EXCESS`): a Tamil
//! word of many characters is wide here as it is wide on the screen.

mod common;

use common::*;
use gpui::{Bounds, Entity, Pixels, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_view::state::{NotebookView, Screen};

/// Sets the language of the process to Tamil. The first call sets it; the calls after it
/// change nothing.
fn tamil() {
    ryn_text::set_language(ryn_text::Decision {
        language: "ta".to_owned(),
        wanted: "ta".to_owned(),
    });
    assert_eq!(
        ryn_text::language(),
        "ta",
        "the texts of this process are Tamil"
    );
}

/// The width of `text` on one line in the text of these tests: 0.6 em a character.
fn drawn(text: &str, size: f32) -> f32 {
    text.chars().count() as f32 * 0.6 * size
}

/// True if `inner` is inside `outer`, with half a pixel of play.
fn inside(inner: Bounds<Pixels>, outer: Bounds<Pixels>) -> bool {
    f(inner.left()) + 0.5 >= f(outer.left())
        && f(inner.right()) <= f(outer.right()) + 0.5
        && f(inner.top()) + 0.5 >= f(outer.top())
        && f(inner.bottom()) <= f(outer.bottom()) + 0.5
}

/// Middlemarch with 14 highlights and 3 notes, as in the captures of the Notebook.
fn middlemarch_notes() -> Fake {
    let mut row = row(1, "Middlemarch", &["George Eliot"]);
    row.highlights = 14;
    row.notes = 3;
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
    tamil();
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
    settle(vcx);
    (view, vcx)
}

/// U8. While a note is edited, Cancel and "Save note" stand together on one line at the
/// right of the key hint (`NotebookEdit.dc.html`): "Save note" did not go to a line of its
/// own under Cancel.
#[test]
fn the_buttons_of_a_note_stay_together_beside_the_hint() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = notebook(&mut cx, middlemarch_notes());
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

/// U9. The count line of a book in the book list shows whole: the list grows, and the cut
/// no longer hides the count of the notes ("14 ஹைலைட்டுகள் · 3 குறிப்…").
#[test]
fn the_count_line_of_a_book_shows_whole() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = notebook(&mut cx, middlemarch_notes());
    let words = ryn_view::notebook::book_line(14, 3);
    let line = bounds(vcx, "book-item-line");
    let item = bounds(vcx, "notebook-book 1");
    let books = bounds(vcx, "notebook-books");
    assert!(
        f(line.size.width) >= drawn(&words, 12.) - 0.5,
        "{line:?} holds “{words}”"
    );
    assert!(inside(item, books), "{item:?} in {books:?}");
    assert!(
        f(line.right()) <= f(item.right()) - 8. + 0.5,
        "{line:?} in {item:?}"
    );
}

/// U9. The search field of the Notebook is as wide as its placeholder: the cut hid "notes"
/// and the verb ("ஹைலைட்டுகளிலும் குறி…").
#[test]
fn the_search_field_of_the_notebook_holds_its_placeholder() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = notebook(&mut cx, middlemarch_notes());
    let words = ryn_text::text!("notebook-search-highlights");
    let field = bounds(vcx, "notebook-search");
    // The padding, the icon, the gap after it, and the edges of the field.
    assert!(
        f(field.size.width) >= drawn(words, 13.5) + 42. - 0.5,
        "{field:?} holds “{words}”"
    );
    assert!(f(field.right()) <= 1280., "{field:?} in the window");
}

/// U9. The line of "All books" in My Words shows whole: "32 சொற்கள் · அனைத்து நூ…" hid
/// "every library".
#[test]
fn the_line_of_all_words_shows_whole() {
    let mut cx = TestAppContext::single();
    let mut fake = middlemarch_notes();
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
    // The padding of the list and of the row, the cover, the gap, and the right edge.
    assert!(
        f(books.size.width) >= drawn(&words, 12.) + 83. - 0.5,
        "{books:?} holds “{words}”"
    );
}

/// U11. The book title of the back button of the reader shows whole beside a long chapter
/// title: the buttons drop their labels, or the chapter title gets narrower, before the
/// book title is cut to "Midd…".
#[test]
fn the_book_title_of_the_reader_bar_keeps_its_room() {
    tamil();
    for width in [1280., 1100.] {
        let mut cx = TestAppContext::single();
        let chapter = chapter(PROSE, 40, vec![]);
        let mut book = reader_book("Middlemarch", &chapter, 1);
        book.toc[0].title =
            "Book II · Chapter 20 · In which Dorothea, newly married, finds Rome a city of visible history"
                .into();
        let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
        let (_view, vcx) = open_reader(&mut cx, fake, book, chapter, width, 800.);
        let title = bounds(vcx, "reader-title");
        let chapter = bounds(vcx, "reader-chapter");
        let contents = bounds(vcx, "reader-contents");
        assert!(
            f(title.size.width) >= drawn("Middlemarch", 13.5) - 0.5,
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
    tamil();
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

/// U12. The comic title of the back button keeps its least room beside the wide Tamil fit
/// control, at 900 px and in private reading with the bookmarks open: Bookmarks drops its label,
/// and the series title gets narrower or goes, before the comic title is cut ("The Lan…",
/// or only "…").
#[test]
fn the_comic_title_of_the_comic_bar_keeps_its_room() {
    for (width, private) in [(900., false), (1280., true), (1280., false)] {
        let mut cx = TestAppContext::single();
        let (view, vcx) = comic_reader(&mut cx, width);
        update_comic(&view, vcx, |c, cx| {
            c.state.private = private;
            if private {
                c.toggle_bookmarks(cx);
            }
            cx.notify();
        });
        let title = bounds(vcx, "comic-title");
        let fit = bounds(vcx, "comic-fit-page");
        // The whole title, or its least room (`bar::BACK_TITLE_LEAST`): the text of these
        // tests is wider than the real faces.
        let least = drawn("The Lantern Keeper #1", 13.5).min(160.);
        assert!(
            f(title.size.width) >= least - 0.5,
            "{width} px, private {private}: the title {title:?} keeps {least} px"
        );
        if let Some(series) = vcx.debug_bounds("comic-series") {
            assert!(
                f(series.left()) >= f(title.right()) && f(series.right()) <= f(fit.left()),
                "{width} px: the series title {series:?} between {title:?} and {fit:?}"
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
}
