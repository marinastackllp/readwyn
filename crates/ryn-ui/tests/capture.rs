#[path = "capture_parts/comics.rs"]
mod comics;
#[path = "capture_parts/maths.rs"]
mod maths;
#[path = "capture_parts/readwyn_fonts.rs"]
mod readwyn_fonts;
#[path = "capture_parts/serve.rs"]
mod serve;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::Focusable;
use gpui::{
    App, AppContext, AsyncApp, Bounds, WindowBounds, WindowHandle, WindowOptions, point, px, size,
};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::reader::ReaderView;
use ryn_ui::reader::bookmarks::ContentsTab;
use ryn_ui::window::{Menu, MenuSpot};
use ryn_view::long_tasks::LongTask;
use ryn_view::reader::model::HighlightPopover;
use ryn_view::state::{BookTab, FacetKind, Layout, NotebookView, Screen};

const ADDED_FONT: u64 = 77;

#[path = "capture/stats.rs"]
mod stats_samples;

#[path = "capture/health.rs"]
mod health_samples;

#[path = "capture/series.rs"]
mod series_samples;

#[path = "capture/smart.rs"]
mod smart_samples;

#[path = "capture/listen.rs"]
mod listen_samples;

#[path = "capture/annotations.rs"]
mod annotation_samples;
#[path = "capture/backend_calls.rs"]
mod backend_calls;
#[path = "capture/books.rs"]
mod book_samples;
#[path = "capture/chapters.rs"]
mod chapter_samples;
#[path = "capture/covers.rs"]
mod cover_samples;
#[path = "capture/design_backend.rs"]
mod design_backend;
#[path = "capture/device_import.rs"]
mod device_import;
#[path = "capture/find.rs"]
mod find_samples;
#[path = "capture/library_screens.rs"]
mod library_screens;
#[path = "capture/lookup.rs"]
mod lookup_samples;
#[path = "capture/open_screen.rs"]
mod open_screen;
#[path = "capture/scripts.rs"]
mod scripts;
#[path = "capture/set_up.rs"]
mod set_up;
#[path = "capture/settings.rs"]
mod settings_screens;
#[path = "capture/book_sources.rs"]
mod source_samples;
#[path = "capture/sync.rs"]
mod sync_samples;

use annotation_samples::*;
use book_samples::*;
use chapter_samples::*;
use cover_samples::*;
use design_backend::*;
use find_samples::*;
use library_screens::*;
use lookup_samples::*;
use open_screen::*;
use scripts::*;
use set_up::*;
use settings_screens::*;
use sync_samples::*;

fn stress_title(screen: &str, id: u64) -> Option<&'static str> {
    match (screen, id) {
        ("notebook-long" | "book-long", 1) => Some(LONG_TITLE),
        _ => None,
    }
}

/// Never `None` for `less_motion`: the system of the capture can ask for less motion.
fn board_accessibility(screen: &str) -> ryn_api::Accessibility {
    let on = screen == "settings-accessibility";
    ryn_api::Accessibility {
        less_motion: Some(on),
        shapes: on.then_some(true),
        ..Appearance::default().accessibility
    }
}

fn empty_library(screen: &str) -> bool {
    matches!(
        screen,
        "welcome"
            | "welcome-device"
            | "welcome-import-stopped"
            | "welcome-language-offer"
            | "import"
            | "import-sandbox"
            | "first-run"
    ) || screen.starts_with("introduction-")
}

fn calibre_folder() -> PathBuf {
    std::env::var_os("HOME")
        .map_or_else(|| PathBuf::from("/Users/admin"), PathBuf::from)
        .join("Calibre Library")
}

fn holds_toast(screen: &str) -> bool {
    matches!(
        screen,
        "added"
            | "comic-import-error"
            | "health-small-cover-settled"
            | "notebook-edit"
            | "offline"
            | "sync-done"
            | "sync-kindle-collections-done"
            | "library-file-error"
            | "toast-long"
            | "toast-stack"
            | "library-add-progress"
            | "library-remove-undo"
    ) || source_samples::holds_error(screen)
}

fn no_device(screen: &str) -> bool {
    empty_library(screen) && !matches!(screen, "welcome-device" | "welcome-import-stopped")
        || matches!(screen, "import-progress" | "offline")
        || screen.starts_with("health-")
}

fn stats_sample_screen(screen: &str) -> &str {
    match screen {
        "stats-book-menu" => "stats",
        other => other,
    }
}

fn on_device_screen(screen: &str) -> bool {
    matches!(
        screen,
        "library-on-device" | "library-list-on-device" | "library-device-hints"
    )
}

fn word_point(r: &ReaderView, width: f32, offset: u32) -> (f32, f32) {
    let layout = r.layout(r.model.place.spread.chapter).unwrap();
    for index in 0..r.pages_per_spread() {
        let Some(page) = layout.pages.get(r.model.place.spread.page + index) else {
            continue;
        };
        for line in &page.lines {
            if let Some(f) = line
                .fragments
                .iter()
                .find(|f| f.start <= offset && offset < f.end())
            {
                let (left, top) = r.text_origin(width, index).unwrap();
                return (left + f.x + 14.0, top + line.top + line.height - 6.0);
            }
        }
    }
    panic!("the word is not on the spread");
}

async fn wait_for(
    cx: &mut AsyncApp,
    window: WindowHandle<LibraryWindow>,
    what: &str,
    done: impl Fn(&LibraryWindow, &App) -> bool,
) {
    let started = Instant::now();
    loop {
        let ready = window
            .update(cx, |view, _, cx| !view.is_busy() && done(view, cx))
            .expect("the window is open");
        if ready {
            return;
        }
        assert!(
            started.elapsed() < Duration::from_secs(20),
            "timed out waiting for {what}"
        );
        cx.background_executor()
            .timer(Duration::from_millis(30))
            .await;
    }
}

type Work = Box<dyn FnOnce(&dyn Backend) + Send>;

static RUNNING: std::sync::Mutex<Vec<Work>> = std::sync::Mutex::new(Vec::new());

struct Request {
    dark: bool,
    accent: Accent,
    screen: String,
    book_end: bool,
    quit: bool,
    saving: bool,
    /// The long tasks that run at the quit.
    tasks: &'static [LongTask],
    larger: ryn_api::LargerText,
    window_size: gpui::Size<gpui::Pixels>,
}

impl Request {
    fn new(theme: &str, screen: &str) -> Request {
        let theme = theme.to_owned();
        let screen = screen.to_owned();
        let (scheme, accent) = theme.split_once('-').unwrap_or((theme.as_str(), "cobalt"));
        let dark = match scheme {
            "light" => false,
            "dark" => true,
            other => panic!("unknown scheme {other}"),
        };
        let accent: Accent = serde_json::from_value(serde_json::Value::String(accent.to_owned()))
            .unwrap_or_else(|_| panic!("unknown accent {accent}"));
        let (screen, width, height) = match screen.split_once('@') {
            Some((base, asked)) => {
                let side = |text: &str| text.parse::<f32>().expect("WIDTH or WIDTHxHEIGHT after @");
                let (width, height) = match asked.split_once('x') {
                    Some((width, height)) => (width, Some(side(height))),
                    None => (asked, None),
                };
                (base.to_owned(), Some(side(width)), height)
            }
            None => (screen, None, None),
        };
        let (screen, book_end) = match screen.strip_suffix("-end") {
            Some(base)
                if ["book-", "comic-book", "source-book"]
                    .iter()
                    .any(|page| base.starts_with(page)) =>
            {
                (base.to_owned(), true)
            }
            _ => (screen, false),
        };
        let tasks: &'static [LongTask] = match screen.as_str() {
            "library-task-quit" => &[LongTask::Merge],
            "library-tasks-quit" => &[LongTask::CountWords, LongTask::SyncDevice],
            _ => &[],
        };
        let (screen, quit) = match screen.strip_suffix("-quit") {
            Some("library-task" | "library-tasks") => ("library".to_owned(), true),
            Some(base @ ("import-progress" | "book-highlights")) => (base.to_owned(), true),
            _ => (screen, false),
        };
        let (screen, saving) = match screen.strip_suffix("-saving") {
            Some(base @ "book-highlights") => (base.to_owned(), true),
            _ => (screen, false),
        };
        let mut larger = ryn_api::LargerText::Off;
        let mut screen = screen;
        for (suffix, size) in [
            ("-larger", ryn_api::LargerText::Percent125),
            ("-larger-150", ryn_api::LargerText::Percent150),
            ("-larger-175", ryn_api::LargerText::Percent175),
            ("-larger-200", ryn_api::LargerText::Percent200),
        ] {
            if let Some(base) = screen.strip_suffix(suffix) {
                screen = base.to_owned();
                larger = size;
                break;
            }
        }
        let mut window_size = if screen.ends_with("-narrow")
            || matches!(
                screen.as_str(),
                "libraries-many" | "footnote-long" | "footnote-long-end" | "reader-title-long"
            ) {
            size(px(960.), px(640.))
        } else if screen == "reader-wide" {
            size(px(1920.), px(1000.))
        } else if screen == "reader-contents-narrow-margins" {
            size(px(974.), px(800.))
        } else if screen.starts_with("edit-many")
            || matches!(
                screen.as_str(),
                "edit"
                    | "edit-more"
                    | "edit-section"
                    | "edit-voice"
                    | "edit-spine"
                    | "merge"
                    | "health-edit-details"
                    | "review-to"
            )
        {
            size(px(1280.), px(880.))
        } else if screen == "review-to-adding" {
            size(px(1280.), px(1000.))
        } else if screen == "review" {
            size(px(1280.), px(840.))
        } else if screen == "notebook" {
            size(px(1280.), px(1000.))
        } else if screen == "notebook-edit" {
            size(px(1280.), px(1090.))
        } else if screen == "notebook-words" {
            size(px(1280.), px(870.))
        } else if screen == "offline" {
            size(px(1280.), px(850.))
        } else if screen == "welcome-import-stopped" {
            size(px(1280.), px(940.))
        } else {
            size(px(1280.), px(800.))
        };
        if let Some(width) = width {
            window_size.width = px(width);
        }
        if let Some(height) = height {
            window_size.height = px(height);
        }
        Request {
            dark,
            accent,
            screen,
            book_end,
            quit,
            saving,
            tasks,
            larger,
            window_size,
        }
    }
}

fn main() {
    if std::env::var_os("RYN_CAPTURE").is_none() {
        eprintln!(
            "capture: skipped: this binary opens a window; run it with tools/readwyn-vm capture"
        );
        return;
    }
    let arguments: Vec<String> = std::env::args().collect();
    if arguments.iter().any(|a| a == "--list") {
        return;
    }
    if arguments.get(1).is_some_and(|a| a == "--serve") {
        let Some(control) = arguments.get(2) else {
            eprintln!("usage: capture --serve CONTROL");
            std::process::exit(2);
        };
        serve::run(PathBuf::from(control));
        return;
    }
    let (Some(theme), Some(screen)) = (arguments.get(1).cloned(), arguments.get(2).cloned()) else {
        eprintln!("usage: capture THEME SCREEN | capture --serve CONTROL");
        std::process::exit(2);
    };
    capture_languages(&screen);
    let request = Request::new(&theme, &screen);
    ryn_ui::application().unwrap().run(move |cx: &mut App| {
        ryn_ui::install(cx);
        let backend = Arc::new(DesignBackend::new(&request.screen));
        cx.spawn(async move |cx| {
            let shown = show(cx, &backend, &request).await;
            let (window, overlay) = (shown.window, shown.overlay);
            let screen = &request.screen;
            // On X11 the window manager can move a window after it maps, so print the bounds again.
            // `ryn-vnc capture` takes the last ones.
            if cfg!(target_os = "linux") {
                for _ in 0..6 {
                    cx.background_executor()
                        .timer(Duration::from_millis(500))
                        .await;
                    settle_pointer(cx, window, screen);
                    let _ = window.update(cx, |_, window, _| print_content(window));
                    if let Some(overlay) = overlay {
                        let _ = overlay.update(cx, |_, window, _| print_content(window));
                    }
                }
                // The driver takes the shot some seconds after the last bounds.
                for _ in 0..20 {
                    cx.background_executor()
                        .timer(Duration::from_millis(500))
                        .await;
                    settle_pointer(cx, window, screen);
                }
            }
        })
        .detach();
    });
}

struct Shown {
    window: WindowHandle<LibraryWindow>,
    overlay: Option<gpui::AnyWindowHandle>,
}

async fn show(cx: &mut AsyncApp, backend: &Arc<DesignBackend>, request: &Request) -> Shown {
    let Request {
        dark,
        accent,
        book_end,
        quit,
        saving,
        tasks,
        larger,
        window_size,
        ..
    } = *request;
    let screen = request.screen.clone();
    backend.show(&screen);
    let backend: Arc<dyn Backend> = backend.clone();
    let window = cx
        .update(|cx| {
            ryn_ui::theme::activate(dark, accent, cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                    point(px(0.), px(40.)),
                    window_size,
                ))),
                titlebar: Some(ryn_ui::titlebar()),
                window_decorations: ryn_ui::chrome::decorations(),
                app_id: ryn_ui::chrome::app_id(),
                ..Default::default()
            };
            let window = cx
                .open_window(options, |window, cx| {
                    cx.new(|cx| LibraryWindow::new(backend, window, cx))
                })
                .expect("the window opens");
            cx.activate(true);
            window
        })
        .expect("the app runs");
    wait_for(cx, window, "the library", |v, _| {
        if empty_library(&screen) {
            return v.state.library.loaded;
        }
        let books = match screen.as_str() {
            "import-progress" => 6,
            "added" => 12,
            "comic-import-error" => 11,
            "library-filter-genre" => 7,
            s if smart_samples::is_filter_screen(s) => 7,
            "library-sort-author" | "group-series-list" => 10,
            _ => 12,
        };
        v.state.library.rows.len() == books
            && (v.state.sync.device_contents.is_some()
                || matches!(screen.as_str(), "sync-access" | "sync-none")
                || mtp_blocked_screen(&screen)
                || no_device(&screen))
    })
    .await;
    window
        .update(cx, |view, window, cx| {
            set_up_screen(view, window, cx, &screen, dark, accent, larger)
        })
        .unwrap();
    match screen.as_str() {
        "health-merge" | "health-merge-progress" | "health-fix-case" | "health-one-name" => {
            wait_for(cx, window, "the panel", |v, _| {
                v.state.health.health.is_some()
                    && (screen.starts_with("health-merge") || v.state.health.findings.is_some())
            })
            .await;
            window
                .update(cx, |view, _, cx| match screen.as_str() {
                    "health-merge" | "health-merge-progress" => view.open_duplicate_merge(0, cx),
                    "health-fix-case" => view.open_fix(health::FixRequest::Case { book: None }, cx),
                    _ => view.open_fix(
                        health::FixRequest::OneName {
                            book: BookId(32),
                            keep: None,
                        },
                        cx,
                    ),
                })
                .unwrap();
            wait_for(cx, window, "the sheet", |v, _| {
                match &v.state.health.sheet {
                    Some(ryn_view::health::HealthSheet::Merge(m)) => m.plan.is_some(),
                    Some(ryn_view::health::HealthSheet::Fix(f)) => f.preview.is_some(),
                    None => false,
                }
            })
            .await;
            if screen == "health-fix-case" {
                window
                    .update(cx, |view, _, cx| view.toggle_fix_change(2, cx))
                    .unwrap();
            }
        }
        "health-duplicates"
        | "health-checks"
        | "health-checks-not-read"
        | "health-small-cover-fetch"
        | "health-small-cover-running"
        | "health-missing-fetch"
        | "health-missing-running"
        | "health-missing-found"
        | "health-missing-none"
        | "health-missing-review" => {
            wait_for(cx, window, "the panel", |v, _| {
                v.state.health.health.is_some() && v.state.health.findings.is_some()
            })
            .await;
        }
        "health-checks-ignored" => {
            wait_for(cx, window, "the panel", |v, _| {
                v.state.health.health.is_some() && v.state.health.findings.is_some()
            })
            .await;
            window
                .update(cx, |view, _, cx| view.toggle_ignored_findings(cx))
                .unwrap();
            // In a translation the findings above can push the first ignored one under the end of
            // the window.
            for _ in 0..10 {
                cx.background_executor()
                    .timer(Duration::from_millis(50))
                    .await;
                window
                    .update(cx, |view, _, cx| {
                        if view.reveal_ignored_findings() {
                            cx.notify();
                        }
                    })
                    .unwrap();
            }
        }
        "health-edit-details" => {
            wait_for(cx, window, "the panel", |v, _| {
                v.state.health.health.is_some() && v.state.health.findings.is_some()
            })
            .await;
            window
                .update(cx, |view, window, cx| {
                    view.edit_from_health(BookId(8), ryn_view::health::EditFrom::Plain, window, cx)
                })
                .unwrap();
            wait_for(cx, window, "the sheet", |v, _| v.edit_open()).await;
            window
                .update(cx, |view, _, cx| {
                    let form = view.edit_form_mut().unwrap();
                    form.values.description =
                        "Victor Frankenstein builds a creature from dead matter and gives it life."
                            .into();
                    view.edit_changed(cx);
                })
                .unwrap();
        }
        "health-small-cover-settled" => {
            wait_for(cx, window, "the panel", |v, _| {
                v.state.health.health.is_some() && v.state.health.findings.is_some()
            })
            .await;
            window
                .update(cx, |view, window, cx| {
                    view.edit_from_health(
                        BookId(1),
                        ryn_view::health::EditFrom::FetchCover,
                        window,
                        cx,
                    )
                })
                .unwrap();
            wait_for(cx, window, "the toast", |v, _| {
                v.state.notices.message.as_deref() == Some(ryn_view::health::no_taller_cover())
            })
            .await;
        }
        _ => {}
    }
    let mut overlay: Option<gpui::AnyWindowHandle> = None;
    match screen.as_str() {
        other if comics::opens_reader(other) => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
            let private = screen == "comic-bookmarks-private";
            window
                .update(cx, |view, _, cx| view.open_reader_as(private, cx))
                .unwrap();
            wait_for(cx, window, "the comic", |v, _| v.comic.is_some()).await;
            window
                .update(cx, |view, _, cx| {
                    let comic = view.comic.clone().unwrap();
                    comic.update(cx, |comic, cx| match screen.as_str() {
                        "comic-fit-width" => comic.set_fit(ryn_view::comic::layout::Fit::Width, cx),
                        "comic-zoom" => comic.set_zoom(1.5, cx),
                        "comic-error" => comic.show_notice(
                            ryn_view::reader::source::Notice::failure(
                                ryn_api::fault::Fault::ReadOnly.message(),
                            ),
                            cx,
                        ),
                        "comic-full-screen" => {
                            let _ = comic.full_screen.state.toggle(false);
                            cx.notify();
                        }
                        other if comics::shows_bookmarks(other) => {
                            comic.toggle_bookmarks(cx);
                            if other == "comic-bookmarks-remove" {
                                comic.show_remove("page-2", cx);
                            }
                        }
                        _ => {}
                    });
                })
                .unwrap();
            wait_for(cx, window, "the pages", |v, cx| {
                v.comic
                    .as_ref()
                    .is_some_and(|c| c.read(cx).pages_ready() && c.read(cx).bookmark_pages_ready())
            })
            .await;
            if comics::shows_bookmarks(&screen) {
                // The pages of the rows decode after they extract.
                cx.background_executor()
                    .timer(Duration::from_millis(800))
                    .await;
            }
        }
        "comic-book" => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
        }
        "comic-book-details" => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
            window
                .update(cx, |view, window, cx| {
                    view.set_book_tab(BookTab::Details, window, cx)
                })
                .unwrap();
            if book_end {
                cx.background_executor()
                    .timer(Duration::from_millis(500))
                    .await;
                window
                    .update(cx, |view, _, cx| {
                        view.scroll_book_to_end();
                        cx.notify();
                    })
                    .unwrap();
            }
        }
        other if source_samples::is_source_screen(other) => {
            source_samples::open(cx, window, other, book_end).await
        }
        other if other.starts_with("stats") => {
            wait_for(cx, window, "the stats", |v, _| {
                v.state.stats.stats.is_some()
            })
            .await;
            if other == "stats-book-menu" {
                window
                    .update(cx, |view, _, cx| {
                        let first = view
                            .state
                            .stats
                            .stats
                            .as_ref()
                            .and_then(|s| s.finished.first())
                            .map(|b| b.row.id);
                        if let Some(book) = first {
                            view.open_book_menu_over_stats(book, 0, cx);
                        }
                    })
                    .unwrap();
                wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
                cx.background_executor()
                    .timer(Duration::from_millis(300))
                    .await;
                window
                    .update(cx, |view, _, cx| view.open_more_status(cx))
                    .unwrap();
            }
            if other.ends_with("-end") {
                cx.background_executor()
                    .timer(Duration::from_millis(500))
                    .await;
                window
                    .update(cx, |view, _, cx| {
                        view.scroll_stats_to_end();
                        cx.notify();
                    })
                    .unwrap();
            }
        }
        other if stats_samples::story_screen(other).is_some() => {
            let (pick, moment) = stats_samples::story_screen(other).unwrap();
            wait_for(cx, window, "the story", |v, _| {
                v.state
                    .stats
                    .story
                    .as_ref()
                    .is_some_and(|s| s.review.is_some())
            })
            .await;
            window
                .update(cx, |view, _, cx| {
                    view.stop_story_clock();
                    if let Some(story) = view.state.stats.story.as_mut() {
                        use ryn_view::stats::{self as v, StoryCard};
                        let cards = story.cards();
                        let index = match pick {
                            stats_samples::StoryPick::Index(i) => i,
                            stats_samples::StoryPick::Last => cards.len() - 1,
                            stats_samples::StoryPick::Kind(is) => cards
                                .iter()
                                .position(|c| matches!(c, StoryCard::Review(r) if is(r)))
                                .expect("the card of the screen"),
                        };
                        let shown = match (cards.get(index), moment) {
                            (Some(StoryCard::Shelf(_)), stats_samples::StoryMoment::Breath) => {
                                Duration::from_millis(2500)
                            }
                            (Some(StoryCard::Shelf(shelf)), stats_samples::StoryMoment::Glide) => {
                                v::BREATH_TIME + v::ShelfTimes::of(shelf).glide / 10
                            }
                            (Some(StoryCard::Shelf(shelf)), _) => {
                                v::ShelfTimes::of(shelf).total() - Duration::from_secs(1)
                            }
                            (Some(StoryCard::Framing(_)), _) => {
                                v::FRAMING_TIME - Duration::from_millis(500)
                            }
                            _ => v::CARD_TIME / 2,
                        };
                        story.index = index;
                        story.play.shown = shown;
                    }
                    if moment == stats_samples::StoryMoment::MusicOpen {
                        view.open_story_pill();
                    }
                    cx.notify();
                })
                .unwrap();
        }
        "library-card" | "library-year-row" => {
            wait_for(cx, window, "the card", |v, _| v.state.stats.card.is_some()).await;
        }
        "drop" | "drop-skip" | "drop-refused" => {
            wait_for(cx, window, "the drop overlay", |v, _| v.drop_open()).await;
        }
        "dropped" => {
            wait_for(cx, window, "the drop overlay", |v, _| v.drop_open()).await;
            window
                .update(cx, |view, window, cx| {
                    view.drop_files(window, cx);
                    view.drag_exited(cx);
                })
                .unwrap();
            wait_for(cx, window, "the dropped books", |v, _| {
                !v.pulsing().is_empty()
            })
            .await;
        }
        "review" => {
            wait_for(cx, window, "the review", |v, _| {
                v.state.sync.dialog.is_some()
            })
            .await;
        }
        "review-long" | "review-to" | "review-to-adding" | "review-kindle-collections" => {
            wait_for(cx, window, "the review", |v, _| {
                v.state.sync.dialog.is_some()
            })
            .await;
        }
        "review-to-shelf" => {
            wait_for(cx, window, "the review", |v, _| {
                v.state.sync.dialog.is_some()
            })
            .await;
            cx.background_executor()
                .timer(Duration::from_millis(500))
                .await;
            window
                .update(cx, |view, _, cx| {
                    view.scroll_review_to_end();
                    cx.notify();
                })
                .unwrap();
        }
        "service-review" | "service-review-from" | "service-syncing" | "service-done" => {
            wait_for(cx, window, "the review of the sync", |v, _| {
                v.state
                    .sync
                    .service_review
                    .as_ref()
                    .is_some_and(|r| !r.is_fetching())
            })
            .await;
            let from = screen == "service-review-from";
            let sync = matches!(screen.as_str(), "service-syncing" | "service-done");
            let done = screen == "service-done";
            window
                .update(cx, |view, _, cx| {
                    if let Some(review) = &mut view.state.sync.service_review {
                        review.toggle_book(BookId(4));
                        review.toggle_change(BookId(7), &ryn_api::ServiceField::Rating);
                        if from {
                            review.tab = ryn_view::sync::ServiceTab::FromService;
                        }
                    }
                    let request = sync.then(|| view.state.sync.service_sync_request());
                    if done && let Some(request) = request.flatten() {
                        view.state
                            .apply_service_sync(request.seq, service_sync_report_sample());
                    }
                    cx.notify();
                })
                .unwrap();
        }
        "goodreads-import-not-export"
        | "goodreads-import-review"
        | "goodreads-import-nothing"
        | "goodreads-import-done" => {
            wait_for(cx, window, "the plan of the export", |v, _| {
                v.state.sync.service_review.as_ref().is_some_and(|r| {
                    !r.is_fetching() || r.import.as_ref().is_some_and(|i| i.error.is_some())
                })
            })
            .await;
            if screen == "goodreads-import-done" {
                window
                    .update(cx, |view, _, cx| view.import_goodreads_review(cx))
                    .unwrap();
                wait_for(cx, window, "the summary of the import", |v, _| {
                    v.state.sync.service_review.as_ref().is_some_and(|r| {
                        matches!(
                            r.phase,
                            ryn_view::sync::service_review::ServicePhase::Done(_)
                        )
                    })
                })
                .await;
            }
        }
        "sync-kobo-unknown-end" | "sync-no-key" => {
            cx.background_executor()
                .timer(Duration::from_millis(500))
                .await;
            window
                .update(cx, |view, _, cx| {
                    view.scroll_sync_to_end();
                    cx.notify();
                })
                .unwrap();
        }
        "sync-kindle-collections-done" => {
            wait_for(cx, window, "the review", |v, _| {
                v.state.sync.dialog.is_some()
            })
            .await;
            window
                .update(cx, |view, window, cx| view.apply_sync(window, cx))
                .unwrap();
            wait_for(cx, window, "the applied sync", |v, _| {
                v.state.sync.last.is_some() && v.state.notices.busy.is_none()
            })
            .await;
        }
        "sync-done" => {
            wait_for(cx, window, "the review", |v, _| {
                v.state.sync.dialog.is_some()
            })
            .await;
            window
                .update(cx, |view, window, cx| view.apply_sync(window, cx))
                .unwrap();
            wait_for(cx, window, "the applied sync", |v, _| {
                v.state.sync.last.is_some() && v.state.notices.busy.is_none()
            })
            .await;
        }
        "sync-eject" => {
            window
                .update(cx, |view, window, cx| view.eject_device(window, cx))
                .unwrap();
        }
        "sync-rename" => {
            wait_for(cx, window, "the record of the device", |v, _| {
                v.state.sync.rename_target().is_some()
            })
            .await;
            window
                .update(cx, |view, window, cx| view.start_device_rename(window, cx))
                .unwrap();
        }
        "library-device-menu" => {
            wait_for(cx, window, "the counts", |v, _| {
                v.state.sync.counts.is_some()
            })
            .await;
            window
                .update(cx, |view, _, cx| view.toggle_menu(Menu::Device, cx))
                .unwrap();
        }
        "book-sent-eject" => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
            window
                .update(cx, |view, _, cx| {
                    view.sent_to_device(SendReport {
                        copied: vec![BookId(1)],
                        ..Default::default()
                    });
                    cx.notify();
                })
                .unwrap();
        }
        "book-long" | "book-details-long" | "book-highlights-long" => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
            let tab = match screen.as_str() {
                "book-details-long" => BookTab::Details,
                "book-highlights-long" => BookTab::Highlights,
                _ => BookTab::Overview,
            };
            window
                .update(cx, |view, window, cx| view.set_book_tab(tab, window, cx))
                .unwrap();
            if screen == "book-details-long" || book_end {
                cx.background_executor()
                    .timer(Duration::from_millis(500))
                    .await;
                window
                    .update(cx, |view, _, cx| {
                        view.scroll_book_to_end();
                        cx.notify();
                    })
                    .unwrap();
            }
        }
        "edit-voice-none" | "edit-long" | "edit-authors-many" | "edit-description-end" => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
            window
                .update(cx, |view, window, cx| {
                    view.open_edit(window, cx);
                    let field = match screen.as_str() {
                        "edit-long" => Some("title"),
                        "edit-authors-many" => Some("authors"),
                        "edit-description-end" => Some("description"),
                        _ => None,
                    };
                    if let Some(field) = field {
                        let input = view.edit_input(field).unwrap();
                        if field == "authors" {
                            input.update(cx, |input, cx| input.set_text("Kal", cx));
                        }
                        window.focus(&input.focus_handle(cx));
                    }
                })
                .unwrap();
            if screen == "edit-description-end" {
                cx.background_executor()
                    .timer(Duration::from_millis(500))
                    .await;
                window
                    .update(cx, |_, window, cx| {
                        window.dispatch_action(Box::new(ryn_ui::input::DocumentEnd), cx)
                    })
                    .unwrap();
            }
        }
        "notebook-words-long" => {
            wait_for(cx, window, "the words", |v, _| {
                v.state.notebook.words.is_some()
            })
            .await;
            window
                .update(cx, |view, _, cx| view.hover_word(Some(0), cx))
                .unwrap();
        }
        "notebook-words" => {
            wait_for(cx, window, "the words", |v, _| {
                v.state.notebook.words.is_some()
            })
            .await;
            window
                .update(cx, |view, _, cx| {
                    view.toggle_word_group("perfunctory", cx);
                    view.hover_word(Some(2), cx);
                })
                .unwrap();
        }
        "words-empty" => {
            wait_for(cx, window, "the words", |v, _| {
                v.state.notebook.words.is_some()
            })
            .await;
        }
        "notebook-context" => {
            wait_for(cx, window, "the notebook", |v, _| {
                v.annotation_input(1).is_some()
            })
            .await;
            window
                .update(cx, |view, _, cx| view.toggle_context(0, cx))
                .unwrap();
        }
        "notebook-edit" => {
            wait_for(cx, window, "the notebook", |v, _| {
                v.annotation_input(5).is_some()
            })
            .await;
            window
                .update(cx, |view, window, cx| {
                    view.delete_annotation_in(5, window, cx)
                })
                .unwrap();
            wait_for(cx, window, "the delete", |v, _| {
                v.state
                    .book
                    .dialog_annotation(5)
                    .is_none_or(|a| a.id != "gone")
                    && v.state.notices.message.is_some()
            })
            .await;
            window
                        .update(cx, |view, window, cx| {
                            view.edit_annotation(1, window, cx);
                            let editor = view.annotation_editor(1).unwrap();
                            editor.update(cx, |input, cx| {
                                input.set_text(
                                    "The joke lands harder on the second read. Book club: start here, then the Finale.",
                                    cx,
                                )
                            });
                            view.hover_highlight(Some(3), cx);
                        })
                        .unwrap();
        }
        "notebook-search" => {
            wait_for(cx, window, "the notebook", |v, _| {
                v.annotation_input(2).is_some()
            })
            .await;
            window
                .update(cx, |view, _, cx| view.set_notebook_query("dorothea", cx))
                .unwrap();
        }
        "book-highlights" | "book-highlights-export" | "book-highlights-colour" => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
            window
                .update(cx, |view, window, cx| {
                    view.set_book_tab(BookTab::Highlights, window, cx);
                    view.hover_highlight(Some(2), cx);
                    match screen.as_str() {
                        "book-highlights-export" => view.toggle_menu(Menu::NotebookExport, cx),
                        "book-highlights-colour" => view.toggle_menu(Menu::HighlightColour(2), cx),
                        _ => {}
                    }
                })
                .unwrap();
        }
        s if smart_samples::is_sheet_screen(s) => {
            wait_for(cx, window, "the count", |v, _| {
                v.smart_form()
                    .is_some_and(|f| f.panel().title != "Counting…")
            })
            .await;
        }
        "notebook" | "notebook-long" => {
            wait_for(cx, window, "the notebook", |v, _| {
                v.annotation_input(2).is_some()
            })
            .await;
            if screen == "notebook" {
                window
                    .update(cx, |view, _, cx| view.hover_highlight(Some(1), cx))
                    .unwrap();
            }
        }
        _ => open_book_screen(cx, window, &screen, book_end, &mut overlay).await,
    }
    if quit {
        let list = cx.update(ryn_ui::shared::long_tasks).unwrap();
        // The tasks run until the next capture of a quit in this process.
        let works = tasks
            .iter()
            .map(|task| list.during(*task, Computer::default(), |_| ()));
        let works = works.map(|work| Box::new(work) as Work).collect();
        *RUNNING.lock().unwrap() = works;
        window
            .update(cx, |view, window, cx| {
                if let Some(status) = view.state.server.status.as_mut() {
                    status.background = false;
                }
                if screen == "book-highlights" {
                    view.edit_annotation(1, window, cx);
                    let editor = view.annotation_editor(1).unwrap();
                    editor.update(cx, |input, cx| input.set_text("Start here.", cx));
                }
                assert!(!view.close_may_go_on(window, cx), "the quit did not ask");
            })
            .unwrap();
    }
    if saving {
        window
            .update(cx, |view, _, cx| {
                view.state.quit.saving = true;
                cx.notify();
            })
            .unwrap();
    }
    // From 150 %, the least window size grows past 1280 × 800 on the display of the VM. The boards
    // show 1280 × 800.
    if larger > ryn_api::LargerText::Percent125 {
        cx.background_executor()
            .timer(Duration::from_millis(300))
            .await;
        window
            .update(cx, |_, window, _| {
                window.set_min_size(window_size);
                window.resize(window_size);
            })
            .unwrap();
        // On X11 a resize gives a wrong origin. A request of the same size gives the true one.
        cx.background_executor()
            .timer(Duration::from_millis(500))
            .await;
        window
            .update(cx, |_, window, _| window.resize(window_size))
            .unwrap();
        source_samples::show_place(cx, window, &screen, book_end).await;
        if let Some(overlay) = overlay {
            let width = match larger {
                ryn_api::LargerText::Percent175 => Some(694. * 1.75),
                ryn_api::LargerText::Percent200 => Some(608. * 2.),
                _ => None,
            };
            if let Some(width) = width {
                overlay
                    .update(cx, |_, window, _| {
                        let height = window.bounds().size.height;
                        let size = size(px(width), height);
                        window.set_min_size(size);
                        window.resize(size);
                    })
                    .unwrap();
            }
        }
    }
    cx.background_executor()
        .timer(Duration::from_millis(1500))
        .await;
    settle_pointer(cx, window, &screen);
    window
        .update(cx, |view, window, cx| {
            if let Some(display) = cx.primary_display() {
                let screen = display.bounds().size;
                println!(
                    "DISPLAY {} {}",
                    f32::from(screen.width),
                    f32::from(screen.height)
                );
            }
            if let Some(reader) = view.reader.clone() {
                let (popover, menu) = reader.read(cx).lookup_bounds();
                if let Some(b) = popover.or(menu) {
                    println!(
                        "POPOVER {} {} {} {}",
                        f32::from(b.origin.x),
                        f32::from(b.origin.y),
                        f32::from(b.size.width),
                        f32::from(b.size.height)
                    );
                }
            }
            print_content(window);
        })
        .unwrap();
    // Print this last: the capture takes the last `CONTENT` line.
    if let Some(overlay) = overlay {
        overlay
            .update(cx, |_, window, _| print_content(window))
            .unwrap();
    }
    Shown { window, overlay }
}

/// The window manager can move the window under the resting pointer after GPUI saw it. GPUI then
/// draws the hover of a wrong row or tile.
fn pointer_spot(screen: &str, viewport: gpui::Size<gpui::Pixels>) -> gpui::Point<gpui::Pixels> {
    match screen {
        "library-on-device" => point(px(842.), px(224.)),
        "library-list-on-device" => point(px(1000.), px(486.)),
        _ => source_samples::pointer(screen, viewport).unwrap_or(point(px(-100.), px(-100.))),
    }
}

/// The reader, the comic reader, and the 3D library get no move: it shows the bars or turns the
/// view.
fn settle_pointer(cx: &mut AsyncApp, window: WindowHandle<LibraryWindow>, screen: &str) {
    let library = window
        .update(cx, |view, _, _| {
            view.reader.is_none() && view.comic.is_none() && view.library3d.is_none()
        })
        .unwrap_or(false);
    if !library {
        return;
    }
    let _ = cx.update_window(window.into(), |_, window, cx| {
        // An event of the platform has the points of the window, not of the zoomed content.
        let spot = pointer_spot(screen, window.viewport_size()) * window.zoom();
        window.dispatch_event(
            gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
                position: spot,
                pressed_button: None,
                modifiers: gpui::Modifiers::default(),
            }),
            cx,
        );
    });
    let toast = holds_toast(screen);
    let _ = window.update(cx, |view, _, cx| {
        view.desk.toast_hovered.set(toast);
        cx.notify();
    });
}

/// The capture drivers read this line.
fn print_content(window: &gpui::Window) {
    let [x, y, width, height] = content_bounds(window);
    println!("CONTENT {x} {y} {width} {height}");
}

fn content_bounds(window: &gpui::Window) -> [f32; 4] {
    let bounds = window.bounds();
    // The viewport is in units of the content: "Larger text" divides it by the zoom.
    let zoom = window.zoom();
    let viewport = window.viewport_size();
    let content = gpui::size(viewport.width * zoom, viewport.height * zoom);
    let top = bounds.origin.y + bounds.size.height - content.height;
    [
        f32::from(bounds.origin.x),
        f32::from(top),
        f32::from(content.width),
        f32::from(content.height),
    ]
}
