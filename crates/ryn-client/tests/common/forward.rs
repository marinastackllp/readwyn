// A `Backend` that forwards each call to `self.core`, through `self.hook` for the calls
// that a flush of the offline queue makes (`send_queued`, and the open of a reader after
// the flush) and for the reading calls. Included by `tests/offline_flush.rs`,
// `tests/offline_highlight_sent_again.rs`, `tests/offline_change_sent_again.rs`, and
// `tests/offline_refused.rs`.

impl ryn_api::PartialBackend for Stopper {
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        self.core.libraries()
    }
    fn create_library(&self, name: &str) -> ApiResult<LibraryInfo> {
        self.core.create_library(name)
    }
    fn default_calibre_library(&self) -> PathBuf {
        self.core.default_calibre_library()
    }
    fn import_calibre(&self, source: Option<PathBuf>) -> ApiResult<ImportReport> {
        self.core.import_calibre(source)
    }
    fn compact(&self, library: &LibraryId) -> ApiResult<CompactReport> {
        self.core.compact(library)
    }
    fn list_books(&self, library: &LibraryId, query: &BookQuery) -> ApiResult<Vec<BookRow>> {
        logged("list_books", || self.core.list_books(library, query))
    }
    fn facets(&self, library: &LibraryId) -> ApiResult<Facets> {
        logged("facets", || self.core.facets(library))
    }
    fn book(&self, library: &LibraryId, book: BookId) -> ApiResult<BookDetail> {
        self.core.book(library, book)
    }
    fn add_books(&self, library: &LibraryId, files: &[PathBuf]) -> ApiResult<AddReport> {
        self.core.add_books(library, files)
    }
    fn convert_library(&self, library: &LibraryId) -> ApiResult<ConversionReport> {
        logged("convert_library", || self.core.convert_library(library))
    }
    fn remove_book(&self, library: &LibraryId, book: BookId) -> ApiResult<()> {
        self.core.remove_book(library, book)
    }
    fn book_file(&self, library: &LibraryId, book: BookId) -> ApiResult<PathBuf> {
        self.core.book_file(library, book)
    }
    fn set_status(
        &self,
        library: &LibraryId,
        book: BookId,
        status: Option<ReadingStatus>,
    ) -> ApiResult<()> {
        self.hook(|| self.core.set_status(library, book, status))
    }
    fn set_shelf(&self, library: &LibraryId, book: BookId, shelf: &str, on: bool) -> ApiResult<()> {
        self.core.set_shelf(library, book, shelf, on)
    }
    fn set_rating(&self, library: &LibraryId, book: BookId, rating: Option<u8>) -> ApiResult<()> {
        self.core.set_rating(library, book, rating)
    }
    fn set_review(
        &self,
        library: &LibraryId,
        book: BookId,
        review: Option<String>,
    ) -> ApiResult<()> {
        self.core.set_review(library, book, review)
    }
    fn record_progress(&self, library: &LibraryId, book: BookId, percent: f32) -> ApiResult<()> {
        self.hook(|| self.core.record_progress(library, book, percent))
    }
    fn fetch_metadata(&self, library: &LibraryId, book: BookId) -> ApiResult<FetchReport> {
        self.core.fetch_metadata(library, book)
    }
    fn count_words(&self, library: &LibraryId, book: BookId) -> ApiResult<WordCountReport> {
        self.core.count_words(library, book)
    }
    fn detect_device(&self) -> ApiResult<Option<DeviceInfo>> {
        self.core.detect_device()
    }
    fn send_to_device(&self, library: &LibraryId, books: &[BookId]) -> ApiResult<SendReport> {
        self.core.send_to_device(library, books)
    }
    fn send_to_mounted_device(
        &self,
        library: &LibraryId,
        books: &[BookId],
        device: &Path,
    ) -> ApiResult<SendReport> {
        self.core.send_to_mounted_device(library, books, device)
    }
    fn detect_devices(&self) -> ApiResult<Vec<DeviceInfo>> {
        self.core.detect_devices()
    }
    fn preview_device_sync(
        &self,
        library: &LibraryId,
        device: &Path,
        direction: SyncDirection,
    ) -> ApiResult<SyncPreview> {
        self.core.preview_device_sync(library, device, direction)
    }
    fn apply_device_sync(
        &self,
        library: &LibraryId,
        preview: u64,
        choices: &SyncChoices,
    ) -> ApiResult<SyncReport> {
        self.core.apply_device_sync(library, preview, choices)
    }
    fn device_books(&self, library: &LibraryId) -> ApiResult<DeviceContents> {
        logged("device_books", || self.core.device_books(library))
    }
    fn mounted_device_books(
        &self,
        library: &LibraryId,
        device: &Path,
    ) -> ApiResult<DeviceContents> {
        self.core.mounted_device_books(library, device)
    }
    fn device_options(&self) -> ApiResult<DeviceOptions> {
        self.core.device_options()
    }
    fn set_device_options(&self, options: DeviceOptions) -> ApiResult<()> {
        self.core.set_device_options(options)
    }
    fn services(&self) -> ApiResult<Vec<ServiceInfo>> {
        self.core.services()
    }
    fn begin_connect(&self, service: &str) -> ApiResult<AuthStart> {
        self.core.begin_connect(service)
    }
    fn finish_connect(&self, service: &str) -> ApiResult<()> {
        self.core.finish_connect(service)
    }
    fn preview_service_sync(
        &self,
        library: &LibraryId,
        service: &str,
    ) -> ApiResult<ServiceSyncPreview> {
        self.core.preview_service_sync(library, service)
    }
    fn sync_service(
        &self,
        library: &LibraryId,
        service: &str,
        changes: &[ServiceChange],
    ) -> ApiResult<ServiceSyncReport> {
        self.core.sync_service(library, service, changes)
    }
    fn open_reader(&self, library: &LibraryId, book: BookId) -> ApiResult<ReaderBook> {
        self.hook(|| self.core.open_reader(library, book))
    }
    fn reader_chapter(
        &self,
        library: &LibraryId,
        book: BookId,
        index: u32,
    ) -> ApiResult<RenderChapter> {
        self.core.reader_chapter(library, book, index)
    }
    fn close_reader(&self, library: &LibraryId, book: BookId) -> ApiResult<()> {
        self.hook(|| self.core.close_reader(library, book))
    }
    fn set_reading_position(
        &self,
        library: &LibraryId,
        book: BookId,
        position: &ReadingPosition,
    ) -> ApiResult<()> {
        self.hook(|| self.core.set_reading_position(library, book, position))
    }
    fn reader_settings(&self) -> ApiResult<ReaderSettings> {
        self.core.reader_settings()
    }
    fn set_reader_settings(&self, settings: ReaderSettings) -> ApiResult<()> {
        self.core.set_reader_settings(settings)
    }
    fn reader_fonts(&self) -> ApiResult<Vec<ryn_api::AddedFont>> {
        self.core.reader_fonts()
    }
    fn add_reader_font(&self, file: &std::path::Path) -> ApiResult<ryn_api::AddedFont> {
        self.core.add_reader_font(file)
    }
    fn remove_reader_font(&self, id: u64) -> ApiResult<()> {
        self.core.remove_reader_font(id)
    }
    fn appearance(&self) -> ApiResult<Appearance> {
        self.core.appearance()
    }
    fn set_appearance(&self, appearance: Appearance) -> ApiResult<()> {
        self.core.set_appearance(appearance)
    }
    fn create_highlight(
        &self,
        library: &LibraryId,
        book: BookId,
        highlight: &NewHighlight,
    ) -> ApiResult<Annotation> {
        self.hook(|| self.core.create_highlight(library, book, highlight))
    }
    fn update_highlight(
        &self,
        library: &LibraryId,
        book: BookId,
        id: &str,
        change: &HighlightChange,
    ) -> ApiResult<()> {
        self.hook(|| self.core.update_highlight(library, book, id, change))
    }
    fn delete_highlight(&self, library: &LibraryId, book: BookId, id: &str) -> ApiResult<()> {
        self.hook(|| self.core.delete_highlight(library, book, id))
    }
    fn restore_highlight(
        &self,
        library: &LibraryId,
        book: BookId,
        annotation: &Annotation,
    ) -> ApiResult<()> {
        self.hook(|| self.core.restore_highlight(library, book, annotation))
    }
    fn put_bookmark(&self, library: &LibraryId, book: BookId, bookmark: &Bookmark) -> ApiResult<()> {
        self.hook(|| self.core.put_bookmark(library, book, bookmark))
    }
    fn remove_bookmark(&self, library: &LibraryId, book: BookId, id: &str) -> ApiResult<()> {
        self.hook(|| self.core.remove_bookmark(library, book, id))
    }
    fn search_book(&self, library: &LibraryId, book: BookId, query: &str) -> ApiResult<BookSearch> {
        self.core.search_book(library, book, query)
    }
    fn match_contexts(
        &self,
        library: &LibraryId,
        book: BookId,
        matches: &[BookMatch],
    ) -> ApiResult<Vec<MatchContext>> {
        self.core.match_contexts(library, book, matches)
    }
    fn reading_stats(&self, query: &StatsQuery) -> ApiResult<ReadingStats> {
        logged("reading_stats", || self.core.reading_stats(query))
    }
    fn year_review(&self, query: &StatsQuery, year: i32) -> ApiResult<YearReview> {
        logged("year_review", || self.core.year_review(query, year))
    }
    fn year_review_card(&self, library: &LibraryId) -> ApiResult<Option<ReviewTeaser>> {
        logged("year_review_card", || self.core.year_review_card(library))
    }
    fn close_year_review_card(&self, library: &LibraryId, year: i32) -> ApiResult<()> {
        self.core.close_year_review_card(library, year)
    }
    fn save_word(&self, term: &str, library: &LibraryId, book: BookId) -> ApiResult<()> {
        self.hook(|| self.core.save_word(term, library, book))
    }
    fn send_queued(&self, mark: &str, change: &ryn_api::Queued) -> ApiResult<()> {
        self.hook(|| self.core.send_queued(mark, change))
    }
}
