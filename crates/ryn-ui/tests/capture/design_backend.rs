//! The sample backend of the capture screens: its state and its helpers. Its calls are in
//! `backend_calls.rs`.

use super::*;

/// True once the screens `book-loading` and `book-loading-skeleton` opened the book: its
/// detail then does not come (`DesignBackend::book`). The next screen clears it.
pub(crate) static HOLD_DETAIL: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

pub(crate) struct DesignBackend {
    pub(crate) screen: CurrentScreen,
    pub(crate) deleted: std::sync::Mutex<Vec<String>>,
    /// True once the screen `library-offline-refused` took its refused books: the next
    /// poll of the server finds none, as with the client.
    pub(crate) refused_taken: std::sync::atomic::AtomicBool,
}

impl DesignBackend {
    pub(crate) fn new(screen: &str) -> DesignBackend {
        DesignBackend {
            screen: CurrentScreen(std::sync::Mutex::new(leak(screen))),
            deleted: Default::default(),
            refused_taken: Default::default(),
        }
    }

    /// Makes `screen` the screen of the backend, with no deleted highlight: the next screen
    /// of `--serve`.
    pub(crate) fn show(&self, screen: &str) {
        HOLD_DETAIL.store(false, std::sync::atomic::Ordering::SeqCst);
        *self
            .screen
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = leak(screen);
        self.deleted
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clear();
        self.refused_taken
            .store(false, std::sync::atomic::Ordering::Relaxed);
    }
}

/// A screen name for the life of the process: some hundred bytes for each screen.
pub(crate) fn leak(screen: &str) -> &'static str {
    Box::leak(screen.to_owned().into_boxed_str())
}

/// The screen that the backend serves. A process of `--serve` shows many screens over one
/// backend, because the Settings window takes the backend of the first library window
/// (`ryn_ui::shared::set_backend`): the screen changes in place.
pub(crate) struct CurrentScreen(pub(crate) std::sync::Mutex<&'static str>);

impl CurrentScreen {
    pub(crate) fn as_str(&self) -> &'static str {
        *self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl std::ops::Deref for CurrentScreen {
    type Target = str;

    fn deref(&self) -> &str {
        self.as_str()
    }
}

impl PartialEq<&str> for CurrentScreen {
    fn eq(&self, other: &&str) -> bool {
        self.as_str() == *other
    }
}

impl std::fmt::Display for CurrentScreen {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

pub(crate) static SPEECH_STOPPED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

pub(crate) fn unsupported_error() -> ApiError {
    ApiError::other("not in the design preview")
}

pub(crate) fn unsupported<T>() -> ApiResult<T> {
    Err(ApiError::other("not in the sample data"))
}

impl DesignBackend {
    pub(crate) fn base_facets(&self) -> Facets {
        // `LibraryFilter.dc.html`: "George Eliot 4", "Jane Austen 6", "Kazuo Ishiguro 2", and
        // "3 of 96 authors"; the other authors have one book each.
        let long = self.screen == "library-filter-long";
        let mut authors = vec![
            FacetValue {
                value: if long {
                    "Gabriel José de la Concordia García Márquez and his translators".into()
                } else {
                    "Kalki Krishnamurthy".into()
                },
                count: if long { 3 } else { 1 },
            },
            FacetValue {
                value: "George Eliot".into(),
                count: 4,
            },
            FacetValue {
                value: "Jane Austen".into(),
                count: 6,
            },
            FacetValue {
                value: "Kazuo Ishiguro".into(),
                count: 2,
            },
        ];
        authors.extend((authors.len()..96).map(|n| FacetValue {
            value: format!("Sample author {n}"),
            count: 1,
        }));
        let added = added_count(&self.screen);
        Facets {
            authors,
            languages: [("eng", 371), ("tam", 12), ("fra", 9), ("deu", 4)]
                .into_iter()
                .map(|(value, count)| FacetValue {
                    value: value.into(),
                    count,
                })
                .collect(),
            total: if empty_library(&self.screen) || self.screen == "library-3d-off" {
                0
            } else {
                412 + added
            },
            statuses: vec![
                (ReadingStatus::ToRead, 124 + added),
                (ReadingStatus::NextUp, 4),
                (ReadingStatus::CurrentlyReading, 3),
                (ReadingStatus::Read, 241),
                (ReadingStatus::DidNotFinish, 9),
            ],
            // The shelves of `LibraryFilter.dc.html`, and more for "Show all 9 shelves". The
            // panel shows the shelves by name: on `LibraryFilterGenre.dc.html` "Book club
            // 2026" and "Victorian" come first, so the other shelves have names after them.
            shelves: if self.screen == "library-filter-genre" {
                &[
                    ("Victorian", 18),
                    ("Book club 2026", 6),
                    ("Wanderlust", 11),
                    ("Weekend reads", 7),
                    ("Wishlist", 25),
                    ("With notes", 3),
                    ("Winter shelf", 41),
                    ("Work", 300),
                    ("Zines", 2),
                ][..]
            } else {
                &[
                    ("Victorian", 18),
                    ("Book club 2026", 6),
                    ("Favourites", 41),
                    ("Owned", 300),
                    ("Lent out", 3),
                    ("Reread", 7),
                    ("Signed", 2),
                    ("Travel", 11),
                    ("Wishlist", 25),
                ][..]
            }
            .iter()
            .map(|&(value, count)| FacetValue {
                value: value.into(),
                count,
            })
            .collect(),
            // The Series section of the Filter boards ("None chosen", "Any series").
            series: [
                ("Chronicles of Barsetshire", 6),
                ("The Earthsea Cycle", 6),
                ("Foundation", 7),
                ("The Wolf Hall Trilogy", 3),
            ]
            .into_iter()
            .map(|(value, count)| FacetValue {
                value: value.into(),
                count,
            })
            .collect(),
            // `ComicLibraryFilter.dc.html`.
            kinds: if comics::is_comic_screen(&self.screen) {
                vec![(BookKind::Comic, 3), (BookKind::Ebook, 409)]
            } else {
                Vec::new()
            },
            ..Facets::default()
        }
    }

    pub(crate) fn sample_book(&self, _: &LibraryId, book: BookId) -> ApiResult<BookDetail> {
        let row = rows_for(&self.screen)
            .into_iter()
            .find(|r| r.id == book)
            .ok_or_else(|| ApiError::not_found("no book"))?;
        let mut annotations = if book == BookId(1) {
            let mut wadded = annotation(
                "wadded",
                WADDED,
                HighlightColor::Blue,
                Some("The joke lands harder on the second read. Book club: start here."),
                "Book II · Chapter XX",
                PageNumber::Estimated { page: 196, of: 880 },
            );
            wadded.context = Some(wadded_context());
            vec![
                annotation(
                    "prelude",
                    PRELUDE,
                    HighlightColor::Yellow,
                    Some("The whole book in one sentence."),
                    "Prelude",
                    PageNumber::Print("3".into()),
                ),
                annotation(
                    "brooke",
                    "Miss Brooke had that kind of beauty which seems to be thrown into relief by poor dress.",
                    HighlightColor::Green,
                    None,
                    "Book I · Chapter I",
                    PageNumber::Print("7".into()),
                ),
                annotation(
                    "roar",
                    ROAR,
                    HighlightColor::Yellow,
                    None,
                    "Book II · Chapter XX",
                    PageNumber::Estimated { page: 196, of: 880 },
                ),
                wadded,
                annotation(
                    "dorothea",
                    "However, Dorothea was crying, and if she had been required to state the cause,",
                    HighlightColor::Pink,
                    if self.screen == "notebook-edit" {
                        Some("She cries alone, and Eliot will not let us look away.")
                    } else {
                        None
                    },
                    "Book II · Chapter XX",
                    PageNumber::Estimated { page: 196, of: 880 },
                ),
            ]
        } else {
            vec![]
        };
        // The boards of the context and the note editor show the list from
        // "Book II · Chapter XX"; the editor board ends with the highlights that this
        // copy does not have.
        match self.screen.as_str() {
            "notebook-context" if book == BookId(1) => {
                annotations.retain(|a| a.id == "wadded" || a.id == "dorothea")
            }
            // `ReaderHighlights`: each highlight in its chapter of the three chapters of the
            // reader, so that the rows of Chapter XX come after p. 3 and p. 7, with the
            // estimate of the library ("~p. 196") while the chapters before are not
            // counted. The highlights of Chapter XX are where the chapter draws them, and
            // the last one after them: the focus is on the first one, at the reading place.
            "reader-highlights" if book == BookId(1) => {
                let drawn = chapter().highlights;
                let length = (chapter().length * 4) as f32;
                for annotation in &mut annotations {
                    annotation.chapter_index = Some(match annotation.id.as_str() {
                        "prelude" => 0,
                        "brooke" => 1,
                        _ => 2,
                    });
                    if let Some(h) = drawn.iter().find(|h| h.id == annotation.id) {
                        annotation.anchor = Some(ryn_api::AnnotationAnchor {
                            chapter: "text/chapter20.xhtml".into(),
                            start: h.start,
                            end: h.end,
                            ..ryn_api::AnnotationAnchor::default()
                        });
                    } else if annotation.id == "dorothea" {
                        let after = drawn.iter().map(|h| h.end).max().unwrap_or(0) + 1;
                        annotation.chapter_progress = after as f32 / length;
                    }
                }
            }
            "notebook-edit" if book == BookId(1) => {
                annotations.retain(|a| !matches!(a.id.as_str(), "prelude" | "brooke"));
                annotations.push(unplaced(
                    "parts",
                    "The novel came out in eight parts, and its readers waited two months for each.",
                    HighlightColor::Yellow,
                ));
                annotations.push(unplaced(
                    "notes",
                    "Notes on the text",
                    HighlightColor::Green,
                ));
                annotations.push(unplaced(
                    "gone",
                    "A highlight to delete.",
                    HighlightColor::Pink,
                ));
                let deleted = self.deleted.lock().unwrap();
                annotations.retain(|a| !deleted.contains(&a.id));
            }
            _ => {}
        }
        // The counts of the notebook boards: 14 highlights and 3 notes, with the list of
        // the books (`notebook_counts`) and after the delete of `NotebookEdit`.
        if book == BookId(1)
            && matches!(
                self.screen.as_str(),
                "notebook"
                    | "notebook-rest"
                    | "notebook-context"
                    | "notebook-edit"
                    | "book-highlights"
            )
        {
            let rest = middlemarch_rest(&annotations, self.screen == "notebook-edit");
            annotations.extend(rest);
        }
        if let Some(detail) = stress_detail(&self.screen, &row, &annotations) {
            return Ok(detail);
        }
        if self.screen == "edit-authors" && book == BookId(3) {
            return Ok(BookDetail {
                spine: None,
                file_spine: false,
                narrated: false,
                row: BookRow {
                    title: "PONNIYIN_SELVAN_V1".into(),
                    authors: vec!["Unknown".into()],
                    languages: vec![],
                    ..row
                },
                description: None,
                publisher: None,
                pubdate: None,
                identifiers: BTreeMap::new(),
                genres: vec![],
                tags: vec![],
                page_count: None,
                page_count_estimated: false,
                word_count: None,
                time_spent_seconds: None,
                rest_of_book_estimate_seconds: None,
                review: None,
                reads: vec![],
                annotations: vec![],
                bookmarks: vec![],
                files: vec![],
                extra: BTreeMap::new(),
                voice: BookVoice::default(),
                review_spoilers: false,
                service_reviews: Vec::new(),
                service_progress: Vec::new(),
                word_count_at: None,
                metadata_fetched: None,
                origin: Default::default(),
                time_left_seconds: None,
                comic: None,
                section: Default::default(),
            });
        }
        if self.screen.starts_with("edit") || self.screen.starts_with("covers-fetch") {
            // The stored details of `EditDetails.dc.html`, which `CoversFetch.dc.html` and
            // `CoversFetchSmaller.dc.html` edit too. On `EditDetailsFetched.dc.html` the
            // title and the year are already saved. Behind the sheet, the boards draw the
            // book page of `Book.dc.html`: its description, the time read ("~7 h"), and
            // the reading history.
            let fetched = self.screen.starts_with("edit-fetched");
            return Ok(BookDetail {
                spine: None,
                // `EditDetailsSpine.dc.html` offers "Use the spine in the book file".
                file_spine: self.screen == "edit-spine",
                narrated: false,
                row: BookRow {
                    title: if fetched {
                        "Middlemarch"
                    } else {
                        "Middlemarch (Norton Critical Edition)"
                    }
                    .into(),
                    ..row
                },
                description: Some(MIDDLEMARCH_DESCRIPTION.into()),
                publisher: Some("W. W. Norton".into()),
                pubdate: Some(if fetched { "1871" } else { "2000" }.into()),
                identifiers: BTreeMap::from([
                    ("isbn".into(), "9780393974591".into()),
                    ("goodreads".into(), "19089".into()),
                    ("calibre".into(), "1207".into()),
                ]),
                genres: vec![
                    "Classics".into(),
                    "Fiction".into(),
                    "Historical fiction".into(),
                ],
                tags: vec!["book club".into()],
                page_count: Some(880),
                page_count_estimated: true,
                word_count: Some(219_880),
                time_spent_seconds: Some(MIDDLEMARCH_TIME_SPENT),
                rest_of_book_estimate_seconds: Some(MIDDLEMARCH_TIME_LEFT),
                review: None,
                reads: middlemarch_reads(),
                annotations,
                bookmarks: vec![],
                files: vec![],
                extra: BTreeMap::new(),
                voice: BookVoice::default(),
                review_spoilers: false,
                service_reviews: Vec::new(),
                service_progress: Vec::new(),
                word_count_at: None,
                metadata_fetched: None,
                origin: Default::default(),
                time_left_seconds: None,
                comic: None,
                section: MIDDLEMARCH_SECTION,
            });
        }
        // The sample of `Book.dc.html` and `BookDetails.dc.html`.
        let day = |text: &str| Timestamp::parse_rfc3339(text).unwrap();
        let mobi_hash = "1".repeat(64);
        let mut detail = BookDetail {
            spine: None,
            file_spine: false,
            narrated: false,
            row,
            description: Some(MIDDLEMARCH_DESCRIPTION.into()),
            publisher: Some("W. W. Norton".into()),
            pubdate: Some("1871-12-01".into()),
            identifiers: BTreeMap::from([
                ("isbn".into(), "9780393974591".into()),
                ("goodreads".into(), "19089".into()),
            ]),
            genres: vec!["Classics".into(), "Fiction".into(), "Historical fiction".into()],
            tags: vec!["book club".into()],
            page_count: Some(880),
            page_count_estimated: true,
            // ~880 pages: 250 words a page (`ryn_formats::estimate_pages`).
            word_count: Some(219_880),
            time_spent_seconds: Some(MIDDLEMARCH_TIME_SPENT),
            rest_of_book_estimate_seconds: Some(MIDDLEMARCH_TIME_LEFT),
            // The review of `BookReview.dc.html`, typed so far.
            review: (self.screen == "book-review").then(|| {
                "Eliot writes about ordinary people as if their lives were the most important thing in the world, and by the end you believe her. Dorothea and Lydgate make the same mistake from opposite sides. The chapter in Rome is the best thing I have read this year.".into()
            }),
            reads: middlemarch_reads(),
            annotations,
            bookmarks: vec![],
            files: vec![
                FileInfo {
                    format: Format::Mobi,
                    path: PathBuf::from("/Users/admin/Books/Middlemarch - George Eliot.mobi"),
                    content_hash: mobi_hash.clone(),
                    size: 2_100_000,
                    original_name: Some("Middlemarch - George Eliot.mobi".into()),
                    converted_from: None,
                    added: Some(day("2019-03-12T10:00:00Z")),
                },
                FileInfo {
                    format: Format::Epub,
                    path: PathBuf::from("/Users/admin/Books/Middlemarch - George Eliot.epub"),
                    content_hash: "2".repeat(64),
                    size: 1_800_000,
                    original_name: None,
                    converted_from: Some(mobi_hash),
                    added: Some(day("2026-10-03T10:00:00Z")),
                },
            ],
            extra: BTreeMap::new(),
            voice: BookVoice::default(),
            review_spoilers: false,
            service_reviews: Vec::new(),
            service_progress: Vec::new(),
            word_count_at: Some(day("2026-10-03T10:00:00Z")),
            metadata_fetched: Some(MetadataFetch {
                sources: vec!["Open Library".into()],
                at: day("2026-10-03T10:00:00Z"),
            }),
            origin: BookOrigin::Calibre { book: 1207 },
            time_left_seconds: None,
            comic: None,
            section: MIDDLEMARCH_SECTION,
        };
        // `HealthEditDetails.dc.html`: the stored details of Frankenstein, which has no
        // description and no ISBN.
        if self.screen == "health-edit-details" && book == BookId(8) {
            detail.description = None;
            detail.publisher = Some("Penguin Classics".into());
            detail.pubdate = Some("1818".into());
            detail.identifiers = BTreeMap::from([
                ("goodreads".into(), "35031085".into()),
                ("calibre".into(), "311".into()),
            ]);
        }
        Ok(detail)
    }

    pub(crate) fn remote(&self, state: LinkState, level: Option<Level>) -> Connection {
        Connection {
            target: Target::AnotherMac {
                address: "192.168.1.20:7313".into(),
            },
            state,
            name: "Sid’s iMac".into(),
            level,
            message: None,
            asked_for: None,
            headless: false,
            pairing_number: None,
            sent_nothing: false,
            refused_pin: None,
        }
    }
}
