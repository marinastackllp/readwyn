use crate::common::*;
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

fn width_of(text: &str, size: f32) -> f32 {
    text.chars().count() as f32 * 0.6 * size
}

fn across(inner: Bounds<Pixels>, outer: Bounds<Pixels>) -> bool {
    f(inner.left()) + 0.5 >= f(outer.left()) && f(inner.right()) <= f(outer.right()) + 0.5
}

#[test]
fn the_name_of_a_style_stays_inside_its_tile() {
    ryn_test_rules::own_process!();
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

#[test]
fn the_title_of_a_file_stays_whole_beside_a_longer_chip() {
    ryn_test_rules::own_process!();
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
