use ryn_text::text;
use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use ryn_api::calls::*;
use ryn_api::*;
use ryn_protocol::wire::{Call, MAX_PICTURES, Standing};

use crate::conn::Pool;
use crate::files::{self, FileCache};

pub struct Wired {
    pool: Pool,
    files: Option<FileCache>,
    /// In the App Sandbox, only the process that showed the Finder dialog or got the drop can read
    /// a file, so the books go over the connection, also to the server of this Mac.
    upload_books: bool,
    uploads: Uploads,
}

#[derive(Default)]
struct Uploads(parking_lot::Mutex<HashMap<LibraryId, AddProgress>>);

impl Uploads {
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

    fn get(&self, library: &LibraryId) -> Option<AddProgress> {
        self.0.lock().get(library).copied()
    }
}

struct SentFiles<T> {
    uploaded: Vec<(PathBuf, T)>,
    back: HashMap<PathBuf, PathBuf>,
    failed: Vec<(PathBuf, ApiError)>,
}

struct Upload<'a> {
    uploads: &'a Uploads,
    library: LibraryId,
    done: u32,
    total: u32,
}

impl Upload<'_> {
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

/// The system opens this address with the program that it picks: a server of another Mac could name
/// a `file:` address of an app or a script.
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

/// `None`: the picture fits, or the file does not read: the upload gives the error.
fn smaller_file(path: &Path) -> Option<Vec<u8>> {
    let file = ryn_api::fs_open::read_no_wait(path).ok()?;
    let is_picture = |m: fs::Metadata| m.is_file() && m.len() <= ryn_covers::MAX_COVER_FILE;
    if !file.metadata().is_ok_and(is_picture) {
        return None;
    }
    let mut bytes = Vec::new();
    file.take(ryn_covers::MAX_COVER_FILE)
        .read_to_end(&mut bytes)
        .ok()?;
    let small = ryn_covers::picture_within(&bytes, MAX_PICTURES).ok()?;
    small.map(|image| image.bytes)
}

fn smaller_pasted(bytes: &[u8], max: usize) -> ApiResult<Vec<u8>> {
    let small = ryn_covers::picture_within(bytes, max)?;
    Ok(small.map_or_else(|| bytes.to_vec(), |image| image.bytes))
}

fn smaller_spine(bytes: &[u8], max: usize) -> ApiResult<Vec<u8>> {
    smaller_pasted(bytes, max).map_err(|_| ApiError::invalid(text!("core-spine-not-image")))
}

/// The cover and a pasted spine go in one message.
fn fit_pictures(edit: &mut BookEdit) -> ApiResult<()> {
    let cover = edit.cover.as_mut().and_then(Option::as_mut);
    let spine = match &mut edit.spine {
        Some(Some(SpineSource::Pasted(bytes))) => Some(bytes),
        _ => None,
    };
    let max = match (&cover, &spine) {
        (Some(cover), Some(spine)) if cover.bytes.len() + spine.len() > MAX_PICTURES => {
            MAX_PICTURES / 2
        }
        _ => MAX_PICTURES,
    };
    if let Some(cover) = cover
        && cover.bytes.len() > max
    {
        *cover = ryn_covers::image_within(cover.clone(), max)?;
    }
    if let Some(spine) = spine
        && spine.len() > max
    {
        *spine = smaller_spine(spine, max)?;
    }
    Ok(())
}

impl Wired {
    pub fn local(pool: Pool) -> Wired {
        Wired {
            pool,
            files: None,
            upload_books: ryn_core::access::sandboxed(),
            uploads: Uploads::default(),
        }
    }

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

    fn start_upload(&self, library: &LibraryId, total: usize) -> Option<Upload<'_>> {
        if !self.upload_books {
            return None;
        }
        Some(self.uploads.start(library, total))
    }

    fn upload(&self, path: &Path) -> ApiResult<PathBuf> {
        // A path crosses the wire as JSON text.
        if self.upload_books || path.to_str().is_none() {
            files::upload(&self.pool, path, None)
        } else {
            Ok(path.to_owned())
        }
    }

    /// A file that does not read or that the server refuses stops no other file. A lost connection
    /// ends the run: each later file would wait for it again.
    fn upload_all<T>(
        &self,
        library: &LibraryId,
        files: Vec<(&PathBuf, T)>,
    ) -> ApiResult<SentFiles<T>> {
        let mut sent = SentFiles {
            uploaded: Vec::new(),
            back: HashMap::new(),
            failed: Vec::new(),
        };
        // It ends with this function: from there on, the server answers the progress.
        let mut upload = self.start_upload(library, files.len());
        for (file, with) in files {
            match self.upload(file) {
                Ok(server) => {
                    sent.back.insert(server.clone(), file.clone());
                    sent.uploaded.push((server, with));
                }
                Err(error)
                    if matches!(error.kind, ErrorKind::Network | ErrorKind::NotConnected) =>
                {
                    return Err(error);
                }
                Err(error) => sent.failed.push((file.clone(), error)),
            }
            if let Some(upload) = &mut upload {
                upload.one_done();
            }
        }
        Ok(sent)
    }

    /// As `add_reviewed` with one new book, but the error of the upload keeps its kind and its mark.
    pub(crate) fn add_new_book(&self, library: &LibraryId, file: &Path) -> ApiResult<AddReport> {
        let upload = self.start_upload(library, 1);
        let path = self.upload(file)?;
        drop(upload);
        self.call(Call::AddReviewed {
            library: library.clone(),
            choices: vec![ryn_api::health::AddChoice {
                path,
                action: ryn_api::health::AddAction::NewBook,
            }],
        })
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

    /// A copy that did not download gives a path that does not exist: the review draws a blank
    /// cover, and the choice still works. A path of the server never reaches the UI.
    fn found_cover(&self, server: &Path, local: Option<PathBuf>) -> PathBuf {
        match (local, &self.files) {
            (Some(local), _) => local,
            (None, Some(cache)) => cache.local(server),
            (None, None) => server.to_owned(),
        }
    }

    pub fn fetch(&self, server: &Path) -> ApiResult<PathBuf> {
        match &self.files {
            None => Ok(server.to_owned()),
            Some(cache) => cache.fetch(&self.pool, server),
        }
    }

    pub fn upload_folder(&self, root: &Path) -> ApiResult<PathBuf> {
        self.upload_folder_with_empty(root, &[])
    }

    pub fn upload_folder_with_empty(&self, root: &Path, empty: &[String]) -> ApiResult<PathBuf> {
        match &self.files {
            None => {
                for relative in empty {
                    let path = root.join(relative);
                    // Never the root of the copy: a copy that went away is not made again.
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
        replace_other: bool,
    ) -> ApiResult<SendReport> {
        self.call(Call::SendToDevice {
            replace_other,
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

    /// The device key, the path, and the device name.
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

    /// The server chooses the paths and the sizes: each path downloads once, and all bodies
    /// together have at most `budget` bytes.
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
        // The staging folder and the folder above it, but never the app folder: if it is gone, the
        // write-back must fail before it writes to the device.
        ryn_api::fs_temp::make_folders(staging, 2)
            .map_err(|e| ryn_api::fault::io_error(staging, &e))?;
        let mut out = Vec::new();
        let mut seen = std::collections::HashSet::new();
        let mut left = budget;
        for relative in changed {
            if !wanted(&relative) || !seen.insert(relative.clone()) {
                continue;
            }
            let server = files::path_on_server(device, &relative);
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

    pub fn stop_command_host(&self, pid: u32) -> ApiResult<()> {
        self.call(Call::StopCommandHost { pid })
    }

    pub fn show_urls(&self, urls: &[String]) -> ApiResult<()> {
        self.call(Call::ShowUrls {
            urls: urls.to_vec(),
        })
    }

    pub fn standing(&self) -> ApiResult<Standing> {
        self.call(Call::Standing)
    }

    pub fn ask_for_level(&self, level: Level) -> ApiResult<()> {
        self.call(Call::AskForLevel { level })
    }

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
            (Some(_), Some(folder)) => Some(files::upload_calibre(&self.pool, &folder, &[])?),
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
        let source = match (&self.files, source) {
            (None, source) => source,
            (Some(_), Some(folder)) => Some(files::upload_calibre(&self.pool, &folder, skip)?),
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

    fn unseen_imports(&self) -> ApiResult<ryn_api::UnseenImports> {
        Ok(ryn_api::UnseenImports::new())
    }

    fn note_import(&self, _job: &ryn_api::Job) -> ApiResult<()> {
        Ok(())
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
        self.localize_rows(&mut preview.books);
        Ok(preview)
    }

    fn series_page(&self, library: &LibraryId, series: &str) -> ApiResult<ryn_api::SeriesPage> {
        let mut page: ryn_api::SeriesPage = self.call(Call::SeriesPage {
            library: library.clone(),
            series: series.to_owned(),
        })?;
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
        let mut spine = detail.spine.as_ref().map(|s| s.thumb_path.clone());
        self.localize(vec![&mut detail.row.thumb_path, &mut spine]);
        detail.spine = match (detail.spine.take(), spine) {
            (Some(info), Some(path)) => Some(ryn_api::SpineInfo {
                thumb_path: path,
                ..info
            }),
            _ => None,
        };
        if let Some(cache) = &self.files {
            cache.keep_local(vec![&mut detail.row.cover_path]);
        }
        Ok(detail)
    }

    fn add_books(&self, library: &LibraryId, files: &[PathBuf]) -> ApiResult<AddReport> {
        let sent = self.upload_all(library, files.iter().map(|file| (file, ())).collect())?;
        let mut report: AddReport = self.call(Call::AddBooks {
            library: library.clone(),
            files: sent.uploaded.into_iter().map(|(path, ())| path).collect(),
        })?;
        self.local_paths(&mut report, &sent.back);
        report.failed.extend(sent.failed);
        Ok(report)
    }

    fn add_progress(&self, library: &LibraryId) -> ApiResult<Option<AddProgress>> {
        if let Some(progress) = self.uploads.get(library) {
            return Ok(Some(progress));
        }
        self.call(Call::AddProgress {
            library: library.clone(),
        })
    }

    fn add_reviewed(
        &self,
        library: &LibraryId,
        choices: &[ryn_api::health::AddChoice],
    ) -> ApiResult<AddReport> {
        let files = choices
            .iter()
            .filter(|choice| choice.action != ryn_api::health::AddAction::Skip)
            .map(|choice| (&choice.path, choice.action))
            .collect();
        let sent = self.upload_all(library, files)?;
        let choice = |(path, action)| ryn_api::health::AddChoice { path, action };
        let mut report: AddReport = self.call(Call::AddReviewed {
            library: library.clone(),
            choices: sent.uploaded.into_iter().map(choice).collect(),
        })?;
        self.local_paths(&mut report, &sent.back);
        report.failed.extend(sent.failed);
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
        let mut edit = edit.clone();
        if let Some(Some(SpineSource::File(path))) = &edit.spine {
            edit.spine = Some(Some(SpineSource::File(self.upload(path)?)));
        }
        fit_pictures(&mut edit)?;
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
            CoverSource::File(path) => match smaller_file(path) {
                Some(small) => CoverSource::Pasted(small),
                None => CoverSource::File(self.upload(path)?),
            },
            CoverSource::Pasted(bytes) => CoverSource::Pasted(smaller_pasted(bytes, MAX_PICTURES)?),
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
        source: &SpineSource,
    ) -> ApiResult<ryn_api::SpinePreview> {
        let source = match source {
            SpineSource::File(path) => match smaller_file(path) {
                Some(small) => SpineSource::Pasted(small),
                None => SpineSource::File(self.upload(path)?),
            },
            SpineSource::Pasted(bytes) => SpineSource::Pasted(smaller_spine(bytes, MAX_PICTURES)?),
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
        for change in &mut found.changes {
            let mut cover = Some(change.found.clone());
            self.localize(vec![&mut change.current, &mut cover]);
            change.found = self.found_cover(&change.found, cover);
        }
        Ok(found)
    }

    fn keep_typed_details(
        &self,
        _sheet: &ryn_api::SheetOf,
        _typed: Option<&ryn_api::TypedDetails>,
    ) -> ApiResult<()> {
        not_here()
    }

    fn typed_details(&self) -> ApiResult<Vec<ryn_api::TypedDetails>> {
        Ok(Vec::new())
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
        _replace_other: bool,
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
// Not UI text: an error for developers: `Client` opens a file from the desktop in its own core.
const FILE_STAYS: &str = "a book file from the desktop stays on this Mac";

impl Wired {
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

    fn reader_book_call(&self, call: Call) -> ApiResult<ReaderBook> {
        let mut reader: ReaderBook = self.call(call)?;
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
            let pictures = chapter.picture_paths_mut();
            let mut paths: Vec<Option<PathBuf>> =
                pictures.iter().map(|path| Some((**path).clone())).collect();
            cache.localize(&self.pool, paths.iter_mut().collect());
            for (picture, local) in pictures.into_iter().zip(paths) {
                *picture = local.unwrap_or_else(|| cache.local(picture));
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
        self.fetch(&path)
    }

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
    ) -> ApiResult<ryn_api::ChangedNote> {
        self.call(Call::UpdateHighlight {
            library: library.clone(),
            book,
            id: id.into(),
            change: change.clone(),
        })
    }

    fn highlight_to_delete(
        &self,
        library: &LibraryId,
        book: BookId,
        shown: &Annotation,
    ) -> ApiResult<Option<Annotation>> {
        Ok(self.book(library, book)?.into_highlight(&shown.id))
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

    fn keep_waiting_notes(
        &self,
        _notes: &[ryn_api::WaitingNote],
        _old: &[ryn_api::WaitingNote],
    ) -> ApiResult<()> {
        not_here()
    }

    fn store_waiting_notes(&self, notes: &[ryn_api::WaitingNote]) -> Vec<ryn_api::WaitingNote> {
        notes.to_vec()
    }

    fn store_notes_in_libraries(&self, notes: &[ryn_api::WaitingNote]) -> Vec<ryn_api::NoteEnd> {
        ryn_api::NoteEnd::of_each(notes, notes)
    }

    fn waiting_notes_come_first(&self) -> ApiResult<()> {
        Ok(())
    }

    fn keep_undecided_review(
        &self,
        _review: &ryn_api::WaitingNote,
        _over: &[ryn_api::WaitingNote],
    ) -> ApiResult<()> {
        not_here()
    }

    fn waiting_reviews(
        &self,
        _library: &LibraryId,
        _book: BookId,
        _stored: Option<&str>,
    ) -> Vec<ryn_api::WaitingNote> {
        Vec::new()
    }

    fn store_notes_of_last_run(&self) -> ApiResult<()> {
        Ok(())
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

    fn listen_control(&self, _turn: ListenTurn, _control: &ListenControl) -> ApiResult<()> {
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

    fn chosen_server(&self) -> Option<std::sync::Arc<dyn ryn_api::server::ChosenServer>> {
        None
    }

    fn computer_of_calls(&self) -> Option<ryn_api::Computer> {
        None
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

    fn refused_notes(&self) -> ApiResult<Vec<ryn_api::RefusedNote>> {
        Ok(Vec::new())
    }

    fn end_refused_notes(&self, _ids: &[String]) -> ApiResult<()> {
        not_here()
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

    fn send_queued(&self, mark: &str, change: &Queued) -> ApiResult<ryn_api::ChangedNote> {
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

impl BookSourceCalls for Wired {
    ryn_api::area_calls!(BookSourceCalls, wired_calls);

    fn book_sources(&self) -> ApiResult<Vec<ryn_api::BookSource>> {
        not_here()
    }

    fn book_list(&self, _source: &str) -> ApiResult<ryn_api::BookList> {
        not_here()
    }

    fn kept_book_list(&self, _source: &str) -> ApiResult<Option<Vec<ryn_api::BookEntry>>> {
        not_here()
    }

    fn book_source_cover(
        &self,
        _source: &str,
        _cover: &ryn_api::SourceFile,
    ) -> ApiResult<Option<ryn_api::BookSourceCover>> {
        not_here()
    }

    fn start_book_downloads(
        &self,
        _source: &str,
        _books: &[ryn_api::BookEntry],
        _library: &LibraryId,
    ) -> ApiResult<()> {
        not_here()
    }

    fn book_queue(&self) -> ApiResult<ryn_api::BookQueue> {
        not_here()
    }

    fn control_book_queue(&self, _control: &ryn_api::BookQueueControl) -> ApiResult<()> {
        not_here()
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

    fn reader_fonts(&self) -> ApiResult<StoredFonts> {
        not_here()
    }

    fn add_reader_font(&self, _file: &Path) -> ApiResult<FontAdd> {
        not_here()
    }

    fn remove_reader_font(&self, _id: u64, _only: Option<&[PathBuf]>) -> ApiResult<()> {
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

    fn command_line(&self) -> ApiResult<Option<ryn_api::CommandLine>> {
        Ok(None)
    }

    fn install_command_line(&self) -> ApiResult<ryn_api::CommandLine> {
        Err(ApiError::invalid(text!("core-command-line-not-in-app")))
    }

    fn command_line_folders(&self) -> ApiResult<Vec<PathBuf>> {
        Ok(Vec::new())
    }

    fn allow_command_line_folder(&self, _folder: &Path) -> ApiResult<Vec<PathBuf>> {
        Ok(Vec::new())
    }

    fn remove_command_line_folder(&self, _folder: &Path) -> ApiResult<Vec<PathBuf>> {
        Ok(Vec::new())
    }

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
    /// With uploads, an entry that is not in `back` is dropped: "Add to that book" would upload the
    /// file of this Mac that the server named.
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
