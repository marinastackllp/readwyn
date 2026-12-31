use super::*;
use gpui::{Entity, VisualTestContext};
use ryn_ui::LibraryWindow;
use std::path::PathBuf;

pub const FILE: FileId = FileId(7);

pub fn sample() -> (ReaderBook, RenderChapter) {
    let chapter = chapter(PROSE, PARAGRAPHS, Vec::new());
    let book = reader_book("Frankenstein", &chapter, 1);
    (book, chapter)
}

pub fn fake(libraries: &[(&str, &str)]) -> Fake {
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let (book, chapter) = sample();
    fake.libraries = libraries
        .iter()
        .map(|(id, name)| library(id, name))
        .collect();
    *fake.opening.lock().unwrap() = Some(Ok(FileOpening::Outside(Box::new(OpenFile {
        id: FILE,
        copy: PathBuf::from("/cache/opened-files/1/Frankenstein.epub"),
        content: FileContent::Book(ReaderBook {
            opened_from_device: None,
            book: BookId(0),
            ..book.clone()
        }),
    }))));
    fake.reader = Some((book, chapter));
    // A curl turn ends in the first frame after 300 ms of the wall clock.
    fake.reader_settings.page_turn = PageTurn::None;
    fake
}

pub fn double_click(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, _, cx| {
        v.open_book_files(vec![PathBuf::from("/Downloads/Frankenstein.epub")], cx)
    });
    settle(vcx);
    update_reader(view, vcx, |_, _, cx| cx.notify());
}
