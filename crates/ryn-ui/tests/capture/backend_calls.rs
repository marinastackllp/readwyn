//! The calls of the sample backend of the capture screens (`DesignBackend`).

use super::*;

impl ryn_api::PartialBackend for DesignBackend {
    fn reading_stats(&self, _query: &StatsQuery) -> ApiResult<ReadingStats> {
        stats_samples::stats_for(stats_sample_screen(&self.screen)).ok_or_else(unsupported_error)
    }

    fn year_review(&self, _query: &StatsQuery, _year: i32) -> ApiResult<YearReview> {
        Ok(stats_samples::review_for(&self.screen))
    }

    fn year_review_card(&self, _library: &LibraryId) -> ApiResult<Option<ReviewTeaser>> {
        Ok(match self.screen.as_str() {
            "library-card" => Some(stats_samples::teaser(false)),
            "library-year-row" => Some(stats_samples::teaser(true)),
            _ => None,
        })
    }

    fn connection(&self) -> ApiResult<Connection> {
        Ok(match self.screen.as_str() {
            "server-code" => self.remote(LinkState::NeedsPairing, None),
            "server-waiting" => self.remote(LinkState::Waiting, None),
            "server-connected" | "book-menu-reading" | "reader-opened-noadd" => {
                self.remote(LinkState::Connected, Some(Level::Reading))
            }
            "book-guest"
            | "book-guest-details"
            | "library-3d-book-guest"
            | "library-filter-smart-guest" => self.remote(LinkState::Connected, Some(Level::Guest)),
            "offline" => self.remote(LinkState::Unreachable, Some(Level::Reading)),
            "switcher-remote" => self.remote(LinkState::Connected, Some(Level::Reading)),
            "status-stack" => self.remote(LinkState::Connected, Some(Level::Admin)),
            // `HealthChecksNotRead`: Library health of Sid’s iMac at the level Read.
            "health-checks-not-read" => self.remote(LinkState::Connected, Some(Level::Reading)),
            // `LibraryRemoteNoSpace`: Add books on Sid’s iMac, which is almost out of space.
            "remote-no-space" => self.remote(LinkState::Connected, Some(Level::Admin)),
            // `LibraryOfflineRefused`: Sid’s iMac refused the changes that this Mac made
            // offline to two books.
            "library-offline-refused" => self.remote(LinkState::Connected, Some(Level::Admin)),
            // The Settings window of `SettingsRemoteRead`, `SettingsRemoteGuest`,
            // `SettingsRemoteAdmin`, and `PairEnter`.
            "settings-remote-read" => self.remote(LinkState::Connected, Some(Level::Reading)),
            "settings-remote-guest" => self.remote(LinkState::Connected, Some(Level::Guest)),
            "settings-remote-admin" => self.remote(LinkState::Connected, Some(Level::Admin)),
            "pair-enter" => self.remote(LinkState::NeedsPairing, None),
            // `PairWaiting`: this Mac asked to pair and waits for Allow, with the
            // pairing number.
            "pair-waiting" => Connection {
                pairing_number: Some("731054".into()),
                ..self.remote(LinkState::Waiting, None)
            },
            // `PairWrongServer`: the device at the address of Sid’s iMac has another key,
            // with "Forget Sid’s iMac…"; `PairForgetServer`: its alert.
            "pair-wrong-server" | "pair-forget-server" => Connection {
                message: Some(ryn_text::text!(
                    "client-not-the-paired",
                    name = "Sid’s iMac"
                )),
                sent_nothing: true,
                refused_pin: Some(SAMPLE_SERVER_ID.into()),
                ..self.remote(LinkState::Denied, None)
            },
            // `PairHeadless`: the server `ryn-server` of a machine without a display.
            "pair-headless" => Connection {
                target: Target::AnotherMac {
                    address: "192.168.1.40:7313".into(),
                },
                name: "home-nas".into(),
                headless: true,
                ..self.remote(LinkState::NeedsPairing, None)
            },
            _ => Connection::this_mac("Sid’s iMac"),
        })
    }

    fn server_status(&self) -> ApiResult<ServerStatus> {
        if let Some(status) = settings_server(&self.screen) {
            return Ok(status);
        }
        let open = self.screen.starts_with("server");
        let off = self.screen.ends_with("-off");
        Ok(ServerStatus {
            enabled: !off,
            running: true,
            name: "Sid’s iMac".into(),
            listen: if open {
                ListenAddress::AllNetworks
            } else {
                ListenAddress::ThisMac
            },
            port: 7313,
            addresses: if open && !off {
                vec!["192.168.1.20:7313".into()]
            } else {
                Vec::new()
            },
            networks: vec![Network {
                name: "en0".into(),
                ip: "192.168.1.20".into(),
            }],
            connected_macs: if off { 0 } else { 2 },
            menu_bar_icon: true,
            requests: u32::from(matches!(self.screen.as_str(), "server" | "pair-request")),
            listen_error: None,
            show: None,
            access_requests: 0,
            // The board shows the background server.
            background: true,
            command_host: None,
            network_paused: false,
            damaged: None,
        })
    }

    fn reader_apps(&self) -> ApiResult<ReaderApps> {
        Ok(settings_reader_apps(&self.screen))
    }

    fn connected_macs(&self) -> ApiResult<ConnectedMacs> {
        if let Some(macs) = settings_macs(&self.screen) {
            return Ok(macs);
        }
        let now = Timestamp::now();
        let requests = if matches!(self.screen.as_str(), "server" | "pair-request") {
            vec![PairRequest {
                id: "macbook-air".into(),
                name: "Sid’s MacBook Air".into(),
                address: "192.168.1.31".into(),
                number: "731054".into(),
                at: Timestamp(now.0 - 60_000),
            }]
        } else {
            Vec::new()
        };
        Ok(ConnectedMacs {
            requests,
            macs: vec![
                PairedMac {
                    id: "studio".into(),
                    name: "Studio Mac mini".into(),
                    level: Level::Admin,
                    connected: !self.screen.ends_with("-off"),
                    last_connected: Some(Timestamp(now.0 - 7_200_000)),
                    paired_at: Timestamp(now.0 - 86_400_000 * 30),
                },
                PairedMac {
                    id: "kitchen".into(),
                    name: "Kitchen iMac".into(),
                    level: Level::Guest,
                    connected: false,
                    last_connected: Some(Timestamp(now.0 - 86_400_000 * 3)),
                    paired_at: Timestamp(now.0 - 86_400_000 * 60),
                },
            ],
            access_requests: Vec::new(),
            codes_closed: false,
        })
    }

    fn new_pairing_code(&self, level: Level) -> ApiResult<PairingCode> {
        Ok(PairingCode {
            code: "482913".into(),
            level,
            expires: Timestamp(Timestamp::now().0 + 600_000),
            name: "Sid’s iMac".into(),
            addresses: vec!["192.168.1.20:7313".into()],
        })
    }

    fn offline_books(&self, library: &LibraryId) -> ApiResult<Vec<BookId>> {
        // Middlemarch, Tomorrow, and Piranesi, as on `LibraryOffline.dc.html`.
        // Twelve books of Home library on `LibrarySwitcherRemote.dc.html`, and none of the
        // other libraries.
        if self.screen == "switcher-remote" {
            return Ok(if library.0 == "home" {
                (1..=12).map(BookId).collect()
            } else {
                Vec::new()
            });
        }
        Ok(if self.screen == "offline" {
            vec![BookId(1), BookId(2), BookId(5)]
        } else {
            Vec::new()
        })
    }

    fn search_book(&self, _: &LibraryId, _: BookId, query: &str) -> ApiResult<BookSearch> {
        Ok(BookSearch {
            query: query.to_owned(),
            matches: chapter_matches(&self.screen, query.trim()),
        })
    }

    fn match_contexts(
        &self,
        _: &LibraryId,
        _: BookId,
        matches: &[BookMatch],
    ) -> ApiResult<Vec<MatchContext>> {
        Ok(matches
            .iter()
            .map(|m| chapter_context(&self.screen, m))
            .collect())
    }

    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        if settings_libraries_screen(&self.screen) || self.screen.starts_with("stats") {
            return Ok(settings_libraries());
        }
        if self.screen == "libraries-many" {
            return Ok((1..=30)
                .map(|n| LibraryInfo {
                    id: LibraryId(if n == 1 {
                        "home".into()
                    } else {
                        format!("lib{n}")
                    }),
                    name: format!("Library {n} of the family, imported from calibre in 2026"),
                    data_folder: PathBuf::from(format!("/Users/admin/Libraries/{n}")),
                })
                .collect());
        }
        // The libraries of `ReaderOpenedFileLibraries` and `ReaderOpenedOtherLibrary`.
        if self.screen == "reader-opened-libraries" || self.screen == "reader-opened-other" {
            return Ok([
                ("home", "Home library"),
                ("classics", "Classics"),
                ("work", "Work"),
            ]
            .into_iter()
            .map(|(id, name)| LibraryInfo {
                id: LibraryId(id.into()),
                name: name.into(),
                data_folder: PathBuf::from(format!("/Users/admin/Libraries/{id}")),
            })
            .collect());
        }
        // The libraries of Sid’s iMac on `LibrarySwitcherRemote.dc.html`.
        if self.screen == "switcher-remote" {
            return Ok([
                ("home", "Home library"),
                ("fiction", "Fiction archive"),
                ("kids", "Kids"),
            ]
            .into_iter()
            .map(|(id, name)| LibraryInfo {
                id: LibraryId(id.into()),
                name: name.into(),
                data_folder: PathBuf::from(format!("/Users/admin/Libraries/{id}")),
            })
            .collect());
        }
        Ok(vec![LibraryInfo {
            id: LibraryId("home".into()),
            name: if self.screen == "library-narrow" {
                "Siddharth's Calibre Library (imported 2026)".into()
            } else if empty_library(&self.screen) {
                "My library".into()
            } else if self.screen == "import-progress" {
                "Calibre Library".into()
            } else {
                "Home library".into()
            },
            data_folder: PathBuf::from(
                "/Users/admin/Library/Application Support/readwyn/Libraries/Home library",
            ),
        }])
    }
    fn create_library(&self, _: &str) -> ApiResult<LibraryInfo> {
        unsupported()
    }
    fn default_calibre_library(&self) -> PathBuf {
        calibre_folder()
    }
    fn import_calibre(&self, _: Option<PathBuf>) -> ApiResult<ImportReport> {
        unsupported()
    }
    fn compact(&self, _: &LibraryId) -> ApiResult<CompactReport> {
        unsupported()
    }
    fn list_books(&self, _: &LibraryId, query: &BookQuery) -> ApiResult<Vec<BookRow>> {
        if empty_library(&self.screen) {
            return Ok(Vec::new());
        }
        // `LibraryFilter.dc.html`: the books of Shelf: Victorian and Author: George Eliot.
        if self.screen == "library-filter" && query.filter != Filter::default() {
            return Ok(series_samples::filter_eliot_rows());
        }
        let text = query.filter.text.as_deref().map(str::to_lowercase);
        let mut rows = rows_for(&self.screen);
        // The books with highlights come by their last highlight, as the list of
        // `Notebook.dc.html` shows them.
        if query.filter.highlighted {
            const NOTEBOOK_ORDER: [&str; 6] = [
                "Middlemarch",
                "Piranesi",
                "Jane Eyre",
                "Persuasion",
                "Station Eleven",
                "Klara and the Sun",
            ];
            rows.sort_by_key(|r| {
                // `LONG_TITLE` is the title of Middlemarch on the stress screens
                // (`stress_title`): Middlemarch stays the first book of `notebook-long`.
                let title = if r.title == LONG_TITLE {
                    "Middlemarch"
                } else {
                    r.title.as_str()
                };
                NOTEBOOK_ORDER
                    .iter()
                    .position(|t| *t == title)
                    .unwrap_or(NOTEBOOK_ORDER.len())
            });
        }
        Ok(rows
            .into_iter()
            .filter(|r| !query.filter.highlighted || r.highlights > 0)
            .filter(|r| {
                query
                    .filter
                    .kind
                    .is_none_or(|k| BookKind::of(&r.formats) == k)
            })
            // The books that arrived on `ImportProgress.dc.html`.
            .filter(|r| self.screen != "import-progress" || IMPORTED.contains(&r.title.as_str()))
            .filter(|r| {
                text.as_ref().is_none_or(|q| {
                    r.title.to_lowercase().contains(q)
                        || r.authors.iter().any(|a| a.to_lowercase().contains(q))
                })
            })
            .collect())
    }
    fn scan_calibre(&self, _: Option<PathBuf>) -> ApiResult<CalibreScan> {
        // `Import.dc.html`.
        Ok(CalibreScan {
            source: calibre_folder(),
            books: 1206,
            bytes: 3_400_000_000,
            seconds: 900,
            list: Vec::new(),
        })
    }
    fn jobs(&self) -> ApiResult<Vec<Job>> {
        // The compaction of `SettingsLibraries`.
        if settings_libraries_screen(&self.screen) {
            return Ok(vec![Job {
                id: JobId(1),
                kind: JobKind::Compact,
                library: LibraryId("fiction".into()),
                state: JobState::Running,
                done: 0,
                total: 0,
                percent: 40,
                current: None,
                step: None,
                seconds_left: None,
                message: None,
                warnings: Vec::new(),
                problem_books: 0,
                device: None,
            }]);
        }
        // "Find better covers" of `CoversFindBetterRunning.dc.html`.
        if self.screen == "covers-running" {
            return Ok(vec![Job {
                id: JobId(7),
                kind: JobKind::FindCovers,
                library: LibraryId("home".into()),
                state: JobState::Running,
                done: 3,
                total: 6,
                percent: 50,
                current: Some("Klara and the Sun".into()),
                step: None,
                seconds_left: Some(20),
                message: None,
                warnings: Vec::new(),
                problem_books: 0,
                device: None,
            }]);
        }
        // The bulk fetches of Library health (`HealthMissingRunning.dc.html`,
        // `HealthSmallCoverRunning.dc.html`).
        let fetch = match self.screen.as_str() {
            "health-missing-running" => Some((JobKind::FetchDetails, 3, 6, "Klara and the Sun")),
            "health-small-cover-running" => Some((JobKind::FindCovers, 1, 2, "Piranesi")),
            _ => None,
        };
        if let Some((kind, done, total, current)) = fetch {
            return Ok(vec![Job {
                id: JobId(7),
                kind,
                library: LibraryId("home".into()),
                state: JobState::Running,
                done,
                total,
                percent: (done * 100 / total) as u8,
                current: Some(current.into()),
                step: None,
                seconds_left: Some(20),
                message: None,
                warnings: Vec::new(),
                problem_books: 0,
                device: None,
            }]);
        }
        // `ImportProgress.dc.html` and `LibraryStatusStack.dc.html`.
        let (library, done, percent, seconds) = match self.screen.as_str() {
            "import-progress" => ("home", 412, 34, 600),
            "status-stack" => ("calibre", 214, 18, 360),
            "import-device-running" => ("home", 4, 33, 20),
            _ => return Ok(Vec::new()),
        };
        let e_reader = self.screen == "import-device-running";
        Ok(vec![Job {
            id: JobId(1),
            kind: JobKind::Import,
            library: LibraryId(library.into()),
            state: JobState::Running,
            done,
            total: if e_reader { 12 } else { 1206 },
            percent,
            current: Some(if e_reader { "Emma" } else { "Middlemarch" }.into()),
            step: Some(if e_reader {
                ImportStep::Copying
            } else {
                ImportStep::Converting(Format::Mobi)
            }),
            seconds_left: Some(seconds),
            message: None,
            warnings: vec![],
            problem_books: 0,
            device: e_reader.then(|| JobDevice {
                name: "Kobo Clara 2E".into(),
                here: true,
            }),
        }])
    }
    fn take_refused_books(&self) -> ApiResult<Vec<RefusedBook>> {
        use std::sync::atomic::Ordering;
        // `LibraryOfflineRefused`: Middlemarch and one more book, once.
        if self.screen.as_str() != "library-offline-refused"
            || self.refused_taken.swap(true, Ordering::Relaxed)
        {
            return Ok(Vec::new());
        }
        let library = LibraryId("home".into());
        Ok(vec![
            RefusedBook {
                library: library.clone(),
                book: BookId(1),
                title: Some("Middlemarch".into()),
            },
            RefusedBook {
                library,
                book: BookId(4),
                title: Some("Persuasion".into()),
            },
        ])
    }
    fn pending_changes(&self) -> ApiResult<PendingChanges> {
        Ok(match self.screen.as_str() {
            // `LibraryOffline.dc.html`.
            "offline" => PendingChanges {
                books: 1,
                highlights: 3,
                bookmarks: 0,
                words: 0,
            },
            // Three of five changes still to send (`LibraryStatusStack.dc.html`).
            "status-stack" => PendingChanges {
                books: 1,
                highlights: 2,
                bookmarks: 0,
                words: 0,
            },
            _ => PendingChanges::default(),
        })
    }
    fn library_stats(&self, library: &LibraryId) -> ApiResult<LibraryStats> {
        // The figures of `SettingsLibraries`.
        if self.screen.starts_with("settings") {
            return Ok(settings_stats(library));
        }
        let books = match (self.screen.as_str(), library.0.as_str()) {
            (_, "fiction") => 1206,
            (_, "kids") => 58,
            (_, "classics") => 96,
            (_, "work") => 38,
            (screen, "home") if !empty_library(screen) => 412 + added_count(screen),
            _ => 0,
        };
        Ok(LibraryStats {
            books,
            had_books: books > 0,
            ..LibraryStats::default()
        })
    }
    fn this_mac_libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(Vec::new())
    }
    fn notebook_counts(&self, _: &LibraryId) -> ApiResult<NotebookCounts> {
        // A new library has no highlight yet (`Welcome.dc.html`: "Notebook 0"), and the
        // library that comes in has the highlights of its books so far
        // (`ImportProgress.dc.html`: "Notebook 88").
        if empty_library(&self.screen) {
            return Ok(NotebookCounts::default());
        }
        if self.screen == "import-progress" {
            return Ok(NotebookCounts {
                highlights: 88,
                notes: 14,
                books: 6,
                words: 0,
            });
        }
        Ok(NotebookCounts {
            highlights: 214,
            notes: 38,
            books: 23,
            // "My Words 32" and "All books · 32 words" of `NotebookWords.dc.html`.
            words: 32,
        })
    }
    fn series_page(&self, _: &LibraryId, _: &str) -> ApiResult<SeriesPage> {
        Ok(series_samples::page(&self.screen))
    }
    fn facets_for(&self, library: &LibraryId, filter: &Filter) -> ApiResult<Facets> {
        if self.screen == "library-filter-genre" && *filter != Filter::default() {
            return Ok(series_samples::filter_genre_tabs());
        }
        if self.screen == "library-filter" && *filter != Filter::default() {
            return Ok(series_samples::filter_eliot_tabs());
        }
        if smart_samples::is_filter_screen(&self.screen) && *filter != Filter::default() {
            return Ok(smart_samples::filter_tabs());
        }
        self.facets(library)
    }
    fn facets(&self, _: &LibraryId) -> ApiResult<Facets> {
        let mut facets = self.base_facets();
        if self.screen == "library-filter-genre" || smart_samples::is_filter_screen(&self.screen) {
            series_samples::labels(&mut facets);
        }
        if smart_samples::is_filter_screen(&self.screen) {
            facets.smart_shelves = smart_samples::shelves(&self.screen);
            if self.screen == "library-filter-no-shelves" {
                facets.shelves.clear();
            }
        }
        if smart_samples::is_sheet_screen(&self.screen) {
            facets.smart_shelves = smart_samples::shelves(&self.screen);
            facets.languages = vec![FacetValue {
                value: "eng".into(),
                count: 371,
            }];
        }
        Ok(facets)
    }
    fn preview_smart_shelf(&self, _: &LibraryId, _: &SmartRules) -> ApiResult<SmartPreview> {
        Ok(smart_samples::preview(&self.screen, rows_for("library")))
    }
    /// The claims of `BookAccessibility.dc.html`; none for `book-accessibility-none`.
    fn book_accessibility(&self, _: &LibraryId, _: BookId) -> ApiResult<BookAccessibility> {
        if self.screen.starts_with("book-accessibility-none") {
            return Ok(BookAccessibility::default());
        }
        let values = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        Ok(BookAccessibility {
            access_modes: values(&["textual", "visual"]),
            access_modes_sufficient: values(&["textual"]),
            features: values(&[
                "displayTransformability",
                "alternativeText",
                "structuralNavigation",
                "tableOfContents",
                "MathML",
                "describedMath",
                "ttsMarkup",
                "aria",
            ]),
            hazards: values(&["none"]),
            summary: Some("Every image has a description. The formulas are in MathML, and the first formula also has a description in words. The chapters have headings at three levels.".into()),
            summary_language: Some("en".into()),
            conforms_to: values(&["EPUB Accessibility 1.1 - WCAG 2.2 Level AA"]),
            certifier: Some("Harbour Accessibility Checks".into()),
            certifier_credential: Some("Sample credential".into()),
            certification_date: Some("2026-11-20".into()),
            certifier_report: Some("https://example.com/keepers-almanac/accessibility-report".into()),
            exemptions: values(&["eaa-microenterprise"]),
            fixed_layout: false,
        })
    }

    fn book(&self, library: &LibraryId, book: BookId) -> ApiResult<BookDetail> {
        // `BookLoading`, `BookLoadingSkeleton`: the detail does not come during the capture,
        // once the screen has opened the book (`HOLD_DETAIL`); a load of the start of the
        // window still answers. The reply waits while the screen shows, so that its thread
        // is free for the next screen of `--serve`.
        let screen = self.screen.as_str();
        if HOLD_DETAIL.load(std::sync::atomic::Ordering::SeqCst)
            && matches!(screen, "book-loading" | "book-loading-skeleton")
        {
            let started = Instant::now();
            while self.screen.as_str() == screen && started.elapsed() < Duration::from_secs(120) {
                std::thread::sleep(Duration::from_millis(50));
            }
        }
        let mut detail = self.sample_book(library, book)?;
        // `StatsBookMenu`: the book of "Books finished" is finished in the library too, with
        // the rating and the date of its tile, so its menu says "Status: Read".
        if self.screen == "stats-book-menu" && detail.row.title == "Station Eleven" {
            detail.row.status = Some(ReadingStatus::Read);
            detail.row.percent_read = Some(100.0);
            detail.row.rating = Some(16);
            detail.reads = vec![ReadRecord {
                number: 1,
                started: Timestamp::parse_rfc3339("2026-10-03T10:00:00Z"),
                finished: Timestamp::parse_rfc3339("2026-10-20T10:00:00Z"),
                outcome: ReadOutcome::Finished,
                rating: Some(16),
            }];
        }
        // `BookMenuSendProgress`, `BookSendProgress`: on currently-reading on Goodreads at the
        // last sync, with 30 % sent two days ago; `BookMenuSendProgressOff`: on another shelf.
        let reading = match self.screen.as_str() {
            "book-menu-send-progress" | "book-send-progress" => Some(true),
            "book-menu-send-progress-off" => Some(false),
            _ => None,
        };
        if let Some(reading) = reading {
            detail.row.status = Some(ReadingStatus::CurrentlyReading);
            detail.row.percent_read = Some(43.0);
            detail.service_progress = vec![ryn_api::ServiceProgress {
                service: "goodreads".into(),
                currently_reading: reading,
                last_sent: Some(ryn_api::ServiceProgressSent {
                    percent: 30,
                    at: Timestamp(Timestamp::now().0 - 2 * 86_400_000),
                }),
            }];
        }
        if comics::is_comic_screen(&self.screen) {
            comics::comic_detail(&mut detail, &self.screen);
        }
        Ok(detail)
    }
    // A book file from the desktop (`ReaderOpened*.dc.html`, `LibraryFileNotOpened`).
    fn open_file(&self, _: &std::path::Path, _: Option<&LibraryId>) -> ApiResult<FileOpening> {
        let content = match self.screen.as_str() {
            "library-file-error" => {
                return Err(ApiError::invalid(ryn_text::text!(
                    "core-open-unreadable",
                    name = "Frankenstein.epub"
                )));
            }
            "reader-opened-other" => {
                return Ok(FileOpening::InLibrary {
                    library: LibraryId("classics".into()),
                    book: BookId(1),
                });
            }
            "comic-opened-file" | "comic-opened-bookmarks" => {
                let mut comic = self.open_comic(&LibraryId("home".into()), comics::LANTERN)?;
                comic.position = None;
                comic.series = None;
                FileContent::Comic(comic)
            }
            _ => {
                let mut book = self.open_reader(&LibraryId("home".into()), BookId(1))?;
                book.title = "Frankenstein".to_owned();
                book.position = None;
                book.bookmarks = Vec::new();
                FileContent::Book(book)
            }
        };
        Ok(FileOpening::Outside(Box::new(OpenFile {
            id: FileId(1),
            copy: PathBuf::from("/tmp/Frankenstein.epub"),
            content,
        })))
    }
    fn file_chapter(&self, _: FileId, index: u32) -> ApiResult<RenderChapter> {
        // A file outside the libraries has no highlight.
        let mut chapter = self.reader_chapter(&LibraryId("home".into()), BookId(1), index)?;
        chapter.highlights.clear();
        Ok(chapter)
    }
    fn file_page(&self, _: FileId, index: u32) -> ApiResult<PathBuf> {
        comics::comic_page(comics::LANTERN, index)
    }
    fn open_comic(&self, _: &LibraryId, book: BookId) -> ApiResult<ComicBook> {
        comics::comic_book(&self.screen, book)
    }
    fn comic_page(&self, _: &LibraryId, book: BookId, index: u32) -> ApiResult<PathBuf> {
        comics::comic_page(book, index)
    }

    /// The drop of `LibraryDrop.dc.html`: two new books and one already in the
    /// library.
    fn add_books(&self, _: &LibraryId, _: &[PathBuf]) -> ApiResult<AddReport> {
        Ok(AddReport {
            added: vec![BookId(4), BookId(5)],
            duplicates: vec![(PathBuf::from("Station Eleven.pdf"), BookId(10))],
            failed: vec![],
            skipped: vec![],
            ..AddReport::default()
        })
    }
    fn remove_book(&self, _: &LibraryId, _: BookId) -> ApiResult<()> {
        unsupported()
    }
    fn book_file(&self, _: &LibraryId, _: BookId) -> ApiResult<PathBuf> {
        unsupported()
    }
    fn set_status(&self, _: &LibraryId, _: BookId, _: Option<ReadingStatus>) -> ApiResult<()> {
        Ok(())
    }
    fn set_shelf(&self, _: &LibraryId, _: BookId, _: &str, _: bool) -> ApiResult<()> {
        Ok(())
    }
    fn set_rating(&self, _: &LibraryId, _: BookId, _: Option<u8>) -> ApiResult<()> {
        // `BookRatingRefused`: the owner of Sid’s iMac set this Mac to Guest meanwhile.
        if self.screen.as_str() == "book-rating-refused" {
            return Err(ApiError::new(
                ErrorKind::Forbidden,
                ryn_text::text!(
                    "server-level-too-low",
                    level = ryn_text::text!("server-level-guest"),
                    name = "Sid’s iMac",
                    needed = ryn_text::text!("server-level-read")
                ),
            ));
        }
        Ok(())
    }
    fn set_review(&self, _: &LibraryId, _: BookId, _: Option<String>) -> ApiResult<()> {
        Ok(())
    }
    fn record_progress(&self, _: &LibraryId, _: BookId, _: f32) -> ApiResult<()> {
        Ok(())
    }
    fn fetch_metadata(&self, _: &LibraryId, _: BookId) -> ApiResult<FetchReport> {
        unsupported()
    }
    fn count_words(&self, _: &LibraryId, _: BookId) -> ApiResult<WordCountReport> {
        unsupported()
    }
    fn detect_device(&self) -> ApiResult<Option<DeviceInfo>> {
        Ok(self.detect_devices()?.into_iter().next())
    }
    fn send_to_device(&self, _: &LibraryId, _: &[BookId]) -> ApiResult<SendReport> {
        unsupported()
    }
    /// The backups of `SettingsDevicesBackups`, and after the restore of
    /// `SettingsDevicesRestored` the backup that undoes it.
    fn device_backups(&self) -> ApiResult<Vec<DeviceBackup>> {
        if !backups_screen(&self.screen) {
            return Ok(Vec::new());
        }
        Ok(sample_backups(self.screen == "settings-ereaders-restored"))
    }
    fn detect_devices(&self) -> ApiResult<Vec<DeviceInfo>> {
        // `SyncNoDevice`, and the library boards without a device.
        if self.screen == "sync-none" || no_device(&self.screen) {
            return Ok(Vec::new());
        }
        // `SyncKindleMtp`: a Kindle that connects over MTP.
        if self.screen == "sync-kindle-mtp" {
            return Ok(vec![kindle_mtp_info()]);
        }
        // `SyncMtpBusy`, `SyncMtpHeld`: an MTP Kindle that Readwyn cannot read now.
        if mtp_blocked_screen(&self.screen) {
            return Ok(vec![mtp_blocked_info(&self.screen)]);
        }
        // `SyncKindle`: a classic Kindle, as the owner's image is.
        if kindle_screen(&self.screen) {
            return Ok(vec![kindle_info()]);
        }
        // `SyncKoboUnknownDatabase`: a Kobo Mini with a firmware older than 3.19.
        if kobo_unknown_screen(&self.screen) {
            return Ok(vec![kobo_mini_info()]);
        }
        // `SyncAndroidTolino`: a Tolino of the Android line.
        if self.screen == "sync-android-tolino" {
            return Ok(vec![android_tolino_info()]);
        }
        // The Kobo Clara 2E of the Sync boards; on `sync-tolino`, a Kobo-made Tolino.
        Ok(vec![DeviceInfo {
            name: "KOBOeReader".into(),
            mount_point: PathBuf::from("/Volumes/KOBOeReader"),
            model: Some("Kobo Clara 2E".into()),
            firmware: Some("4.41.23145".into()),
            art: Some("kobo-386".into()),
            id: Some("6f1d2c3a".into()),
            needs_access: false,
            blocked: None,
            key: Some("kobo:6f1d2c3a".into()),
            connection: DeviceConnection::Usb,
            free_bytes: Some(11_200_000_000),
            capacity_bytes: Some(16_000_000_000),
            book_count: Some(34),
            // The alert on unplug shows while Readwyn writes.
            writing: self.screen == "sync-eject",
            kind: ryn_api::DeviceKind::Kobo,
            unavailable: Vec::new(),
        }]
        .into_iter()
        .map(|mut device| {
            // In the App Sandbox, before the user selects the device in Finder, the app
            // cannot read its model.
            // The Tolino Vision Color: firmware 5.x, device ID 690, and the drawing of the
            // Kobo Libra Colour (390), as `ryn_kobo::drawing_product` gives it.
            if self.screen == "sync-tolino" {
                device.model = Some("Tolino Vision Color".into());
                device.firmware = Some("5.18.279364".into());
                device.art = Some("kobo-390".into());
            }
            if self.screen == "sync-access" {
                device.needs_access = true;
                device.model = None;
                device.firmware = None;
                device.art = None;
                device.id = None;
                device.key = None;
                device.book_count = None;
                device.free_bytes = None;
            }
            device
        })
        // `LibraryDeviceHints`: a Kindle too.
        .chain((self.screen == "library-device-hints").then(kindle_info))
        .collect())
    }
    fn sandboxed(&self) -> bool {
        matches!(
            self.screen.as_str(),
            "sync-access"
                | "settings-sandbox"
                | "import-sandbox"
                | "settings-libraries-command-line-damaged"
                | "settings-libraries-command-line-reset"
        )
    }
    /// `SettingsLibrariesCommandLineDamaged`: access.json does not parse.
    fn command_line_folders(&self) -> ApiResult<Vec<PathBuf>> {
        if matches!(
            self.screen.as_str(),
            "settings-libraries-command-line-damaged" | "settings-libraries-command-line-reset"
        ) {
            return Err(ApiError::new(
                ErrorKind::Io,
                ryn_text::text!("core-file-unreadable", what = "access"),
            )
            .marked(ErrorMark::FileDoesNotParse));
        }
        Ok(Vec::new())
    }
    fn preview_device_sync(
        &self,
        _: &LibraryId,
        _: &std::path::Path,
        direction: SyncDirection,
    ) -> ApiResult<SyncPreview> {
        if kindle_collections_screen(&self.screen) {
            return Ok(kindle_collections_preview(direction));
        }
        Ok(design_preview(&self.screen, direction))
    }
    /// `SyncDone`: the sync applies. It is Device → Readwyn, which writes nothing to the
    /// device, so the core reports no backup of the device database.
    fn apply_device_sync(&self, _: &LibraryId, _: u64, _: &SyncChoices) -> ApiResult<SyncReport> {
        if kindle_collections_screen(&self.screen) {
            return Ok(kindle_collections_report());
        }
        Ok(SyncReport::default())
    }
    /// The counts of the Sync boards: 8 and 5 changes; after the sync of `SyncDone`, 4
    /// changes to the device; after the sync of `SyncKindleCollectionsDone`, 3 changes
    /// from the Kindle.
    fn sync_counts(&self, _: &LibraryId, _: &std::path::Path) -> ApiResult<SyncCounts> {
        let count = |changes, books| ChangeCount { changes, books };
        // `LibraryDeviceHints`, `SyncNoneShared`: nothing to sync.
        if matches!(
            self.screen.as_str(),
            "library-device-hints" | "sync-none-shared"
        ) {
            return Ok(SyncCounts::default());
        }
        // Nothing goes to a Kobo whose database Readwyn does not know.
        if kobo_unknown_screen(&self.screen) {
            return Ok(SyncCounts {
                from_device: count(3, 2),
                to_device: count(0, 0),
            });
        }
        // `SyncAndroidTolino`: 2 highlights of notes.txt, and nothing goes to the Tolino.
        if self.screen == "sync-android-tolino" {
            return Ok(SyncCounts {
                from_device: count(2, 1),
                to_device: count(0, 0),
            });
        }
        if kindle_screen(&self.screen) {
            return Ok(SyncCounts {
                from_device: count(3, 2),
                // After the sync of `SyncKindleCollectionsDone`, nothing goes to the
                // Kindle: the card of the sidebar counts the 3 changes from the device, as
                // `sync-done` counts after its sync. Nothing goes to the Kindle of
                // `SyncKindleMtp` either: progress and collections are in `cc.db`.
                to_device: if self.screen == "sync-kindle-collections-done"
                    || self.screen == "sync-kindle-mtp"
                {
                    count(0, 0)
                } else if kindle_collections_screen(&self.screen) {
                    count(5, 3)
                } else {
                    count(1, 1)
                },
            });
        }
        Ok(if self.screen == "sync-done" {
            SyncCounts {
                from_device: count(0, 0),
                to_device: count(4, 3),
            }
        } else {
            SyncCounts {
                from_device: count(8, 3),
                to_device: count(5, 4),
            }
        })
    }
    /// "Recent syncs" of the Sync board.
    fn recent_syncs(&self, _: &LibraryId, _: u32) -> ApiResult<Vec<SyncRecord>> {
        let now = Timestamp::now();
        // `SyncAndroidTolino`: one sync from the Tolino, and one with Goodreads.
        if self.screen == "sync-android-tolino" {
            return Ok(vec![
                SyncRecord {
                    at: Timestamp(now.0 - 30 * 60_000),
                    peer: ANDROID_TOLINO_KEY.into(),
                    name: "Tolino".into(),
                    direction: Some(SyncDirection::FromDevice),
                    changes: 4,
                    unticked: 0,
                    left_out: 0,
                },
                SyncRecord {
                    at: Timestamp(now.0 - 5 * 86_400_000),
                    peer: "service:goodreads".into(),
                    name: "Goodreads".into(),
                    direction: None,
                    changes: 2,
                    unticked: 0,
                    left_out: 0,
                },
            ]);
        }
        let record = |minutes: i64, direction, changes, left_out| SyncRecord {
            at: Timestamp(now.0 - minutes * 60_000),
            peer: "kobo:6f1d2c3a".into(),
            name: "Kobo Clara 2E".into(),
            direction,
            changes,
            unticked: 0,
            left_out,
        };
        Ok(vec![
            record(30, Some(SyncDirection::ToDevice), 11, 0),
            record(32, Some(SyncDirection::FromDevice), 4, 1),
            SyncRecord {
                at: Timestamp(now.0 - 5 * 86_400_000),
                peer: "service:goodreads".into(),
                name: "Goodreads".into(),
                direction: None,
                changes: 2,
                unticked: 0,
                left_out: 0,
            },
        ])
    }
    /// "Your e-readers" of `SyncNoDevice`, and the e-readers of `SettingsDevices` and
    /// `SettingsDevicesBackups`.
    fn known_devices(&self) -> ApiResult<Vec<KnownDevice>> {
        if backups_screen(&self.screen) {
            return Ok(backups_ereaders());
        }
        if self.screen.starts_with("settings") {
            return Ok(settings_ereaders());
        }
        // A new user has never connected a device: the sidebar card of `Welcome.dc.html`
        // says how to connect one.
        if empty_library(&self.screen) {
            return Ok(Vec::new());
        }
        let now = Timestamp::now();
        if self.screen == "sync-android-tolino" {
            return Ok(vec![KnownDevice {
                key: ANDROID_TOLINO_KEY.into(),
                name: "Tolino".into(),
                custom_name: None,
                model: Some("Tolino".into()),
                volume: "tolino".into(),
                art: None,
                first_synced: Timestamp::parse_rfc3339("2026-11-03T10:00:00Z").unwrap(),
                last_synced: Some(Timestamp(now.0 - 3_600_000)),
                books: 2,
                connected: Some(PathBuf::from("/Volumes/tolino")),
            }]);
        }
        if kindle_screen(&self.screen) {
            return Ok(vec![KnownDevice {
                key: "kindle:5c2ab494".into(),
                name: "Kindle".into(),
                custom_name: None,
                model: None,
                volume: "Kindle".into(),
                art: Some("kindle".into()),
                first_synced: Timestamp::parse_rfc3339("2026-11-03T10:00:00Z").unwrap(),
                last_synced: Some(Timestamp(now.0 - 3_600_000)),
                books: 5,
                connected: Some(kindle_mount(&self.screen)),
            }]);
        }
        if kobo_unknown_screen(&self.screen) {
            return Ok(vec![KnownDevice {
                key: "kobo:3e1f0a2b".into(),
                name: "Kobo Mini".into(),
                custom_name: None,
                model: Some("Kobo Mini".into()),
                volume: "KOBOeReader".into(),
                art: Some("kobo-340".into()),
                first_synced: Timestamp::parse_rfc3339("2026-11-03T10:00:00Z").unwrap(),
                last_synced: Some(Timestamp(now.0 - 3_600_000)),
                books: 5,
                connected: Some(PathBuf::from("/Volumes/KOBOeReader")),
            }]);
        }
        let connected = (self.screen != "sync-none" && !mtp_blocked_screen(&self.screen))
            .then(|| PathBuf::from("/Volumes/KOBOeReader"));
        let clara = if self.screen == "sync-tolino" {
            "Tolino Vision Color"
        } else {
            "Kobo Clara 2E"
        };
        Ok(vec![
            KnownDevice {
                key: "kobo:6f1d2c3a".into(),
                name: clara.into(),
                custom_name: None,
                model: Some(clara.into()),
                volume: "KOBOeReader".into(),
                art: Some("kobo-386".into()),
                first_synced: Timestamp::parse_rfc3339("2024-03-14T10:00:00Z").unwrap(),
                last_synced: Some(Timestamp(now.0 - 2 * 3_600_000)),
                // The books synced: the Kobo holds 34, 3 of them not in the library
                // (`SyncNoDevice.dc.html`).
                books: 31,
                connected,
            },
            KnownDevice {
                key: "kobo:9a0b".into(),
                name: "Kobo Libra 2".into(),
                custom_name: None,
                model: Some("Kobo Libra 2".into()),
                volume: "KOBOeReader".into(),
                art: Some("kobo-388".into()),
                first_synced: Timestamp::parse_rfc3339("2025-11-02T10:00:00Z").unwrap(),
                last_synced: Timestamp::parse_rfc3339("2026-08-02T10:00:00Z"),
                books: 12,
                connected: None,
            },
        ])
    }
    fn device_import_books(
        &self,
        _: &LibraryId,
        _: &std::path::Path,
    ) -> ApiResult<DeviceImportBooks> {
        Ok(device_import::books(&self.screen))
    }
    fn device_import_looks(
        &self,
        _: &std::path::Path,
        keys: &[String],
    ) -> ApiResult<Vec<DeviceImportLook>> {
        Ok(device_import::looks(keys))
    }
    fn device_books(&self, _: &LibraryId) -> ApiResult<DeviceContents> {
        // `LibraryOnDevice.dc.html`, `LibraryListOnDevice.dc.html`: five books are on the
        // Kobo.
        if on_device_screen(&self.screen) {
            return Ok(DeviceContents {
                in_library: [1, 2, 3, 5, 9].map(BookId).to_vec(),
                not_in_library: vec![],
                registered: None,
                // `LibraryDeviceHints`: the Kobo adds one of them after the eject.
                not_yet_added: u32::from(self.screen == "library-device-hints"),
            });
        }
        if kindle_screen(&self.screen) {
            return Ok(DeviceContents {
                in_library: vec![BookId(1)],
                not_in_library: vec![DeviceBookInfo {
                    title: "Kindle User's Guide, 2nd Ed.".into(),
                    author: Some("Amazon".into()),
                    path: "documents/Kindle_Users_Guide.azw".into(),
                    on_card: false,
                    percent_read: Some(5.5),
                    in_device_database: true,
                    size: Some(459_902),
                }],
                registered: Some(RegisteredDevice {
                    key: "kindle:5c2ab494".into(),
                    model: None,
                    volume: "Kindle".into(),
                    first_seen: Timestamp::parse_rfc3339("2026-11-03T10:00:00Z").unwrap(),
                }),
                not_yet_added: 0,
            });
        }
        // `SyncAndroidTolino`: one book of the Tolino is not in the library.
        if self.screen == "sync-android-tolino" {
            return Ok(DeviceContents {
                in_library: vec![BookId(1), BookId(2)],
                not_in_library: vec![DeviceBookInfo {
                    title: "Willkommen bei tolino".into(),
                    author: Some("tolino media".into()),
                    path: "Books/Preinstalled/Willkommen.epub".into(),
                    on_card: false,
                    percent_read: None,
                    in_device_database: true,
                    size: Some(812_000),
                }],
                registered: Some(RegisteredDevice {
                    key: ANDROID_TOLINO_KEY.into(),
                    model: Some("Tolino".into()),
                    volume: "tolino".into(),
                    first_seen: Timestamp::parse_rfc3339("2026-11-03T10:00:00Z").unwrap(),
                }),
                not_yet_added: 0,
            });
        }
        // `SyncKoboUnknownDatabase`: one book of the Kobo Mini is not in the library.
        if kobo_unknown_screen(&self.screen) {
            return Ok(DeviceContents {
                in_library: vec![BookId(1)],
                not_in_library: vec![device_book(
                    "The Kobo Store sampler",
                    "Rakuten Kobo",
                    "kepub",
                    None,
                    400_000,
                )],
                registered: Some(RegisteredDevice {
                    key: "kobo:3e1f0a2b".into(),
                    model: Some("Kobo Mini".into()),
                    volume: "KOBOeReader".into(),
                    first_seen: Timestamp::parse_rfc3339("2026-11-03T10:00:00Z").unwrap(),
                }),
                not_yet_added: 0,
            });
        }
        Ok(DeviceContents {
            // `LibrarySortAuthor.dc.html`: Middlemarch is the book 4 of its sample.
            in_library: match self.screen.as_str() {
                "library-sort-author" => vec![BookId(4)],
                // `SyncNoneShared`: no book is on both sides.
                "sync-none-shared" => vec![],
                _ => vec![BookId(1)],
            },
            // `SyncDeviceOnly`: three books on the device are not in the library.
            not_in_library: vec![
                device_book(
                    "The Kobo Store sampler",
                    "Rakuten Kobo",
                    "kepub",
                    None,
                    400_000,
                ),
                device_book("Emma", "Jane Austen", "kepub", Some(62.0), 1_100_000),
                device_book("Daniel Deronda", "George Eliot", "epub", None, 2_000_000),
            ],
            registered: Some(RegisteredDevice {
                key: "kobo:6f1d2c3a".into(),
                model: Some("Kobo Clara 2E".into()),
                volume: "KOBOeReader".into(),
                first_seen: Timestamp::parse_rfc3339("2024-03-14T10:00:00Z").unwrap(),
            }),
            not_yet_added: 0,
        })
    }
    fn device_options(&self) -> ApiResult<DeviceOptions> {
        Ok(DeviceOptions {
            skip_finished_when_reopened: true,
            convert_to_kepub: true,
            merge: true,
            kindle_content_type: ryn_api::KindleContentType::Ebok,
        })
    }
    fn set_device_options(&self, _: DeviceOptions) -> ApiResult<()> {
        Ok(())
    }
    /// Middlemarch is on the Kobo, as KEPUB (`BookDetails`).
    fn device_files(&self, _: &LibraryId, book: BookId) -> ApiResult<Vec<DeviceFile>> {
        if book != BookId(1) {
            return Ok(Vec::new());
        }
        Ok(vec![DeviceFile {
            key: "kobo:design".into(),
            device_name: "Kobo Clara 2E".into(),
            mount: PathBuf::from("/Volumes/KOBOeReader"),
            path: "Readwyn/Middlemarch.kepub.epub".into(),
            format: if comics::is_comic_screen(&self.screen) {
                DeviceFileFormat::Cbz
            } else {
                DeviceFileFormat::Kepub
            },
            size: 1_900_000,
            // `ComicBookDetails.dc.html`: the comic went to the Kobo on the day of its
            // first read.
            sent: Timestamp::parse_rfc3339(if comics::is_comic_screen(&self.screen) {
                "2026-10-18T10:00:00Z"
            } else {
                "2026-10-02T10:00:00Z"
            }),
        }])
    }
    fn services(&self) -> ApiResult<Vec<ServiceInfo>> {
        // `SettingsLibrariesServiceKey`, `SettingsServiceKey`, `SyncServiceNoKey`: Goodreads
        // without a developer key; `SettingsServiceKeyRefused`: a saved key and a connected
        // account.
        let no_key = matches!(
            self.screen.as_str(),
            "settings-libraries-no-key" | "settings-service-key" | "sync-no-key"
        );
        Ok(vec![ServiceInfo {
            id: "goodreads".into(),
            name: "Goodreads".into(),
            // `BookMenu`, `BookAudiobook`, `LibraryBookMenu`, `LibraryBookMenuKey`: no account,
            // so the menu has no "Send progress to Goodreads".
            connected: !no_key
                && !matches!(
                    self.screen.as_str(),
                    "book-menu" | "book-audiobook" | "library-book-menu" | "library-book-menu-key"
                )
                && !self.screen.starts_with("book-menu-rest-"),
            last_synced: (!no_key).then(|| Timestamp(Timestamp::now().0 - 86_400_000)),
            developer_key: if no_key {
                ryn_api::DeveloperKeyState::Missing
            } else if self.screen == "settings-service-key-refused" {
                ryn_api::DeveloperKeyState::Saved
            } else {
                ryn_api::DeveloperKeyState::Configured
            },
        }])
    }
    fn begin_connect(&self, _: &str) -> ApiResult<AuthStart> {
        unsupported()
    }
    fn finish_connect(&self, _: &str) -> ApiResult<()> {
        unsupported()
    }
    fn preview_service_sync(&self, _: &LibraryId, _: &str) -> ApiResult<ServiceSyncPreview> {
        // `SyncServiceReviewNone.dc.html`: Readwyn and Goodreads agree.
        if self.screen == "service-review-none" {
            return Ok(ServiceSyncPreview::default());
        }
        // `SyncServiceReviewNoneLeftOut.dc.html`: nothing to sync, and a book whose ISBN search
        // lost the connection.
        if self.screen == "service-review-none-left-out" {
            return Ok(ServiceSyncPreview {
                changes: Vec::new(),
                left_out: vec![ryn_api::ServiceLeftOut {
                    book: BookId(9),
                    title: "Project Hail Mary".to_owned(),
                    reason: ryn_text::text!("fault-network-lost").to_owned(),
                }],
                progress: Vec::new(),
            });
        }
        // `SyncServiceReviewNoneProgress.dc.html`: nothing to sync, and a book whose progress
        // differs from the last progress sent.
        if self.screen == "service-review-none-progress" {
            return Ok(ServiceSyncPreview {
                progress: vec![service_progress_note()],
                ..ServiceSyncPreview::default()
            });
        }
        // The same with 40 books left out: the list scrolls, and Done stays in view.
        if self.screen == "service-review-none-left-out-long" {
            return Ok(ServiceSyncPreview {
                changes: Vec::new(),
                left_out: (1..=40)
                    .map(|n| ryn_api::ServiceLeftOut {
                        book: BookId(n),
                        title: format!("Book {n}"),
                        reason: ryn_text::text!("fault-network-lost").to_owned(),
                    })
                    .collect(),
                progress: Vec::new(),
            });
        }
        Ok(service_review_sample())
    }
    fn sync_service(
        &self,
        _: &LibraryId,
        _: &str,
        _: &[ServiceChange],
    ) -> ApiResult<ServiceSyncReport> {
        unsupported()
    }
    fn preview_goodreads_import(
        &self,
        _: &LibraryId,
        _: &str,
    ) -> ApiResult<GoodreadsImportPreview> {
        // `ImportGoodreadsNotExport.dc.html`: a CSV file without the column "Book Id".
        if self.screen == "goodreads-import-not-export" {
            return Err(ApiError::invalid(ryn_text::text!(
                "core-goodreads-export-no-column",
                column = "Book Id"
            )));
        }
        Ok(goodreads_import_sample(
            self.screen == "goodreads-import-nothing",
        ))
    }
    fn import_goodreads(
        &self,
        _: &LibraryId,
        _: &str,
        changes: &[ServiceChange],
    ) -> ApiResult<ServiceSyncReport> {
        Ok(goodreads_import_report_sample(changes))
    }
    fn open_reader(&self, _: &LibraryId, book: BookId) -> ApiResult<ReaderBook> {
        let title = match self.screen.as_str() {
            "reader-title-long" => {
                "Middlemarch: A Study of Provincial Life, in Eight Books, with an Introduction, Notes, and Appendices by the Editors of the Edition"
            }
            _ => "Middlemarch",
        };
        let head = match self.screen.as_str() {
            "reader-head-long" => {
                "Book II · Chapter 20 · In which Dorothea, newly married, finds Rome a city of visible history"
            }
            _ => "Book II · Chapter XX",
        };
        if self.screen == "reader-scroll-bookmark" {
            let mut reader = scroll_book(book, title);
            let start = scroll_offset(SCROLL_XX, SCROLL_TEXT[0]);
            reader.set_bookmarks(vec![sample_bookmark(
                "here",
                "text/chapter20.xhtml",
                start,
                "Book II · Chapter XX",
                SCROLL_TEXT[0],
                Timestamp::now(),
            )]);
            return Ok(reader);
        }
        if self.screen.starts_with("reader-scroll") {
            return Ok(scroll_book(book, title));
        }
        // `ReaderHighlights` shows Chapter XX, the third chapter, with the bookmarks of the
        // board ("Bookmarks 4").
        if bookmark_screen(&self.screen) || self.screen == "reader-highlights" {
            return Ok(bookmark_book(book, title, &self.screen));
        }
        if mid_book(&self.screen) {
            return Ok(ReaderBook {
                opened_from_device: None,
                book,
                title: title.into(),
                chapters: (0..=MID_BOOK_CHAPTERS)
                    .map(|n| format!("text/chapter{}.xhtml", n + 1))
                    .collect(),
                chapter_lengths: mid_book_lengths(&self.screen),
                toc: mid_book_toc(),
                position: None,
                language: Some("eng".into()),
                bookmarks: Vec::new(),
            });
        }
        Ok(ReaderBook {
            opened_from_device: None,
            book,
            title: title.into(),
            chapters: vec!["text/chapter20.xhtml".into()],
            chapter_lengths: vec![chapter_for(&self.screen).length],
            toc: vec![TocEntry {
                title: head.into(),
                depth: 0,
                chapter: 0,
                offset: 0,
            }],
            position: None,
            // A book in Japanese for the offer of a font (`ReaderScriptOffer.dc.html`).
            language: Some(if self.screen == "reader-script-offer" {
                "ja".into()
            } else {
                "eng".into()
            }),
            bookmarks: Vec::new(),
        })
    }
    fn reader_chapter(&self, _: &LibraryId, _: BookId, index: u32) -> ApiResult<RenderChapter> {
        if self.screen.starts_with("reader-scroll") {
            return Ok(scroll_chapter(index));
        }
        Ok(chapter_at(&self.screen, index))
    }
    fn my_words(&self, _: Option<&WordBook>) -> ApiResult<MyWords> {
        let mut words = design_words(self.screen == "words-empty");
        if self.screen == "notebook-words-long" {
            let phrase = "take something with a pinch of salt, and then a little more salt";
            let mut group = words.groups[0].clone();
            group.headword = phrase.into();
            if let Some(entry) = &mut group.entry {
                entry.headword = phrase.into();
                entry.pronunciation = Some("teɪk ˈsʌmθɪŋ wɪð ə pɪn(t)ʃ əv sɔːlt".into());
            }
            for term in &mut group.terms {
                term.term = phrase.into();
                term.book_title = Some(LONG_TITLE.into());
            }
            words.groups.insert(0, group);
            words.books[0].title = LONG_TITLE.into();
        }
        Ok(words)
    }

    fn look_up(&self, paragraph: &str, position: u32) -> ApiResult<Option<Lookup>> {
        let mut found = design_lookup(paragraph, position);
        if no_dictionary_screen(&self.screen) {
            // No dictionary is ready (Linux before the download of Open English WordNet): the word
            // without an entry and without a source, not yet in My Words ("Save to My
            // Words" on `LinuxReaderLookup.dc.html` and `LinuxLookupDownload.dc.html`).
            return Ok(found.map(|mut lookup| {
                lookup.source.clear();
                lookup.sources.clear();
                lookup.readings.truncate(1);
                for reading in &mut lookup.readings {
                    reading.entry = None;
                    reading.saved = false;
                }
                lookup
            }));
        }
        if let Some(lookup) = &mut found {
            stress_lookup(&self.screen, lookup);
        }
        Ok(found)
    }
    /// Speaks in silence until a stop: the speak button shows its speaking state.
    fn speak(&self, _: &str, _: Option<&WordBook>) -> ApiResult<()> {
        SPEECH_STOPPED.store(false, std::sync::atomic::Ordering::SeqCst);
        while !SPEECH_STOPPED.load(std::sync::atomic::Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(50));
        }
        Ok(())
    }
    fn stop_speaking(&self) -> ApiResult<()> {
        SPEECH_STOPPED.store(true, std::sync::atomic::Ordering::SeqCst);
        Ok(())
    }
    /// The voice of the EditDetails preview: British, from the spelling.
    fn book_voice(&self, _: &LibraryId, _: BookId) -> ApiResult<BookVoice> {
        Ok(BookVoice {
            automatic: Some("en-GB".into()),
            source: Some(VoiceSource::Spelling),
            chosen: None,
        })
    }
    /// Settings › Reading › Listen (`SettingsSpeak.dc.html`).
    fn speak_settings(&self, _: &[String]) -> ApiResult<SpeakSettings> {
        Ok(listen_samples::speak_settings(&self.screen))
    }
    fn ready_voices(&self, _: &str) -> ApiResult<Vec<VoiceOption>> {
        Ok(listen_samples::ready_voices())
    }
    fn audiobook(&self, _: &LibraryId, _: BookId) -> ApiResult<AudiobookState> {
        Ok(listen_samples::audiobook(&self.screen))
    }
    /// The English voices of the sample data.
    fn voices(&self, language: &str) -> ApiResult<Vec<String>> {
        if self.screen == "edit-voice-none" {
            return Ok(Vec::new());
        }
        Ok(match language {
            "eng" | "en" => ["en-AU", "en-GB", "en-IN", "en-US"]
                .map(String::from)
                .to_vec(),
            "tam" | "ta" => vec!["ta-IN".to_owned()],
            _ => Vec::new(),
        })
    }
    fn set_reading_position(&self, _: &LibraryId, _: BookId, _: &ReadingPosition) -> ApiResult<()> {
        Ok(())
    }
    fn reader_settings(&self) -> ApiResult<ReaderSettings> {
        Ok(ReaderSettings::default())
    }
    /// The font of `ReaderFontsAdded.dc.html`: Literata under the name of the board.
    fn reader_fonts(&self) -> ApiResult<Vec<AddedFont>> {
        if self.screen != "reader-text-added" {
            return Ok(Vec::new());
        }
        let mut face = ryn_ui::fonts::data("Literata-Regular").unwrap().to_vec();
        for (from, to) in [("Literata", "Vollkorn")] {
            let utf16 = |text: &str| -> Vec<u8> {
                text.encode_utf16().flat_map(u16::to_be_bytes).collect()
            };
            for (from, to) in [
                (from.as_bytes().to_vec(), to.as_bytes().to_vec()),
                (utf16(from), utf16(to)),
            ] {
                let mut at = 0;
                while let Some(found) = face[at..].windows(from.len()).position(|w| w == from) {
                    face[at + found..at + found + to.len()].copy_from_slice(&to);
                    at += found + to.len();
                }
            }
        }
        Ok(vec![AddedFont {
            id: ADDED_FONT,
            family: "Vollkorn".into(),
            faces: vec![face],
        }])
    }
    // The footer of the reader preview: "18 min left in chapter".
    fn reading_time_left(
        &self,
        _: &LibraryId,
        _: BookId,
        _: &ReadingPosition,
    ) -> ApiResult<TimeLeft> {
        if comics::is_comic_screen(&self.screen) {
            return Ok(comics::time_left(&self.screen));
        }
        Ok(TimeLeft {
            chapter_seconds: Some(18 * 60),
            book_seconds: Some(14 * 3600),
            words_per_minute: 250,
        })
    }
    fn set_reader_settings(&self, _: ReaderSettings) -> ApiResult<()> {
        Ok(())
    }
    fn appearance(&self) -> ApiResult<Appearance> {
        Ok(Appearance {
            accessibility: board_accessibility(&self.screen),
            ..Appearance::default()
        })
    }
    /// "Change spine" of `EditDetailsSpine.dc.html`: the sample spine of Middlemarch.
    fn spine_image(
        &self,
        _: &LibraryId,
        _: BookId,
        source: &SpineSource,
    ) -> ApiResult<SpinePreview> {
        Ok(sample_spine(match source {
            SpineSource::BookFile => SpineOrigin::BookFile,
            _ => SpineOrigin::Chosen,
        }))
    }
    fn library_3d_books(&self, _: &LibraryId) -> ApiResult<Vec<Library3dBook>> {
        let guest = self.screen == "library-3d-book-guest";
        let count = if self.screen == "library-3d-tier" {
            5_012
        } else {
            10_000
        };
        Ok(design_books_3d(count)
            .into_iter()
            .map(|b| if guest { b.without_reading() } else { b })
            .collect())
    }
    /// The language of the app (`SettingsLanguage*.dc.html`, `LinuxSettingsLanguage*.dc.html`,
    /// `LibraryLanguageOffer*.dc.html`). The offer of a language shows only on its screens.
    fn language_setting(&self) -> ApiResult<LanguageSetting> {
        let linux = cfg!(target_os = "linux");
        let offer = self.screen.starts_with("library-language-offer");
        Ok(LanguageSetting {
            chosen: match self.screen.as_str() {
                "settings-language-restart" if linux => Some("ta".into()),
                "settings-language-restart" => Some("de".into()),
                "settings-language-downloading" => Some("ta".into()),
                _ => None,
            },
            system: vec![if offer { "ta-IN" } else { "en-US" }.into()],
            offers_closed: if offer { Vec::new() } else { vec!["ta".into()] },
        })
    }
    /// The Readwyn font of each script, with the sizes of the boards. A script with a Readwyn
    /// font in the folder of `RYN_SCRIPT_FONTS` has it ready and in use.
    fn script_fonts(&self) -> ApiResult<Vec<ScriptFont>> {
        let sizes = [800_000, 23_200_000, 42_900_000, 28_800_000, 34_200_000];
        let mut fonts: Vec<ScriptFont> = Script::ALL
            .into_iter()
            .zip(sizes)
            .map(|(script, size)| ScriptFont {
                script,
                size,
                ready: false,
                download: DictionaryState::NotDownloaded,
                used: None,
                families: Vec::new(),
                serif_families: Vec::new(),
            })
            .collect();
        let downloading = |done: u64, total: u64| DictionaryState::Downloading {
            done,
            total: Some(total),
            seconds_left: None,
        };
        let ready = |font: &mut ScriptFont| {
            font.ready = true;
            font.used = Some(ScriptFontUse::Readwyn);
        };
        match self.screen.as_str() {
            // `SettingsLanguageFonts.dc.html`: each state of a row.
            "settings-language-fonts" => {
                ready(&mut fonts[0]);
                fonts[1].download = downloading(3_100_000, 23_200_000);
                fonts[2].download = DictionaryState::Failed {
                    message: "The download stopped: this Mac could not reach the server.".into(),
                };
            }
            "settings-language-remove" | "library-language-offer-ready" => ready(&mut fonts[0]),
            "settings-language-restart" if cfg!(target_os = "linux") => ready(&mut fonts[0]),
            "settings-language-downloading" | "library-language-offer-downloading" => {
                fonts[0].download = downloading(300_000, 800_000)
            }
            "library-language-offer-failed" => {
                fonts[0].download = DictionaryState::Failed {
                    message: "The download stopped: this computer could not reach the server."
                        .into(),
                }
            }
            _ => {}
        }
        // The Readwyn fonts of `RYN_SCRIPT_FONTS` are ready and in use on every screen.
        for font in &mut fonts {
            if let Some(readwyn) = crate::readwyn_fonts::readwyn_font(font.script) {
                ready(font);
                font.download = DictionaryState::NotDownloaded;
                font.families = readwyn.families.clone();
                font.serif_families = readwyn.serif_families.clone();
            }
        }
        Ok(fonts)
    }
    /// The faces of the Readwyn font of `script` in the folder of `RYN_SCRIPT_FONTS`, else
    /// none, as for a font that is not downloaded.
    fn script_font_faces(&self, script: Script) -> ApiResult<Vec<Vec<u8>>> {
        Ok(crate::readwyn_fonts::readwyn_faces(script).unwrap_or_default())
    }
    /// The materials of the 3D library (`Library3dDownload.dc.html`, `Library3dDownloading.dc.html`,
    /// `Settings3d.dc.html`, `Settings3dDownloading.dc.html`, `Settings3dNoMaterials.dc.html`).
    fn library_3d_materials(&self, _: Option<&str>) -> ApiResult<Library3dMaterials> {
        let downloading = DictionaryState::Downloading {
            done: 34_000_000,
            total: Some(84_000_000),
            seconds_left: Some(70),
        };
        Ok(match self.screen.as_str() {
            "library-3d-materials" => Library3dMaterials {
                folder: "/nowhere".into(),
                missing: 84_000_000,
                ..Library3dMaterials::default()
            },
            "library-3d-materials-downloading" | "settings-3d-downloading" => Library3dMaterials {
                folder: "/nowhere".into(),
                missing: 50_000_000,
                kept: 34_000_000,
                download: downloading,
                accepted: true,
            },
            "settings-3d-none" => Library3dMaterials::default(),
            // The other screens: every file is there; `READWYN_LIBRARY3D_ASSETS` gives the assets.
            _ => Library3dMaterials {
                kept: 84_000_000,
                accepted: true,
                ..Library3dMaterials::default()
            },
        })
    }
    fn library_3d_settings(&self) -> ApiResult<Library3dSettings> {
        let mut settings = Library3dSettings {
            controls_shown: self.screen != "library-3d",
            ..Library3dSettings::default()
        };
        if self.screen == "library-3d-tier" {
            settings.set_library(
                &LibraryId("home".into()),
                Library3dState {
                    chosen: None,
                    automatic: Some("gallery".into()),
                    shown: Some("gallery".into()),
                },
            );
        }
        // `SettingsLibraries.dc.html`: Kids has the larger space "Home library" by choice;
        // automatic would give the reading nook.
        if settings_libraries_screen(&self.screen) {
            settings.set_library(
                &LibraryId("kids".into()),
                Library3dState {
                    chosen: Some("home".into()),
                    automatic: Some("nook".into()),
                    shown: Some("home".into()),
                },
            );
        }
        Ok(settings)
    }
    fn set_appearance(&self, _: Appearance) -> ApiResult<()> {
        Ok(())
    }
    fn create_highlight(
        &self,
        _: &LibraryId,
        _: BookId,
        _: &NewHighlight,
    ) -> ApiResult<Annotation> {
        unsupported()
    }
    fn update_highlight(
        &self,
        _: &LibraryId,
        _: BookId,
        _: &str,
        _: &HighlightChange,
    ) -> ApiResult<()> {
        unsupported()
    }
    fn delete_highlight(&self, _: &LibraryId, _: BookId, id: &str) -> ApiResult<()> {
        self.deleted.lock().unwrap().push(id.to_owned());
        Ok(())
    }
    fn search_highlights(&self, library: &LibraryId, query: &str) -> ApiResult<Vec<HighlightHits>> {
        let detail = self.book(library, BookId(1))?;
        let annotations: Vec<Annotation> = detail
            .annotations
            .into_iter()
            .filter(|a| {
                ryn_api::notebook::matches_query(&a.text, query)
                    || a.note
                        .as_deref()
                        .is_some_and(|n| ryn_api::notebook::matches_query(n, query))
            })
            .collect();
        Ok(if annotations.is_empty() {
            Vec::new()
        } else {
            vec![HighlightHits {
                book: BookId(1),
                title: detail.row.title,
                authors: detail.row.authors,
                annotations,
            }]
        })
    }

    // The Settings window: `SettingsLibraries`, `SettingsDevices`, `SettingsReading`,
    // `SettingsWordNet`, `SettingsRemoteRead`.
    fn on_device_connect(&self) -> ApiResult<OnDeviceConnect> {
        Ok(OnDeviceConnect::ShowSync)
    }
    fn dictionaries(&self) -> ApiResult<Vec<DictionaryInfo>> {
        Ok(settings_dictionaries(&self.screen))
    }
    /// The card of a new version (`LinuxLibrary`, `LinuxUpdateServer`).
    fn update_notices(&self) -> ApiResult<Vec<UpdateNotice>> {
        Ok(match self.screen.as_str() {
            "update-app" => vec![UpdateNotice {
                kind: UpdateKind::App,
                version: "0.2.0".into(),
                current: "0.1.0".into(),
                download: "https://readwyn.com/download".into(),
                server_name: None,
            }],
            "update-server" => vec![UpdateNotice {
                kind: UpdateKind::Server,
                version: "0.2.0".into(),
                current: "0.1.0".into(),
                download: "https://readwyn.com/download/server".into(),
                server_name: Some("Sid’s NAS".into()),
            }],
            _ => Vec::new(),
        })
    }
    /// The card of a crash report (`LibraryClosedUnexpectedly`).
    // `SettingsLibrariesCommandLine` (outside the App Sandbox: "Install…") and
    // `SettingsLibrariesCommandLineStore` (the App Store build: the command and "Copy command").
    fn command_line(&self) -> ApiResult<Option<ryn_api::CommandLine>> {
        let store = match self.screen.as_str() {
            "settings-libraries-command-line" => false,
            "settings-libraries-command-line-store"
            | "settings-libraries-command-line-damaged"
            | "settings-libraries-command-line-reset" => true,
            _ => return Ok(None),
        };
        Ok(Some(ryn_api::CommandLine {
            program: "/Applications/Readwyn.app/Contents/Helpers/readwyn-cli".into(),
            link: ryn_api::command_line::LINK.into(),
            // `SettingsLibrariesCommandLineDamaged` shows the installed program.
            state: if self.screen.ends_with("-damaged") || self.screen.ends_with("-reset") {
                ryn_api::CommandLineState::Installed
            } else {
                ryn_api::CommandLineState::Missing
            },
            can_install: !store,
        }))
    }
    fn crash_report(&self) -> ApiResult<Option<CrashReport>> {
        Ok((self.screen == "crash-report").then(|| CrashReport {
            path: "/Users/admin/Library/Application Support/readwyn/Crash Reports/readwyn-2026-11-17-120000-app-1.txt".into(),
        }))
    }
    fn offline_storage(&self) -> ApiResult<OfflineBooks> {
        Ok(OfflineBooks {
            books: 12,
            bytes: 1_100_000_000,
        })
    }

    // Library health (`Health*.dc.html`).
    fn library_health(&self, _: &LibraryId) -> ApiResult<health::LibraryHealth> {
        let mut health = health_samples::health();
        // `HealthChecksNotRead`: Sid’s iMac did not read 66 files of the library yet.
        if self.screen == "health-checks-not-read" {
            health.unchecked = 66;
        }
        Ok(health)
    }
    fn health_findings(&self, _: &LibraryId, check: health::Check) -> ApiResult<health::Findings> {
        Ok(health_samples::findings(check))
    }
    fn merge_plan(
        &self,
        _: &LibraryId,
        keep: BookId,
        _: &[BookId],
    ) -> ApiResult<health::MergePlan> {
        Ok(health_samples::plan(keep))
    }
    fn preview_fix(
        &self,
        _: &LibraryId,
        request: &health::FixRequest,
    ) -> ApiResult<health::FixPreview> {
        Ok(health_samples::preview(request))
    }
    /// `HealthSmallCoverSettled`: no source has a taller cover.
    fn fetch_taller_cover(&self, _: &LibraryId, _: BookId) -> ApiResult<Option<CoverImage>> {
        Ok(None)
    }
}
