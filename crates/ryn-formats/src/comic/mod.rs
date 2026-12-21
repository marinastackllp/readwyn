//! Comic archives: CBZ (ZIP), CB7 (7z), and CBT (TAR). The reader lists the page images
//! in reading order, reads `ComicInfo.xml`, finds the cover, and writes a CBZ copy for a
//! device.
//!
//! Rules:
//!
//! - A page is a file entry with an image extension outside hidden and `__MACOSX`
//!   folders ([`is_page_name`]).
//! - The reading order is the natural order of the entry paths ([`natural_cmp`]).
//! - `ComicInfo.xml` at the root (else the shallowest) gives the metadata. Its `Pages`
//!   indices refer to the reading order. A page of the type `Deleted` is not in the
//!   scan.
//! - The cover is the first page of the type `FrontCover`, else the first page.

mod archive;
mod image;
mod info;
mod order;
mod zip_source;

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufWriter, Read, Seek, Write};
use std::path::{Path, PathBuf};

use ryn_api::{ComicPage, Format, ReadingDirection, SeriesRef};
use ryn_parse::clean::clean_value;

pub use archive::ZipPages;
pub use image::{DecodeCost, decode_cost, image_size, is_animated, still_frame};
pub(crate) use image::{png_bytes_per_pixel, read_size};
pub use info::{ComicInfo, ComicInfoPage, Manga, parse_comic_info};
pub use order::{is_page_name, natural_cmp};

use crate::meta::{cover_from_bytes, is_valid_isbn, normalize_date, normalize_isbn};
use crate::{Cover, EmbeddedMetadata, FormatError};
use archive::{Archive, Found, Limits, Listing, Probe, Watched, zip_failed};
use order::natural_order;

/// The most bytes of one decompressed page. A larger page fails the scan, the copy, and
/// [`ZipPages::read`].
pub const MAX_PAGE_BYTES: u64 = 256 * 1024 * 1024;

/// The most decompressed bytes of the pages of one archive (of all entries of a 7z
/// archive, which a pass decompresses in full). A larger archive fails the scan and the
/// copy.
pub const MAX_ARCHIVE_BYTES: u64 = 16 * 1024 * 1024 * 1024;

/// The most times that the decompressed bytes of an archive (counted as for
/// [`MAX_ARCHIVE_BYTES`]) can be the length of the archive file, beyond
/// [`RATIO_SLACK_BYTES`]. A larger archive fails the scan and the copy. Page images
/// (JPEG, PNG, GIF, WebP) are compressed already, so an archive barely compresses them
/// again: the archives of `corpus/comics/` decompress to at most 2.2 times their length.
/// A small archive of zeros would else give a reading copy of up to
/// [`MAX_ARCHIVE_BYTES`] on the disk (`docs/security.md`).
pub const MAX_COMPRESSION_RATIO: u64 = 100;

/// The decompressed bytes that an archive can have beyond [`MAX_COMPRESSION_RATIO`]
/// times its length: a small archive with a text file or a few pages that compress well
/// still scans.
pub const RATIO_SLACK_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq)]
pub struct ComicScan {
    pub format: Format,
    /// The pages in reading order, without the deleted pages.
    pub pages: Vec<ComicPage>,
    pub direction: ReadingDirection,
    pub info: Option<ComicInfo>,
    pub cover_index: usize,
    /// The bytes of the cover page. `None` if the entry does not read or its bytes are
    /// not a known image type.
    pub cover: Option<Cover>,
}

/// Scans a comic archive: its pages in reading order with their sizes, its
/// `ComicInfo.xml`, and its cover.
///
/// The scan reads the central directory (ZIP) or the headers (TAR), at most
/// 256 KB of each page for its size, and the cover up to the end of its image
/// (`crate::image_end`). A 7z archive decompresses
/// once in its stored order; it keeps one possible cover in memory, and decompresses a
/// second time only if its `ComicInfo.xml` comes after a `FrontCover` page that is not
/// the first page. A page that does not give its size has the size 0 by 0: it is
/// corrupt, and the scan continues.
pub fn scan(path: &Path, format: Format) -> Result<ComicScan, FormatError> {
    scan_limited(path, format, &Limits::DEFAULT)
}

pub(crate) fn scan_limited(
    path: &Path,
    format: Format,
    limits: &Limits,
) -> Result<ComicScan, FormatError> {
    let (mut archive, listing) = Archive::open(path, format, Probe::Sizes, limits)?;
    let (pages, info) = sorted(listing)?;
    let info = info.and_then(|(_, bytes)| parse_comic_info(&bytes));
    let (kept, cover_index, comic_pages) = {
        let entries = page_entries(info.as_ref());
        let (kept, cover_index) = kept_and_cover(&entries, pages.len());
        let comic_pages: Vec<ComicPage> = kept
            .iter()
            .map(|&i| {
                let (width, height) = pages[i].size.unwrap_or((0, 0));
                ComicPage {
                    name: pages[i].name.clone(),
                    width,
                    height,
                    spread: width > height || entries.get(&i).is_some_and(|p| p.double),
                }
            })
            .collect();
        (kept, cover_index, comic_pages)
    };
    let cover = archive
        .read(&pages[kept[cover_index]], limits)
        .ok()
        .and_then(cover_of_page);
    let direction = match info.as_ref().map(|i| i.manga) {
        Some(Manga::YesAndRightToLeft) => ReadingDirection::RightToLeft,
        _ => ReadingDirection::LeftToRight,
    };
    Ok(ComicScan {
        format,
        pages: comic_pages,
        direction,
        info,
        cover_index,
        cover,
    })
}

/// The cover of a comic from the bytes of its cover page (`docs/security.md`). The window
/// decodes the cover in full, so:
///
/// - An animated GIF or WebP gives the still picture of its first frame, a PNG
///   ([`still_frame`]).
/// - A picture whose decode takes more than [`crate::MAX_DECODED_IMAGE_BYTES`] by its
///   headers ([`decode_cost`]), for example a PNG of 16 bits for each channel, or a GIF
///   with a frame outside its logical screen, is no cover.
fn cover_of_page(bytes: Vec<u8>) -> Option<Cover> {
    if is_animated(&bytes) {
        // One frame on the canvas of the header, at 4 bytes for each pixel.
        let (width, height) = image_size(&bytes)?;
        let frame = u64::from(width)
            .saturating_mul(u64::from(height))
            .saturating_mul(4);
        if frame > crate::MAX_DECODED_IMAGE_BYTES {
            return None;
        }
        return still_frame(&bytes).map(|png| Cover {
            bytes: png,
            // Not UI text: the extension of the cover file.
            extension: "png".to_owned(),
        });
    }
    match decode_cost(&bytes) {
        Some(DecodeCost::Bytes(cost)) if cost <= crate::MAX_DECODED_IMAGE_BYTES => {
            cover_from_bytes(bytes)
        }
        Some(_) => None,
        None => cover_from_bytes(bytes),
    }
}

/// The `Pages` entry of each page index of `info`: the first entry of an index, as
/// [`ComicInfo::page`] gives it. The map costs one pass over the entries, so that a
/// `ComicInfo.xml` with many entries cannot make the scan quadratic (`docs/security.md`).
fn page_entries(info: Option<&ComicInfo>) -> HashMap<usize, &ComicInfoPage> {
    let mut entries = HashMap::new();
    for page in info.into_iter().flat_map(|info| info.pages.iter()) {
        if let Ok(image) = usize::try_from(page.image) {
            entries.entry(image).or_insert(page);
        }
    }
    entries
}

/// The pages of a scan of `count` pages in reading order, and the position of the cover
/// among them. A page of the type `Deleted` is not in the scan; if every page is
/// deleted, the marks are wrong and all pages stay. The cover is the first page of the
/// type `FrontCover`, else the first page. `entries` is [`page_entries`].
fn kept_and_cover(entries: &HashMap<usize, &ComicInfoPage>, count: usize) -> (Vec<usize>, usize) {
    let mut kept: Vec<usize> = (0..count)
        // Not UI text: a type of a page of ComicInfo.xml.
        .filter(|i| !entries.get(i).is_some_and(|p| p.is("Deleted")))
        .collect();
    if kept.is_empty() {
        kept = (0..count).collect();
    }
    let cover = kept
        .iter()
        .position(|i| entries.get(i).is_some_and(|p| p.is("FrontCover")))
        .unwrap_or(0);
    (kept, cover)
}

/// Sorts the pages of a listing into reading order. Fails if there is no page.
#[allow(clippy::type_complexity)]
fn sorted(listing: Listing) -> Result<(Vec<Found>, Option<(String, Vec<u8>)>), FormatError> {
    let Listing { pages, info } = listing;
    if pages.is_empty() {
        return Err(FormatError::NoPages);
    }
    // Entries with the same name keep their archive order. The key of each name is made
    // once (`natural_order`).
    let order = natural_order(&pages, |page| page.name.as_str());
    let mut slots: Vec<Option<Found>> = pages.into_iter().map(Some).collect();
    let pages = order
        .into_iter()
        .filter_map(|i| slots.get_mut(i).and_then(Option::take))
        .collect();
    Ok((pages, info))
}

/// The embedded metadata of a scanned comic, from its `ComicInfo.xml`
/// (`docs/reading/comics.md`, "ComicInfo.xml").
///
/// A number that is absent, does not parse, or is negative counts as absent. The schema
/// writes -1 for "unknown". The elements give these values. This function maps `Title`,
/// the authors, `Series`, `Summary`, `Publisher`, the date, `LanguageISO`, `GTIN`, and
/// `Tags`. The core reads the genres, the volume, the reading direction, and the pages
/// from the scan ([`ComicScan`]).
///
/// | ComicInfo | Readwyn |
/// |---|---|
/// | `Title` | The title. Without a `Title`: "Series #Number", or the series alone without a number. Without both: the file name. |
/// | `Writer`, then `Penciller` | The authors, each name once, in that order. Without both: `CoverArtist`. The lists are comma-separated, and each keeps its first `MAX_METADATA_LIST` names. |
/// | `Series`, `Number` | The series and its number. A number that is not a number gives 1. |
/// | `Volume` | The extra field `volume`. |
/// | `Summary` | The description. |
/// | `Publisher` | The publisher. |
/// | `Year`, `Month`, `Day` | The published date: `YYYY`, `YYYY-MM`, or `YYYY-MM-DD`, as far as the values are valid. A year is valid from 1000 to 9999. |
/// | `LanguageISO` | The language. |
/// | `Genre` | The genres (comma-separated). |
/// | `Tags` | The embedded subjects (extra field `subjects`), not the tags of the library. |
/// | `GTIN` | The identifier `isbn` if it is a valid ISBN, else `gtin`. |
/// | `Manga` = `YesAndRightToLeft` | The comic reads from right to left: the extra field `comic:direction` with the value `right-to-left`. The value compares without regard to case. |
/// | `Pages` / `Page` | `Image` is the 0-based index of the page in the reading order. `Type` `FrontCover` marks the cover. `Type` `Deleted` takes the page out of the reading order. The types compare without regard to case. `DoublePage` with the value `true` or `1` marks a spread. |
///
/// Each text is under the clean text rule ([`EmbeddedMetadata::cleaned`]).
pub fn metadata(scan: &ComicScan) -> EmbeddedMetadata {
    let mut meta = EmbeddedMetadata {
        cover: scan.cover.clone(),
        ..EmbeddedMetadata::default()
    };
    let Some(info) = &scan.info else {
        return meta;
    };
    // A title of only hidden characters is no title: the series names the comic.
    meta.title = info.title.as_deref().and_then(clean_value).or_else(|| {
        info.series.as_ref().map(|series| match &info.number {
            Some(number) => format!("{series} #{number}"),
            None => series.clone(),
        })
    });
    let mut seen = HashSet::new();
    let creators = if info.writers.is_empty() && info.pencillers.is_empty() {
        info.cover_artists.clone()
    } else {
        info.writers
            .iter()
            .chain(&info.pencillers)
            .cloned()
            .collect()
    };
    meta.authors = creators
        .into_iter()
        .filter(|name| seen.insert(name.clone()))
        .collect();
    meta.series = info.series.as_ref().map(|name| SeriesRef {
        name: name.clone(),
        index: info
            .number
            .as_deref()
            .and_then(|n| n.trim().parse::<f64>().ok())
            .filter(|n| n.is_finite())
            .unwrap_or(1.0),
    });
    meta.description = info.summary.clone();
    meta.publisher = info.publisher.clone();
    meta.pubdate = pubdate(info);
    meta.languages = info.language.iter().cloned().collect();
    if let Some(gtin) = info.gtin.as_deref().map(str::trim) {
        match normalize_isbn(gtin).filter(|isbn| is_valid_isbn(isbn)) {
            Some(isbn) => meta.identifiers.insert("isbn".into(), isbn),
            None => meta.identifiers.insert("gtin".into(), gtin.to_owned()),
        };
    }
    meta.subjects = info.tags.clone();
    meta.cleaned()
}

/// The publication date: `YYYY`, `YYYY-MM`, or `YYYY-MM-DD`, as far as the values are
/// valid.
fn pubdate(info: &ComicInfo) -> Option<String> {
    let year = info.year.filter(|y| (1000..=9999).contains(y))?;
    let Some(month) = info.month.filter(|m| (1..=12).contains(m)) else {
        return Some(format!("{year:04}"));
    };
    let full = info
        .day
        .map(|day| format!("{year:04}-{month:02}-{day:02}"))
        .filter(|date| normalize_date(date).as_deref() == Some(date.as_str()));
    Some(full.unwrap_or_else(|| format!("{year:04}-{month:02}")))
}

/// Writes a CBZ copy of a comic archive at `out`: every page image in reading order
/// (the deleted pages too, so that the indices of `ComicInfo.xml` stay right), with its
/// entry name and byte-identical content up to the end of its image (`crate::image_end`:
/// bytes after the image never reach the disk), then `ComicInfo.xml` byte-identical if the
/// archive has one. All entries are stored without compression. The entry name is the
/// name of the page (`normalize_entry_name`): a slash between its folders.
///
/// A page that does not read (a damaged entry, a block of a CB7 that does not decode) is
/// left out, and the other pages stay: the page reader shows the placeholder for it. A
/// copy in which no page reads fails with the error of the first page.
///
/// The copy goes to a temporary file in the folder of `out`, which is synced and renamed
/// at the end: a crash leaves no half file at `out`. The name of the temporary file holds
/// the ID of this process (`ryn_api::fs_temp::temporary_name`), so that the next start
/// removes it if the process stops before the rename. On an error the temporary file
/// goes. An error of the system (a full disk, a disk error) is [`FormatError::Io`].
///
/// The rename reaches the disk with a checked sync of the folder of `out`
/// (`ryn_api::fs_temp::sync_folder_checked`), as `ryn_api::fs_temp::replace` does. If that
/// sync fails, the copy fails: the rename can be lost, so the copy never says that it
/// worked. The copy at `out` is whole all the same.
pub fn write_cbz(path: &Path, format: Format, out: &Path) -> Result<(), FormatError> {
    write_cbz_limited(path, format, out, &Limits::DEFAULT)
}

pub(crate) fn write_cbz_limited(
    path: &Path,
    format: Format,
    out: &Path,
    limits: &Limits,
) -> Result<(), FormatError> {
    write_cbz_synced(
        path,
        format,
        out,
        limits,
        ryn_api::fs_temp::sync_folder_checked,
    )
}

/// [`write_cbz_limited`] with `sync_folder` as the sync of the folder after the rename.
fn write_cbz_synced(
    path: &Path,
    format: Format,
    out: &Path,
    limits: &Limits,
    sync_folder: fn(&Path) -> std::io::Result<()>,
) -> Result<(), FormatError> {
    let (mut archive, listing) = Archive::open(path, format, Probe::List, limits)?;
    let (pages, info) = sorted(listing)?;
    let temp = temp_path(out);
    let result = (|| {
        let file = File::create(&temp)?;
        let mut zip = zip::ZipWriter::new(BufWriter::new(file));
        let mut written = HashSet::new();
        let options = |len: u64| {
            zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Stored)
                .large_file(len >= u64::from(u32::MAX))
        };
        let not_written = |e: zip::result::ZipError| {
            // Not UI text: an error of the reader of the file format, for developers.
            zip_failed("the CBZ does not write", e)
        };
        // The first page that did not read: the error of a copy without a page.
        let mut damage: Option<FormatError> = None;
        let mut write_page = |i: usize, reader: &mut dyn Read| {
            let page: &Found = &pages[i];
            if !written.insert(page.name.clone()) {
                return Ok(());
            }
            zip.start_file(page.name.as_str(), options(page.len))
                .map_err(not_written)?;
            let mut source = Watched::new(reader);
            if let Err(e) = std::io::copy(&mut source, &mut zip) {
                // The copy reads the page and writes the CBZ: an error of the system on
                // either side (a disk error, a full disk) is a fault of the computer, not
                // of the file (`archive::read_failed`).
                if !source.failed || e.raw_os_error().is_some() {
                    return Err(FormatError::Io(e));
                }
                // A damaged page: the copy leaves it out, and the page reader shows the
                // placeholder for it. The other pages stay.
                zip.abort_file().map_err(not_written)?;
                written.remove(&page.name);
                if damage.is_none() {
                    // Not UI text: an error of the reader of the file format, for developers.
                    let reason = format!("the page {} does not read: {e}", page.name);
                    damage = Some(FormatError::Malformed(reason));
                }
            }
            Ok(())
        };
        // A 7z archive reads its `ComicInfo.xml` in the same pass as the pages.
        let info = archive
            .each_in_order(&pages, limits, &mut write_page)?
            .or(info);
        // A copy without a page is no comic.
        if written.is_empty() {
            return Err(damage.unwrap_or(FormatError::NoPages));
        }
        if let Some((name, bytes)) = &info
            && written.insert(name.clone())
        {
            zip.start_file(name.as_str(), options(bytes.len() as u64))
                // Not UI text: an error of the reader of the file format, for developers.
                .map_err(|e| zip_failed("the CBZ does not write", e))?;
            zip.write_all(bytes)?;
        }
        let mut writer = zip
            .finish()
            // Not UI text: an error of the reader of the file format, for developers.
            .map_err(|e| zip_failed("the CBZ does not write", e))?;
        writer.flush()?;
        // A page that was left out was written in part, and the pages after it wrote
        // over it: the file ends where the end record ends.
        let end = writer.stream_position()?;
        let file = writer
            .into_inner()
            .map_err(|e| FormatError::Io(e.into_error()))?;
        file.set_len(end)?;
        file.sync_all()?;
        ryn_api::fs_retry::rename(&temp, out)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&temp);
        return result;
    }
    // The rename reaches the disk with the folder. An error of that sync (a disk error) can
    // lose the rename: the copy fails.
    if let Some(folder) = out.parent().filter(|folder| !folder.as_os_str().is_empty()) {
        sync_folder(folder)?;
    }
    result
}

/// The temporary file of the copy `out`: `.<name>.<pid>-<unique>.tmp` in its folder.
fn temp_path(out: &Path) -> PathBuf {
    let name = out
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "comic.cbz".into());
    out.with_file_name(ryn_api::fs_temp::temporary_name(&name))
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "mod_folder_sync_tests.rs"]
mod folder_sync_tests;

#[cfg(test)]
#[path = "mod_clean_text_tests.rs"]
mod clean_text_tests;

#[cfg(test)]
#[path = "mod_damaged_archives_tests.rs"]
mod damaged_archives_tests;

#[cfg(test)]
#[path = "mod_still_covers_tests.rs"]
mod still_covers_tests;

#[cfg(test)]
#[path = "mod_padded_pages_tests.rs"]
mod padded_pages_tests;
