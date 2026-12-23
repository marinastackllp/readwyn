//! Library windows and readers that the tests open, with the tree for screen readers.

use super::*;
use std::time::Duration;

use ryn_ui::settings::SettingsWindow;
use ryn_view::settings::state::Tab;
use ryn_view::state::{BookTab, Screen};

/// Each restart of the app from now on (`App::restart`).
pub fn count_restarts(vcx: &mut VisualTestContext) -> Shared<()> {
    let restarts = Shared::default();
    let seen = restarts.clone();
    vcx.update(|_, cx| {
        cx.on_app_restart(move |_| seen.lock().unwrap().push(()))
            .detach();
    });
    restarts
}

/// Draws until the chapter is laid out in full.
pub fn lay_out(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    for _ in 0..20_000 {
        if read_reader(view, vcx, |r| r.layout(0).is_some_and(|l| l.complete)) {
            settle(vcx);
            return;
        }
        vcx.executor()
            .advance_clock(std::time::Duration::from_millis(4));
        vcx.run_until_parked();
    }
    panic!("the chapter is not laid out");
}

/// Draws until the chapter is laid out in full.
pub fn lay_out_or_stop(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    for _ in 0..20_000 {
        if read_reader(view, vcx, |r| r.layout(0).is_some_and(|l| l.complete)) {
            break;
        }
        vcx.executor().advance_clock(Duration::from_millis(4));
        vcx.run_until_parked();
    }
    settle(vcx);
}

/// The page of Middlemarch, with the tree for screen readers.
pub fn open_book(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_with(cx, tagged_library());
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    settle(vcx);
    (view, vcx)
}

/// The library window over `backend`, with the tree for screen readers and the device read.
pub fn open_devices(
    cx: &mut TestAppContext,
    backend: Devices,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let backend: Arc<dyn Backend> = Arc::new(backend);
    let (view, vcx) = cx.add_window_view(move |window, cx| LibraryWindow::new(backend, window, cx));
    vcx.simulate_resize(gpui::size(gpui::px(1280.), gpui::px(800.)));
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    update(&view, vcx, |v, _, cx| v.load_device_contents(cx));
    (view, vcx)
}

/// The reader of a long chapter of Middlemarch with no turn animation, laid out to its end
/// as the counting of the pages does between frames, with the tree for screen readers.
pub fn open_laid_out(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let mut backend = two_books();
    backend.reader_settings.page_turn = PageTurn::None;
    let (view, vcx) = open_reader(cx, backend, book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    for _ in 0..20_000 {
        if read_reader(&view, vcx, |r| r.layout(0).is_some_and(|l| l.complete)) {
            settle(vcx);
            return (view, vcx);
        }
        vcx.executor()
            .advance_clock(std::time::Duration::from_millis(4));
        vcx.run_until_parked();
    }
    panic!("the chapter is not laid out");
}

/// The library window with a Kobo, on the library, with the tree for screen readers.
pub fn open_library_with_kobo(
    cx: &mut TestAppContext,
    fake: Fake,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| v.load_device_contents(cx));
    (view, vcx)
}

/// The library window with a Kobo, on the library, with the tree for screen readers.
pub fn open_library_with_review(
    cx: &mut TestAppContext,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open(cx, sync_fake(), Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| v.load_device_contents(cx));
    (view, vcx)
}

/// The reader of a long chapter of Middlemarch, 1280 × 800 px (a spread of two pages),
/// with the tree for screen readers. The focus is on the page.
pub fn open_middlemarch(
    cx: &mut TestAppContext,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let (view, vcx) = open_reader(cx, two_books(), book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    (view, vcx)
}

/// The reader of a long chapter of Middlemarch, 1280 × 800 px, with the tree for screen
/// readers, in the view of `settings`.
pub fn open_middlemarch_in(
    cx: &mut TestAppContext,
    settings: ReaderSettings,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let mut backend = two_books();
    backend.reader_settings = settings;
    let (view, vcx) = open_reader(cx, backend, book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    (view, vcx)
}

/// The reader of a long chapter of Middlemarch, 1280 × 800 px (a spread of two pages), with
/// the bookmarks `marks`, the tree for screen readers, no animation of a turn, and the
/// chapter laid out in full. Its second entry of the contents starts in the middle of the
/// chapter. The focus is on the page.
pub fn open_middlemarch_marked(
    cx: &mut TestAppContext,
    marks: Vec<Bookmark>,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let chapter = chapter(PROSE, 40, vec![]);
    let mut book = reader_book("Middlemarch", &chapter, 3);
    if let Some(entry) = book.toc.get_mut(1) {
        entry.offset = chapter.length / 2;
    }
    book.bookmarks = marks;
    let mut backend = two_books();
    backend.reader_settings.page_turn = PageTurn::None;
    let (view, vcx) = open_reader(cx, backend, book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    lay_out(&view, vcx);
    (view, vcx)
}

/// The page of Middlemarch, with the tree for screen readers.
pub fn open_middlemarch_page(
    cx: &mut TestAppContext,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let books = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let (view, vcx) = open(cx, books, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    settle(vcx);
    (view, vcx)
}

/// The reader of a long chapter of Middlemarch, 1280 × 800 px (a spread of two pages),
/// with the bookmarks `marks`, the tree for screen readers, the chapter laid out in full,
/// and the turn `turn`. The focus is on the page.
pub fn open_middlemarch_with(
    cx: &mut TestAppContext,
    turn: PageTurn,
    marks: Vec<Bookmark>,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let chapter = chapter(PROSE, 40, vec![]);
    let mut book = reader_book("Middlemarch", &chapter, 3);
    book.bookmarks = marks;
    let mut backend = two_books();
    backend.reader_settings.page_turn = turn;
    let (view, vcx) = open_reader(cx, backend, book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    lay_out(&view, vcx);
    (view, vcx)
}

/// The page of Middlemarch over `books`, with the tree for screen readers.
pub fn open_page(
    cx: &mut TestAppContext,
    books: Fake,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_with(cx, books);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    settle(vcx);
    (view, vcx)
}

/// The page of Middlemarch on `tab`, with the tree for screen readers.
pub fn open_page_on(
    cx: &mut TestAppContext,
    books: Fake,
    tab: BookTab,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_with(cx, books);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, window, cx| v.set_book_tab(tab, window, cx));
    settle(vcx);
    (view, vcx)
}

/// The settings window on `tab`, with the tree for screen readers.
pub fn open_settings(
    cx: &mut TestAppContext,
    backend: Fake,
    tab: Tab,
) -> (Entity<SettingsWindow>, &mut VisualTestContext) {
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let backend = Arc::new(backend);
    let (view, vcx) =
        cx.add_window_view(move |window, cx| SettingsWindow::new(backend, tab, window, cx));
    vcx.simulate_resize(size(px(780.), px(1000.)));
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    (view, vcx)
}

/// The library window on the Sync screen, with the tree for screen readers.
pub fn open_sync(
    cx: &mut TestAppContext,
    fake: Fake,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| {
        v.go(Screen::Sync, cx);
        v.load_device_contents(cx);
    });
    (view, vcx)
}

/// The Sync screen of the Kobo, with the tree for screen readers.
pub fn open_sync_focused(
    cx: &mut TestAppContext,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open(
        cx,
        sync_fake_with_words(),
        Appearance::default(),
        1280.,
        800.,
    );
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, window, cx| {
        v.go(Screen::Sync, cx);
        v.load_device_contents(cx);
        v.focus_sync_screen(window);
    });
    (view, vcx)
}

/// The library window on the Sync screen, with the tree for screen readers.
pub fn open_sync_from_library(
    cx: &mut TestAppContext,
    fake: Fake,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_library_with_kobo(cx, fake);
    update(&view, vcx, |v, _, cx| {
        v.go(Screen::Sync, cx);
        v.load_device_contents(cx);
    });
    (view, vcx)
}

pub fn open_two_books(
    cx: &mut TestAppContext,
) -> (gpui::Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open(cx, two_books_counted(), Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    (view, vcx)
}

/// The library window with the Kobo of `sync_fake`.
pub fn open_two_books_with_review(
    cx: &mut TestAppContext,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open(
        cx,
        two_books_review_fake(),
        Appearance::default(),
        1280.,
        800.,
    );
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| v.load_device_contents(cx));
    (view, vcx)
}

pub fn open_victorian_library(
    cx: &mut TestAppContext,
) -> (gpui::Entity<LibraryWindow>, &mut VisualTestContext) {
    open_with(cx, victorian_library())
}

/// The library window with the tree for screen readers.
pub fn open_victorian_shelf(
    cx: &mut TestAppContext,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open(cx, victorian_shelf(), Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    (view, vcx)
}

/// The library over `books`, with the tree for screen readers.
pub fn open_with(
    cx: &mut TestAppContext,
    books: Fake,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open(cx, books, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    (view, vcx)
}

/// Middlemarch in the reader over `backend` ([`annotated_middlemarch`]), with the highlights
/// of the library placed in its chapter, laid out whole, and the tree for screen readers.
pub fn open_highlighted(
    cx: &mut TestAppContext,
    backend: Fake,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let placed = backend
        .details
        .lock()
        .unwrap()
        .iter()
        .flat_map(|detail| &detail.annotations)
        .filter_map(|a| {
            let anchor = a.anchor.as_ref()?;
            Some(PlacedHighlight {
                id: a.id.clone(),
                start: anchor.start,
                end: anchor.end,
                color: a.color,
                note: a.note.clone(),
            })
        })
        .collect();
    open_with_highlights(cx, backend, placed)
}

/// The reader of a long chapter of Middlemarch with `highlights`, 1280 × 800 px, over
/// `backend`, with the tree for screen readers, laid out in full.
pub fn open_with_highlights(
    cx: &mut TestAppContext,
    mut backend: Fake,
    highlights: Vec<PlacedHighlight>,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let chapter = chapter(PROSE, 40, highlights);
    let book = reader_book("Middlemarch", &chapter, 3);
    backend.reader_settings.page_turn = PageTurn::None;
    let (view, vcx) = open_reader(cx, backend, book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    for _ in 0..20_000 {
        if read_reader(&view, vcx, |r| r.layout(0).is_some_and(|l| l.complete)) {
            settle(vcx);
            return (view, vcx);
        }
        vcx.executor()
            .advance_clock(std::time::Duration::from_millis(4));
        vcx.run_until_parked();
    }
    panic!("the chapter is not laid out");
}

/// The library window with the Kobo, with the tree for screen readers.
pub fn open_with_kobo(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_with(cx, kobo_fake());
    update(&view, vcx, |v, _, cx| v.load_device_contents(cx));
    (view, vcx)
}

/// Opens the page of Middlemarch from the grid, with the keyboard.
pub fn tab_into_middlemarch(vcx: &mut VisualTestContext) {
    assert!(tab_to(vcx, "Middlemarch", 60), "Tab reaches Middlemarch");
    press(vcx, "enter");
    settle(vcx);
}

/// Lets the clock run until the counting has the total of the pages.
pub fn wait_for_total(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    for _ in 0..20_000 {
        if read_reader(view, vcx, |r| r.model.page_total()).is_some() {
            settle(vcx);
            return;
        }
        vcx.executor().advance_clock(STEP);
        vcx.run_until_parked();
    }
    panic!("the pages are not counted");
}
