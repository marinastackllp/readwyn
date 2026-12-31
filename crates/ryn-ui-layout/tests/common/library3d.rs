use super::*;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_ui::LibraryWindow;
use ryn_ui::library3d::Library3dView;
use ryn_ui::reader::print::PRINT_HEIGHT;
use std::sync::atomic::Ordering;

pub fn book_3d(id: u64, title: &str, author: &str, genre: Genre) -> Library3dBook {
    Library3dBook {
        language: None,
        spine_ratio: None,
        id: BookId(id),
        title: title.into(),
        authors: vec![author.into()],
        surname: author.rsplit(' ').next().unwrap().into(),
        series: None,
        year: Some(1989),
        pages: Some(333),
        genre,
        genre_chosen: false,
        has_cover: false,
        cover_color: None,
        readable: true,
        status: Some(ReadingStatus::ToRead),
        percent_read: None,
    }
}

pub fn fake() -> Fake {
    let mut fake = Fake::new(vec![detail(row(
        1,
        "A Winter in Ostrava Road",
        &["Ingrid Greer"],
    ))]);
    fake.facets.total = 22;
    fake.books_3d = (1..=22)
        .map(|i| {
            book_3d(
                i,
                if i == 1 {
                    "A Winter in Ostrava Road"
                } else {
                    "Gardens of the North"
                },
                if i == 1 { "Ingrid Greer" } else { "Ann Lee" },
                if i % 2 == 0 {
                    Genre::LiteraryFiction
                } else {
                    Genre::Fantasy
                },
            )
        })
        .collect();
    fake
}

pub fn view_3d(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Entity<Library3dView> {
    view.read_with(vcx, |v, _| v.library3d.clone())
        .expect("the 3D library is open")
}

pub fn enter_in(
    cx: &mut TestAppContext,
    fake: Fake,
) -> (
    Entity<LibraryWindow>,
    Entity<Library3dView>,
    &mut VisualTestContext,
) {
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, w, cx| v.enter_library_3d(w, cx));
    let l3d = view_3d(&view, vcx);
    (view, l3d, vcx)
}

/// The print of the pages is small: at its full size, a debug build paints it in 270 ms.
pub fn text_of_the_book(share: Option<f32>) -> (ReaderBook, RenderChapter) {
    PRINT_HEIGHT.store(96, Ordering::Relaxed);
    let chapter = chapter(PROSE, 40, vec![]);
    let mut book = reader_book("A Winter in Ostrava Road", &chapter, 3);
    book.position = share.map(|s| ReadingPosition {
        chapter: chapter.path.clone(),
        offset: (chapter.length as f32 * s) as u32,
    });
    (book, chapter)
}

pub fn book_out_in(
    cx: &mut TestAppContext,
    mut fake: Fake,
    share: Option<f32>,
) -> (
    Entity<LibraryWindow>,
    Entity<Library3dView>,
    &mut VisualTestContext,
) {
    fake.settings_3d.lock().unwrap().controls_shown = true;
    if fake.comic.is_none() {
        fake.reader = Some(text_of_the_book(share));
    }
    let (view, l3d, vcx) = enter_in(cx, fake);
    let slot = l3d.read_with(vcx, |l, _| {
        l.library.as_ref().unwrap().slot_of(BookId(1)).unwrap()
    });
    l3d.update(vcx, |l, cx| l.take_out(slot, cx));
    settle(vcx);
    (view, l3d, vcx)
}

pub fn fake_without_materials() -> Fake {
    let mut fake = fake();
    fake.materials_3d = Library3dMaterials {
        missing: 40_000_000,
        ..Library3dMaterials::default()
    };
    fake
}
