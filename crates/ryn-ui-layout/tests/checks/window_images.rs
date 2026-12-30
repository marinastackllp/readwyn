use crate::common;

use std::path::Path;

use common::*;
use gpui::{Entity, ImgResourceLoader, Resource, TestAppContext, VisualTestContext, px};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::picture::{Fit, Picture, PictureFile, PictureLoader};
use ryn_view::state::{Layout, Screen};

const BOOKS: u64 = 200;

/// GPUI never empties the image cache of the app. The question starts a load, so ask it once.
fn in_the_cache_of_the_app(vcx: &mut VisualTestContext, file: &Path) -> bool {
    let whole = Resource::Path(file.into());
    let fitted = Picture {
        file: PictureFile::Path(file.to_owned()),
        fit: Fit::COVER,
    };
    vcx.update(|_, cx| {
        !cx.fetch_asset::<ImgResourceLoader>(&whole).1
            || !cx.fetch_asset::<PictureLoader>(&fitted).1
    })
}

/// The file of each cover is a real one: only a cover that decodes is in the cache.
fn open_with_covers<'a>(
    cx: &'a mut TestAppContext,
    covers: &Path,
) -> (Entity<LibraryWindow>, &'a mut VisualTestContext) {
    let mut fake = Fake::new(numbered_books(BOOKS));
    let cover = image::RgbaImage::from_pixel(16, 24, image::Rgba([90, 60, 30, 255]));
    for row in &mut fake.rows {
        let file = covers.join(format!("{}.png", row.id.0));
        if row.id.0 <= 60 || row.id.0 == BOOKS {
            cover.save(&file).unwrap();
        }
        row.highlights = 1;
        row.cover_path = Some(file.clone());
        row.thumb_path = Some(file);
    }
    open_with(cx, fake)
}

#[test]
fn a_long_grid_loads_the_covers_that_show_into_the_cache_of_its_window() {
    the_covers_that_show_are_in_the_cache_of_the_window(Layout::Grid);
}

#[test]
fn a_long_list_loads_the_covers_that_show_into_the_cache_of_its_window() {
    the_covers_that_show_are_in_the_cache_of_the_window(Layout::List);
}

fn the_covers_that_show_are_in_the_cache_of_the_window(layout: Layout) {
    let covers = tempfile::tempdir().unwrap();
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with_covers(&mut cx, covers.path());
    let cached = |vcx: &mut VisualTestContext, book: u64| {
        let file = covers.path().join(format!("{book}.png"));
        view.read_with(vcx, |v, cx| v.cover_cached(&file, cx))
    };
    update(&view, vcx, |v, _, cx| v.set_layout(layout, cx));
    settle(vcx);
    assert!(cached(vcx, 1));
    assert!(!cached(vcx, BOOKS));

    update(&view, vcx, |v, _, _| {
        v.scroll_books_to(gpui::ListOffset {
            item_ix: BOOKS as usize,
            offset_in_item: px(0.),
        })
    });
    redraw(vcx);
    assert!(cached(vcx, BOOKS), "at the end");

    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
    assert!(vcx.debug_bounds("notebook-book 1").is_some());
    for book in [1, BOOKS] {
        let file = covers.path().join(format!("{book}.png"));
        assert!(!in_the_cache_of_the_app(vcx, &file), "{book}");
    }
}
