//! The set-up of the library screens: the selection, the merge, the split, the statuses,
//! the covers, and the fetches of Library health.

use super::*;

pub(crate) fn select_screen(
    view: &mut LibraryWindow,
    screen: &str,
    window: &mut gpui::Window,
    cx: &mut gpui::Context<LibraryWindow>,
) {
    use ryn_view::many::{ManyField, ManyForm, Mode};
    // Middlemarch, Persuasion, and Piranesi are on the Kobo.
    if let Some(contents) = &mut view.state.sync.device_contents {
        contents.in_library = vec![BookId(1), BookId(4), BookId(5)];
    }
    let pick = |view: &mut LibraryWindow, ids: &[u64]| {
        for &id in ids {
            view.state.selection.toggle(BookId(id));
        }
    };
    match screen {
        "select" | "select-remove" => {
            // Persuasion to Frankenstein, and Jane Eyre: 9 highlights.
            pick(view, &[4, 5, 6, 7, 8, 11]);
            set_statuses(view);
            for row in &mut view.state.library.rows {
                row.highlights = match row.id.0 {
                    4 => 5,
                    11 => 4,
                    _ => 0,
                };
                row.reviewed = row.id == BookId(4);
            }
            if screen == "select" {
                view.toggle_menu(Menu::SelectionStatus, cx);
            } else {
                view.ask_remove_selection(window, cx);
            }
        }
        "select-list" => {
            view.set_layout(Layout::List, cx);
            pick(view, &[4, 5, 6]);
            set_statuses(view);
            // Victorian holds one of the three, Book club 2026 all three.
            for row in &mut view.state.library.rows {
                row.shelves = match row.id.0 {
                    5 => vec!["Victorian".into(), "Book club 2026".into()],
                    4 | 6 => vec!["Book club 2026".into()],
                    _ => Vec::new(),
                };
            }
            view.state.library.facets.shelves = ["Victorian", "Book club 2026", "Favourites"]
                .iter()
                .map(|name| FacetValue {
                    value: (*name).to_owned(),
                    count: 1,
                })
                .collect();
            view.toggle_menu(Menu::SelectionShelves, cx);
        }
        _ => {
            let rows = view.state.library.rows.clone();
            pick(view, &rows.iter().map(|r| r.id.0).collect::<Vec<_>>());
            let mut authors: Vec<String> = Vec::new();
            for row in &rows {
                for author in &row.authors {
                    if !authors.contains(author) {
                        authors.push(author.clone());
                    }
                }
            }
            let series = screen == "edit-many-series";
            let shared = BooksDetails {
                books: rows.len() as u32,
                authors: Shared::Mixed,
                series: Shared::Mixed,
                publisher: if series {
                    Shared::Same(Some("Penguin Classics".into()))
                } else {
                    Shared::Mixed
                },
                pubdate: Shared::Mixed,
                language: Shared::Same(Some("eng".into())),
                genres: Shared::Mixed,
                tags: if series {
                    Shared::Same(vec!["book club".into()])
                } else {
                    Shared::Mixed
                },
                section: if series {
                    Shared::Mixed
                } else {
                    Shared::Same(None)
                },
            };
            // The order of the library behind the sheet, as "Edit details…" words it
            // (`ViewState::open_edit_many_request`): the sort button shows "Last read",
            // so the note says "Last read, Newest first" (`EditDetailsMany.dc.html`).
            let order = ryn_view::library::state::order_words(&view.state.library.query);
            let mut form = ManyForm::new(
                view.state
                    .library
                    .current
                    .clone()
                    .unwrap_or_else(|| LibraryId("library".into())),
                rows.iter().map(|r| r.id).collect(),
                rows.iter().map(|r| r.title.clone()).collect(),
                rows.iter()
                    .map(|r| r.thumb_path.clone().or_else(|| r.cover_path.clone()))
                    .collect(),
                &authors,
                shared,
                order,
            );
            if series {
                form.authors.names = vec!["Jane Austen".into()];
                form.series = "Austen’s novels".into();
                form.number_in_order = true;
                form.set_mode(ManyField::Genres, Mode::Remove);
                form.genres.names = vec!["Romance".into()];
            } else {
                form.on_device = 3;
                form.device = Some("Kobo".into());
                form.published = "1871".into();
                form.set_mode(ManyField::Tags, Mode::Add);
                form.tags.names = vec!["To sort".into()];
            }
            view.open_many_with(form, cx);
            view.many_changed(cx);
        }
    }
    cx.notify();
}

/// EPUB merge (`EpubMergeBar.dc.html`, `EpubMerge.dc.html`): Klara and the Sun and The
/// Remains of the Day selected; merge-bar opens the "…" menu of the bar, merge the merge
/// sheet with The Remains of the Day first.
pub(crate) fn merge_screen(
    view: &mut LibraryWindow,
    screen: &str,
    cx: &mut gpui::Context<LibraryWindow>,
) {
    for id in [6, 12] {
        view.state.selection.toggle(BookId(id));
    }
    if screen == "merge-bar" {
        view.toggle_menu(Menu::SelectionMore, cx);
    } else {
        let rows: Vec<BookRow> = [12, 6]
            .iter()
            .filter_map(|&id| {
                view.state
                    .library
                    .rows
                    .iter()
                    .find(|r| r.id == BookId(id))
                    .cloned()
            })
            .collect();
        let library = view
            .state
            .library
            .current
            .clone()
            .unwrap_or_else(|| LibraryId("home".into()));
        view.open_merge_with(
            ryn_view::omnibus::MergeForm::new(library, rows, vec![Some(245), Some(303)]),
            cx,
        );
    }
    cx.notify();
}

/// The split sheet of Middlemarch (`EpubSplit.dc.html`): the Prelude, the eight books
/// with their chapters, and the Finale; the eight books checked, Book I open.
pub(crate) fn split_form() -> ryn_view::omnibus::SplitForm {
    let books = [
        ("Book I: Miss Brooke", 120, 3),
        ("Book II: Old and Young", 110, 2),
        ("Book III: Waiting for Death", 105, 2),
        ("Book IV: Three Love Problems", 102, 2),
        ("Book V: The Dead Hand", 108, 2),
        ("Book VI: The Widow and the Wife", 112, 2),
        ("Book VII: Two Temptations", 104, 2),
        ("Book VIII: Sunset and Sunrise", 118, 2),
    ];
    let numerals = [
        "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII", "XIII", "XIV",
        "XV", "XVI", "XVII",
    ];
    let entry = |label: &str, depth: u32, words_before: u64| SplitEntry {
        label: label.to_owned(),
        depth,
        words_before,
        splittable: true,
        front_page: false,
    };
    let mut entries = vec![entry("Prelude", 0, 0)];
    let mut words = 300u64;
    let mut chapter = 0;
    for (title, pages, chapters) in books {
        entries.push(entry(title, 0, words));
        let book_words = pages * 250;
        for k in 0..chapters {
            entries.push(entry(
                &format!("Chapter {}", numerals[chapter]),
                1,
                words + book_words * k / chapters,
            ));
            chapter += 1;
        }
        words += book_words;
    }
    entries.push(entry("Finale", 0, words));
    let outline = SplitOutline {
        entries,
        words: words + 1500,
        words_per_page: 250,
    };
    let mut form = ryn_view::omnibus::SplitForm::new(
        LibraryId("home".into()),
        BookId(1),
        "Middlemarch",
        &["George Eliot".to_owned()],
        outline,
    );
    // The Prelude and the Finale have no entries under them: the sheet does not check
    // them, and they start no book.
    form.toggle_expanded(1);
    form
}

/// The split sheet of a Middlemarch whose contents list the chapters without books
/// (`EpubSplitNone.dc.html`): no entry has entries under it, so no entry is checked, and
/// "Split into 0 books" is off.
pub(crate) fn split_none_form() -> ryn_view::omnibus::SplitForm {
    let labels = [
        "Title page",
        "Prelude",
        "Chapter I",
        "Chapter II",
        "Chapter III",
        "Chapter IV",
        "Chapter V",
        "Chapter VI",
        "Chapter VII",
        "Chapter VIII",
        "Chapter IX",
    ];
    let entries = labels
        .iter()
        .enumerate()
        .map(|(i, label)| SplitEntry {
            label: (*label).to_owned(),
            depth: 0,
            words_before: i as u64 * 2500,
            splittable: true,
            front_page: i == 0,
        })
        .collect();
    let outline = SplitOutline {
        entries,
        words: 316_000,
        words_per_page: 250,
    };
    ryn_view::omnibus::SplitForm::new(
        LibraryId("home".into()),
        BookId(1),
        "Middlemarch",
        &["George Eliot".to_owned()],
        outline,
    )
}

/// The statuses of `LibraryList.dc.html`, so that no status is common to the selection.
fn set_statuses(view: &mut LibraryWindow) {
    for row in &mut view.state.library.rows {
        let status = match row.id.0 {
            4 => Some(ReadingStatus::NextUp),
            5 | 6 | 9 | 10 | 11 => Some(ReadingStatus::Read),
            7 => Some(ReadingStatus::ToRead),
            8 => Some(ReadingStatus::DidNotFinish),
            _ => row.status,
        };
        row.status = status;
        // A read book is at 100 % (`LibrarySelectList.dc.html`), and Frankenstein stopped
        // at 35 % (`LibrarySelect.dc.html`: the red bar to about a third).
        match status {
            Some(ReadingStatus::Read) => row.percent_read = Some(100.0),
            Some(ReadingStatus::DidNotFinish) => row.percent_read = Some(35.0),
            _ => {}
        }
    }
}

/// The run of "Find better covers" of `CoversFindBetter.dc.html`: 4 better covers for the
/// 6 selected books, the cover that the user chose of Jane Eyre, and Piranesi without a
/// taller cover.
fn found_covers() -> FoundCovers {
    let size = |width, height| CoverSize { width, height };
    let change =
        |book: u64, title: &str, author: &str, now: Option<CoverSize>, found, source: &str| {
            CoverChange {
                book: BookId(book),
                title: title.into(),
                authors: vec![author.into()],
                current: now.and_then(|_| cover_of(title)),
                current_size: now,
                found: cover_of(title).unwrap_or_default(),
                found_size: found,
                source: if source == "Google Books" {
                    "google"
                } else {
                    "openlibrary"
                }
                .into(),
                source_name: source.into(),
            }
        };
    let kept = |book: u64, title: &str, reason| KeptCover {
        book: BookId(book),
        title: title.into(),
        reason,
    };
    FoundCovers {
        job: Some(JobId(7)),
        books: 6,
        changes: vec![
            change(
                4,
                "Persuasion",
                "Jane Austen",
                Some(size(326, 500)),
                size(781, 1200),
                "Open Library",
            ),
            change(
                6,
                "Klara and the Sun",
                "Kazuo Ishiguro",
                Some(size(128, 194)),
                size(791, 1200),
                "Google Books",
            ),
            change(
                10,
                "Station Eleven",
                "Emily St. John Mandel",
                None,
                size(800, 1200),
                "Open Library",
            ),
            change(
                8,
                "Frankenstein",
                "Mary Shelley",
                Some(size(320, 500)),
                size(768, 1200),
                "Open Library",
            ),
        ],
        kept: vec![
            kept(11, "Jane Eyre", CoverKept::Chosen),
            kept(5, "Piranesi", CoverKept::NoTaller),
        ],
    }
}

/// The bulk fetches of Library health: the running notice of "Fetch missing details"
/// (`HealthMissingRunning.dc.html`) and of "Find better covers" in Small cover
/// (`HealthSmallCoverRunning.dc.html`), the notice of the found details
/// (`HealthMissingFound.dc.html`), the notice of a run that found nothing
/// (`HealthMissingNone.dc.html`), and the review with the ISBN of Piranesi unticked
/// (`HealthMissingReview.dc.html`). The other screens of the panel show no run.
pub(crate) fn health_fetch_screen(
    view: &mut LibraryWindow,
    screen: &str,
    window: &mut gpui::Window,
    cx: &mut gpui::Context<LibraryWindow>,
) {
    use ryn_view::health::fetch::FetchDetails;
    let run = FetchDetails {
        job: Some(JobId(7)),
        library: Some(LibraryId("home".into())),
        ..FetchDetails::default()
    };
    match screen {
        "health-missing-running" => view.set_fetch_details(run, window, cx),
        "health-small-cover-running" => {
            let run = ryn_view::covers::FindCovers {
                job: Some(JobId(7)),
                library: Some(LibraryId("home".into())),
                ..ryn_view::covers::FindCovers::default()
            };
            view.set_find_covers(run, window, cx)
        }
        "health-missing-none" => {
            let run = FetchDetails {
                found: Some(health_samples::none_details()),
                ..run
            };
            view.set_fetch_details(run, window, cx);
        }
        "health-missing-found" | "health-missing-review" => {
            let mut run = FetchDetails {
                found: Some(health_samples::found_details()),
                reviewing: screen == "health-missing-review",
                ..run
            };
            if run.reviewing {
                let piranesi = run
                    .found
                    .as_ref()
                    .and_then(|f| f.changes.iter().find(|c| c.title == "Piranesi"))
                    .map(|c| c.book)
                    .unwrap();
                run.toggle(health::FieldPick {
                    book: piranesi,
                    field: health::DetailField::Isbn,
                });
            }
            view.set_fetch_details(run, window, cx);
        }
        _ => {}
    }
}

/// The screens of "Find better covers": the button of the selection bar
/// (`CoversSelection.dc.html`), the running notice (`CoversFindBetterRunning.dc.html`),
/// the notice of the found covers (`CoversFindBetterDone.dc.html`), and the review with
/// Frankenstein unticked (`CoversFindBetter.dc.html`).
pub(crate) fn covers_screen(
    view: &mut LibraryWindow,
    screen: &str,
    window: &mut gpui::Window,
    cx: &mut gpui::Context<LibraryWindow>,
) {
    use ryn_view::covers::FindCovers;
    let run = FindCovers {
        job: Some(JobId(7)),
        library: Some(LibraryId("home".into())),
        ..FindCovers::default()
    };
    match screen {
        "covers-select" => {
            for id in [4, 5, 6, 7, 8, 11] {
                view.state.selection.toggle(BookId(id));
            }
        }
        "covers-running" => view.set_find_covers(run, window, cx),
        _ => {
            let mut run = FindCovers {
                found: Some(found_covers()),
                reviewing: screen == "covers-review",
                ..run
            };
            if run.reviewing {
                run.toggle(BookId(8));
            }
            view.set_find_covers(run, window, cx);
        }
    }
}

/// The screens of Settings › Libraries: `SettingsLibraries`, the alert of "Delete…"
/// (`SettingsLibrariesDelete`), and the states of the developer key of a reading service
/// (`SettingsLibrariesServiceKey`, `SettingsServiceKey`, `SettingsServiceKeyRefused`). Each has the figures and the compaction of the libraries.
pub(crate) fn settings_libraries_screen(screen: &str) -> bool {
    matches!(
        screen,
        "settings-libraries"
            | "settings-libraries-no-key"
            | "settings-libraries-delete"
            | "settings-service-key"
            | "settings-service-key-refused"
            | "settings-libraries-command-line"
            | "settings-libraries-command-line-store"
            | "settings-libraries-command-line-damaged"
            | "settings-libraries-command-line-reset"
    )
}
