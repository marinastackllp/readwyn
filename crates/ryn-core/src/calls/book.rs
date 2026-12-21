//! The area trait `BookCalls` of [`ryn_api::Backend`] for [`Core`].

use crate::*;

impl BookCalls for Core {
    fn list_books(&self, library: &LibraryId, query: &BookQuery) -> ApiResult<Vec<BookRow>> {
        let scope = self.as_library_list().book_scope(library, &query.filter)?;
        let (mut rows, version, to_keep) = self.with_store(library, |store| {
            let (rows, to_keep) = self
                .library_list_fields
                .kept_rows
                .list(library, store, query, &scope)?;
            Ok((rows, store.version(), to_keep))
        })?;
        // The copy of the kept rows, the facets, and the genres and tags run at once: after
        // a pause, the macOS VM runs the first work of a thread slowly, and the first switch
        // to a library waits for each (`docs/storage.md`, "The kept rows of the library
        // list").
        std::thread::scope(|scope| {
            let threads = to_keep.map(|to_keep| {
                (
                    scope.spawn(|| self.library_list_fields.kept_rows.keep(to_keep, &rows)),
                    // The facets call after the first list of a library counts the genres
                    // and the tags of its books (`library_labels` of `ryn-stats`): they count now.
                    // An error here shows in that call.
                    scope.spawn(|| {
                        let _ = self.as_stats().library_labels(library);
                    }),
                )
            });
            // A list of all books gives the facets too: the next facets call needs no query.
            if query.filter == Filter::default() {
                self.library_list_fields
                    .known_facets
                    .set(library, version, &rows);
            }
            if let Some((keep, labels)) = threads {
                for thread in [keep, labels] {
                    thread
                        .join()
                        .unwrap_or_else(|panic| std::panic::resume_unwind(panic));
                }
            }
        });
        if series::groups(query) {
            let numbers = self.with_store(library, |store| {
                store.cache().series_numbers().map_err(store_error)
            })?;
            rows = series::group_rows(rows, query, &numbers);
        }
        // Outside the store lock: the first list after an import makes the thumbnails.
        covers::add_thumbnails(
            &self.paths.cover_thumbs(library, covers::GRID),
            ryn_api::book_rows_mut(&mut rows),
            &self.known_thumbs,
        );
        Ok(rows)
    }

    fn series_page(&self, library: &LibraryId, series: &str) -> ApiResult<ryn_api::SeriesPage> {
        let query = BookQuery {
            filter: Filter {
                series: Some(series.to_owned()),
                ..Filter::default()
            },
            ..BookQuery::default()
        };
        Ok(series::page(series, self.list_books(library, &query)?))
    }

    fn preview_smart_shelf(
        &self,
        library: &LibraryId,
        rules: &ryn_api::SmartRules,
    ) -> ApiResult<ryn_api::SmartPreview> {
        self.as_library_list().preview_rules(library, rules)
    }

    fn facets(&self, library: &LibraryId) -> ApiResult<Facets> {
        let mut facets = self.with_store(library, |store| {
            match self
                .library_list_fields
                .known_facets
                .get(library, store.version())
            {
                Some(facets) => Ok(facets),
                // The counts of a large library take a while (60,000 books: about
                // 150 ms in a VM): the next call of the same version reads them here.
                None => {
                    let facets = store.cache().facets().map_err(store_error)?;
                    self.library_list_fields.known_facets.put(
                        library,
                        store.version(),
                        facets.clone(),
                    );
                    Ok(facets)
                }
            }
        })?;
        let labels = self.as_stats().library_labels(library)?;
        facets.genres = labels.genres.clone();
        facets.tags = labels.tags.clone();
        facets.smart_shelves = self.as_library_list().counted_smart_shelves(library)?;
        Ok(facets)
    }

    /// The facets of the books of `filter`. With a filter, the list of the smart shelves stays out.
    fn facets_for(&self, library: &LibraryId, filter: &Filter) -> ApiResult<Facets> {
        if *filter == Filter::default() {
            return self.facets(library);
        }
        let scope = self.as_library_list().book_scope(library, filter)?;
        let mut facets = self.with_store(library, |store| {
            store
                .cache()
                .facets_scoped(filter, &scope)
                .map_err(store_error)
        })?;
        facets.genres = self.as_stats().genre_facets_for(library, filter)?;
        Ok(facets)
    }

    fn book(&self, library: &LibraryId, book: BookId) -> ApiResult<BookDetail> {
        let mut detail = self.with_store(library, |store| Core::detail(store, book))?;
        self.complete_detail(library, &mut detail)?;
        // Outside the store lock: the first look at a book makes its thumbnail. A cover
        // that the core cannot make a thumbnail of gives no picture.
        let folder = self.paths.cover_thumbs(library, covers::BOOK);
        detail.row.thumb_path = detail
            .row
            .cover_path
            .as_deref()
            .and_then(|cover| covers::checked_thumbnail(&folder, cover, covers::BOOK));
        // Edit details offers "Use the spine in the book file" only for a file with a spine
        // image.
        detail.file_spine = spines::file_has_spine(self, &detail);
        // "Listen" of the menu of the book names the narration of its reading file
        // (`BookMenu.dc.html`).
        detail.narrated = self.listening.has_narration(&detail);
        Ok(detail)
    }

    fn add_books(&self, library: &LibraryId, files: &[PathBuf]) -> ApiResult<AddReport> {
        let files: Vec<(PathBuf, ryn_host::add_files::AddMode)> = files
            .iter()
            .map(|f| (f.clone(), ryn_host::add_files::AddMode::Check))
            .collect();
        self.as_health().add_in_modes(library, &files)
    }

    fn add_progress(&self, library: &LibraryId) -> ApiResult<Option<ryn_api::AddProgress>> {
        Ok(self.add_fields.add_progress(library))
    }

    fn add_reviewed(
        &self,
        library: &LibraryId,
        choices: &[ryn_api::health::AddChoice],
    ) -> ApiResult<AddReport> {
        self.as_health().add_reviewed_files(library, choices)
    }

    fn check_files(&self, files: &[PathBuf]) -> Vec<ryn_api::FileCheck> {
        ryn_add::books::check_files(files)
    }

    fn convert_library(&self, library: &LibraryId) -> ApiResult<ryn_api::ConversionReport> {
        let report = self.as_add().convert_missing(library)?;
        Ok(report)
    }

    fn remove_book(&self, library: &LibraryId, book: BookId) -> ApiResult<()> {
        let hashes = self.with_store(library, |store| {
            let detail = Core::detail(store, book)?;
            ryn_host::store::append(store, vec![Event::BookRemoved { book }])?;
            Ok(comics::comic_hashes(&detail))
        })?;
        self.as_reading().forget_comics(library, &hashes);
        Ok(())
    }

    fn book_file(&self, library: &LibraryId, book: BookId) -> ApiResult<PathBuf> {
        let detail = self.book(library, book)?;
        Format::ALL
            .iter()
            .find_map(|format| detail.files.iter().find(|f| f.format == *format))
            .map(|f| f.path.clone())
            .ok_or_else(|| {
                ApiError::not_found(text!(
                    "core-no-book-file",
                    title = detail.row.title.as_str()
                ))
            })
    }

    fn books_details(
        &self,
        library: &LibraryId,
        books: &[BookId],
    ) -> ApiResult<ryn_api::BooksDetails> {
        self.books_details_now(library, books)
    }

    fn edit_books(
        &self,
        library: &LibraryId,
        books: &[BookId],
        edit: &ryn_api::BooksEdit,
    ) -> ApiResult<ryn_api::BooksEditReport> {
        self.edit_books_now(library, books, edit)
    }

    fn remove_books(&self, library: &LibraryId, books: &[BookId]) -> ApiResult<()> {
        self.remove_books_now(library, books)
    }
}
