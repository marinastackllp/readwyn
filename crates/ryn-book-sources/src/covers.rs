use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use parking_lot::Mutex;
use ryn_api::{BookEntry, BookSourceCover, FileHash, SourceFile};
use ryn_http::Request;

use crate::BookSourcesHost;
use crate::list::MAX_COVER_BYTES;
use crate::sources::Source;

/// The covers have a width of 480 px. The window decodes the file as it is, so a larger image
/// costs memory for each cover on the page.
const MAX_COVER_SIDE: u32 = 2_048;

/// Some thousands of covers.
const MAX_KEPT_BYTES: u64 = 256 * 1024 * 1024;
/// A look at the folder after each cover would cost more than the cover.
const TRIM_AFTER_BYTES: u64 = 32 * 1024 * 1024;

/// The server counts the requests of 10 seconds.
const BUSY_PAUSE: Duration = Duration::from_secs(10);

/// The server takes 100 requests in a pause from one address. The list and the books need some too.
const REQUESTS_IN_A_PAUSE: usize = 80;

const TOO_MANY_REQUESTS: u16 = 429;

#[derive(Default)]
pub(crate) struct CoverRequests {
    busy_until: Mutex<Option<Instant>>,
    /// The requests of the last pause.
    asked: Mutex<Vec<Instant>>,
    written_since_trim: Mutex<u64>,
}

impl CoverRequests {
    /// False: the server would refuse the request, and the window asks again later.
    fn may_ask(&self) -> bool {
        if (self.busy_until.lock()).is_some_and(|until| Instant::now() < until) {
            return false;
        }
        let mut asked = self.asked.lock();
        asked.retain(|at| at.elapsed() < BUSY_PAUSE);
        let free = asked.len() < REQUESTS_IN_A_PAUSE;
        if free {
            asked.push(Instant::now());
        }
        free
    }

    fn trim_is_due(&self, written: u64) -> bool {
        let mut since_trim = self.written_since_trim.lock();
        *since_trim += written;
        let due = *since_trim >= TRIM_AFTER_BYTES;
        if due {
            *since_trim = 0;
        }
        due
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum CoverFault {
    #[error("the size of the file is not the size in the entry, or it is past the limit")]
    Size,
    #[error("the SHA-256 of the file is not the SHA-256 in the entry")]
    Hash,
    #[error("the file is not a JPEG that the app can draw as it is")]
    NotAnImage,
    #[error("a side of the image is too long")]
    TooLarge,
}

pub fn check_cover(cover: &SourceFile, bytes: &[u8]) -> Result<(u32, u32), CoverFault> {
    if bytes.len() as u64 != cover.size || cover.size > MAX_COVER_BYTES {
        return Err(CoverFault::Size);
    }
    if ryn_hash::sha256_hex(bytes) != cover.sha256.as_str() {
        return Err(CoverFault::Hash);
    }
    let header = ryn_formats::raster::header(bytes)
        .filter(|header| ryn_formats::raster::extension(header.format) == "jpg")
        .ok_or(CoverFault::NotAnImage)?;
    if header.width.max(header.height) > MAX_COVER_SIDE {
        return Err(CoverFault::TooLarge);
    }
    let image = ryn_covers::checked_image(bytes).map_err(|_| CoverFault::NotAnImage)?;
    // Other bytes: the window cannot decode the file as it is, or data follows the image.
    if image.bytes != bytes {
        return Err(CoverFault::NotAnImage);
    }
    Ok((image.width, image.height))
}

fn folder(host: &dyn BookSourcesHost, source: &Source) -> PathBuf {
    host.paths().book_source_folder(source.id()).join("covers")
}

fn file_name(cover: &FileHash) -> String {
    format!("{}.jpg", cover.as_str())
}

fn hash_of(file_name: &str) -> Option<FileHash> {
    FileHash::new(file_name.strip_suffix(".jpg")?)
}

pub(crate) fn cover(
    host: &dyn BookSourcesHost,
    requests: &CoverRequests,
    source: &Source,
    cover: &SourceFile,
) -> Option<BookSourceCover> {
    let folder = folder(host, source);
    let path = folder.join(file_name(&cover.sha256));
    let checked = |bytes: &[u8]| {
        let (width, height) = check_cover(cover, bytes)?;
        Ok::<_, CoverFault>(BookSourceCover {
            path: path.clone(),
            width,
            height,
        })
    };
    if let Some(bytes) = crate::kept::read_limited(&path, MAX_COVER_BYTES)
        && let Ok(kept) = checked(&bytes)
    {
        return Some(kept);
    }
    let bytes = fetch(host, requests, source, cover)?;
    let fresh = checked(&bytes)
        .inspect_err(|e| log::warn!("the cover {}: {e}", cover.sha256.as_str()))
        .ok()?;
    if let Err(e) = ryn_host::config::write_cache_if_changed(&path, &bytes) {
        log::warn!("the cover {} is not kept: {e}", cover.sha256.as_str());
        return None;
    }
    if requests.trim_is_due(cover.size) {
        trim(&folder, MAX_KEPT_BYTES);
    }
    Some(fresh)
}

fn fetch(
    host: &dyn BookSourcesHost,
    requests: &CoverRequests,
    source: &Source,
    cover: &SourceFile,
) -> Option<Vec<u8>> {
    if !(1..=MAX_COVER_BYTES).contains(&cover.size) || !requests.may_ask() {
        return None;
    }
    let url = source.file_url(&cover.sha256);
    let request = Request::get(&url).redirects_within(&[]).limit(cover.size);
    let answer = ryn_host::network::client_for(host.http(), &url).send(&request);
    match answer {
        Ok(response) if response.is_success() => Some(response.body),
        Ok(response) => {
            if response.status == TOO_MANY_REQUESTS {
                *requests.busy_until.lock() = Some(Instant::now() + BUSY_PAUSE);
            }
            log::warn!("no cover {}: {}", cover.sha256.as_str(), response.status);
            None
        }
        Err(e) => {
            log::warn!("no cover {}: {e}", cover.sha256.as_str());
            None
        }
    }
}

struct Kept {
    path: PathBuf,
    hash: FileHash,
    size: u64,
    written: SystemTime,
}

fn kept(folder: &Path) -> Vec<Kept> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter_map(|entry| {
            let hash = hash_of(entry.file_name().to_str()?)?;
            let metadata = entry.metadata().ok().filter(fs::Metadata::is_file)?;
            Some(Kept {
                path: entry.path(),
                hash,
                size: metadata.len(),
                written: metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH),
            })
        })
        .collect()
}

fn remove(cover: &Kept) {
    if let Err(e) = ryn_api::fs_retry::remove_file(&cover.path) {
        log::warn!("the cover {} stays: {e}", cover.path.display());
    }
}

pub(crate) fn sweep(host: &dyn BookSourcesHost, source: &Source, entries: &[BookEntry]) {
    let folder = folder(host, source);
    ryn_api::fs_temp::sweep(&folder);
    let named: HashSet<&FileHash> = entries.iter().map(|entry| &entry.cover.sha256).collect();
    kept(&folder)
        .iter()
        .filter(|cover| !named.contains(&cover.hash))
        .for_each(remove);
    trim(&folder, MAX_KEPT_BYTES);
}

fn trim(folder: &Path, max: u64) {
    let mut covers = kept(folder);
    covers.sort_by_key(|cover| cover.written);
    let mut total: u64 = covers.iter().map(|cover| cover.size).sum();
    for cover in &covers {
        if total <= max {
            return;
        }
        remove(cover);
        total -= cover.size;
    }
}

#[cfg(test)]
#[path = "covers_tests.rs"]
mod tests;
