use std::collections::HashMap;
use std::fs;
use std::io::{self, BufWriter};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, SystemTime};

use image::imageops::FilterType;
use image::{DynamicImage, ImageFormat};
use parking_lot::Mutex;
use ryn_api::BookRow;
use ryn_formats::MAX_COVER_PIXELS;
use ryn_formats::raster;

pub use ryn_host::config::ThumbBox;

/// The library grid and the lists: a 160-point tile, 2:3, at Retina scale.
pub const GRID: ThumbBox = ThumbBox {
    width: 320,
    height: 480,
};

/// The book screen: a 290-point cover, 2:3, at Retina scale.
pub const BOOK: ThumbBox = ThumbBox {
    width: 580,
    height: 870,
};

/// The most thumbnails that the core makes at the same time.
const MAX_THREADS: usize = 4;

/// The largest thumbnail, as a multiple of each side of its box.
const MAX_THUMB_FACTOR: u32 = 4;

/// The largest image file that the user can choose as a cover: a read of an endless file such as
/// `/dev/zero` must not take all memory. A large uncompressed TIFF has some tens of MB.
pub const MAX_COVER_FILE: u64 = 256 << 20;

/// At this quality and at full colour resolution, the re-encoding shows no visible change.
const JPEG_QUALITY: u8 = 92;

#[derive(Default, Clone)]
pub struct KnownThumbs(Arc<Mutex<HashMap<PathBuf, Known>>>);

impl KnownThumbs {
    pub fn load(&self, folder: &Path) {
        self.0
            .lock()
            .entry(folder.to_owned())
            .or_insert_with(|| Known::load(folder));
    }
}

#[derive(Default)]
struct Known {
    modified: Option<SystemTime>,
    thumbs: HashMap<String, Thumb>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Thumb {
    File(String),
    Cover,
    NoPicture,
}

/// A file name never holds a `/`.
const NO_PICTURE: &str = "/";

impl Thumb {
    fn of(cover: &Path, picture: Option<&Path>) -> Thumb {
        match picture {
            None => Thumb::NoPicture,
            Some(picture) if picture == cover => Thumb::Cover,
            Some(picture) => picture.file_name().map_or(Thumb::Cover, |n| {
                Thumb::File(n.to_string_lossy().into_owned())
            }),
        }
    }

    fn from_index(name: &str) -> Thumb {
        match name {
            "" => Thumb::Cover,
            NO_PICTURE => Thumb::NoPicture,
            name => Thumb::File(name.to_owned()),
        }
    }

    fn index_name(&self) -> &str {
        match self {
            Thumb::File(name) => name,
            Thumb::Cover => "",
            Thumb::NoPicture => NO_PICTURE,
        }
    }

    fn path(&self, folder: &Path, cover: &Path) -> Option<PathBuf> {
        match self {
            Thumb::File(name) => Some(folder.join(name)),
            Thumb::Cover => Some(cover.to_owned()),
            Thumb::NoPicture => None,
        }
    }
}

/// The first word of the first line of the index file. An index file of another form
/// gives no time, so the core checks each cover again.
const INDEX_FORM: &str = "thumbs-5";

/// The file is outside the folder, so a write of it does not change the time of the folder.
fn index_file(folder: &Path) -> PathBuf {
    folder.with_extension("index")
}

impl Known {
    fn load(folder: &Path) -> Known {
        let Ok(text) = fs::read_to_string(index_file(folder)) else {
            return Known::default();
        };
        let mut lines = text.lines();
        let modified = lines.next().and_then(|stamp| {
            let stamp = stamp.strip_prefix(INDEX_FORM)?.strip_prefix(' ')?;
            let (secs, nanos) = stamp.split_once(' ')?;
            let since = Duration::new(secs.parse().ok()?, nanos.parse().ok()?);
            SystemTime::UNIX_EPOCH.checked_add(since)
        });
        let thumbs = lines
            .filter_map(|line| {
                let (stem, name) = line.split_once('\t')?;
                Some((stem.to_owned(), Thumb::from_index(name)))
            })
            .collect();
        Known { modified, thumbs }
    }

    fn save(&self, folder: &Path) {
        let Some(since) = self
            .modified
            .and_then(|m| m.duration_since(SystemTime::UNIX_EPOCH).ok())
        else {
            return;
        };
        let mut text = format!(
            "{INDEX_FORM} {} {}\n",
            since.as_secs(),
            since.subsec_nanos()
        );
        for (stem, thumb) in &self.thumbs {
            text.push_str(stem);
            text.push('\t');
            text.push_str(thumb.index_name());
            text.push('\n');
        }
        let _ = ryn_api::fs_temp::replace(&index_file(folder), text.as_bytes());
    }
}

pub fn sweep(cache_root: &Path, library: &ryn_api::LibraryId) {
    let covers = cache_root.join(&library.0).join("covers");
    ryn_api::fs_temp::sweep(&covers);
    let Ok(sizes) = fs::read_dir(&covers) else {
        return;
    };
    for entry in sizes.flatten() {
        if entry.file_type().is_ok_and(|t| t.is_dir()) {
            ryn_api::fs_temp::sweep(&entry.path());
        }
    }
}

enum Found {
    NoCover,
    Known(Option<PathBuf>),
    Unknown,
}

const PARALLEL_LOOKUPS: usize = 2_000;

/// In the macOS VM, the lookups of 10,000 rows took 4 to 5 ms of the first list, so a long list is
/// read in parts on threads.
fn known_paths(
    thumbs: &HashMap<String, Thumb>,
    folder: &Path,
    rows: &[&mut BookRow],
) -> Vec<Found> {
    let look = |row: &&mut BookRow| -> Found {
        let Some(cover) = row.cover_path.as_deref() else {
            return Found::NoCover;
        };
        let stem = cover
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        match thumbs.get(stem) {
            Some(thumb) => Found::Known(thumb.path(folder, cover)),
            None => Found::Unknown,
        }
    };
    if rows.len() < PARALLEL_LOOKUPS {
        return rows.iter().map(look).collect();
    }
    let parts = thread::available_parallelism()
        .map_or(1, |n| n.get())
        .min(MAX_THREADS);
    let chunk = rows.len().div_ceil(parts);
    let mut found: Vec<Found> = std::iter::repeat_with(|| Found::NoCover)
        .take(rows.len())
        .collect();
    thread::scope(|scope| {
        let mut parts = rows.chunks(chunk).zip(found.chunks_mut(chunk));
        let first = parts.next();
        for (rows, found) in parts {
            scope.spawn(move || {
                for (found, row) in found.iter_mut().zip(rows) {
                    *found = look(row);
                }
            });
        }
        if let Some((rows, found)) = first {
            for (found, row) in found.iter_mut().zip(rows) {
                *found = look(row);
            }
        }
    });
    found
}

fn modified(folder: &Path) -> Option<SystemTime> {
    fs::metadata(folder).and_then(|m| m.modified()).ok()
}

pub fn add_thumbnails<'a>(
    folder: &Path,
    rows: impl IntoIterator<Item = &'a mut BookRow>,
    known: &KnownThumbs,
) {
    let rows: Vec<&'a mut BookRow> = rows.into_iter().collect();
    let mut work: Vec<&'a mut BookRow> = Vec::new();
    {
        let mut map = known.0.lock();
        let entry = map
            .entry(folder.to_owned())
            .or_insert_with(|| Known::load(folder));
        let now = modified(folder);
        if now.is_none() || entry.modified != now {
            entry.thumbs.clear();
            entry.modified = now;
        }
        let found = known_paths(&entry.thumbs, folder, &rows);
        for (row, found) in rows.into_iter().zip(found) {
            match found {
                Found::NoCover => {}
                Found::Known(path) => row.thumb_path = path,
                Found::Unknown => work.push(row),
            }
        }
    }
    if work.is_empty() {
        return;
    }
    let threads = thread::available_parallelism()
        .map_or(1, |n| n.get())
        .min(MAX_THREADS)
        .min(work.len());
    let queue = Mutex::new(work);
    let done = Mutex::new(Vec::new());
    let run = || {
        loop {
            let Some(row) = queue.lock().pop() else {
                break;
            };
            let Some(cover) = row.cover_path.clone() else {
                continue;
            };
            // A read or a write that failed says nothing about the cover: the next list tries again.
            let Ok(picture) = find_or_make(folder, &cover, GRID) else {
                row.thumb_path = None;
                continue;
            };
            let stem = cover
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or_default();
            done.lock()
                .push((stem.to_owned(), Thumb::of(&cover, picture.as_deref())));
            row.thumb_path = picture;
        }
    };
    if threads <= 1 {
        run();
    } else {
        thread::scope(|scope| {
            for _ in 0..threads {
                if thread::Builder::new().spawn_scoped(scope, run).is_err() {
                    run();
                    break;
                }
            }
        });
    }
    let done = done.into_inner();
    let mut map = known.0.lock();
    if let Some(entry) = map.get_mut(folder) {
        let now = modified(folder);
        if done.is_empty() && entry.modified == now {
            return;
        }
        entry.thumbs.extend(done);
        entry.modified = now;
        entry.save(folder);
    }
}

/// The picture of `cover` that the UI can decode for `size`: its thumbnail in `folder`,
/// made if it is missing, or the cover itself if it is less than 1.5 times the box, its
/// header reads, and the window can decode it as it is (`raster::window_decodes_as_is`:
/// for example a PNG without a colour profile). The cover file is named by its content
/// hash, so a thumbnail of the same stem belongs to it.
///
/// `None` if the core cannot make a thumbnail: the cover or its header does not read, the
/// cover is a link, a pipe, or a device, the cover is over `MAX_COVER_PIXELS` or another
/// limit of [`decode_cover`], or it does not decode. The UI decodes a picture in full, without
/// these limits, so it never gets such a cover: a GIF header before other bytes can claim
/// gigapixels.
pub fn checked_thumbnail(folder: &Path, cover: &Path, size: ThumbBox) -> Option<PathBuf> {
    find_or_make(folder, cover, size).ok().flatten()
}

/// [`checked_thumbnail`], with an error if the read of the cover or the write of the
/// thumbnail failed. `Ok(None)` is a fact of the cover, which the index keeps.
fn find_or_make(folder: &Path, cover: &Path, size: ThumbBox) -> io::Result<Option<PathBuf>> {
    let Some(stem) = cover.file_stem() else {
        return Ok(None);
    };
    let stem = stem.to_string_lossy().into_owned();
    for extension in ["jpg", "png"] {
        let thumb = folder.join(format!("{stem}.{extension}"));
        if thumb.is_file() {
            return Ok(Some(thumb));
        }
    }
    make_thumbnail(folder, &stem, cover, size)
}

/// A picture for the UI comes from `checked_thumbnail`: the cover that this function gives can be
/// over the limits.
pub fn thumbnail(folder: &Path, cover: &Path, size: ThumbBox) -> PathBuf {
    checked_thumbnail(folder, cover, size).unwrap_or_else(|| cover.to_owned())
}

/// `None` if the cover is its own thumbnail. A cover of 400 x 167,000 pixels is less than 1.5 times
/// the grid box in its width, but the UI would decode 267 MB of it.
pub fn thumbnail_size(width: u32, height: u32, size: ThumbBox) -> Option<(u32, u32)> {
    if width == 0 || height == 0 {
        return None;
    }
    let (max_w, max_h) = (
        size.width.saturating_mul(MAX_THUMB_FACTOR),
        size.height.saturating_mul(MAX_THUMB_FACTOR),
    );
    let scale = f64::max(
        size.width as f64 / width as f64,
        size.height as f64 / height as f64,
    );
    if scale > 2.0 / 3.0 {
        if width <= max_w && height <= max_h {
            return None;
        }
    } else {
        let w = ((width as f64 * scale).round() as u32).max(size.width);
        let h = ((height as f64 * scale).round() as u32).max(size.height);
        if w <= max_w && h <= max_h {
            return Some((w, h));
        }
    }
    let scale = f64::min(max_w as f64 / width as f64, max_h as f64 / height as f64);
    let w = ((width as f64 * scale).round() as u32).clamp(1, max_w);
    let h = ((height as f64 * scale).round() as u32).clamp(1, max_h);
    Some((w, h))
}

/// Makes the thumbnail of `cover` and returns its path. A small cover is its own
/// thumbnail if the window can decode it as it is (`raster::window_decodes_as_is`), and so
/// is such a cover that decodes when the file write fails. `Ok(None)` if the header of the
/// cover does not read, if the cover is over the limits, or if it does not decode. An error
/// if the cover file does not read, or if the window cannot decode the cover as it is and
/// the file write fails.
fn make_thumbnail(
    folder: &Path,
    stem: &str,
    cover: &Path,
    size: ThumbBox,
) -> io::Result<Option<PathBuf>> {
    let Some(bytes) = read_cover(cover)? else {
        return Ok(None);
    };
    // The header reader of the `image` crate inflates the colour profile of a PNG and keeps its
    // text chunks.
    let Some(header) = raster::header(&bytes).filter(|h| h.pixels() <= MAX_COVER_PIXELS) else {
        return Ok(None);
    };
    let as_is = raster::window_decodes_as_is(&bytes);
    let (w, h) = match thumbnail_size(header.width, header.height, size) {
        Some(thumb) => thumb,
        None if as_is => return Ok(Some(cover.to_owned())),
        None => (header.width, header.height),
    };
    let Some(image) = raster::decode_scaled(&bytes, w, h) else {
        return Ok(None);
    };
    let small = if (image.width(), image.height()) == (w, h) {
        image
    } else {
        image.resize_exact(w, h, FilterType::Lanczos3)
    };
    let (extension, small) = if small.color().has_alpha() {
        ("png", small)
    } else {
        ("jpg", DynamicImage::ImageRgb8(small.into_rgb8()))
    };
    match write_thumbnail(folder, stem, extension, &small) {
        Err(_) if as_is => Ok(Some(cover.to_owned())),
        written => written.map(Some),
    }
}

/// Writes the thumbnail `small` of the cover `stem` to `folder`, as a PNG if `extension`
/// is `png`, else as a JPEG.
fn write_thumbnail(
    folder: &Path,
    stem: &str,
    extension: &str,
    small: &DynamicImage,
) -> io::Result<PathBuf> {
    // `covers/<size>`: the cache folder of the library stays if it went away.
    ryn_api::fs_temp::make_folders(folder, 2)?;
    let thumb = folder.join(format!("{stem}.{extension}"));
    let temp = folder.join(ryn_api::fs_temp::temporary_name(stem));
    let written = (|| {
        let mut out = BufWriter::new(fs::File::create(&temp)?);
        match extension {
            "png" => small.write_to(&mut out, ImageFormat::Png),
            _ => image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, JPEG_QUALITY)
                .encode_image(small),
        }
        .map_err(io::Error::other)?;
        out.into_inner()?.sync_all()?;
        fs::rename(&temp, &thumb)
    })();
    if written.is_err() {
        let _ = fs::remove_file(&temp);
    }
    written.map(|()| thumb)
}

/// Reads a cover file for a decode: only a regular file of at most `MAX_COVER_FILE` bytes.
/// `Ok(None)` for a larger file, and for a cover blob that is a link, a pipe, or a device,
/// as in [`make_thumbnail`].
fn read_cover(cover: &Path) -> io::Result<Option<Vec<u8>>> {
    if ryn_store::blob::is_not_regular(cover) || fs::metadata(cover)?.len() > MAX_COVER_FILE {
        return Ok(None);
    }
    match ryn_store::blob::read_regular(cover) {
        // The entry changed after the check: it is not a regular file now.
        Err(e) if e.kind() == io::ErrorKind::InvalidInput => Ok(None),
        read => read.map(Some),
    }
}

/// Decodes `cover` for an image of at least `width` x `height`
/// (`ryn_formats::raster::decode_scaled`): a JPEG at a scale, also a JPEG of CMYK, any
/// other image in full. A PNG decodes without its colour profile and its text chunks.
/// `Ok(None)` if the cover does not decode, if it has more than [`MAX_COVER_PIXELS`] or
/// another limit of a cover, or if its decoder panics. An error if the file does not read.
pub fn decode_cover(cover: &Path, width: u32, height: u32) -> io::Result<Option<DynamicImage>> {
    let bytes = read_cover(cover)?;
    Ok(bytes.and_then(|bytes| raster::decode_scaled(&bytes, width, height)))
}

#[cfg(test)]
fn decode_full_within(cover: &Path, max_alloc: u64) -> Option<DynamicImage> {
    raster::decode(&read_cover(cover).ok()??, max_alloc)
}

#[cfg(test)]
fn decode_jpeg_scaled(cover: &Path, width: u32, height: u32) -> Option<DynamicImage> {
    let bytes = read_cover(cover).ok()??;
    let header = raster::header(&bytes)?;
    if header.format != ImageFormat::Jpeg {
        return None;
    }
    raster::decode_scaled(&bytes, width, height)
}

#[cfg(test)]
#[path = "covers_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "covers_progressive_image_limit_tests.rs"]
mod covers_progressive_image_limit_tests;

#[cfg(test)]
#[path = "covers_size_limits_tests.rs"]
mod covers_size_limits_tests;

#[cfg(test)]
#[path = "covers_decoded_bytes_tests.rs"]
mod decoded_bytes_tests;

#[cfg(test)]
#[path = "covers_no_picture_tests.rs"]
mod no_picture_tests;

#[cfg(test)]
#[path = "covers_known_paths_tests.rs"]
mod known_paths_tests;

#[cfg(test)]
#[path = "covers_links_and_pipes_tests.rs"]
mod links_and_pipes_tests;

#[cfg(test)]
#[path = "covers_window_decodes_as_is_tests.rs"]
mod window_decodes_as_is_tests;
