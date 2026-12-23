//! Comics: the page list of a comic archive, the reading copy, the pages that the page
//! reader asks for, and the progress of a page (`docs/reading/comics.md`).
//!
//! The page list of each archive is a cache file: `<cache root>/<library>/comics/
//! <hash>.json`. A CB7 or a CBT also has a reading copy, a CBZ with stored entries and
//! the same page bytes up to the end of each image (`ryn_formats::image_end`):
//! `<hash>.cbz`. A page file holds the image only too. The page reader and "Send to
//! device" read the CBZ
//! (the original, or the reading copy), because a ZIP opens each page at once. The core
//! makes both when a comic is added or imported, and again when one of them is missing.
//! The page that a reader asks for goes to `comics/pages/<hash>/`. The core keeps a few
//! comics open at once, each with its own pages folder: the reader of this Mac and the
//! readers of other Macs through the server do not take each other's pages.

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

/// The version of the page-list file. A file of another version is made again. Version 2:
/// the names of the pages are under the clean text rule and have a slash between their
/// folders (`ryn_formats::comic`).
const TABLE_VERSION: u32 = 2;

/// The page list of one comic archive, as the cache file keeps it.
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

/// The comic archive of a book ([`BookDetail::comic_file`]).
pub fn comic_file(detail: &BookDetail) -> Option<&FileInfo> {
    detail.comic_file()
}

/// The content hashes of the comic archives of a book ([`BookDetail::comic_hashes`]).
pub fn comic_hashes(detail: &BookDetail) -> Vec<String> {
    detail.comic_hashes()
}

/// Removes the temporary files that a step of an earlier process left in the comic cache
/// of a library (a kill or a power loss in the middle of a reading copy or a page): in
/// the comic cache folder and in each pages folder. The core calls it when a library
/// opens.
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

/// The most comics that stay open at once. The comic that was used longest ago closes
/// first, and its pages folder goes. Each open comic has its own pages folder, so the page
/// reader of this Mac and the page readers of other Macs through the server do not take
/// each other's pages.
const OPEN_LIMIT: usize = 4;

/// The most pixels of a page that the reader shows: 100 megapixels, 400 MB when the
/// reader decodes it. A page with more pixels shows the placeholder.
pub(crate) const MAX_PAGE_PIXELS: u64 = 100_000_000;

/// The most bytes of the decoded frames of a page (`ryn_formats::comic::decode_cost`):
/// the bytes of a page of [`MAX_PAGE_PIXELS`] at 4 bytes for each pixel. A PNG of 16 bits
/// for each channel, or an animated GIF or WebP, can need more than its pixels tell. A
/// page with more shows the placeholder.
pub(crate) const MAX_PAGE_DECODED_BYTES: u64 = MAX_PAGE_PIXELS * 4;

/// The most page files that the pages folder of an open comic keeps. The page that the
/// reader asks for stays; the files that the reader asked for longest ago go first. The
/// reader asks for the pages around the spread that it shows, and asks again for a page
/// that it needs later.
pub(crate) const MAX_PAGE_FILES: usize = 64;
/// The most bytes of the page files that the pages folder of an open comic keeps. The
/// page that the reader asks for stays, also if it is larger; the files that the reader
/// asked for longest ago go first.
pub(crate) const MAX_PAGE_FILES_BYTES: u64 = 64 * 1024 * 1024;

/// Keeps the page list of a comic that was added or imported, and makes the reading copy
/// of a CB7 or a CBT. `folder` is the comic cache folder of the library. `archive` is a
/// blob: one that is a link, a pipe, or a device is not read (`ryn_host::blobs`).
pub fn keep_comic_in(folder: &Path, hash: &str, archive: &Path, scan: &ComicScan) -> ApiResult<()> {
    ryn_host::blobs::check(archive)?;
    let file = folder.join(format!("{hash}.json"));
    let json =
        serde_json::to_vec(&ComicTable::of(scan)).map_err(|e| ApiError::other(e.to_string()))?;
    // The comic cache folder of the library: the cache folder of the library stays.
    ryn_host::config::make_folders(folder, 1)?;
    ryn_host::config::write_cache_if_changed(&file, &json)?;
    if scan.format != Format::Cbz {
        reading_copy_in(folder, hash, archive, scan.format)?;
    }
    Ok(())
}

/// The reading copy of a CB7 or a CBT in `folder`, made now if it is missing.
///
/// The copy goes through a temporary file of this process, which `write_cbz` syncs and
/// renames: a copy that stops halfway is never taken for a whole one. On an error the
/// temporary file goes; a file that a stopped process left goes with the sweep of the
/// folder, here and when the library opens ([`sweep`]).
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

/// The CBZ with the pages of the archive `file` of a file outside the libraries: the file
/// itself, else its reading copy in `folder`.
pub(crate) fn cbz_in(folder: &Path, hash: &str, file: &Path, format: Format) -> ApiResult<PathBuf> {
    if format == Format::Cbz {
        return Ok(file.to_owned());
    }
    reading_copy_in(folder, hash, file, format)
}

/// The image file of page `index` in `folder`, taken out of the archive now if it is
/// missing. The page reader decodes the file, so only a checked page goes there
/// ([`check_page`]); a page that fails the check is an error, and the reader shows the
/// placeholder. The folder keeps the newest page files ([`prune_pages`]).
pub(crate) fn extract_page(
    table: &ComicTable,
    archive: &Mutex<ZipPages>,
    folder: &Path,
    index: u32,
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
    // An animated page is kept as the still picture of its first frame, a PNG: the window
    // decodes each frame of an animation and keeps all of them (`docs/security.md`).
    let still = folder.join(format!("{index}.png"));
    for kept in [&file, &still] {
        if kept.is_file() {
            // The page is in use again: it becomes the newest page file of the folder.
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
        .map_err(|e| format_error(folder, e))?;
    check_page(&bytes)?;
    let (file, bytes) = match ryn_formats::comic::still_frame(&bytes) {
        Some(png) => (still, png),
        None => (file, bytes),
    };
    // The window inflates the colour profile of a PNG and keeps each of its text chunks: a
    // PNG page with a profile or many text chunks goes there without them
    // (`ryn_formats::raster::png_for_window`).
    let bytes = ryn_formats::raster::png_for_window(&bytes).unwrap_or(bytes);
    // `comics/pages/<hash>`: the cache folder of the library stays.
    ryn_host::config::make_folders(folder, 3)?;
    // A temporary file of this process, renamed over the page: a reader never sees half a
    // page. On an error it goes. Its name starts with a dot, so the prune leaves it.
    ryn_api::fs_temp::replace(&file, &bytes).map_err(|e| io_error(&file, e))?;
    prune_pages(folder, &file);
    Ok(file)
}

/// Checks the bytes of a page before the page reader decodes them (`docs/security.md`,
/// "Files from outside"):
///
/// - A picture (JPEG, PNG, GIF, WebP, BMP, TIFF) has at most [`MAX_PAGE_PIXELS`] pixels
///   by its header, and its decoded frames take at most [`MAX_PAGE_DECODED_BYTES`]. A
///   GIF whose frame lies outside its logical screen is damaged.
/// - Other bytes are an SVG image that passes `ryn_formats::svg::check_svg`, else they
///   are damaged. An SVG image that names a file or a URL outside itself is refused: the
///   renderer of the window would read it.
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
            Err(SvgRefusal::NotSvg) => Err(damaged()),
            Err(SvgRefusal::TooLarge { width, height }) => Err(too_large_error(width, height)),
            Err(SvgRefusal::TooComplex) => Err(ApiError::invalid(text!("core-page-too-complex"))),
            Err(SvgRefusal::NamesFiles) => Err(ApiError::invalid(text!("core-page-names-files"))),
        },
    }
}

/// Keeps at most [`MAX_PAGE_FILES`] page files of at most [`MAX_PAGE_FILES_BYTES`] in
/// `folder`, the newest first, and always `keep`. The other page files go. A file whose
/// name starts with a dot (a page that is written now) stays.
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
    // The page that the reader asked for first, then the newest.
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

/// The comics that readers have open, the most recent first, and the libraries whose old
/// pages folders were removed in this process.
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

    /// Closes every comic of `library`: the library is deleted.
    pub(crate) fn close_library(&mut self, library: &LibraryId) {
        self.open.retain(|open| open.library != *library);
        self.cleaned.remove(library);
    }
}

pub(crate) type OpenComicSlot = Mutex<OpenComics>;

impl dyn ReadingHost + '_ {
    /// Keeps the page list of a comic that was added, and makes its reading copy.
    pub fn keep_comic(
        &self,
        library: &LibraryId,
        hash: &str,
        archive: &Path,
        scan: &ComicScan,
    ) -> ApiResult<()> {
        keep_comic_in(&folder(self, library), hash, archive, scan)
    }

    /// The page list of the comic archive `file`: the cache file, else a new scan.
    pub(crate) fn comic_table(
        &self,
        library: &LibraryId,
        file: &FileInfo,
    ) -> ApiResult<ComicTable> {
        let path = table_file(self, library, &file.content_hash);
        if let Ok(bytes) = std::fs::read(&path)
            && let Ok(table) = serde_json::from_slice::<ComicTable>(&bytes)
            && table.version == TABLE_VERSION
        {
            return Ok(table);
        }
        // A blob that is a link, a pipe, or a device is not read (`ryn_host::blobs`).
        ryn_host::blobs::check(&file.path)?;
        let scan = ryn_formats::comic::scan(&file.path, file.format)
            .map_err(|e| format_error(&file.path, e))?;
        let table = ComicTable::of(&scan);
        let json = serde_json::to_vec(&table).map_err(|e| ApiError::other(e.to_string()))?;
        ryn_host::config::make_folders(&folder(self, library), 1)?;
        ryn_host::config::write_cache_if_changed(&path, &json)?;
        Ok(table)
    }

    /// The CBZ that holds the pages of the comic archive `file`: a CBZ itself, else its
    /// reading copy, made now if it is missing. A blob that is a link, a pipe, or a device
    /// is not read (`ryn_host::blobs`): the page reader and "Send to device" read the CBZ.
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

    /// The place of the page that `position` names in the archive `file`: its name and its
    /// index. A name that the archive does not have is refused.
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

    /// The comic as the page reader opens it, without a reading session
    /// (`ReaderCalls::comic_book`). It does not go into the open comics.
    pub fn comic_book_of(&self, library: &LibraryId, book: BookId) -> ApiResult<ComicBook> {
        Ok(self.read_comic(library, book)?.0)
    }

    /// The comic as the page reader opens it, with its archive file and its page list.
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
        // A progress that came later than the stored page (a device sync, or "Set" in
        // the Details tab) moves the place to its page.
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
        // "Read again": a comic read to its end opens on its cover.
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

    /// Puts a comic first in the open comics. The comic that was used longest ago closes
    /// if there are more than [`OPEN_LIMIT`], and its pages folder goes. At the first
    /// open in a library, the pages folders of earlier runs go.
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

    /// The open comic `book` of `library`, put first, else the comic opened now.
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

    /// The image file of page `index` of the comic `book`, which opens if it is not open.
    /// The page comes out of the archive without the lock of the open comics, so another
    /// reader is not held. A page with more than `MAX_PAGE_PIXELS` pixels is an error.
    pub fn comic_page_file(
        &self,
        library: &LibraryId,
        book: BookId,
        index: u32,
    ) -> ApiResult<PathBuf> {
        let (hash, table, archive) = self.open_comic_entry(library, book)?;
        extract_page(&table, &archive, &pages_folder(self, library, &hash), index)
    }

    /// Closes the comic `book` of `library` if it is open. Its pages stay until it is one
    /// of the comics used longest ago, so a reader of another Mac that still reads it
    /// gets its pages.
    pub(crate) fn close_comic(&self, library: &LibraryId, book: BookId) {
        let mut comics = self.reading_fields().comic.lock();
        // The archive closes; the pages folder stays as the last of the open comics.
        if let Some(at) = comics
            .open
            .iter()
            .position(|open| open.library == *library && open.book == book)
        {
            let open = comics.open.remove(at);
            comics.open.push(open);
        }
    }

    /// Removes the cache files of the comic archives `hashes` of `library`: the page
    /// list, the reading copy, and the pages. The comics close.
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

    /// The number of pages of `book` if it is a comic: an open comic, else `None` for the
    /// open EPUB of the reader, else the page list of its archive.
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

    /// The facts of a comic for the book screen: its pages, and the page where the
    /// reader opens it. `None` if the book is not a comic, or its archive does not scan.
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

/// The page index of a comic position: its offset (`ryn_api::ComicBook`).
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
