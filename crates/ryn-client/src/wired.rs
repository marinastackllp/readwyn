//! The business logic of a server behind the protocol: the background server of this Mac
//! through its Unix socket, or the server of another Mac through TCP.

use ryn_text::text;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use ryn_api::calls::*;
use ryn_api::*;
use ryn_protocol::wire::{Call, Standing};

use crate::conn::Pool;
use crate::files::{self, FileCache};

/// The business logic of a server over a [`Pool`]. For the server of another Mac,
/// `files` holds the local copies of its files and the uploads go over the network.
pub struct Wired {
    pool: Pool,
    files: Option<FileCache>,
    /// The server cannot read the files that the user gives this process: in the App
    /// Sandbox, only the process that showed the Finder dialog or got the drop can. The
    /// books to add then go over the connection, also to the server of this Mac.
    upload_books: bool,
    /// The uploads of the runs of "Add books" that go on: while they go on,
    /// `BookCalls::add_progress` answers them without a call.
    uploads: Uploads,
}

/// The progress of the uploads of the runs of "Add books", by library. Two runs in one
/// library at the same time add up. The lock is held only to change or to copy the
/// numbers.
#[derive(Default)]
struct Uploads(parking_lot::Mutex<HashMap<LibraryId, AddProgress>>);

impl Uploads {
    /// Starts the upload of `total` files of a run in `library`. Its share leaves the record
    /// when the guard drops: at the end of the upload loop, also by an error or a panic.
    fn start(&self, library: &LibraryId, total: usize) -> Upload<'_> {
        let total = u32::try_from(total).unwrap_or(u32::MAX);
        let mut uploads = self.0.lock();
        let progress = uploads.entry(library.clone()).or_default();
        progress.step = AddStep::Uploading;
        progress.total = progress.total.saturating_add(total);
        Upload {
            uploads: self,
            library: library.clone(),
            done: 0,
            total,
        }
    }

    /// The progress of the uploads in `library`, or `None` if no upload goes on.
    fn get(&self, library: &LibraryId) -> Option<AddProgress> {
        self.0.lock().get(library).copied()
    }
}

/// The share of the upload of one run of "Add books" in [`Uploads`].
struct Upload<'a> {
    uploads: &'a Uploads,
    library: LibraryId,
    done: u32,
    total: u32,
}

impl Upload<'_> {
    /// One more file of the run is uploaded, or failed to upload.
    fn one_done(&mut self) {
        self.done = self.done.saturating_add(1);
        if let Some(progress) = self.uploads.0.lock().get_mut(&self.library) {
            progress.done = progress.done.saturating_add(1);
        }
    }
}

impl Drop for Upload<'_> {
    fn drop(&mut self) {
        let mut uploads = self.uploads.0.lock();
        let Some(progress) = uploads.get_mut(&self.library) else {
            return;
        };
        progress.done = progress.done.saturating_sub(self.done);
        progress.total = progress.total.saturating_sub(self.total);
        if progress.total == 0 {
            uploads.remove(&self.library);
        }
    }
}

fn not_here<T>() -> ApiResult<T> {
    Err(ApiError::other(text!("client-not-here")))
}

/// The answer of `BeginConnect` names the page "to allow access" of a reading service, and
/// the app opens it with the program that the system picks. A server of another Mac could
/// name a `file:` address of an app or a script, or an address of any other scheme, so
/// the address must be an https address of the web.
fn check_auth_start(answer: &serde_json::Value) -> ApiResult<()> {
    let url = answer
        .get("url")
        .and_then(|url| url.as_str())
        .unwrap_or_default();
    let https = url
        .get(..8)
        .is_some_and(|scheme| scheme.eq_ignore_ascii_case("https://"));
    if https && ryn_api::web_link_address(url) == Some(url) {
        Ok(())
    } else {
        Err(ApiError::invalid(text!("client-connect-page-not-web")))
    }
}

fn no_server<T>() -> ApiResult<T> {
    // Not UI text: an error for developers: the app does not make this call on another Mac.
    Err(ApiError::other("Readwyn server is not supported"))
}

/// The plain methods of one area (`ryn_api::area_calls!`): each sends its call.
macro_rules! wired_calls {
    ($(
        $(#[$doc:meta])*
        $level:ident $path:ident $variant:ident
        fn $method:ident(
            &$self_:ident $(, $($arg:ident: $mode:ident $($ty:ty)?),+ $(,)?)?
        ) -> $answer:ty $(= $fake:expr)?;
    )*) => {$(
        fn $method(
            &$self_ $(, $($arg: ryn_api::call_arg!(signature $mode $($ty)?)),+)?
        ) -> $answer {
            $self_.call(Call::$variant $({ $($arg: ryn_api::call_arg!(send $mode $arg)),+ })?)
        }
    )*};
}

impl Wired {
    /// The background server of this Mac: the paths in its answers are paths on this
    /// Mac.
    pub fn local(pool: Pool) -> Wired {
        Wired {
            pool,
            files: None,
            upload_books: ryn_core::access::sandboxed(),
            uploads: Uploads::default(),
        }
    }

    /// The server of another Mac, with the local copies of its files in `cache`.
    pub fn remote(pool: Pool, cache: PathBuf) -> Wired {
        Wired {
            pool,
            files: Some(FileCache::new(cache)),
            upload_books: true,
            uploads: Uploads::default(),
        }
    }

    pub fn pool(&self) -> &Pool {
        &self.pool
    }

    pub fn is_remote(&self) -> bool {
        self.files.is_some()
    }

    fn call<T: serde::de::DeserializeOwned>(&self, call: Call) -> ApiResult<T> {
        if matches!(call, Call::BeginConnect { .. }) {
            let answer: serde_json::Value = self.pool.call(call)?;
            check_auth_start(&answer)?;
            return serde_json::from_value(answer).map_err(|e| self.pool.bad_answer(&e));
        }
        self.pool.call(call)
    }

    /// The record of the upload of a run of "Add books" of `total` files in `library`, if
    /// the files go over the connection ([`Wired::upload`]). Without an upload, the run
    /// has no upload loop that takes time, and the server answers its progress.
    fn start_upload(&self, library: &LibraryId, total: usize) -> Option<Upload<'_>> {
        if !self.upload_books {
            return None;
        }
        Some(self.uploads.start(library, total))
    }

    /// The path of `path` on the server: the path itself for this Mac's server, else the
    /// path of an upload of the file.
    fn upload(&self, path: &Path) -> ApiResult<PathBuf> {
        if self.upload_books {
            files::upload(&self.pool, path, None)
        } else {
            Ok(path.to_owned())
        }
    }

    fn localize_rows(&self, rows: &mut [BookRow]) {
        if let Some(cache) = &self.files {
            cache.localize_rows(&self.pool, rows);
        }
    }

    fn localize(&self, slots: Vec<&mut Option<PathBuf>>) {
        if let Some(cache) = &self.files {
            cache.localize(&self.pool, slots);
        }
    }

    /// The path that the review draws for the found cover `server` after
    /// [`Wired::localize`] gave `local`: the local copy, or, if the copy did not download
    /// (an error, or over [`files::MAX_IMAGE_BYTES`]), the path of the copy in the file
    /// cache, which does not exist. The review then draws a blank cover, and the choice
    /// still works: the server applies its own file. A path of the server never reaches
    /// the UI.
    fn found_cover(&self, server: &Path, local: Option<PathBuf>) -> PathBuf {
        match (local, &self.files) {
            (Some(local), _) => local,
            (None, Some(cache)) => cache.local(server),
            // The server of this Mac: `localize` keeps its paths.
            (None, None) => server.to_owned(),
        }
    }

    /// The local copy of a server file.
    pub fn fetch(&self, server: &Path) -> ApiResult<PathBuf> {
        match &self.files {
            None => Ok(server.to_owned()),
            Some(cache) => cache.fetch(&self.pool, server),
        }
    }

    /// Uploads a copy of a device and returns its path on the server.
    pub fn upload_folder(&self, root: &Path) -> ApiResult<PathBuf> {
        self.upload_folder_with_empty(root, &[])
    }

    /// [`Wired::upload_folder`] with the empty files `empty` of the copy
    /// (`DeviceCopy::empty_files`). A server of this Mac reads the folder itself: the empty
    /// files are then made in it.
    pub fn upload_folder_with_empty(&self, root: &Path, empty: &[String]) -> ApiResult<PathBuf> {
        match &self.files {
            None => {
                for relative in empty {
                    let path = root.join(relative);
                    // The folders of the file under the root of the copy, but never the
                    // root: a copy that went away is not made again. An error of this Mac
                    // gives the message of its fault (`ryn_api::fault::io_error`).
                    if let Some(parent) = path.parent() {
                        let levels = relative.split('/').count().saturating_sub(1);
                        ryn_api::fs_temp::make_folders(parent, levels)
                            .map_err(|e| ryn_api::fault::io_error(parent, &e))?;
                    }
                    std::fs::write(&path, b"").map_err(|e| ryn_api::fault::io_error(&path, &e))?;
                }
                Ok(root.to_owned())
            }
            Some(_) => files::upload_folder_with_empty(&self.pool, root, empty),
        }
    }

    pub fn send_to_device_at(
        &self,
        library: &LibraryId,
        books: &[BookId],
        device: &Path,
        options: &DeviceOptions,
    ) -> ApiResult<SendReport> {
        self.call(Call::SendToDevice {
            library: library.clone(),
            books: books.to_vec(),
            device: device.to_owned(),
            options: *options,
        })
    }

    pub fn preview_sync_at(
        &self,
        library: &LibraryId,
        device: &Path,
        direction: SyncDirection,
        options: &DeviceOptions,
    ) -> ApiResult<SyncPreview> {
        self.call(Call::PreviewDeviceSync {
            library: library.clone(),
            device: device.to_owned(),
            direction,
            options: *options,
        })
    }

    pub fn device_books_at(&self, library: &LibraryId, device: &Path) -> ApiResult<DeviceContents> {
        self.call(Call::DeviceBooks {
            library: library.clone(),
            device: device.to_owned(),
        })
    }

    pub fn sync_counts_at(
        &self,
        library: &LibraryId,
        device: &Path,
        options: &DeviceOptions,
    ) -> ApiResult<SyncCounts> {
        self.call(Call::SyncCounts {
            library: library.clone(),
            device: device.to_owned(),
            options: *options,
        })
    }

    /// The recorded device paths of a book: the device key, the path, and the device
    /// name.
    pub fn book_device_paths(
        &self,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<Vec<(String, String, String)>> {
        self.call(Call::BookDevicePaths {
            library: library.clone(),
            book,
        })
    }

    /// The changes of the device copy `device` on the server, for the paths that `wanted`
    /// takes: each with the file in `staging` that holds its new content, or `None` for a
    /// removal. A path that `wanted` refuses is not downloaded. The server names the paths and the sizes, so each path is downloaded
    /// once, one body at a time, into a file, and the bodies together have at most
    /// `budget` bytes: a body over the rest of the budget fails before this Mac reads it.
    pub fn device_changes(
        &self,
        device: &Path,
        staging: &Path,
        budget: u64,
        wanted: impl Fn(&str) -> bool,
    ) -> ApiResult<Vec<(String, Option<PathBuf>)>> {
        let changed: Vec<String> = self.call(Call::DeviceChanges {
            device: device.to_owned(),
        })?;
        // The staging folder and the folder of the staged write-backs, but never the app
        // folder above them: if it is gone, the write-back fails with `fault-folder-gone`
        // before it writes to the device (`ryn_api::fs_temp::make_folders`).
        ryn_api::fs_temp::make_folders(staging, 2)
            .map_err(|e| ryn_api::fault::io_error(staging, &e))?;
        let mut out = Vec::new();
        let mut seen = std::collections::HashSet::new();
        let mut left = budget;
        for relative in changed {
            if !wanted(&relative) || !seen.insert(relative.clone()) {
                continue;
            }
            let server = device.join(&relative);
            let bytes = match self
                .pool
                .call_raw_within(&Call::GetFile { path: server }, &[], left)
            {
                Ok((_, bytes)) => bytes,
                Err(e) if e.kind == ryn_api::ErrorKind::NotFound => {
                    out.push((relative, None));
                    continue;
                }
                Err(e) => return Err(e),
            };
            left = left.saturating_sub(bytes.len() as u64);
            let file = staging.join(out.len().to_string());
            fs::write(&file, &bytes).map_err(|e| ryn_api::fault::io_error(&file, &e))?;
            out.push((relative, Some(file)));
        }
        Ok(out)
    }

    pub fn stop_server(&self) -> ApiResult<()> {
        self.call(Call::StopServer)
    }

    /// Asks the command host with process `pid` to give up the libraries. Any other server
    /// refuses the call.
    pub fn stop_command_host(&self, pid: u32) -> ApiResult<()> {
        self.call(Call::StopCommandHost { pid })
    }

    /// Hands `urls` to the app that runs on this Mac (a second start of the app).
    pub fn show_urls(&self, urls: &[String]) -> ApiResult<()> {
        self.call(Call::ShowUrls {
            urls: urls.to_vec(),
        })
    }

    /// The BCP 47 tag that the speech of `book` asks for.
    pub fn speech_tag(&self, book: &WordBook) -> ApiResult<Option<String>> {
        self.call(Call::SpeechTag { book: book.clone() })
    }

    pub fn standing(&self) -> ApiResult<Standing> {
        self.call(Call::Standing)
    }

    pub fn ask_for_level(&self, level: Level) -> ApiResult<()> {
        self.call(Call::AskForLevel { level })
    }

    /// Which terms of `terms` My Words has, in any case.
    pub fn words_saved(&self, terms: &[String]) -> ApiResult<Vec<bool>> {
        self.call(Call::WordsSaved {
            terms: terms.to_vec(),
        })
    }
}

impl LibraryCalls for Wired {
    ryn_api::area_calls!(LibraryCalls, wired_calls);

    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        self.call(Call::Libraries)
    }

    fn default_calibre_library(&self) -> PathBuf {
        self.call(Call::DefaultCalibreLibrary).unwrap_or_default()
    }

    fn import_calibre(&self, source: Option<PathBuf>) -> ApiResult<ImportReport> {
        let source = match (&self.files, source) {
            (None, source) => source,
            (Some(_), Some(folder)) => Some(files::upload_folder(&self.pool, &folder)?),
            (Some(_), None) => {
                return Err(ApiError::invalid(text!("client-choose-calibre-folder")));
            }
        };
        self.call(Call::ImportCalibre { source })
    }

    fn scan_calibre(&self, source: Option<PathBuf>) -> ApiResult<ryn_api::CalibreScan> {
        self.call(Call::ScanCalibre { source })
    }

    fn start_import(
        &self,
        source: Option<PathBuf>,
        into: &ryn_api::ImportInto,
        skip: &[BookId],
    ) -> ApiResult<ryn_api::Job> {
        // Another Mac reads no folder of this Mac: the calibre library goes there first.
        let source = match (&self.files, source) {
            (None, source) => source,
            (Some(_), Some(folder)) => Some(files::upload_folder(&self.pool, &folder)?),
            (Some(_), None) => {
                return Err(ApiError::invalid(text!("client-choose-calibre-folder")));
            }
        };
        self.call(Call::StartImport {
            source,
            into: into.clone(),
            skip: skip.to_vec(),
        })
    }

    fn this_mac_libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        self.libraries()
    }

    fn jobs(&self) -> ApiResult<Vec<ryn_api::Job>> {
        self.call(Call::Jobs)
    }

    fn app_jobs(&self) -> ApiResult<Vec<ryn_api::Job>> {
        self.jobs()
    }

    fn stop_job(&self, job: ryn_api::JobId) -> ApiResult<()> {
        self.call(Call::StopJob { job })
    }
}

impl BookCalls for Wired {
    ryn_api::area_calls!(BookCalls, wired_calls);

    fn list_books(&self, library: &LibraryId, query: &BookQuery) -> ApiResult<Vec<BookRow>> {
        let mut rows: Vec<BookRow> = self.call(Call::ListBooks {
            library: library.clone(),
            query: query.clone(),
        })?;
        self.localize_rows(&mut rows);
        Ok(rows)
    }

    fn preview_smart_shelf(
        &self,
        library: &LibraryId,
        rules: &ryn_api::SmartRules,
    ) -> ApiResult<ryn_api::SmartPreview> {
        let mut preview: ryn_api::SmartPreview = self.call(Call::PreviewSmartShelf {
            library: library.clone(),
            rules: rules.clone(),
        })?;
        // The covers are files of the other Mac: the sheet gets their local copies.
        self.localize_rows(&mut preview.books);
        Ok(preview)
    }

    fn series_page(&self, library: &LibraryId, series: &str) -> ApiResult<ryn_api::SeriesPage> {
        let mut page: ryn_api::SeriesPage = self.call(Call::SeriesPage {
            library: library.clone(),
            series: series.to_owned(),
        })?;
        // The covers are files of the other Mac: the page gets their local copies.
        let mut rows: Vec<BookRow> = Vec::new();
        for place in &page.places {
            if let ryn_api::SeriesPlace::Book { row, .. } = place {
                rows.push(row.clone());
            }
        }
        self.localize_rows(&mut rows);
        let mut rows = rows.into_iter();
        for place in &mut page.places {
            if let ryn_api::SeriesPlace::Book { row, .. } = place
                && let Some(local) = rows.next()
            {
                *row = local;
            }
        }
        Ok(page)
    }

    fn book(&self, library: &LibraryId, book: BookId) -> ApiResult<BookDetail> {
        let mut detail: BookDetail = self.call(Call::Book {
            library: library.clone(),
            book,
        })?;
        // The spine image of Edit details is a file of the other Mac too: the UI gets its
        // local copy, or no spine.
        let mut spine = detail.spine.as_ref().map(|s| s.thumb_path.clone());
        self.localize(vec![&mut detail.row.thumb_path, &mut spine]);
        detail.spine = match (detail.spine.take(), spine) {
            (Some(info), Some(path)) => Some(ryn_api::SpineInfo {
                thumb_path: path,
                ..info
            }),
            _ => None,
        };
        // The cover is a path on the other Mac: the UI gets its local copy or nothing.
        if let Some(cache) = &self.files {
            cache.keep_local(vec![&mut detail.row.cover_path]);
        }
        Ok(detail)
    }

    fn add_books(&self, library: &LibraryId, files: &[PathBuf]) -> ApiResult<AddReport> {
        let mut back = HashMap::new();
        let mut uploaded = Vec::new();
        let mut failed = Vec::new();
        // While the files go over the connection, `add_progress` answers the upload.
        let mut upload = self.start_upload(library, files.len());
        for file in files {
            match self.upload(file) {
                Ok(server) => {
                    back.insert(server.clone(), file.clone());
                    uploaded.push(server);
                }
                Err(error) => failed.push((file.clone(), error.message)),
            }
            if let Some(upload) = &mut upload {
                upload.one_done();
            }
        }
        // After the upload, the server answers the progress of the add.
        drop(upload);
        let mut report: AddReport = self.call(Call::AddBooks {
            library: library.clone(),
            files: uploaded,
        })?;
        self.local_paths(&mut report, &back);
        report.failed.extend(failed);
        Ok(report)
    }

    /// The progress of the upload of a run, without a call, while the files of the run go
    /// over the connection; after the upload, the progress that the server gives.
    fn add_progress(&self, library: &LibraryId) -> ApiResult<Option<AddProgress>> {
        if let Some(progress) = self.uploads.get(library) {
            return Ok(Some(progress));
        }
        self.call(Call::AddProgress {
            library: library.clone(),
        })
    }

    /// Uploads each file of a choice again: the review keeps the paths of this Mac.
    fn add_reviewed(
        &self,
        library: &LibraryId,
        choices: &[ryn_api::health::AddChoice],
    ) -> ApiResult<AddReport> {
        let mut back = HashMap::new();
        let mut uploaded = Vec::new();
        let mut failed = Vec::new();
        // While the files go over the connection, `add_progress` answers the upload.
        let total = choices
            .iter()
            .filter(|choice| choice.action != ryn_api::health::AddAction::Skip)
            .count();
        let mut upload = self.start_upload(library, total);
        for choice in choices {
            if choice.action == ryn_api::health::AddAction::Skip {
                continue;
            }
            match self.upload(&choice.path) {
                Ok(server) => {
                    back.insert(server.clone(), choice.path.clone());
                    uploaded.push(ryn_api::health::AddChoice {
                        path: server,
                        action: choice.action,
                    });
                }
                Err(error) => failed.push((choice.path.clone(), error.message)),
            }
            if let Some(upload) = &mut upload {
                upload.one_done();
            }
        }
        // After the upload, the server answers the progress of the add.
        drop(upload);
        let mut report: AddReport = self.call(Call::AddReviewed {
            library: library.clone(),
            choices: uploaded,
        })?;
        self.local_paths(&mut report, &back);
        report.failed.extend(failed);
        Ok(report)
    }

    fn check_files(&self, files: &[PathBuf]) -> Vec<ryn_api::FileCheck> {
        ryn_api::check_by_extension(files)
    }

    fn book_file(&self, library: &LibraryId, book: BookId) -> ApiResult<PathBuf> {
        let server: PathBuf = self.call(Call::BookFile {
            library: library.clone(),
            book,
        })?;
        self.fetch(&server)
    }
}

impl ReadingCalls for Wired {
    ryn_api::area_calls!(ReadingCalls, wired_calls);

    fn set_status(
        &self,
        library: &LibraryId,
        book: BookId,
        status: Option<ReadingStatus>,
    ) -> ApiResult<()> {
        self.call(Call::SetStatus {
            library: library.clone(),
            book,
            status,
        })
    }

    fn record_progress(&self, library: &LibraryId, book: BookId, percent: f32) -> ApiResult<()> {
        self.call(Call::RecordProgress {
            library: library.clone(),
            book,
            percent,
        })
    }

    fn set_books_status(
        &self,
        library: &LibraryId,
        books: &[BookId],
        status: Option<ReadingStatus>,
    ) -> ApiResult<()> {
        self.call(Call::SetBooksStatus {
            library: library.clone(),
            books: books.to_vec(),
            status,
        })
    }
}

impl DetailCalls for Wired {
    ryn_api::area_calls!(DetailCalls, wired_calls);

    fn edit_details(
        &self,
        library: &LibraryId,
        book: BookId,
        edit: &BookEdit,
    ) -> ApiResult<EditReport> {
        // A spine image file goes to the server first, as the file of a cover does.
        let mut edit = edit.clone();
        if let Some(Some(ryn_api::SpineSource::File(path))) = &edit.spine {
            edit.spine = Some(Some(ryn_api::SpineSource::File(self.upload(path)?)));
        }
        self.call(Call::EditDetails {
            library: library.clone(),
            book,
            edit,
        })
    }

    fn cover_image(
        &self,
        library: &LibraryId,
        book: BookId,
        source: &CoverSource,
    ) -> ApiResult<CoverImage> {
        let source = match source {
            CoverSource::File(path) => CoverSource::File(self.upload(path)?),
            other => other.clone(),
        };
        self.call(Call::CoverImage {
            library: library.clone(),
            book,
            source,
        })
    }

    fn spine_image(
        &self,
        library: &LibraryId,
        book: BookId,
        source: &ryn_api::SpineSource,
    ) -> ApiResult<ryn_api::SpinePreview> {
        let source = match source {
            ryn_api::SpineSource::File(path) => ryn_api::SpineSource::File(self.upload(path)?),
            other => other.clone(),
        };
        self.call(Call::SpineImage {
            library: library.clone(),
            book,
            source,
        })
    }

    fn found_covers(&self, job: ryn_api::JobId) -> ApiResult<ryn_api::FoundCovers> {
        let mut found: ryn_api::FoundCovers = self.call(Call::FoundCovers { job })?;
        // The covers are files of the server: the review draws local copies.
        for change in &mut found.changes {
            let mut cover = Some(change.found.clone());
            self.localize(vec![&mut change.current, &mut cover]);
            change.found = self.found_cover(&change.found, cover);
        }
        Ok(found)
    }
}

impl SyncCalls for Wired {
    ryn_api::area_calls!(SyncCalls, wired_calls);

    fn detect_device(&self) -> ApiResult<Option<DeviceInfo>> {
        not_here()
    }

    fn send_to_device(&self, _library: &LibraryId, _books: &[BookId]) -> ApiResult<SendReport> {
        not_here()
    }

    fn send_to_mounted_device(
        &self,
        _library: &LibraryId,
        _books: &[BookId],
        _device: &Path,
    ) -> ApiResult<SendReport> {
        not_here()
    }

    fn detect_devices(&self) -> ApiResult<Vec<DeviceInfo>> {
        not_here()
    }

    fn preview_device_sync(
        &self,
        _library: &LibraryId,
        _device: &Path,
        _direction: SyncDirection,
    ) -> ApiResult<SyncPreview> {
        not_here()
    }

    fn apply_device_sync(
        &self,
        library: &LibraryId,
        preview: u64,
        choices: &SyncChoices,
    ) -> ApiResult<SyncReport> {
        self.call(Call::ApplyDeviceSync {
            library: library.clone(),
            preview,
            choices: choices.clone(),
        })
    }

    fn device_books(&self, _library: &LibraryId) -> ApiResult<DeviceContents> {
        not_here()
    }

    fn mounted_device_books(
        &self,
        _library: &LibraryId,
        _device: &Path,
    ) -> ApiResult<DeviceContents> {
        not_here()
    }

    fn device_options(&self) -> ApiResult<DeviceOptions> {
        not_here()
    }

    fn set_device_options(&self, _options: DeviceOptions) -> ApiResult<()> {
        not_here()
    }

    fn sync_counts(&self, _library: &LibraryId, _device: &Path) -> ApiResult<SyncCounts> {
        // Not UI text: the same error.
        Err(ApiError::other("change counts are not supported"))
    }

    fn preview_device_sync_with(
        &self,
        library: &LibraryId,
        device: &Path,
        direction: SyncDirection,
        options: &DeviceOptions,
    ) -> ApiResult<SyncPreview> {
        self.preview_sync_at(library, device, direction, options)
    }

    /// The e-reader is on the computer of the user: the client reads it there.
    fn device_import_books(
        &self,
        _library: &LibraryId,
        _device: &Path,
    ) -> ApiResult<ryn_api::DeviceImportBooks> {
        not_here()
    }

    fn device_import_looks(
        &self,
        _device: &Path,
        _keys: &[String],
    ) -> ApiResult<Vec<ryn_api::DeviceImportLook>> {
        not_here()
    }

    fn import_device_books(
        &self,
        _library: &LibraryId,
        _device: &Path,
        _keys: &[String],
    ) -> ApiResult<ryn_api::DeviceImportReport> {
        not_here()
    }

    fn eject_device(&self, _device: &Path) -> ApiResult<()> {
        // Not UI text: the same error.
        Err(ApiError::other("eject is not supported"))
    }

    fn known_devices(&self) -> ApiResult<Vec<KnownDevice>> {
        self.call(Call::KnownDevices)
    }

    fn forget_device(&self, key: &str) -> ApiResult<()> {
        self.call(Call::ForgetDevice {
            key: key.to_owned(),
        })
    }

    fn device_options_for(&self, _key: &str) -> ApiResult<DeviceOptions> {
        self.device_options()
    }

    fn set_device_options_for(&self, _key: &str, options: DeviceOptions) -> ApiResult<()> {
        self.set_device_options(options)
    }

    fn on_device_connect(&self) -> ApiResult<ryn_api::OnDeviceConnect> {
        Ok(ryn_api::OnDeviceConnect::default())
    }

    fn set_on_device_connect(&self, _action: ryn_api::OnDeviceConnect) -> ApiResult<()> {
        // Not UI text: the same error.
        Err(ApiError::other("the connect action is not supported"))
    }

    fn device_files(
        &self,
        _library: &LibraryId,
        _book: BookId,
    ) -> ApiResult<Vec<ryn_api::DeviceFile>> {
        Ok(Vec::new())
    }

    fn remove_from_device(
        &self,
        library: &LibraryId,
        book: BookId,
        device: &Path,
    ) -> ApiResult<()> {
        self.call(Call::RemoveFromDevice {
            library: library.clone(),
            book,
            device: device.to_owned(),
        })
    }

    fn device_backups_folder(&self) -> ApiResult<PathBuf> {
        // Not UI text: the same error.
        Err(ApiError::other("device backups are not supported"))
    }

    fn device_backups(&self) -> ApiResult<Vec<ryn_api::DeviceBackup>> {
        // Not UI text: the same error.
        Err(ApiError::other("device backups are not supported"))
    }

    fn restore_device_backup(
        &self,
        _device: &std::path::Path,
        _backup: &str,
    ) -> ApiResult<ryn_api::RestoreReport> {
        // Not UI text: the same error.
        Err(ApiError::other("device backups are not supported"))
    }
}
/// The answer of a server to a call of a file from the desktop.
// Not UI text: an error for developers: `Client` opens a file from the desktop in its own core.
const FILE_STAYS: &str = "a book file from the desktop stays on this Mac";

impl Wired {
    /// `OpenReader` of the server, for `open_reader` and `open_reader_privately`.
    fn open_reader_call(
        &self,
        library: &LibraryId,
        book: BookId,
        private: bool,
    ) -> ApiResult<ReaderBook> {
        self.reader_book_call(Call::OpenReader {
            library: library.clone(),
            book,
            private,
        })
    }

    /// The book that the server gives for `call`: `OpenReader` or `ReaderBook`.
    fn reader_book_call(&self, call: Call) -> ApiResult<ReaderBook> {
        let mut reader: ReaderBook = self.call(call)?;
        // The depth of each entry is a number of the other server: the table gets the
        // levels of the reader of a book.
        ryn_api::toc::bound_depths(&mut reader.toc);
        Ok(reader)
    }
}

impl ReaderCalls for Wired {
    ryn_api::area_calls!(ReaderCalls, wired_calls);

    fn add_bookmark(
        &self,
        library: &LibraryId,
        book: BookId,
        position: &ReadingPosition,
    ) -> ApiResult<ryn_api::Bookmark> {
        self.call(Call::AddBookmark {
            library: library.clone(),
            book,
            position: position.clone(),
        })
    }

    fn remove_bookmark(&self, library: &LibraryId, book: BookId, id: &str) -> ApiResult<()> {
        self.call(Call::RemoveBookmark {
            library: library.clone(),
            book,
            id: id.into(),
        })
    }

    fn open_reader(&self, library: &LibraryId, book: BookId) -> ApiResult<ReaderBook> {
        self.open_reader_call(library, book, false)
    }

    fn open_reader_privately(&self, library: &LibraryId, book: BookId) -> ApiResult<ReaderBook> {
        self.open_reader_call(library, book, true)
    }

    fn reader_book(&self, library: &LibraryId, book: BookId) -> ApiResult<ReaderBook> {
        self.reader_book_call(Call::ReaderBook {
            library: library.clone(),
            book,
        })
    }

    fn reader_chapter(
        &self,
        library: &LibraryId,
        book: BookId,
        index: u32,
    ) -> ApiResult<RenderChapter> {
        let mut chapter: RenderChapter = self.call(Call::ReaderChapter {
            library: library.clone(),
            book,
            index,
        })?;
        if !ryn_api::reading_place::runs_fit(&chapter) {
            return Err(self.pool.bad_answer(
                // Not UI text: the log, for developers.
                &"a run of the chapter ends past the last offset",
            ));
        }
        if let Some(cache) = &self.files {
            let mut paths: Vec<Option<PathBuf>> = Vec::new();
            for block in &chapter.blocks {
                if let RenderBlock::Image(image) = block {
                    paths.push(Some(image.path.clone()));
                }
            }
            cache.localize(&self.pool, paths.iter_mut().collect());
            let mut local = paths.into_iter();
            for block in &mut chapter.blocks {
                if let RenderBlock::Image(image) = block {
                    // An image that did not download gets the path of its local copy,
                    // which is not there: the reader draws no image. The path of the
                    // server is a path on the other Mac, and the reader must never read
                    // it on this Mac.
                    let server = std::mem::take(&mut image.path);
                    image.path = local
                        .next()
                        .flatten()
                        .unwrap_or_else(|| cache.local(&server));
                }
            }
        }
        Ok(chapter)
    }

    fn open_comic(&self, library: &LibraryId, book: BookId) -> ApiResult<ryn_api::ComicBook> {
        self.call(Call::OpenComic {
            library: library.clone(),
            book,
            private: false,
        })
    }

    fn open_comic_privately(
        &self,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<ryn_api::ComicBook> {
        self.call(Call::OpenComic {
            library: library.clone(),
            book,
            private: true,
        })
    }

    fn comic_page(&self, library: &LibraryId, book: BookId, index: u32) -> ApiResult<PathBuf> {
        let path: PathBuf = self.call(Call::ComicPage {
            library: library.clone(),
            book,
            index,
        })?;
        // The page file is on the server: a copy of it comes to this Mac.
        self.fetch(&path)
    }

    // A file from the desktop never leaves this Mac: `Client` opens it in its own core.
    fn open_file(&self, _: &Path, _: Option<&LibraryId>) -> ApiResult<ryn_api::FileOpening> {
        Err(ApiError::invalid(FILE_STAYS))
    }

    fn file_chapter(&self, _: ryn_api::FileId, _: u32) -> ApiResult<RenderChapter> {
        Err(ApiError::invalid(FILE_STAYS))
    }

    fn file_page(&self, _: ryn_api::FileId, _: u32) -> ApiResult<PathBuf> {
        Err(ApiError::invalid(FILE_STAYS))
    }

    fn search_file(&self, _: ryn_api::FileId, _: &str) -> ApiResult<ryn_api::BookSearch> {
        Err(ApiError::invalid(FILE_STAYS))
    }

    fn file_contexts(
        &self,
        _: ryn_api::FileId,
        _: &[ryn_api::BookMatch],
    ) -> ApiResult<Vec<ryn_api::MatchContext>> {
        Err(ApiError::invalid(FILE_STAYS))
    }

    fn close_file(&self, _: ryn_api::FileId) -> ApiResult<()> {
        Err(ApiError::invalid(FILE_STAYS))
    }

    fn close_reader(&self, library: &LibraryId, book: BookId) -> ApiResult<()> {
        self.call(Call::CloseReader {
            library: library.clone(),
            book,
        })
    }

    fn set_reading_position(
        &self,
        library: &LibraryId,
        book: BookId,
        position: &ReadingPosition,
    ) -> ApiResult<()> {
        self.call(Call::SetReadingPosition {
            library: library.clone(),
            book,
            position: position.clone(),
        })
    }

    fn reading_time_left(
        &self,
        library: &LibraryId,
        book: BookId,
        position: &ReadingPosition,
    ) -> ApiResult<ryn_api::TimeLeft> {
        self.call(Call::ReadingTimeLeft {
            library: library.clone(),
            book,
            position: position.clone(),
        })
    }

    fn search_book(&self, library: &LibraryId, book: BookId, query: &str) -> ApiResult<BookSearch> {
        self.call(Call::SearchBook {
            library: library.clone(),
            book,
            query: query.into(),
        })
    }

    fn match_contexts(
        &self,
        library: &LibraryId,
        book: BookId,
        matches: &[BookMatch],
    ) -> ApiResult<Vec<MatchContext>> {
        self.call(Call::MatchContexts {
            library: library.clone(),
            book,
            matches: matches.to_vec(),
        })
    }
}

impl NotebookCalls for Wired {
    ryn_api::area_calls!(NotebookCalls, wired_calls);

    fn create_highlight(
        &self,
        library: &LibraryId,
        book: BookId,
        highlight: &NewHighlight,
    ) -> ApiResult<Annotation> {
        self.call(Call::CreateHighlight {
            library: library.clone(),
            book,
            highlight: highlight.clone(),
        })
    }

    fn update_highlight(
        &self,
        library: &LibraryId,
        book: BookId,
        id: &str,
        change: &HighlightChange,
    ) -> ApiResult<()> {
        self.call(Call::UpdateHighlight {
            library: library.clone(),
            book,
            id: id.into(),
            change: change.clone(),
        })
    }

    fn delete_highlight(&self, library: &LibraryId, book: BookId, id: &str) -> ApiResult<()> {
        self.call(Call::DeleteHighlight {
            library: library.clone(),
            book,
            id: id.into(),
        })
    }

    fn restore_highlight(
        &self,
        library: &LibraryId,
        book: BookId,
        annotation: &ryn_api::Annotation,
    ) -> ApiResult<()> {
        self.call(Call::RestoreHighlight {
            library: library.clone(),
            book,
            annotation: annotation.clone(),
        })
    }

    fn export_highlights(
        &self,
        library: &LibraryId,
        book: BookId,
        format: ryn_api::ExportFormat,
    ) -> ApiResult<ryn_api::HighlightExport> {
        Ok(ryn_api::export_highlights(
            &self.book(library, book)?,
            format,
        ))
    }

    fn save_word(&self, term: &str, library: &LibraryId, book: BookId) -> ApiResult<()> {
        self.call(Call::SaveWord {
            term: term.into(),
            library: library.clone(),
            book,
        })
    }

    fn my_words(&self, book: Option<&WordBook>) -> ApiResult<MyWords> {
        let mut words: MyWords = self.call(Call::MyWords {
            book: book.cloned(),
        })?;
        self.localize(words.books.iter_mut().map(|b| &mut b.thumb_path).collect());
        Ok(words)
    }

    fn search_words(&self, book: Option<&WordBook>, query: &str) -> ApiResult<MyWords> {
        Ok(self.my_words(book)?.matching(query))
    }
}

impl DictionaryCalls for Wired {
    ryn_api::area_calls!(DictionaryCalls, wired_calls);

    fn look_up(&self, _paragraph: &str, _position: u32) -> ApiResult<Option<ryn_api::Lookup>> {
        Ok(None)
    }

    fn look_up_in(
        &self,
        paragraph: &str,
        position: u32,
        _source: &str,
    ) -> ApiResult<Option<ryn_api::Lookup>> {
        self.look_up(paragraph, position)
    }

    fn dictionaries(&self) -> ApiResult<Vec<ryn_api::DictionaryInfo>> {
        not_here()
    }

    fn set_dictionary_order(&self, _names: &[String]) -> ApiResult<()> {
        not_here()
    }

    fn download_dictionary(&self, _name: &str) -> ApiResult<()> {
        not_here()
    }

    fn stop_dictionary_download(&self, _name: &str) -> ApiResult<()> {
        not_here()
    }

    fn remove_dictionary(&self, _name: &str) -> ApiResult<()> {
        not_here()
    }

    fn speak(&self, _text: &str, _book: Option<&WordBook>) -> ApiResult<()> {
        // Not UI text: an error for developers: the app does not make this call on another Mac.
        Err(ApiError::other("speech is not supported"))
    }

    fn stop_speaking(&self) -> ApiResult<()> {
        Ok(())
    }

    fn voices(&self, _language: &str) -> ApiResult<Vec<String>> {
        Ok(Vec::new())
    }

    fn speak_settings(&self, _languages: &[String]) -> ApiResult<SpeakSettings> {
        not_here()
    }

    fn add_speak_language(&self, _language: &str) -> ApiResult<()> {
        not_here()
    }

    fn set_language_voice(&self, _language: &str, _voice: Option<&str>) -> ApiResult<()> {
        not_here()
    }

    fn download_voice_pack(&self, _pack: &str) -> ApiResult<()> {
        not_here()
    }

    fn stop_voice_pack_download(&self, _pack: &str) -> ApiResult<()> {
        not_here()
    }

    fn remove_voice_pack(&self, _pack: &str) -> ApiResult<()> {
        not_here()
    }

    fn play_voice_sample(&self, _voice: &str) -> ApiResult<()> {
        not_here()
    }

    fn ready_voices(&self, _language: &str) -> ApiResult<Vec<VoiceOption>> {
        Ok(Vec::new())
    }

    fn listen(&self, _request: &ListenRequest) -> ApiResult<ListenStart> {
        not_here()
    }

    fn listen_state(&self) -> ApiResult<ListenState> {
        Ok(ListenState::default())
    }

    fn listen_control(&self, _control: &ListenControl) -> ApiResult<()> {
        Ok(())
    }

    fn audiobook(&self, _library: &LibraryId, _book: BookId) -> ApiResult<AudiobookState> {
        Ok(AudiobookState::None {
            voice: None,
            voices: Vec::new(),
            automatic: false,
            kept: None,
        })
    }

    fn create_audiobook(&self, _library: &LibraryId, _book: BookId) -> ApiResult<()> {
        not_here()
    }

    fn stop_audiobook(&self, _library: &LibraryId, _book: BookId) -> ApiResult<()> {
        Ok(())
    }

    fn remove_audiobook(&self, _library: &LibraryId, _book: BookId) -> ApiResult<()> {
        not_here()
    }
}

impl ServerCalls for Wired {
    ryn_api::area_calls!(ServerCalls, wired_calls);

    fn connection(&self) -> ApiResult<ryn_api::Connection> {
        Ok(ryn_api::Connection::this_mac(text!("client-this-mac")))
    }

    fn server_status(&self) -> ApiResult<ServerStatus> {
        self.call(Call::ServerStatus)
    }

    fn set_server_enabled(&self, _on: bool) -> ApiResult<()> {
        no_server()
    }

    /// The server of the socket of this computer resets the file. A server of another
    /// device refuses the call (`Call::local_only`).
    fn reset_damaged_file(&self, file: ryn_api::DamagedFile) -> ApiResult<()> {
        self.call(Call::ResetDamagedFile { file })
    }

    fn connected_macs(&self) -> ApiResult<ConnectedMacs> {
        self.call(Call::ConnectedMacs)
    }

    fn answer_request(
        &self,
        id: &str,
        at: ryn_api::Timestamp,
        allow: bool,
        level: Level,
    ) -> ApiResult<()> {
        self.call(Call::AnswerRequest {
            id: id.into(),
            at,
            allow,
            level,
        })
    }

    fn reader_apps(&self) -> ApiResult<ryn_api::ReaderApps> {
        self.call(Call::ReaderApps)
    }

    fn connect_to(&self, _address: &str) -> ApiResult<ryn_api::Connection> {
        no_server()
    }

    fn pair_with_code(&self, _code: &str) -> ApiResult<ryn_api::Connection> {
        no_server()
    }

    fn ask_to_pair(&self) -> ApiResult<ryn_api::Connection> {
        no_server()
    }

    fn use_this_mac(&self) -> ApiResult<ryn_api::Connection> {
        no_server()
    }

    fn forget_server(&self, _server_id: &str) -> ApiResult<ryn_api::Connection> {
        no_server()
    }

    fn check_connection(&self) -> ApiResult<ryn_api::Connection> {
        self.connection()
    }

    fn ask_for_level(&self, _level: Level) -> ApiResult<ryn_api::Connection> {
        no_server()
    }

    fn answer_access_request(
        &self,
        id: &str,
        allow: bool,
        level: Level,
        at: ryn_api::Timestamp,
    ) -> ApiResult<()> {
        self.call(Call::AnswerAccessRequest {
            id: id.into(),
            allow,
            level,
            at,
        })
    }

    fn pending_changes(&self) -> ApiResult<ryn_api::PendingChanges> {
        Ok(ryn_api::PendingChanges::default())
    }

    fn take_refused_books(&self) -> ApiResult<Vec<ryn_api::RefusedBook>> {
        Ok(Vec::new())
    }
}

impl OfflineCalls for Wired {
    ryn_api::area_calls!(OfflineCalls, wired_calls);

    fn set_available_offline(
        &self,
        _library: &LibraryId,
        _book: BookId,
        _on: bool,
    ) -> ApiResult<()> {
        // Not UI text: the same error.
        Err(ApiError::other("available offline is not supported"))
    }

    fn offline_books(&self, _library: &LibraryId) -> ApiResult<Vec<BookId>> {
        Ok(Vec::new())
    }

    fn offline_storage(&self) -> ApiResult<ryn_api::OfflineBooks> {
        Ok(ryn_api::OfflineBooks::default())
    }

    fn remove_offline_books(&self) -> ApiResult<()> {
        Ok(())
    }

    fn send_queued(&self, mark: &str, change: &Queued) -> ApiResult<()> {
        self.call(Call::SendQueued {
            mark: mark.to_owned(),
            change: change.clone(),
        })
    }
}

impl StatsCalls for Wired {
    ryn_api::area_calls!(StatsCalls, wired_calls);

    fn reading_stats(&self, query: &ryn_api::StatsQuery) -> ApiResult<ryn_api::ReadingStats> {
        let mut stats: ryn_api::ReadingStats = self.call(Call::ReadingStats {
            query: query.clone(),
        })?;
        let mut rows: Vec<BookRow> = stats.finished.iter().map(|f| f.row.clone()).collect();
        self.localize_rows(&mut rows);
        for (book, row) in stats.finished.iter_mut().zip(rows) {
            book.row = row;
        }
        Ok(stats)
    }

    fn year_review(
        &self,
        query: &ryn_api::StatsQuery,
        year: i32,
    ) -> ApiResult<ryn_api::YearReview> {
        let mut review: ryn_api::YearReview = self.call(Call::YearReview {
            query: query.clone(),
            year,
        })?;
        ryn_api::stats::each_review_book_mut(&mut review, &mut |b| {
            self.localize(vec![&mut b.cover])
        });
        Ok(review)
    }

    fn year_review_card(
        &self,
        _library: &ryn_api::LibraryId,
    ) -> ApiResult<Option<ryn_api::ReviewTeaser>> {
        Ok(None)
    }

    fn close_year_review_card(&self, _library: &ryn_api::LibraryId, _year: i32) -> ApiResult<()> {
        Ok(())
    }
}

impl Library3dCalls for Wired {
    ryn_api::area_calls!(Library3dCalls, wired_calls);

    fn library_3d_settings(&self) -> ApiResult<ryn_api::Library3dSettings> {
        not_here()
    }

    fn set_library_3d_settings(&self, _settings: &ryn_api::Library3dSettings) -> ApiResult<()> {
        not_here()
    }

    fn library_3d_materials(&self, _tier: Option<&str>) -> ApiResult<ryn_api::Library3dMaterials> {
        not_here()
    }

    fn download_library_3d_materials(&self, _tier: &str) -> ApiResult<()> {
        not_here()
    }

    fn stop_library_3d_materials_download(&self) -> ApiResult<()> {
        not_here()
    }

    fn remove_library_3d_materials(&self) -> ApiResult<()> {
        not_here()
    }

    fn library_3d_books(&self, library: &LibraryId) -> ApiResult<Vec<ryn_api::Library3dBook>> {
        self.call(Call::Library3dBooks {
            library: library.clone(),
        })
    }
}

impl HealthCalls for Wired {
    ryn_api::area_calls!(HealthCalls, wired_calls);

    fn library_health(&self, library: &LibraryId) -> ApiResult<ryn_api::health::LibraryHealth> {
        let mut health: ryn_api::health::LibraryHealth = self.call(Call::LibraryHealth {
            library: library.clone(),
        })?;
        for group in &mut health.duplicates {
            let mut rows: Vec<BookRow> = group.books.iter().map(|b| b.row.clone()).collect();
            self.localize_rows(&mut rows);
            for (book, row) in group.books.iter_mut().zip(rows) {
                book.row = row;
            }
        }
        Ok(health)
    }

    fn health_findings(
        &self,
        library: &LibraryId,
        check: ryn_api::health::Check,
    ) -> ApiResult<ryn_api::health::Findings> {
        let mut findings: ryn_api::health::Findings = self.call(Call::HealthFindings {
            library: library.clone(),
            check,
        })?;
        let mut rows: Vec<BookRow> = findings.findings.iter().map(|f| f.row.clone()).collect();
        self.localize_rows(&mut rows);
        for (finding, row) in findings.findings.iter_mut().zip(rows) {
            finding.row = row;
        }
        let mut rows: Vec<BookRow> = findings
            .ignored_findings
            .iter()
            .map(|f| f.row.clone())
            .collect();
        self.localize_rows(&mut rows);
        for (finding, row) in findings.ignored_findings.iter_mut().zip(rows) {
            finding.row = row;
        }
        Ok(findings)
    }

    fn found_details(&self, job: ryn_api::JobId) -> ApiResult<ryn_api::health::FoundDetails> {
        let mut found: ryn_api::health::FoundDetails = self.call(Call::FoundDetails { job })?;
        // The thumbnails and the found covers are files of the server: the review draws
        // local copies.
        for change in &mut found.changes {
            let mut slots = vec![&mut change.thumb];
            let mut covers = Vec::new();
            for field in &mut change.fields {
                if let ryn_api::health::FoundValue::Cover { file, .. } = &mut field.value {
                    covers.push((Some(file.clone()), file));
                }
            }
            let mut copies: Vec<Option<PathBuf>> = covers.iter().map(|(c, _)| c.clone()).collect();
            slots.extend(copies.iter_mut());
            self.localize(slots);
            for ((_, file), local) in covers.into_iter().zip(copies) {
                *file = self.found_cover(file, local);
            }
        }
        Ok(found)
    }
}

impl AppCalls for Wired {
    ryn_api::area_calls!(AppCalls, wired_calls);

    fn sandboxed(&self) -> bool {
        false
    }

    fn remember_folder(&self, _folder: &Path, _with: ryn_api::FolderUse) -> ApiResult<()> {
        Ok(())
    }

    fn reader_settings(&self) -> ApiResult<ReaderSettings> {
        not_here()
    }

    fn set_reader_settings(&self, _settings: ReaderSettings) -> ApiResult<()> {
        not_here()
    }

    fn reader_fonts(&self) -> ApiResult<Vec<AddedFont>> {
        not_here()
    }

    fn add_reader_font(&self, _file: &Path) -> ApiResult<AddedFont> {
        not_here()
    }

    fn remove_reader_font(&self, _id: u64) -> ApiResult<()> {
        not_here()
    }

    fn appearance(&self) -> ApiResult<Appearance> {
        not_here()
    }

    fn set_appearance(&self, _appearance: Appearance) -> ApiResult<()> {
        not_here()
    }

    fn accent_icon(&self, _accent: Accent, _program: &Path) -> ApiResult<Option<PathBuf>> {
        Ok(None)
    }

    fn download_accent_icon(&self, _accent: Accent, _program: &Path) -> ApiResult<PathBuf> {
        not_here()
    }

    fn update_notices(&self) -> ApiResult<Vec<ryn_api::UpdateNotice>> {
        Ok(Vec::new())
    }

    fn dismiss_update(&self, _kind: ryn_api::UpdateKind, _version: &str) -> ApiResult<()> {
        Ok(())
    }

    fn crash_report(&self) -> ApiResult<Option<ryn_api::CrashReport>> {
        Ok(None)
    }

    fn dismiss_crash_report(&self, _report: &ryn_api::CrashReport) -> ApiResult<()> {
        Ok(())
    }

    // The program of the app is on the computer of the app, not on the server.
    fn command_line(&self) -> ApiResult<Option<ryn_api::CommandLine>> {
        Ok(None)
    }

    fn install_command_line(&self) -> ApiResult<ryn_api::CommandLine> {
        Err(ApiError::invalid(text!("core-command-line-not-in-app")))
    }

    // The folders of the program are bookmarks in the container of this Mac.
    fn command_line_folders(&self) -> ApiResult<Vec<PathBuf>> {
        Ok(Vec::new())
    }

    fn allow_command_line_folder(&self, _folder: &Path) -> ApiResult<Vec<PathBuf>> {
        Ok(Vec::new())
    }

    fn remove_command_line_folder(&self, _folder: &Path) -> ApiResult<Vec<PathBuf>> {
        Ok(Vec::new())
    }

    // The language and the fonts of the scripts belong to this computer: they never go
    // over the wire.
    fn language_setting(&self) -> ApiResult<ryn_api::LanguageSetting> {
        not_here()
    }

    fn set_language(&self, _language: Option<&str>) -> ApiResult<()> {
        not_here()
    }

    fn close_language_offer(&self, _language: &str) -> ApiResult<()> {
        not_here()
    }

    fn script_fonts(&self) -> ApiResult<Vec<ryn_api::ScriptFont>> {
        Ok(Vec::new())
    }

    fn download_script_font(&self, _script: ryn_api::Script) -> ApiResult<()> {
        not_here()
    }

    fn stop_script_font_download(&self, _script: ryn_api::Script) -> ApiResult<()> {
        Ok(())
    }

    fn remove_script_font(&self, _script: ryn_api::Script) -> ApiResult<()> {
        not_here()
    }

    fn set_script_font_use(
        &self,
        _script: ryn_api::Script,
        _used: ryn_api::ScriptFontUse,
    ) -> ApiResult<()> {
        not_here()
    }

    fn script_font_faces(&self, _script: ryn_api::Script) -> ApiResult<Vec<Vec<u8>>> {
        Ok(Vec::new())
    }
}

impl Wired {
    /// Gives the paths of an add report back as the paths of this Mac, and the rows of
    /// its review their local covers. If the files of the add went as uploads, `back` maps
    /// each upload to its file, and an entry of any other path is dropped: the review would
    /// offer it, and "Add to that book" would upload that file of this Mac to the server.
    /// The server of this Mac without uploads names the files of this Mac, and keeps its
    /// paths.
    fn local_paths(&self, report: &mut AddReport, back: &HashMap<PathBuf, PathBuf>) {
        if self.upload_books {
            report
                .duplicates
                .retain(|(path, _)| back.contains_key(path));
            report.failed.retain(|(path, _)| back.contains_key(path));
            report.skipped.retain(|(path, _)| back.contains_key(path));
            report.added_to.retain(|(path, _)| back.contains_key(path));
            report.review.retain(|entry| back.contains_key(&entry.path));
        }
        let local = |p: &PathBuf| back.get(p).cloned().unwrap_or_else(|| p.clone());
        for (path, _) in &mut report.duplicates {
            *path = local(path);
        }
        for (path, _) in &mut report.failed {
            *path = local(path);
        }
        for (path, _) in &mut report.skipped {
            *path = local(path);
        }
        for (path, _) in &mut report.added_to {
            *path = local(path);
        }
        let mut rows: Vec<BookRow> = report.review.iter().map(|m| m.book.clone()).collect();
        self.localize_rows(&mut rows);
        for (review, row) in report.review.iter_mut().zip(rows) {
            review.path = local(&review.path);
            review.book = row;
        }
    }
}
#[cfg(test)]
#[path = "wired_add_progress_tests.rs"]
mod add_progress_tests;

#[cfg(test)]
#[path = "wired_panic_tests.rs"]
mod panic_tests;

#[cfg(test)]
#[path = "wired_begin_connect_web_address_tests.rs"]
mod wired_begin_connect_web_address_tests;

#[cfg(test)]
#[path = "wired_toc_depth_from_a_server_tests.rs"]
mod toc_depth_from_a_server_tests;
