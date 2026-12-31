use super::*;
use gpui::accesskit::Rect;
use std::time::Duration;

use ryn_ui::settings::SettingsWindow;
use ryn_view::settings::state::Tab;
use ryn_view::state::{BookTab, Screen};

pub fn count_restarts(vcx: &mut VisualTestContext) -> Shared<()> {
    let restarts = Shared::default();
    let seen = restarts.clone();
    vcx.update(|_, cx| {
        cx.on_app_restart(move |_| seen.lock().unwrap().push(()))
            .detach();
    });
    restarts
}

/// The layout of a longer chapter costs more CPU time than the window. A test of a place that must
/// stay in a new layout needs one: here, a lost place can stay on its page.
pub const PARAGRAPHS: usize = 14;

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

pub fn open_book(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_with(cx, tagged_library());
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    settle(vcx);
    (view, vcx)
}

pub fn open_devices(
    cx: &mut TestAppContext,
    backend: Devices,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let backend: Arc<dyn Backend> = Arc::new(backend);
    let (view, vcx) = open_view(
        cx,
        gpui::size(gpui::px(1280.), gpui::px(800.)),
        true,
        move |window, cx| LibraryWindow::new(backend, window, cx),
    );
    update(&view, vcx, |v, _, cx| v.load_device_contents(cx));
    (view, vcx)
}

pub fn open_laid_out(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let chapter = chapter(PROSE, PARAGRAPHS, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let mut backend = two_books();
    backend.reader_settings.page_turn = PageTurn::None;
    let (view, vcx) = open_reader_a11y(cx, backend, book, chapter, 1280., 800.);
    lay_out(&view, vcx);
    (view, vcx)
}

pub fn open_library_with_kobo(
    cx: &mut TestAppContext,
    fake: Fake,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_a11y(cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.load_device_contents(cx));
    (view, vcx)
}

pub fn open_library_with_review(
    cx: &mut TestAppContext,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_a11y(cx, sync_fake(), Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.load_device_contents(cx));
    (view, vcx)
}

pub fn open_middlemarch(
    cx: &mut TestAppContext,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let chapter = chapter(PROSE, PARAGRAPHS, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    open_reader_a11y(cx, two_books(), book, chapter, 1280., 800.)
}

pub fn open_middlemarch_in(
    cx: &mut TestAppContext,
    settings: ReaderSettings,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let chapter = chapter(PROSE, PARAGRAPHS, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let mut backend = two_books();
    backend.reader_settings = settings;
    open_reader_a11y(cx, backend, book, chapter, 1280., 800.)
}

pub fn open_middlemarch_marked(
    cx: &mut TestAppContext,
    marks: Vec<Bookmark>,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let chapter = chapter(PROSE, PARAGRAPHS, vec![]);
    let mut book = reader_book("Middlemarch", &chapter, 3);
    if let Some(entry) = book.toc.get_mut(1) {
        entry.offset = chapter.length / 2;
    }
    book.bookmarks = marks;
    let mut backend = two_books();
    backend.reader_settings.page_turn = PageTurn::None;
    let (view, vcx) = open_reader_a11y(cx, backend, book, chapter, 1280., 800.);
    lay_out(&view, vcx);
    (view, vcx)
}

pub fn open_middlemarch_page(
    cx: &mut TestAppContext,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let books = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let (view, vcx) = open_a11y(cx, books, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    settle(vcx);
    (view, vcx)
}

pub fn open_middlemarch_with(
    cx: &mut TestAppContext,
    turn: PageTurn,
    marks: Vec<Bookmark>,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let chapter = chapter(PROSE, PARAGRAPHS, vec![]);
    let mut book = reader_book("Middlemarch", &chapter, 3);
    book.bookmarks = marks;
    let mut backend = two_books();
    backend.reader_settings.page_turn = turn;
    let (view, vcx) = open_reader_a11y(cx, backend, book, chapter, 1280., 800.);
    lay_out(&view, vcx);
    (view, vcx)
}

pub fn open_page(
    cx: &mut TestAppContext,
    books: Fake,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_with(cx, books);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    settle(vcx);
    (view, vcx)
}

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
    cx.update(|cx| ryn_ui::shared::set_backend(backend.clone(), cx));
    let (view, vcx) = open_view(
        cx,
        gpui::size(gpui::px(780.), gpui::px(1000.)),
        true,
        move |window, cx| SettingsWindow::new(backend, tab, window, cx),
    );
    (view, vcx)
}

pub fn open_sync(
    cx: &mut TestAppContext,
    fake: Fake,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_a11y(cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.go(Screen::Sync, cx);
        v.load_device_contents(cx);
    });
    (view, vcx)
}

pub fn open_sync_focused(
    cx: &mut TestAppContext,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_a11y(
        cx,
        sync_fake_with_words(),
        Appearance::default(),
        1280.,
        800.,
    );
    update(&view, vcx, |v, window, cx| {
        v.go(Screen::Sync, cx);
        v.load_device_contents(cx);
        v.focus_sync_screen(window);
    });
    (view, vcx)
}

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
    let (view, vcx) = open_a11y(cx, two_books_counted(), Appearance::default(), 1280., 800.);
    (view, vcx)
}

pub fn open_two_books_with_review(
    cx: &mut TestAppContext,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_a11y(
        cx,
        two_books_review_fake(),
        Appearance::default(),
        1280.,
        800.,
    );
    update(&view, vcx, |v, _, cx| v.load_device_contents(cx));
    (view, vcx)
}

pub fn open_victorian_library(
    cx: &mut TestAppContext,
) -> (gpui::Entity<LibraryWindow>, &mut VisualTestContext) {
    open_with(cx, victorian_library())
}

pub fn open_victorian_shelf(
    cx: &mut TestAppContext,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_a11y(cx, victorian_shelf(), Appearance::default(), 1280., 800.);
    (view, vcx)
}

pub fn open_with(
    cx: &mut TestAppContext,
    books: Fake,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_a11y(cx, books, Appearance::default(), 1280., 800.);
    (view, vcx)
}

pub fn open_highlighted(
    cx: &mut TestAppContext,
    backend: Fake,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let placed = backend.placed_details();
    open_with_highlights(cx, backend, placed)
}

pub fn open_with_highlights(
    cx: &mut TestAppContext,
    backend: Fake,
    highlights: Vec<PlacedHighlight>,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    open_and_lay_out(cx, backend, chapter(PROSE, 40, highlights))
}

/// [`open_highlighted`] with a chapter of five pages: its layout costs a tenth.
pub fn open_short_highlighted(
    cx: &mut TestAppContext,
    backend: Fake,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let placed = backend.placed_details();
    open_short_with_highlights(cx, backend, placed)
}

pub fn open_short_with_highlights(
    cx: &mut TestAppContext,
    backend: Fake,
    highlights: Vec<PlacedHighlight>,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    open_and_lay_out(cx, backend, chapter(PROSE, 10, highlights))
}

fn open_and_lay_out(
    cx: &mut TestAppContext,
    mut backend: Fake,
    chapter: RenderChapter,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let book = reader_book("Middlemarch", &chapter, 3);
    backend.reader_settings.page_turn = PageTurn::None;
    let (view, vcx) = open_reader_a11y(cx, backend, book, chapter, 1280., 800.);
    lay_out(&view, vcx);
    (view, vcx)
}

pub fn open_with_kobo(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_with(cx, kobo_fake());
    update(&view, vcx, |v, _, cx| v.load_device_contents(cx));
    (view, vcx)
}

pub fn tab_into_middlemarch(vcx: &mut VisualTestContext) {
    assert!(tab_to(vcx, "Middlemarch", 60), "Tab reaches Middlemarch");
    press(vcx, "enter");
    settle(vcx);
}

pub fn focus_first_book(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, window, cx| v.focus_search(window, cx));
    press(vcx, "down");
    let book = focused(vcx);
    assert!(
        book.as_ref()
            .is_some_and(|(_, name)| name.contains(", by ")),
        "{book:?}"
    );
}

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

pub fn in_language(code: &str) {
    ryn_text::set_language(ryn_text::Decision {
        language: code.to_owned(),
        wanted: code.to_owned(),
    });
    assert_eq!(ryn_text::language(), code, "the language of this process");
}

/// The font of the tests draws each character 0.6 em wide.
pub fn width_of(text: &str, size: f32) -> f32 {
    text.chars().count() as f32 * 0.6 * size
}

pub fn rect(bounds: Bounds<Pixels>) -> Rect {
    Rect::new(
        f64::from(f(bounds.left())),
        f64::from(f(bounds.top())),
        f64::from(f(bounds.right())),
        f64::from(f(bounds.bottom())),
    )
}

pub fn rect_inside(part: Rect, whole: Rect) -> bool {
    part.x0 >= whole.x0 - 0.5
        && part.x1 <= whole.x1 + 0.5
        && part.y0 >= whole.y0 - 0.5
        && part.y1 <= whole.y1 + 0.5
}

pub fn is_inside(part: Bounds<Pixels>, whole: Bounds<Pixels>) -> bool {
    rect_inside(rect(part), rect(whole))
}
