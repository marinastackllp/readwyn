mod archive;
mod image;
mod info;
mod order;
mod sevenz_source;
mod zip_source;

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufWriter, Read, Seek, Write};
use std::path::{Path, PathBuf};

use ryn_api::{ComicPage, Format, ReadingDirection, SeriesRef};
use ryn_parse::clean::clean_value;

pub use archive::ZipPages;
pub(crate) use archive::read_failed;
pub use image::{DecodeCost, decode_cost, image_size, is_animated, still_frame};
pub(crate) use image::{png_bytes_per_pixel, read_size};
pub use info::{ComicInfo, ComicInfoPage, Manga, parse_comic_info};
pub use order::{is_page_name, natural_cmp};

use crate::meta::{cover_from_bytes, is_valid_isbn, normalize_date, normalize_isbn};
use crate::{Cover, EmbeddedMetadata, FormatError};
use archive::{Archive, Found, Limits, Listing, Probe, Watched, unless_malformed, zip_failed};
use order::natural_order;

/// The most bytes of one decompressed page.
pub const MAX_PAGE_BYTES: u64 = 256 * 1024 * 1024;

/// The most decompressed bytes of the pages of one archive (of all entries of a 7z archive).
pub const MAX_ARCHIVE_BYTES: u64 = 16 * 1024 * 1024 * 1024;

/// The most times that an archive can decompress to its own length: a decompression bomb. The
/// comics of the corpus reach 2.2.
pub const MAX_COMPRESSION_RATIO: u64 = 100;

/// Lets a small archive with a text file or a few pages that compress well pass
/// [`MAX_COMPRESSION_RATIO`].
pub const RATIO_SLACK_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq)]
pub struct ComicScan {
    pub format: Format,
    pub pages: Vec<ComicPage>,
    pub direction: ReadingDirection,
    pub info: Option<ComicInfo>,
    pub cover_index: usize,
    pub cover: Option<Cover>,
}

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
    let cover =
        unless_malformed(archive.read(&pages[kept[cover_index]], limits))?.and_then(cover_of_page);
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

fn cover_of_page(bytes: Vec<u8>) -> Option<Cover> {
    if is_animated(&bytes) {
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

/// One pass: a search for each page makes the scan quadratic for a `ComicInfo.xml` with many
/// entries.
fn page_entries(info: Option<&ComicInfo>) -> HashMap<usize, &ComicInfoPage> {
    let mut entries = HashMap::new();
    for page in info.into_iter().flat_map(|info| info.pages.iter()) {
        if let Ok(image) = usize::try_from(page.image) {
            entries.entry(image).or_insert(page);
        }
    }
    entries
}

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

#[allow(clippy::type_complexity)]
fn sorted(listing: Listing) -> Result<(Vec<Found>, Option<(String, Vec<u8>)>), FormatError> {
    let Listing { pages, info } = listing;
    if pages.is_empty() {
        return Err(FormatError::NoPages);
    }
    let order = natural_order(&pages, |page| page.name.as_str());
    let mut slots: Vec<Option<Found>> = pages.into_iter().map(Some).collect();
    let pages = order
        .into_iter()
        .filter_map(|i| slots.get_mut(i).and_then(Option::take))
        .collect();
    Ok((pages, info))
}

pub fn metadata(scan: &ComicScan) -> EmbeddedMetadata {
    let mut meta = EmbeddedMetadata {
        cover: scan.cover.clone(),
        ..EmbeddedMetadata::default()
    };
    let Some(info) = &scan.info else {
        return meta;
    };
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

/// Writes the deleted pages too, so that the indices of `ComicInfo.xml` stay right.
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
                // A system error is a fault of the computer, also on the read: the page is not
                // damaged.
                if !source.failed || e.raw_os_error().is_some() {
                    return Err(FormatError::Io(e));
                }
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
        let info = archive
            .each_in_order(&pages, limits, &mut write_page)?
            .or(info);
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
        // An aborted page was written in part: its bytes can reach past the end record.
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
    if let Some(folder) = out.parent().filter(|folder| !folder.as_os_str().is_empty()) {
        sync_folder(folder)?;
    }
    result
}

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
#[path = "mod_sevenz_blocks_tests.rs"]
mod sevenz_blocks_tests;

#[cfg(test)]
#[path = "mod_still_covers_tests.rs"]
mod still_covers_tests;

#[cfg(test)]
#[path = "mod_padded_pages_tests.rs"]
mod padded_pages_tests;
