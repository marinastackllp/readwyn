use super::*;

pub(crate) fn set_up_screen(
    view: &mut LibraryWindow,
    window: &mut gpui::Window,
    cx: &mut gpui::Context<LibraryWindow>,
    screen: &str,
    dark: bool,
    accent: Accent,
    larger: ryn_api::LargerText,
) {
    view.set_appearance(
        Appearance {
            scheme: if dark { Scheme::Dark } else { Scheme::Light },
            accent,
            accessibility: ryn_api::Accessibility {
                stronger_contrast: (screen == "library-3d-keyboard-strong").then_some(true),
                larger_text: larger,
                ..board_accessibility(screen)
            },
            ..Appearance::default()
        },
        cx,
    );
    view.desk.toast_hovered.set(holds_toast(screen));
    match screen {
        "library" | "library-strips" | "update-app" | "update-server" | "crash-report" => {}
        "library-narrow" => {}
        "library-sidebar" => view.desk.sidebar_open = true,
        "library-filter" => {
            view.toggle_facet(FacetKind::Shelf, "Victorian", cx);
            view.toggle_facet(FacetKind::Author, "George Eliot", cx);
            view.toggle_menu(Menu::Filter, cx);
        }
        "library-filter-long" => view.toggle_menu(Menu::Filter, cx),
        "library-add-menu" => view.toggle_menu(Menu::AddBooks, cx),
        "library-book-menu" => view.open_book_menu(BookId(1), MenuSpot::Pointer(330, 210), cx),
        "library-filter-smart" | "library-filter-smart-guest" => {
            view.toggle_facet(FacetKind::SmartShelf, "short", cx);
            view.toggle_menu(Menu::Filter, cx);
        }
        "library-filter-no-shelves" => view.toggle_menu(Menu::Filter, cx),
        s if smart_samples::is_sheet_screen(s) => {
            view.open_smart_form(smart_samples::form(s), cx);
            if s == "smart-shelf-rules" {
                view.toggle_menu(Menu::SmartField(1), cx);
            }
            if matches!(s, "smart-shelf-delete" | "smart-shelf-hand-delete") {
                view.ask_delete_smart_shelf(true, window, cx);
            }
        }
        "library-list" => {
            view.set_layout(Layout::List, cx);
            view.toggle_menu(Menu::Sort, cx);
        }
        "library-on-device" => view.desk.hovered_book = Some(BookId(4)),
        "library-list-on-device" => {
            view.set_layout(Layout::List, cx);
            view.desk.hovered_book = Some(BookId(4));
        }
        "library-filter-genre" => {
            view.toggle_facet(FacetKind::Genre, "literary-fiction", cx);
            view.toggle_facet(FacetKind::Tag, "19th century", cx);
            view.toggle_menu(Menu::Filter, cx);
        }
        "library-sort-author" => {
            view.set_layout(Layout::List, cx);
            view.sort_by(SortKey::Author, cx);
            view.toggle_menu(Menu::Sort, cx);
        }
        "group-series" => {
            view.set_group_series(true, cx);
            view.toggle_menu(Menu::Sort, cx);
        }
        "group-series-drawn" => view.set_group_series(true, cx),
        "group-series-list" => {
            view.set_group_series(true, cx);
            view.set_layout(Layout::List, cx);
        }
        "series" | "series-done" => {
            view.set_group_series(true, cx);
            view.open_series(series_samples::BARSETSHIRE, cx);
        }
        "series-start" => {
            view.set_group_series(true, cx);
            view.open_series(series_samples::EARTHSEA, cx);
        }
        "libraries-many" => view.toggle_menu(Menu::Libraries, cx),
        "toast-long" => {
            view.state.notices.message = Some(ryn_text::text!(
                "core-open-unreadable",
                name = "The Complete Works of an Author with a Very Long Name, Volume One of Twelve.epub"
            ));
            view.state.notices.is_error = true;
        }
        "library-remove-undo" => {
            view.hold_book_removal(BookId(1), cx);
            view.hover_held_toasts();
        }
        "toast-stack" => {
            view.hold_book_removal(BookId(1), cx);
            view.hover_held_toasts();
            let added = ryn_text::text!("import-added", count = 2);
            view.state.checked(added);
            cx.notify();
        }
        "book"
        | "book-menu"
        | "book-menu-rest-status"
        | "book-menu-rest-aim"
        | "book-menu-rest-rating"
        | "book-menu-rest-page"
        | "book-menu-rest-typing"
        | "edit"
        | "edit-more"
        | "edit-cover"
        | "edit-voice"
        | "book-details-long"
        | "book-long"
        | "book-highlights-long"
        | "edit-voice-none"
        | "edit-long"
        | "edit-authors-many"
        | "edit-description-end"
        | "book-review"
        | "book-details"
        | "book-status"
        | "book-remove"
        | "book-remove-device"
        | "book-send-again"
        | "edit-fetched"
        | "edit-fetched-end"
        | "book-menu-send-progress"
        | "book-menu-send-progress-off"
        | "book-send-progress"
        | "edit-discard"
        | "edit-section"
        | "edit-section-closed"
        | "edit-spine"
        | "book-accessibility"
        | "book-accessibility-none" => view.select_book(BookId(1), cx),
        "edit-authors" => view.select_book(BookId(3), cx),
        "book-menu-shelf" | "book-menu-rating" | "book-status-reread" | "book-reread" => {
            view.select_book(BookId(1), cx)
        }
        "book-rating-refused" => view.select_book(BookId(1), cx),
        "library-book-menu-key" => {}
        "library-list-book-menu" => view.set_layout(Layout::List, cx),
        "library-device-menu" | "library-device-hints" => {}
        "book-sent-eject" => view.select_book(BookId(1), cx),
        "book-loading" | "book-loading-skeleton" => {
            if screen == "book-loading" {
                view.set_skeleton_delay(Duration::from_secs(3600));
            }
            HOLD_DETAIL.store(true, std::sync::atomic::Ordering::SeqCst);
            // The start of the window can have loaded the detail of the book already.
            view.state.book.detail = None;
            view.select_book(BookId(1), cx);
        }
        "library-add-progress" => {
            let home = LibraryId("home".into());
            view.state.notices.busy = Some(ryn_text::text!("import-adding-books").to_owned());
            view.state.begin_add(&home);
            if let Some(poll) = view.state.add_poll() {
                view.state.apply_add_progress(
                    &poll,
                    Some(AddProgress {
                        done: 2,
                        total: 12,
                        step: AddStep::Reading,
                    }),
                );
            }
            cx.notify();
        }
        "sync-rename" => view.go(Screen::Sync, cx),
        "sync"
        | "sync-no-key"
        | "sync-none-shared"
        | "sync-adding"
        | "sync-access"
        | "sync-none"
        | "sync-eject"
        | "sync-kindle"
        | "sync-kobo-unknown"
        | "sync-kobo-unknown-end"
        | "sync-tolino"
        | "sync-android-tolino"
        | "sync-kindle-mtp"
        | "sync-mtp-busy"
        | "sync-mtp-held"
        | "sync-mtp-no-storage" => view.go(Screen::Sync, cx),
        "service-review"
        | "service-review-from"
        | "service-review-edition"
        | "service-review-none"
        | "service-review-none-left-out"
        | "service-review-none-left-out-long"
        | "service-review-none-progress"
        | "service-review-none-no-match"
        | "service-syncing"
        | "service-done" => {
            view.go(Screen::Sync, cx);
            view.service_action("goodreads".into(), window, cx);
        }
        "goodreads-import"
        | "goodreads-import-not-export"
        | "goodreads-import-review"
        | "goodreads-import-nothing"
        | "goodreads-import-done" => {
            view.open_goodreads_import(window, cx);
            if screen != "goodreads-import" {
                let file = std::env::temp_dir().join("goodreads_library_export.csv");
                // Not UI text: the header of a library export of Goodreads.
                std::fs::write(&file, "Book Id,Title,Exclusive Shelf,My Review\n")
                    .expect("the stand-in of the export");
                view.read_goodreads_export(file, cx);
            }
        }
        "service-review-fetching" => {
            view.go(Screen::Sync, cx);
            if let Some(library) = view.state.library.current.clone() {
                view.state
                    .sync
                    .open_service_review(library, "goodreads".into());
            }
        }
        "sync-device-only" => {
            view.go(Screen::Sync, cx);
            view.state.sync.show_device_extras = true;
        }
        "sync-done" => {
            view.go(Screen::Sync, cx);
            view.preview_sync(
                PathBuf::from("/Volumes/KOBOeReader"),
                SyncDirection::FromDevice,
                window,
                cx,
            );
        }
        "review-to" | "review-to-adding" | "review-to-shelf" => {
            view.go(Screen::Sync, cx);
            view.preview_sync(
                PathBuf::from("/Volumes/KOBOeReader"),
                SyncDirection::ToDevice,
                window,
                cx,
            );
        }
        "review-kindle-collections" | "sync-kindle-collections-done" => {
            view.go(Screen::Sync, cx);
            view.preview_sync(
                PathBuf::from("/Volumes/Kindle"),
                SyncDirection::ToDevice,
                window,
                cx,
            );
        }
        other
            if settings_tab(other).is_some()
                || other == "about"
                || other == "shortcuts"
                || other == "latin-letters"
                || other == "han-forms" => {}
        "library-3d-off" => {}
        other if other.starts_with("library-3d") => view.enter_library_3d(window, cx),
        "review" | "review-long" => {
            view.go(Screen::Sync, cx);
            view.preview_sync(
                PathBuf::from("/Volumes/KOBOeReader"),
                SyncDirection::FromDevice,
                window,
                cx,
            );
        }
        "notebook" | "notebook-rest" | "notebook-long" | "notebook-context" | "notebook-edit"
        | "notebook-search" => view.go(Screen::Notebook, cx),
        "book-highlights" | "book-highlights-export" | "book-highlights-colour" => {
            view.select_book(BookId(1), cx)
        }
        other
            if listen_samples::is_book_screen(other) || listen_samples::is_reader_screen(other) =>
        {
            view.select_book(BookId(1), cx)
        }
        "notebook-words" | "words-empty" | "notebook-words-long" => {
            view.go(Screen::Notebook, cx);
            view.set_notebook_view(NotebookView::Words, cx);
        }
        "reader"
        | "reader-note"
        | "reader-full-screen"
        | "reader-full-screen-top"
        | "reader-full-screen-bottom"
        | "lookup"
        | "lookup-phrase"
        | "lookup-none"
        | "lookup-menu"
        | "footnote-long"
        | "footnote-long-end"
        | "reader-note-long"
        | "reader-head-long"
        | "reader-title-long"
        | "reader-settings"
        | "reader-text-sepia"
        | "reader-text-fonts"
        | "reader-text-spacing"
        | "reader-text-added"
        | "reader-text-layout"
        | "reader-scroll"
        | "reader-scroll-contents"
        | "reader-scroll-bookmark"
        | "reader-bookmarks"
        | "reader-bookmarks-empty"
        | "reader-bookmarks-remove"
        | "reader-bookmarks-private"
        | "reader-bookmark-spread"
        | "reader-error-long"
        | "reader-wide"
        | "reader-table"
        | "reader-poetry"
        | "reader-maths"
        | "lookup-cjk"
        | "lookup-end"
        | "lookup-source-long"
        | "reader-contents"
        | "reader-contents-narrow-margins"
        | "reader-contents-one-page"
        | "reader-contents-one-page-narrow-margins"
        | "reader-contents-curl"
        | "reader-contents-slide"
        | "reader-highlights"
        | "reader-light"
        | "reader-link-focus"
        | "reader-web-link"
        | "reader-footnote-focus"
        | "reader-footnote-end"
        | "reader-picture"
        | "reader-picture-zoom"
        | "reader-select"
        | "reader-highlight-deleted"
        | "reader-back-after-jump"
        | "lookup-no-dictionary"
        | "lookup-downloading"
        | "lookup-getting-ready"
        | "lookup-download-error"
        | "lookup-trying-again" => {
            view.select_book(BookId(1), cx);
        }
        "offline" => {}
        other if other.starts_with("stats") => {
            view.state.stats.range = match other.trim_end_matches("-end") {
                "stats-week" | "stats-empty" | "stats-week-past" => StatsRange::Week,
                "stats-year" => StatsRange::Year,
                "stats-all" | "stats-all-kobo" => StatsRange::AllTime,
                _ => StatsRange::Month,
            };
            view.go(Screen::Stats, cx)
        }
        other if stats_samples::story_screen(other).is_some() => view.open_story(2026, cx),
        "library-card" | "library-year-row" => {}
        other if other.starts_with("library-language-offer") => {}
        "reader-script-offer" => view.select_book(BookId(1), cx),
        "search" => {
            view.focus_search(window, cx);
            view.state.library.extras.search_open = true;
            view.type_search("ishi", cx);
        }
        "first-run" => {
            view.load_server(cx);
            view.open_intro(ryn_view::intro::Intro::first_run(), cx);
        }
        "intro-start-reading" => {
            let mut intro = ryn_view::intro::Intro::first_run();
            for _ in 0..ryn_view::intro::SLIDES.len() {
                intro.advance();
            }
            view.open_intro(intro, cx);
        }
        other if other.starts_with("introduction-") => {
            let slide: usize = other["introduction-".len()..].parse().unwrap_or(1);
            let mut intro = ryn_view::intro::Intro::first_run();
            for _ in 0..slide {
                intro.advance();
            }
            view.load_server(cx);
            view.open_intro(intro, cx);
        }
        "connection-unread" => {}
        "welcome"
        | "welcome-device"
        | "welcome-language-offer"
        | "import-progress"
        | "import-device-running"
        | "pair-request" => {
            view.load_server(cx);
        }
        "import" | "import-sandbox" => view.import_calibre(None, cx),
        "import-device" | "import-device-empty" => view.open_device_import(None, cx),
        "import-device-done" | "import-device-stopped" | "welcome-import-stopped" => {
            device_import::show_end(view, screen);
            cx.notify();
        }
        "added" => {
            let report = AddReport {
                added: ADDED.to_vec(),
                ..AddReport::default()
            };
            let (message, _) = ryn_view::state::add_message(&report, Some("Home library"), 1);
            view.state.show_added(ADDED.to_vec(), message);
            view.refresh(cx);
        }
        "switcher-remote" => view.toggle_menu(Menu::Libraries, cx),
        "remote-no-space" => {
            let full = ryn_text::text!("server-almost-out-of-space", name = "Sid’s iMac");
            let report = AddReport {
                failed: ["Daniel Deronda", "Romola", "Silas Marner"]
                    .iter()
                    .map(|t| (PathBuf::from(format!("{t}.epub")), full.clone()))
                    .collect(),
                ..AddReport::default()
            };
            let (message, _) = ryn_view::state::add_message(&report, Some("Home library"), 0);
            view.state.notices.error(message);
            cx.notify();
        }
        "status-stack" => view.state.library.extras.pending_peak = 5,
        "library-offline-refused" => {}
        "book-guest" | "book-guest-reading" | "book-guest-details" | "book-menu-reading"
        | "reader-private" => view.select_book(BookId(1), cx),
        "find" | "find-closed" | "find-back" => view.select_book(BookId(1), cx),
        "drop" | "drop-skip" | "drop-refused" | "dropped" => {
            let names: &[&str] = match screen {
                "drop" => &[
                    "Silas Marner.epub",
                    "Adam Bede - George Eliot.azw3",
                    "reading notes.docx",
                ],
                "drop-skip" => &["Piranesi.epub", "Station Eleven.pdf", "Reading notes.docx"],
                "drop-refused" => &["Reading notes.docx", "Cover photo.heic"],
                _ => &["Persuasion.epub", "Piranesi.epub", "Station Eleven.pdf"],
            };
            let paths = names
                .iter()
                .map(|n| PathBuf::from("/Users/admin/Downloads").join(n))
                .collect();
            view.drag_files(paths, cx);
        }
        "select" | "select-list" | "select-remove" | "edit-many" | "edit-many-series" => {
            select_screen(view, screen, window, cx)
        }
        "covers-select" | "covers-running" | "covers-found" | "covers-review" => {
            covers_screen(view, screen, window, cx)
        }
        "covers-fetch" | "covers-fetch-smaller" => view.select_book(BookId(1), cx),
        "merge-bar" | "merge" => merge_screen(view, screen, cx),
        "split-menu" | "split" | "split-none" => view.select_book(BookId(1), cx),
        other if comics::opens_reader(other) => view.select_book(comics::screen_book(other), cx),
        "comic-book" | "comic-book-details" => view.select_book(comics::LANTERN, cx),
        "comic-filter" => {
            view.toggle_facet(FacetKind::Format, "comic", cx);
            view.toggle_menu(Menu::Filter, cx);
        }
        "comic-import-error" => {
            let report = AddReport {
                added: vec![ADDED_COMIC],
                duplicates: vec![],
                failed: vec![],
                skipped: vec![(
                    PathBuf::from("/Users/admin/Downloads/no-pages.cbz"),
                    ryn_api::SkipReason::NoPages,
                )],
                ..AddReport::default()
            };
            let (message, _) = ryn_view::state::add_message(&report, Some("Home library"), 0);
            view.state.show_added(vec![ADDED_COMIC], message);
            view.refresh(cx);
        }
        "health-duplicates" | "health-merge" => view.go(Screen::Health, cx),
        "health-checks"
        | "health-checks-ignored"
        | "health-checks-not-read"
        | "health-fix-case"
        | "health-one-name"
        | "health-small-cover-settled"
        | "health-small-cover-fetch"
        | "health-small-cover-running"
        | "health-missing-fetch"
        | "health-missing-running"
        | "health-missing-found"
        | "health-missing-none"
        | "health-missing-review"
        | "health-edit-details" => {
            view.go(Screen::Health, cx);
            view.set_health_tab(ryn_view::health::HealthTab::Checks, cx);
            match screen {
                "health-fix-case" => view.select_check(health::Check::Case, cx),
                "health-one-name" => view.select_check(health::Check::AuthorSpellings, cx),
                "health-small-cover-settled"
                | "health-small-cover-fetch"
                | "health-small-cover-running" => view.select_check(health::Check::SmallCover, cx),
                "health-checks-not-read" => view.select_check(health::Check::BrokenEpub, cx),
                _ => view.select_check(health::Check::MissingDetails, cx),
            }
            health_fetch_screen(view, screen, window, cx);
        }
        "import-duplicates" => {
            view.open_add_review(&health_samples::add_report(), cx);
        }
        other
            if other.starts_with("reader-opened")
                || other.starts_with("comic-opened")
                || other == "library-file-error" => {}
        other if source_samples::is_source_screen(other) => {}
        other => panic!("unknown screen {other}"),
    }
}
