use ryn_text::text;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use parking_lot::Mutex;
use ryn_api::{
    ApiError, ApiResult, BookDetail, BookId, ComicBook, ComicFacts, ComicPage, FileInfo, Format,
    LibraryId, ReadingDirection, ReadingPosition, place_page,
};
use ryn_formats::comic::{ComicScan, ZipPages};
use ryn_host::Host;
use ryn_host::config::io_error;
use ryn_host::store::store_error;
use serde::{Deserialize, Serialize};

use crate::ReadingHost;
use crate::reader::format_error;

const TABLE_VERSION: u32 = 3;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct ComicTable {
    version: u32,
    pub(crate) pages: Vec<ComicPage>,
    pub(crate) direction: ReadingDirection,
}

impl ComicTable {
    pub(crate) fn of(scan: &ComicScan) -> ComicTable {
        ComicTable {
            version: TABLE_VERSION,
            pages: scan.pages.clone(),
            direction: scan.direction,
        }
    }
}

pub fn comic_file(detail: &BookDetail) -> Option<&FileInfo> {
    detail.comic_file()
}

pub fn comic_hashes(detail: &BookDetail) -> Vec<String> {
    detail.comic_hashes()
}

pub fn sweep(cache_root: &Path, library: &LibraryId) {
    let folder = comics_folder(cache_root, library);
    ryn_api::fs_temp::sweep(&folder);
    let Ok(pages) = std::fs::read_dir(folder.join("pages")) else {
        return;
    };
    for entry in pages.flatten() {
        if entry.file_type().is_ok_and(|t| t.is_dir()) {
            ryn_api::fs_temp::sweep(&entry.path());
        }
    }
}

pub fn comics_folder(cache_root: &Path, library: &LibraryId) -> PathBuf {
    cache_root.join(&library.0).join("comics")
}

fn folder(core: &dyn Host, library: &LibraryId) -> PathBuf {
    comics_folder(&core.paths().cache_root, library)
}

fn table_file(core: &dyn Host, library: &LibraryId, hash: &str) -> PathBuf {
    folder(core, library).join(format!("{hash}.json"))
}

fn pages_folder(core: &dyn Host, library: &LibraryId, hash: &str) -> PathBuf {
    folder(core, library).join("pages").join(hash)
}

const OPEN_LIMIT: usize = 4;

/// The most pixels of a page that the reader shows: 400 MB when the reader decodes it.
pub(crate) const MAX_PAGE_PIXELS: u64 = 100_000_000;

/// The most bytes of the decoded frames of a page. A PNG of 16 bits for each channel, or an
/// animation, needs more than its pixels tell.
pub(crate) const MAX_PAGE_DECODED_BYTES: u64 = MAX_PAGE_PIXELS * 4;

/// The most page files that the pages folder of an open comic keeps.
pub(crate) const MAX_PAGE_FILES: usize = 64;
/// The most bytes of the page files that the pages folder of an open comic keeps.
pub(crate) const MAX_PAGE_FILES_BYTES: u64 = 64 * 1024 * 1024;

fn kept_table(file: &Path) -> Option<ComicTable> {
    let table: ComicTable = serde_json::from_slice(&std::fs::read(file).ok()?).ok()?;
    (table.version == TABLE_VERSION).then_some(table)
}

fn keep_table(folder: &Path, hash: &str, scan: &ComicScan) -> ApiResult<ComicTable> {
    let file = folder.join(format!("{hash}.json"));
    let table = ComicTable::of(scan);
    let json = serde_json::to_vec(&table).map_err(|e| ApiError::other(e.to_string()))?;
    ryn_host::config::make_folders(folder, 1)?;
    if file.is_file() && kept_table(&file).is_none() {
        // Before the write of the table: a table of this version vouches for the copy beside it.
        let copy = folder.join(format!("{hash}.cbz"));
        match std::fs::remove_file(&copy) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(io_error(&copy, e)),
            _ => {}
        }
    }
    ryn_host::config::write_cache_if_changed(&file, &json)?;
    Ok(table)
}

pub fn keep_comic_in(folder: &Path, hash: &str, archive: &Path, scan: &ComicScan) -> ApiResult<()> {
    ryn_host::blobs::check(archive)?;
    keep_table(folder, hash, scan)?;
    if scan.format != Format::Cbz {
        reading_copy_in(folder, hash, archive, scan.format)?;
    }
    Ok(())
}

fn reading_copy_in(
    folder: &Path,
    hash: &str,
    archive: &Path,
    format: Format,
) -> ApiResult<PathBuf> {
    let copy = folder.join(format!("{hash}.cbz"));
    if !copy.is_file() {
        ryn_host::config::make_folders(folder, 1)?;
        ryn_api::fs_temp::sweep(folder);
        ryn_formats::comic::write_cbz(archive, format, &copy)
            .map_err(|e| format_error(&copy, e))?;
    }
    Ok(copy)
}

pub(crate) fn cbz_in(folder: &Path, hash: &str, file: &Path, format: Format) -> ApiResult<PathBuf> {
    if format == Format::Cbz {
        return Ok(file.to_owned());
    }
    reading_copy_in(folder, hash, file, format)
}

pub(crate) fn extract_page(
    table: &ComicTable,
    archive: &Mutex<ZipPages>,
    folder: &Path,
    index: u32,
    not_read: fn(&Path, ryn_formats::FormatError) -> ApiError,
) -> ApiResult<PathBuf> {
    let page = table
        .pages
        .get(index as usize)
        // Not UI text: an error for developers: the reader asks only for a page of the comic.
        .ok_or_else(|| ApiError::not_found(format!("the comic has no page {index}")))?;
    too_large(page.width, page.height)?;
    let extension = Path::new(&page.name)
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .filter(|e| e.chars().all(|c| c.is_ascii_alphanumeric()))
        .unwrap_or_else(|| "img".to_owned());
    let file = folder.join(format!("{index}.{extension}"));
    let still = folder.join(format!("{index}.png"));
    for kept in [&file, &still] {
        if kept.is_file() {
            // `prune_pages` removes the oldest files first, so a page in use becomes the newest.
            let _ = std::fs::File::options()
                .write(true)
                .open(kept)
                .and_then(|f| f.set_modified(SystemTime::now()));
            return Ok(kept.clone());
        }
    }
    let bytes = archive
        .lock()
        .read(&page.name)
        .map_err(|e| not_read(folder, e))?;
    if let Some((width, height)) = ryn_formats::comic::image_size(&bytes) {
        too_large(width, height)?;
    }
    let (file, bytes) = match ryn_formats::comic::still_frame(&bytes) {
        Some(png) => (still.clone(), png),
        None => (file, bytes),
    };
    check_page(&bytes)?;
    let format = ryn_formats::raster::format_of(&bytes);
    let bytes = ryn_formats::raster::picture_for_window(bytes, MAX_PAGE_PIXELS)
        .ok_or_else(|| ApiError::invalid(text!("core-page-damaged")))?;
    let file = if ryn_formats::raster::format_of(&bytes) == format {
        file
    } else {
        still
    };
    ryn_host::config::make_folders(folder, 3)?;
    ryn_api::fs_temp::replace(&file, &bytes).map_err(|e| io_error(&file, e))?;
    prune_pages(folder, &file);
    Ok(file)
}

pub(crate) fn check_page(bytes: &[u8]) -> ApiResult<()> {
    use ryn_formats::comic::{DecodeCost, decode_cost, image_size};
    use ryn_formats::svg::{SvgRefusal, check_svg};
    let damaged = || ApiError::invalid(text!("core-page-damaged"));
    match decode_cost(bytes) {
        Some(DecodeCost::FrameOutsideScreen) => Err(damaged()),
        Some(DecodeCost::Bytes(cost)) => {
            let (width, height) = image_size(bytes).unwrap_or((0, 0));
            too_large(width, height)?;
            if cost > MAX_PAGE_DECODED_BYTES {
                return Err(too_large_error(width, height));
            }
            Ok(())
        }
        None => match check_svg(bytes, MAX_PAGE_PIXELS) {
            Ok(_) => Ok(()),
            Err(SvgRefusal::NotSvg | SvgRefusal::NoFont) => Err(damaged()),
            Err(SvgRefusal::TooLarge { width, height }) => Err(too_large_error(width, height)),
            Err(SvgRefusal::TooComplex) => Err(ApiError::invalid(text!("core-page-too-complex"))),
            Err(SvgRefusal::NamesFiles) => Err(ApiError::invalid(text!("core-page-names-files"))),
        },
    }
}

/// A file whose name starts with a dot is a page that is written now: it stays.
fn prune_pages(folder: &Path, keep: &Path) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    let mut files: Vec<(SystemTime, u64, PathBuf)> = entries
        .flatten()
        .filter(|entry| !entry.file_name().to_string_lossy().starts_with('.'))
        .filter_map(|entry| {
            let meta = entry.metadata().ok().filter(|meta| meta.is_file())?;
            Some((meta.modified().ok()?, meta.len(), entry.path()))
        })
        .collect();
    if files.len() <= MAX_PAGE_FILES
        && files.iter().map(|(_, len, _)| len).sum::<u64>() <= MAX_PAGE_FILES_BYTES
    {
        return;
    }
    files.sort_by(|a, b| (b.2 == keep).cmp(&(a.2 == keep)).then(b.0.cmp(&a.0)));
    let mut kept = 0usize;
    let mut bytes = 0u64;
    for (_, len, path) in files {
        if path == keep
            || (kept < MAX_PAGE_FILES && bytes.saturating_add(len) <= MAX_PAGE_FILES_BYTES)
        {
            kept += 1;
            bytes = bytes.saturating_add(len);
            continue;
        }
        let _ = std::fs::remove_file(path);
    }
}

struct OpenComic {
    library: LibraryId,
    book: BookId,
    hash: String,
    table: Arc<ComicTable>,
    archive: Arc<Mutex<ZipPages>>,
}

#[derive(Default)]
pub(crate) struct OpenComics {
    open: Vec<OpenComic>,
    cleaned: HashSet<LibraryId>,
}

impl OpenComics {
    fn find(&self, library: &LibraryId, book: BookId) -> Option<&OpenComic> {
        self.open
            .iter()
            .find(|open| open.library == *library && open.book == book)
    }

    pub(crate) fn forget(&mut self, library: &LibraryId, book: BookId) {
        self.open
            .retain(|open| !(open.library == *library && open.book == book));
    }

    pub(crate) fn close_library(&mut self, library: &LibraryId) {
        self.open.retain(|open| open.library != *library);
        self.cleaned.remove(library);
    }
}

pub(crate) type OpenComicSlot = Mutex<OpenComics>;

impl dyn ReadingHost + '_ {
    pub fn keep_comic(
        &self,
        library: &LibraryId,
        hash: &str,
        archive: &Path,
        scan: &ComicScan,
    ) -> ApiResult<()> {
        keep_comic_in(&folder(self, library), hash, archive, scan)
    }

    pub(crate) fn comic_table(
        &self,
        library: &LibraryId,
        file: &FileInfo,
    ) -> ApiResult<ComicTable> {
        if let Some(table) = kept_table(&table_file(self, library, &file.content_hash)) {
            return Ok(table);
        }
        ryn_host::blobs::check(&file.path)?;
        let scan = ryn_formats::comic::scan(&file.path, file.format)
            .map_err(|e| format_error(&file.path, e))?;
        keep_table(&folder(self, library), &file.content_hash, &scan)
    }

    pub fn comic_cbz(&self, library: &LibraryId, file: &FileInfo) -> ApiResult<PathBuf> {
        ryn_host::blobs::check(&file.path)?;
        if file.format == Format::Cbz {
            return Ok(file.path.clone());
        }
        reading_copy_in(
            &folder(self, library),
            &file.content_hash,
            &file.path,
            file.format,
        )
    }

    pub(crate) fn comic_place(
        &self,
        library: &LibraryId,
        file: &FileInfo,
        position: &ReadingPosition,
    ) -> ApiResult<ReadingPosition> {
        let table = self.comic_table(library, file)?;
        let index = table
            .pages
            .iter()
            .position(|page| page.name == position.chapter)
            .ok_or_else(|| {
                // Not UI text: the same error.
                ApiError::invalid(format!("the comic has no page {}", position.chapter))
            })?;
        Ok(ReadingPosition {
            chapter: position.chapter.clone(),
            offset: index as u32,
        })
    }

    pub fn comic_book_of(&self, library: &LibraryId, book: BookId) -> ApiResult<ComicBook> {
        Ok(self.read_comic(library, book)?.0)
    }

    fn read_comic(
        &self,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<(ComicBook, FileInfo, ComicTable)> {
        let (detail, stored) = self.with_store(library, |store| {
            let detail = self.detail(store, book)?;
            let position = store.cache().reading_position(book).map_err(store_error)?;
            Ok((detail, position))
        })?;
        let file = comic_file(&detail)
            // Not UI text: an error for developers: the app opens only a comic as a comic.
            .ok_or_else(|| ApiError::invalid(format!("{} is not a comic", detail.row.title)))?
            .clone();
        let table = self.comic_table(library, &file)?;
        let mut comic = ComicBook {
            book,
            title: detail.row.title.clone(),
            pages: table.pages.clone(),
            direction: table.direction,
            position: stored,
            series: detail.row.series.clone(),
            bookmarks: Vec::new(),
        };
        if !comic.pages.is_empty() {
            let page = place_page(
                &comic.pages,
                comic.position.as_ref(),
                detail.row.percent_read,
            );
            if page != comic.page_of(comic.position.as_ref()) {
                comic.position = Some(comic.position_of(page));
            }
        }
        if detail.row.read_to_end() {
            comic.position = None;
        }
        comic.set_bookmarks(detail.bookmarks.clone());
        Ok((comic, file, table))
    }

    pub(crate) fn open_comic_book(
        &self,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<ComicBook> {
        let (comic, file, table) = self.read_comic(library, book)?;
        let cbz = self.comic_cbz(library, &file)?;
        let archive = ZipPages::open(&cbz).map_err(|e| format_error(&cbz, e))?;
        self.keep_open(OpenComic {
            library: library.clone(),
            book,
            hash: file.content_hash.clone(),
            table: Arc::new(table),
            archive: Arc::new(Mutex::new(archive)),
        });
        Ok(comic)
    }

    fn keep_open(&self, comic: OpenComic) {
        let mut gone = Vec::new();
        {
            let mut comics = self.reading_fields().comic.lock();
            if comics.cleaned.insert(comic.library.clone()) {
                gone.push(folder(self, &comic.library).join("pages"));
            }
            comics
                .open
                .retain(|open| !(open.library == comic.library && open.book == comic.book));
            comics.open.insert(0, comic);
            while comics.open.len() > OPEN_LIMIT {
                let old = comics
                    .open
                    .pop()
                    .expect("the list is longer than the limit");
                if comics
                    .open
                    .iter()
                    .all(|o| o.hash != old.hash || o.library != old.library)
                {
                    gone.push(pages_folder(self, &old.library, &old.hash));
                }
            }
        }
        // Outside the lock: the pages of other readers do not wait for the file system.
        for folder in gone {
            let _ = std::fs::remove_dir_all(folder);
        }
    }

    fn open_comic_entry(
        &self,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<(String, Arc<ComicTable>, Arc<Mutex<ZipPages>>)> {
        let found = {
            let mut comics = self.reading_fields().comic.lock();
            let at = comics
                .open
                .iter()
                .position(|open| open.library == *library && open.book == book);
            at.map(|at| {
                let open = comics.open.remove(at);
                let entry = (open.hash.clone(), open.table.clone(), open.archive.clone());
                comics.open.insert(0, open);
                entry
            })
        };
        if let Some(entry) = found {
            return Ok(entry);
        }
        self.open_comic_book(library, book)?;
        let comics = self.reading_fields().comic.lock();
        let open = comics
            .find(library, book)
            // Not UI text: an error for developers: the reader asks only for an open comic.
            .ok_or_else(|| ApiError::not_found("the comic is not open"))?;
        Ok((open.hash.clone(), open.table.clone(), open.archive.clone()))
    }

    pub fn comic_page_file(
        &self,
        library: &LibraryId,
        book: BookId,
        index: u32,
    ) -> ApiResult<PathBuf> {
        let (hash, table, archive) = self.open_comic_entry(library, book)?;
        extract_page(
            &table,
            &archive,
            &pages_folder(self, library, &hash),
            index,
            format_error,
        )
    }

    /// The comic stays in the list, as the next one to go: `keep_open` deletes its pages folder
    /// when it drops the comic.
    pub(crate) fn close_comic(&self, library: &LibraryId, book: BookId) {
        let mut comics = self.reading_fields().comic.lock();
        if let Some(at) = comics
            .open
            .iter()
            .position(|open| open.library == *library && open.book == book)
        {
            let open = comics.open.remove(at);
            comics.open.push(open);
        }
    }

    pub fn forget_comics(&self, library: &LibraryId, hashes: &[String]) {
        if hashes.is_empty() {
            return;
        }
        self.reading_fields()
            .comic
            .lock()
            .open
            .retain(|open| !(open.library == *library && hashes.contains(&open.hash)));
        let folder = folder(self, library);
        for hash in hashes {
            let _ = std::fs::remove_file(folder.join(format!("{hash}.json")));
            let _ = std::fs::remove_file(folder.join(format!("{hash}.cbz")));
            let _ = std::fs::remove_dir_all(pages_folder(self, library, hash));
        }
    }

    pub(crate) fn comic_pages(
        &self,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<Option<usize>> {
        let open = self
            .reading_fields()
            .comic
            .lock()
            .find(library, book)
            .map(|open| open.table.pages.len());
        if open.is_some() {
            return Ok(open);
        }
        if self.reader_has_open(library, book) {
            return Ok(None);
        }
        let detail = self.with_store(library, |store| self.detail(store, book))?;
        match comic_file(&detail) {
            Some(file) => Ok(Some(self.comic_table(library, file)?.pages.len())),
            None => Ok(None),
        }
    }

    pub fn comic_facts(
        &self,
        library: &LibraryId,
        detail: &BookDetail,
        position: Option<&ReadingPosition>,
    ) -> Option<ComicFacts> {
        let file = comic_file(detail)?;
        let open = self
            .reading_fields()
            .comic
            .lock()
            .find(library, detail.row.id)
            .map(|open| open.table.clone());
        let table = match open {
            Some(table) => table,
            None => Arc::new(self.comic_table(library, file).ok()?),
        };
        let page = place_page(&table.pages, position, detail.row.percent_read);
        Some(ComicFacts {
            pages: table.pages.len() as u32,
            page: if table.pages.is_empty() {
                0
            } else {
                page as u32 + 1
            },
            direction: table.direction,
        })
    }
}

fn too_large(width: u32, height: u32) -> ApiResult<()> {
    if width as u64 * height as u64 > MAX_PAGE_PIXELS {
        return Err(too_large_error(width, height));
    }
    Ok(())
}

fn too_large_error(width: u32, height: u32) -> ApiError {
    ApiError::invalid(text!("core-page-too-large", width = width, height = height))
}

pub(crate) fn page_index(position: &ReadingPosition) -> usize {
    position.offset as usize
}

#[cfg(test)]
#[path = "comics_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "comics_page_check_tests.rs"]
mod page_check_tests;

#[cfg(all(test, unix))]
#[path = "comics_blob_links_and_pipes_tests.rs"]
mod blob_links_and_pipes_tests;

#[cfg(test)]
#[path = "comics_png_for_window_tests.rs"]
mod png_for_window_tests;
