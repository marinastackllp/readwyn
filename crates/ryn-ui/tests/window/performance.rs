//! The window checks of the speed and the memory: the image caches, large libraries, the
//! idle window, long chapters, far chapters, the switch of libraries, and a book that opens
//! again.

use super::*;

/// True if GPUI's app-wide image cache holds the file. That cache never lets an image go,
/// so a screen that draws a cover or a book picture uses its own cache.
fn in_app_image_cache(cx: &mut AsyncApp, path: &std::path::Path) -> bool {
    let resource = gpui::Resource::Path(path.into());
    cx.update(|cx| !cx.fetch_asset::<gpui::ImgResourceLoader>(&resource).1)
        .unwrap()
}

/// The book screen's cover and the reader's pictures stay out of GPUI's app-wide image
/// cache, so they go when the screen shows another book or the reader closes.
pub(crate) async fn image_cache_checks(
    cx: &mut AsyncApp,
    window: WindowHandle<LibraryWindow>,
    calls: &Arc<FakeBackend>,
) {
    let dir = std::env::temp_dir().join(format!("ryn-window-images-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let cover = dir.join("cover.png");
    let picture = dir.join("picture.png");
    image::RgbaImage::from_pixel(200, 300, image::Rgba([120, 40, 40, 255]))
        .save(&cover)
        .unwrap();
    image::RgbaImage::from_pixel(400, 300, image::Rgba([40, 40, 120, 255]))
        .save(&picture)
        .unwrap();

    window
        .update(cx, |view, _, cx| {
            if let Some(reader) = view.reader.clone() {
                reader.update(cx, |r, cx| r.close(cx));
            }
        })
        .unwrap();
    wait_for(cx, window, "the reader to close", |v| v.reader.is_none()).await;
    for book in calls.books.lock().unwrap().iter_mut() {
        if book.id == BookId(1) {
            book.cover_path = Some(cover.clone());
        }
    }
    window
        .update(cx, |view, _, cx| view.select_book(BookId(1), cx))
        .unwrap();
    wait_for(cx, window, "the cover", |v| {
        v.state
            .book
            .detail
            .as_ref()
            .is_some_and(|d| d.row.cover_path.as_ref() == Some(&cover))
    })
    .await;
    cx.background_executor()
        .timer(Duration::from_millis(800))
        .await;

    *calls.picture.lock().unwrap() = Some(picture.clone());
    window
        .update(cx, |view, window, cx| view.open_reader(window, cx))
        .unwrap();
    wait_reader(cx, window, "the reader", |r| r.layout(0).is_some()).await;
    let end = fake_chapter(1).length - 1;
    with_reader(cx, window, |r, cx| r.go_to(1, end, cx));
    wait_reader(cx, window, "the picture's page", |r| {
        r.layout(1).is_some_and(|l| {
            l.pages
                .get(r.model.place.spread.page)
                .is_some_and(|p| !p.images.is_empty())
                || l.pages
                    .get(r.model.place.spread.page + 1)
                    .is_some_and(|p| !p.images.is_empty())
        })
    })
    .await;
    cx.background_executor()
        .timer(Duration::from_millis(800))
        .await;
    with_reader(cx, window, |r, cx| r.close(cx));
    wait_for(cx, window, "the reader to close", |v| v.reader.is_none()).await;
    *calls.picture.lock().unwrap() = None;

    assert!(
        !in_app_image_cache(cx, &cover),
        "the cover is in the app-wide cache"
    );
    assert!(
        !in_app_image_cache(cx, &picture),
        "the picture is in the app-wide cache"
    );
    std::fs::remove_dir_all(&dir).ok();
}

/// A library of 600 books: the grid and the list build only the books in view, so the
/// covers of the books far below are not loaded.
pub(crate) async fn large_library_checks(
    cx: &mut AsyncApp,
    window: WindowHandle<LibraryWindow>,
    calls: &Arc<FakeBackend>,
) {
    let dir = std::env::temp_dir().join(format!("ryn-window-large-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut png = Vec::new();
    image::RgbaImage::from_pixel(16, 24, image::Rgba([90, 60, 30, 255]))
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
    let books: Vec<BookRow> = (0..600u64)
        .map(|i| {
            let thumb = dir.join(format!("cover-{i}.png"));
            std::fs::write(&thumb, &png).unwrap();
            let mut book = row(1000 + i, &format!("Book {i}"), "An Author", "eng", None);
            if i % 7 == 0 {
                book.status = Some(ReadingStatus::CurrentlyReading);
                book.percent_read = Some(40.);
            }
            book.cover_path = Some(thumb.clone());
            book.thumb_path = Some(thumb);
            book
        })
        .collect();
    // Each probe of the app-wide cache starts a load of its image, so each check probes
    // another book.
    let first = books[0].thumb_path.clone().unwrap();
    let last = books[599].thumb_path.clone().unwrap();
    let next_to_last = books[598].thumb_path.clone().unwrap();
    *calls.books.lock().unwrap() = books;
    let sizes_read = ryn_ui::ui::image_sizes_read();
    window
        .update(cx, |view, _, cx| {
            view.back_to_library(cx);
            view.set_layout(Layout::Grid, cx);
            view.refresh(cx);
        })
        .unwrap();
    wait_for(cx, window, "the large library", |v| {
        v.state.library.rows.len() == 600
    })
    .await;
    cx.background_executor()
        .timer(Duration::from_millis(1000))
        .await;
    // The grid takes each cover's size from its decoded image, not from the file on the
    // main thread.
    assert_eq!(
        ryn_ui::ui::image_sizes_read(),
        sizes_read,
        "the grid read cover files on the main thread"
    );
    let (first_cached, last_cached) = window
        .update(cx, |view, _, cx| {
            (view.cover_cached(&first, cx), view.cover_cached(&last, cx))
        })
        .unwrap();
    assert!(first_cached, "the first cover is not in the grid's cache");
    assert!(
        !last_cached,
        "the grid loaded the cover of the last of 600 books"
    );
    assert!(
        !in_app_image_cache(cx, &first),
        "the grid's cover is in the app-wide cache"
    );
    assert!(
        !in_app_image_cache(cx, &last),
        "the grid loaded the cover of the last of 600 books"
    );

    window
        .update(cx, |view, _, cx| view.set_layout(Layout::List, cx))
        .unwrap();
    wait_for(cx, window, "the list", |v| {
        v.state.library.layout == Layout::List
    })
    .await;
    cx.background_executor()
        .timer(Duration::from_millis(1000))
        .await;
    assert!(
        !in_app_image_cache(cx, &next_to_last),
        "the list loaded the cover of the next-to-last of 600 books"
    );

    let top = |cx: &mut AsyncApp| {
        window
            .update(cx, |view, _, _| {
                let top = view.books_list_top();
                (top.item_ix, f32::from(top.offset_in_item))
            })
            .unwrap()
    };
    let start = top(cx);
    wheel_notch(-3);
    let at_once = top(cx);
    assert_eq!(at_once, start, "the wheel notch moved the list at once");
    let mut seen = vec![start];
    let started = Instant::now();
    while started.elapsed() < Duration::from_millis(600) {
        cx.background_executor()
            .timer(Duration::from_millis(4))
            .await;
        let now = top(cx);
        if seen.last() != Some(&now) {
            seen.push(now);
        }
    }
    assert!(
        seen.len() >= 3,
        "the wheel notch did not move the list through steps: {seen:?}"
    );
    window
        .update(cx, |view, _, cx| view.set_layout(Layout::Grid, cx))
        .unwrap();
    std::fs::remove_dir_all(&dir).ok();
}

/// 600 books with highlights: the book list of the Notebook builds only the books in
/// view, and draws their covers through the window's cover cache, so the covers of the
/// books far below are not loaded and no cover stays in GPUI's app-wide cache.
pub(crate) async fn notebook_list_checks(
    cx: &mut AsyncApp,
    window: WindowHandle<LibraryWindow>,
    calls: &Arc<FakeBackend>,
) {
    let dir = std::env::temp_dir().join(format!("ryn-window-notebook-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut png = Vec::new();
    image::RgbaImage::from_pixel(16, 24, image::Rgba([40, 90, 120, 255]))
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
    let mut books: Vec<BookRow> = (0..600u64)
        .map(|i| {
            let thumb = dir.join(format!("notebook-cover-{i}.png"));
            std::fs::write(&thumb, &png).unwrap();
            let mut book = row(
                3000 + i,
                &format!("Noted book {i}"),
                "An Author",
                "eng",
                None,
            );
            book.highlights = 3;
            book.notes = 1;
            book.thumb_path = Some(thumb);
            book
        })
        .collect();
    let first = books[0].thumb_path.clone().unwrap();
    let last = books[599].thumb_path.clone().unwrap();
    // Books without highlights: the notebook does not list them.
    books.extend((0..20u64).map(|i| {
        let mut book = row(
            3700 + i,
            &format!("Unmarked book {i}"),
            "An Author",
            "eng",
            None,
        );
        book.highlights = 0;
        book
    }));
    let before = std::mem::replace(&mut *calls.books.lock().unwrap(), books);
    let sizes_read = ryn_ui::ui::image_sizes_read();
    window
        .update(cx, |view, window, cx| {
            view.set_notebook_view(NotebookView::Highlights, cx);
            view.go(Screen::Notebook, cx);
            window.refresh();
        })
        .unwrap();
    wait_for(cx, window, "the notebook of 600 books", |v| {
        v.state.notebook.books.len() == 600
    })
    .await;
    cx.background_executor()
        .timer(Duration::from_millis(1000))
        .await;
    // The list takes each cover's size from its decoded image, not from the file on the
    // main thread.
    assert_eq!(
        ryn_ui::ui::image_sizes_read(),
        sizes_read,
        "the notebook read cover files on the main thread"
    );
    let (first_cached, last_cached) = window
        .update(cx, |view, _, cx| {
            (view.cover_cached(&first, cx), view.cover_cached(&last, cx))
        })
        .unwrap();
    assert!(
        first_cached,
        "the first cover of the notebook is not in the window's cover cache"
    );
    assert!(
        !last_cached,
        "the notebook loaded the cover of the last of 600 books"
    );
    // Each probe of the app-wide cache starts a load of its image: probe each once.
    assert!(
        !in_app_image_cache(cx, &first),
        "the notebook's cover is in the app-wide cache"
    );
    assert!(
        !in_app_image_cache(cx, &last),
        "the notebook loaded the cover of the last of 600 books into the app-wide cache"
    );

    let later: Vec<PathBuf> = (20..100)
        .map(|i| dir.join(format!("notebook-cover-{i}.png")))
        .collect();
    for _ in 0..20 {
        wheel_notch_at(-3, Some(300.));
        cx.background_executor()
            .timer(Duration::from_millis(50))
            .await;
    }
    cx.background_executor()
        .timer(Duration::from_millis(1000))
        .await;
    let scrolled = window
        .update(cx, |view, _, cx| {
            later.iter().any(|p| view.cover_cached(p, cx))
        })
        .unwrap();
    assert!(scrolled, "the wheel did not move the book list");

    *calls.books.lock().unwrap() = before;
    window
        .update(cx, |view, _, cx| view.go(Screen::Library, cx))
        .unwrap();
    wait_for(cx, window, "the library", |v| {
        v.state.screen == Screen::Library
    })
    .await;
    std::fs::remove_dir_all(&dir).ok();
}

/// The CPU time of the process, all threads (`ryn_test_rules::cpu`).
fn cpu_time() -> Duration {
    ryn_test_rules::cpu::process_cpu_time()
}

/// A window that shows nothing new stops its frame requests, so it uses almost no CPU.
/// A change after that still draws.
pub(crate) async fn idle_checks(
    cx: &mut AsyncApp,
    window: WindowHandle<LibraryWindow>,
    calls: &Arc<FakeBackend>,
) {
    wait_for(cx, window, "a quiet window", |_| true).await;
    cx.background_executor().timer(Duration::from_secs(2)).await;
    let (cpu, start) = (cpu_time(), Instant::now());
    cx.background_executor().timer(Duration::from_secs(3)).await;
    let percent = (cpu_time() - cpu).as_secs_f64() / start.elapsed().as_secs_f64() * 100.;
    assert!(percent < 0.5, "an idle window uses {percent:.2} % CPU");

    // New books after the window went idle: their covers load only in a drawn frame.
    let dir = std::env::temp_dir().join(format!("ryn-window-idle-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let thumb = dir.join("cover.png");
    image::RgbaImage::from_pixel(16, 24, image::Rgba([30, 90, 60, 255]))
        .save(&thumb)
        .unwrap();
    let mut book = row(5000, "After the pause", "An Author", "eng", None);
    book.cover_path = Some(thumb.clone());
    book.thumb_path = Some(thumb.clone());
    *calls.books.lock().unwrap() = vec![book];
    window.update(cx, |view, _, cx| view.refresh(cx)).unwrap();
    wait_for(cx, window, "the new book", |v| {
        v.state.library.rows.len() == 1
    })
    .await;
    let started = Instant::now();
    loop {
        let drawn = window
            .update(cx, |view, _, cx| view.cover_cached(&thumb, cx))
            .unwrap();
        if drawn {
            break;
        }
        assert!(
            started.elapsed() < Duration::from_secs(3),
            "no frame drew the change after the window went idle"
        );
        cx.background_executor()
            .timer(Duration::from_millis(20))
            .await;
    }
    std::fs::remove_dir_all(&dir).ok();
}

/// A chapter of 20,000 paragraphs: the reader shows its first page at once and lays out
/// the rest in later frames.
pub(crate) async fn long_chapter_checks(
    cx: &mut AsyncApp,
    window: WindowHandle<LibraryWindow>,
    calls: &Arc<FakeBackend>,
) {
    *calls.long_chapter.lock().unwrap() = Some(20_000);
    *calls.position.lock().unwrap() = None;
    window
        .update(cx, |view, _, cx| view.select_book(BookId(1), cx))
        .unwrap();
    wait_for(cx, window, "the book", |v| v.state.book.detail.is_some()).await;
    let started = Instant::now();
    window
        .update(cx, |view, window, cx| view.open_reader(window, cx))
        .unwrap();
    wait_reader(cx, window, "the first page", |r| r.layout(0).is_some()).await;
    let first_page = started.elapsed();
    println!("the first page of a long chapter: {first_page:?}");
    assert!(
        first_page < Duration::from_millis(400),
        "the first page of a long chapter took {first_page:?}"
    );
    let started = Instant::now();
    loop {
        let line = with_reader(cx, window, |r, _| r.page_line()).unwrap_or_default();
        if line.contains(" of ") {
            break;
        }
        assert!(
            started.elapsed() < Duration::from_secs(60),
            "the book was not laid out: {line}"
        );
        cx.background_executor()
            .timer(Duration::from_millis(50))
            .await;
    }
    with_reader(cx, window, |r, cx| r.close(cx));
    wait_for(cx, window, "the reader to close", |v| v.reader.is_none()).await;
    *calls.long_chapter.lock().unwrap() = None;
}

/// A book of 12 chapters: once the whole book is laid out for its page numbers, the
/// reader keeps the pages and the render trees of the chapters near the spread only.
pub(crate) async fn far_chapter_checks(
    cx: &mut AsyncApp,
    window: WindowHandle<LibraryWindow>,
    calls: &Arc<FakeBackend>,
) {
    *calls.chapters.lock().unwrap() = Some(12);
    *calls.position.lock().unwrap() = None;
    window
        .update(cx, |view, _, cx| view.select_book(BookId(1), cx))
        .unwrap();
    wait_for(cx, window, "the book", |v| v.state.book.detail.is_some()).await;
    window
        .update(cx, |view, window, cx| view.open_reader(window, cx))
        .unwrap();
    wait_reader(cx, window, "the first page", |r| r.shows_spread()).await;
    let started = Instant::now();
    loop {
        let line = with_reader(cx, window, |r, _| r.page_line()).unwrap_or_default();
        if line.contains(" of ") {
            break;
        }
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "the book was not laid out: {line}"
        );
        cx.background_executor()
            .timer(Duration::from_millis(50))
            .await;
    }
    let (layouts, chapters) = with_reader(cx, window, |r, _| r.kept_chapters());
    assert!(
        layouts <= 2,
        "the reader keeps the pages of {layouts} chapters"
    );
    assert!(chapters <= 2, "the reader keeps {chapters} render trees");
    with_reader(cx, window, |r, cx| r.go_to(9, 0, cx));
    wait_reader(cx, window, "chapter 10", |r| {
        r.model.place.spread.chapter == 9 && r.shows_spread()
    })
    .await;
    with_reader(cx, window, |r, cx| r.close(cx));
    wait_for(cx, window, "the reader to close", |v| v.reader.is_none()).await;
    *calls.chapters.lock().unwrap() = None;
}

/// A switch to a library lists its books first; the background work of the library (the
/// check for books to convert) waits for the list, so it does not slow the list down.
pub(crate) async fn library_switch_checks(
    cx: &mut AsyncApp,
    window: WindowHandle<LibraryWindow>,
    calls: &Arc<FakeBackend>,
) {
    *calls.list_delay.lock().unwrap() = Duration::from_millis(300);
    calls.calls.lock().unwrap().clear();
    window
        .update(cx, |view, _, cx| {
            view.select_library(LibraryId("main".into()), cx)
        })
        .unwrap();
    let started = Instant::now();
    while !calls.calls.lock().unwrap().iter().any(|c| c == "convert") {
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "no check for books to convert"
        );
        cx.background_executor()
            .timer(Duration::from_millis(20))
            .await;
    }
    *calls.list_delay.lock().unwrap() = Duration::ZERO;
    let log = calls.calls.lock().unwrap().clone();
    let done = log
        .iter()
        .position(|c| c == "list done")
        .unwrap_or(usize::MAX);
    let convert = log.iter().position(|c| c == "convert").unwrap();
    assert!(
        done < convert,
        "the check started before the list ended: {log:?}"
    );
}

/// A book that opens again in the same layout has its page numbers at once: the reader
/// does not lay out the whole book again. The first chapter is long, so a new layout of
/// the book takes seconds.
pub(crate) async fn reopen_checks(
    cx: &mut AsyncApp,
    window: WindowHandle<LibraryWindow>,
    calls: &Arc<FakeBackend>,
) {
    *calls.chapters.lock().unwrap() = Some(3);
    *calls.long_chapter.lock().unwrap() = Some(20_000);
    *calls.position.lock().unwrap() = None;
    window
        .update(cx, |view, _, cx| view.select_book(BookId(1), cx))
        .unwrap();
    wait_for(cx, window, "the book", |v| v.state.book.detail.is_some()).await;
    let open = |cx: &mut AsyncApp| {
        window
            .update(cx, |view, window, cx| view.open_reader(window, cx))
            .unwrap();
    };
    open(cx);
    wait_reader(cx, window, "the first page", |r| r.shows_spread()).await;
    let started = Instant::now();
    let line = loop {
        let line = with_reader(cx, window, |r, _| r.page_line()).unwrap_or_default();
        if line.contains(" of ") {
            break line;
        }
        assert!(
            started.elapsed() < Duration::from_secs(60),
            "the book was not laid out: {line}"
        );
        cx.background_executor()
            .timer(Duration::from_millis(50))
            .await;
    };
    with_reader(cx, window, |r, cx| r.close(cx));
    wait_for(cx, window, "the reader to close", |v| v.reader.is_none()).await;

    *calls.position.lock().unwrap() = None;
    open(cx);
    wait_reader(cx, window, "the first page again", |r| r.shows_spread()).await;
    let again = with_reader(cx, window, |r, _| r.page_line()).unwrap_or_default();
    assert_eq!(again, line, "the page numbers of a book that opens again");

    with_reader(cx, window, |r, cx| r.close(cx));
    wait_for(cx, window, "the reader to close", |v| v.reader.is_none()).await;
    *calls.chapters.lock().unwrap() = None;
    *calls.long_chapter.lock().unwrap() = None;
}
