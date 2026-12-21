//! The reader in Dutch: the faults Z3 and Z4 of the first review of the other languages
//! (`docs/ui/text.md`, "The check of the screens in each language"). A Dutch text is longer
//! than English: each screen changes its layout, not the text. The language of a process is
//! set once, before its first text, so these tests have a binary of their own. Each test
//! sets Dutch at its start: the call is a no-op after the first.
//!
//! The text of these tests is 0.6 em a letter.

mod common;

use common::*;
use gpui::{Bounds, Pixels, TestAppContext, VisualTestContext};
use ryn_api::*;

fn in_dutch() {
    ryn_text::set_language(ryn_text::Decision {
        language: "nl".to_owned(),
        wanted: "nl".to_owned(),
    });
    assert_eq!(
        ryn_text::language(),
        "nl",
        "the texts of this process are Dutch"
    );
}

/// The width of `text` at `size` px in the text system of the tests.
fn width_of(text: &str, size: f32) -> f32 {
    text.chars().count() as f32 * 0.6 * size
}

/// True if `inner` is inside `outer` from side to side, with half a pixel of play.
fn across(inner: Bounds<Pixels>, outer: Bounds<Pixels>) -> bool {
    f(inner.left()) + 0.5 >= f(outer.left()) && f(inner.right()) <= f(outer.right()) + 0.5
}

/// Z3: the name of each style of the Text panel ("Goed leesbaar") stays inside the edges of
/// its tile: a longer name wraps inside the padding of the name, and the tile grows.
#[test]
fn the_name_of_a_style_stays_inside_its_tile() {
    in_dutch();
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let (view, vcx) = open_reader(&mut cx, fake, book, chapter, 1280., 800.);
    update_reader(&view, vcx, |r, _, cx| {
        r.toggle_panel(ryn_ui::reader::ReaderPanel::Settings, cx)
    });
    let mut wrapped = false;
    for n in 0..ReaderStyle::ALL.len() {
        let tile = bounds(vcx, leak(format!("reader-choice Style {n}")));
        let name = bounds(vcx, leak(format!("reader-style-name {n}")));
        assert!(across(name, tile), "style {n}: {name:?} in {tile:?}");
        assert!(
            f(name.bottom()) <= f(tile.bottom()) + 0.5,
            "style {n}: {name:?} in {tile:?}"
        );
        wrapped |= f(name.size.height) > 16.;
    }
    assert!(wrapped, "“Goed leesbaar” wraps in its tile");
}

/// A Dutch reader with the file "Frankenstein.epub" that no library has, beside three
/// libraries (`reader-opened-libraries`), with the window controls of Linux at the end of the
/// bar, as the captures draw them.
fn file_in_dutch(cx: &mut TestAppContext, width: f32) -> &mut VisualTestContext {
    in_dutch();
    cx.update(ryn_ui::chrome::simulate);
    let chapter = chapter(PROSE, 40, Vec::new());
    let book = reader_book("Frankenstein", &chapter, 1);
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.libraries = vec![
        library("home", "Home library"),
        library("classics", "Classics"),
        library("work", "Work"),
    ];
    *fake.opening.lock().unwrap() = Some(Ok(FileOpening::Outside(Box::new(OpenFile {
        id: FileId(7),
        copy: std::path::PathBuf::from("/cache/opened-files/1/Frankenstein.epub"),
        content: FileContent::Book(ReaderBook {
            opened_from_device: None,
            book: BookId(0),
            ..book.clone()
        }),
    }))));
    fake.reader = Some((book, chapter));
    let (view, vcx) = open(cx, fake, Appearance::default(), width, 800.);
    update(&view, vcx, |v, _, cx| {
        v.open_book_files(
            vec![std::path::PathBuf::from("/Downloads/Frankenstein.epub")],
            cx,
        )
    });
    settle(vcx);
    update_reader(&view, vcx, |_, _, cx| cx.notify());
    vcx
}

/// Z4: the title of the file shows whole in the bar of a file. The chip "Niet in je
/// bibliotheek" and the button "Voeg toe aan Home library" are longer than English: the
/// chip goes before the title gets cut, and nothing runs under the add button.
#[test]
fn the_title_of_a_file_stays_whole_beside_a_longer_chip() {
    for width in [1216., 1280., 1600.] {
        let mut cx = TestAppContext::single();
        let vcx = file_in_dutch(&mut cx, width);
        let add = bounds(vcx, "reader-add");
        let title = vcx
            .debug_bounds("reader-file-title")
            .unwrap_or_else(|| panic!("at {width} px the title shows"));
        assert!(
            f(title.size.width) >= width_of("Frankenstein", 12.5) - 0.5,
            "at {width} px the title {title:?} is whole"
        );
        assert!(
            f(title.right()) + 8. <= f(add.left()),
            "at {width} px: {title:?} before {add:?}"
        );
        if let Some(chip) = vcx.debug_bounds("reader-not-in-library") {
            assert!(
                f(chip.left()) >= f(title.right()),
                "at {width} px: {chip:?} after {title:?}"
            );
            assert!(
                f(chip.right()) + 8. <= f(add.left()),
                "at {width} px: {chip:?} before {add:?}"
            );
        }
    }
}
