//! Opens books in the Readwyn reader, page by page, for the readability check of
//! `docs/information/conversion.md`, "Check a converted book": each run's file is
//! added to a library (the app converts it to EPUB 3), and the reader shows its converted
//! EPUB 3 at about 15 % and 55 % of its text.
//!
//! Usage: `read-capture LIST`. Each line of LIST is `NAME<TAB>PATH`. For each page the
//! binary prints `DISPLAY width height`, then `READY n NAME x y width height` with the
//! bounds of the window content, and waits until `/tmp/ryn-read-ack` holds `n`. It prints
//! `DONE` at the end.
//!
//! The binary opens a window. It runs only in the VM, through
//! `tools/readwyn-vm read-capture`.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{
    App, AppContext, AsyncApp, Bounds, WindowBounds, WindowHandle, WindowOptions, point, px, size,
};
use ryn_api::calls::*;
use ryn_api::{Backend, BookId};
use ryn_ui::LibraryWindow;

async fn wait_for(
    cx: &mut AsyncApp,
    window: WindowHandle<LibraryWindow>,
    what: &str,
    done: impl Fn(&LibraryWindow, &App) -> bool,
) -> bool {
    let started = Instant::now();
    loop {
        let ready = window
            .update(cx, |view, _, cx| !view.is_busy() && done(view, cx))
            .expect("the window is open");
        if ready {
            return true;
        }
        if started.elapsed() > Duration::from_secs(120) {
            eprintln!("timed out waiting for {what}");
            return false;
        }
        cx.background_executor()
            .timer(Duration::from_millis(50))
            .await;
    }
}

fn place(lengths: &[u32], fraction: f64) -> (u32, u32) {
    let total: u64 = lengths.iter().map(|l| *l as u64).sum();
    let mut target = (total as f64 * fraction) as u64;
    for (i, &l) in lengths.iter().enumerate() {
        if target < l as u64 {
            return (i as u32, target as u32);
        }
        target -= l as u64;
    }
    (lengths.len().saturating_sub(1) as u32, 0)
}

fn main() {
    if std::env::var_os("RYN_CAPTURE").is_none() {
        eprintln!("this binary opens windows: it runs only in the VM, which sets RYN_CAPTURE");
        return;
    }
    let list = std::env::args().nth(1).expect("usage: read-capture LIST");
    let runs: Vec<(String, PathBuf)> = std::fs::read_to_string(&list)
        .expect("the list")
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .map(|(n, p)| (n.to_owned(), PathBuf::from(p)))
        .collect();
    let home = std::env::temp_dir().join("ryn-read-home");
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(&home).unwrap();
    let core = Arc::new(ryn_core::Core::production(&home).expect("the core"));
    let library = core.create_library("Readability").expect("a library").id;
    let mut books: Vec<(String, BookId)> = Vec::new();
    for (name, path) in &runs {
        match core.add_books(&library, std::slice::from_ref(path)) {
            Ok(report) => {
                let book = report
                    .added
                    .first()
                    .copied()
                    .or_else(|| report.duplicates.first().map(|(_, b)| *b));
                match book {
                    Some(b) => books.push((name.clone(), b)),
                    None => eprintln!("{name}: not added: {:?}", report.failed),
                }
            }
            Err(e) => eprintln!("{name}: {e}"),
        }
    }
    println!("ADDED {}", books.len());
    let backend: Arc<dyn Backend> = core.clone();
    ryn_ui::application().run(move |cx: &mut App| {
        ryn_ui::install(cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                point(px(0.), px(40.)),
                size(px(1280.), px(800.)),
            ))),
            titlebar: Some(ryn_ui::titlebar()),
            ..Default::default()
        };
        let window = cx
            .open_window(options, |window, cx| {
                cx.new(|cx| LibraryWindow::new(backend.clone(), window, cx))
            })
            .expect("the window opens");
        cx.activate(true);
        let core = core.clone();
        cx.spawn(async move |cx| {
            wait_for(cx, window, "the library", |v, _| {
                !v.state.library.rows.is_empty()
            })
            .await;
            let mut n = 0;
            for (name, book) in books {
                let Ok(reader_book) = core.open_reader(&library, book) else {
                    eprintln!("{name}: the reader does not open it");
                    continue;
                };
                window
                    .update(cx, |view, _, cx| view.select_book(book, cx))
                    .unwrap();
                if !wait_for(cx, window, "the book", |v, _| {
                    v.state
                        .book
                        .detail
                        .as_ref()
                        .is_some_and(|d| d.row.id == book)
                })
                .await
                {
                    continue;
                }
                window
                    .update(cx, |view, window, cx| view.open_reader(window, cx))
                    .unwrap();
                if !wait_for(cx, window, "the reader", |v, cx| {
                    v.reader
                        .as_ref()
                        .is_some_and(|r| r.read(cx).layout(0).is_some())
                })
                .await
                {
                    continue;
                }
                let reader = window
                    .update(cx, |v, _, _| v.reader.clone().unwrap())
                    .unwrap();
                for fraction in [0.15, 0.55] {
                    let (chapter, offset) = place(&reader_book.chapter_lengths, fraction);
                    cx.update(|cx| reader.update(cx, |r, cx| r.go_to(chapter, offset, cx)))
                        .unwrap();
                    let laid_out = wait_for(cx, window, "the page", |_, cx| {
                        reader.read(cx).layout(chapter).is_some()
                    })
                    .await;
                    if !laid_out {
                        continue;
                    }
                    cx.background_executor()
                        .timer(Duration::from_millis(900))
                        .await;
                    n += 1;
                    window
                        .update(cx, |_, window, cx| {
                            if let Some(display) = cx.primary_display() {
                                let s = display.bounds().size;
                                println!("DISPLAY {} {}", f32::from(s.width), f32::from(s.height));
                            }
                            let bounds = window.bounds();
                            let content = window.viewport_size();
                            let top = bounds.origin.y + bounds.size.height - content.height;
                            println!(
                                "READY {n} {name}@{} {} {} {} {}",
                                (fraction * 100.0) as u32,
                                f32::from(bounds.origin.x),
                                f32::from(top),
                                f32::from(content.width),
                                f32::from(content.height)
                            );
                        })
                        .unwrap();
                    // The driver captures the screen, then acknowledges.
                    let ack = std::path::Path::new("/tmp/ryn-read-ack");
                    let started = Instant::now();
                    loop {
                        if std::fs::read_to_string(ack).is_ok_and(|s| s.trim() == n.to_string()) {
                            break;
                        }
                        if started.elapsed() > Duration::from_secs(120) {
                            break;
                        }
                        cx.background_executor()
                            .timer(Duration::from_millis(100))
                            .await;
                    }
                }
                cx.update(|cx| reader.update(cx, |r, cx| r.close(cx)))
                    .unwrap();
                wait_for(cx, window, "the reader to close", |v, _| v.reader.is_none()).await;
            }
            println!("DONE");
        })
        .detach();
    });
}
