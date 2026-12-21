//! Cover thumbnails for the library grid, the lists, and the book screen.
//!
//! The grid draws a cover at most 160 points wide, and the book screen 290 points wide.
//! A calibre cover is often 1000 x 1500 pixels or larger, and the UI decodes the whole
//! file into memory and into a GPU texture. A thumbnail costs a small part of that. The
//! thumbnails are a cache: the core makes a missing one the next time a screen needs it, so
//! the folders of the thumbnails and their index files can be deleted at any time.

use std::collections::HashMap;
use std::fs;
use std::io::BufWriter;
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

/// The largest thumbnail, as a multiple of each side of its box. A thumbnail that would
/// be larger is scaled down until it fits, with the aspect ratio of its cover: its short
/// side then covers less than its box. Only a cover wider than 8:3 or taller than 1:6
/// reaches the limit (`docs/security.md`).
const MAX_THUMB_FACTOR: u32 = 4;

/// The largest image file that the user can choose as a cover: 256 MiB. A cover from a
/// camera or a scan is a few MB, a large uncompressed TIFF some tens of MB. The limit
/// keeps a read of a huge or endless file (a device such as `/dev/zero`) from taking all
/// memory (`docs/security.md`).
pub const MAX_COVER_FILE: u64 = 256 << 20;

/// The JPEG quality of a thumbnail. At this quality and at full colour resolution, the
/// re-encoding shows no visible change.
const JPEG_QUALITY: u8 = 92;

/// The thumbnails that the core saw in each folder: for each cover stem, what the UI
/// gets (`Thumb`). A list of 10,000 books then checks no file: it checks only the time
/// the folder last changed. The core also saves them next to the folder (see
/// `index_file`), so a new process checks no file either.
#[derive(Default, Clone)]
pub struct KnownThumbs(Arc<Mutex<HashMap<PathBuf, Known>>>);

impl KnownThumbs {
    /// Reads the index file of `folder`, unless the core knows the folder. The open of a
    /// library calls it on a thread of its own, before the sweeps: in the macOS VM, the read
    /// of the index of 10,000 books took 6 to 8 ms of the first list.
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

/// The picture of a cover that the UI gets.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Thumb {
    /// The thumbnail file of this name in the folder.
    File(String),
    /// The cover itself: it is small and the window can decode it as it is
    /// (`raster::window_decodes_as_is`), or the core decoded such a cover and could not
    /// write the thumbnail.
    Cover,
    /// No picture: the core cannot make a thumbnail of the cover ([`checked_thumbnail`]).
    NoPicture,
}

/// The name of the thumbnail in the index file for [`Thumb::NoPicture`]. A file name
/// never holds a `/`.
const NO_PICTURE: &str = "/";

impl Thumb {
    /// What the UI gets for `cover`: `picture` from [`checked_thumbnail`].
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

    /// The path that the UI gets for `cover` in `folder`.
    fn path(&self, folder: &Path, cover: &Path) -> Option<PathBuf> {
        match self {
            Thumb::File(name) => Some(folder.join(name)),
            Thumb::Cover => Some(cover.to_owned()),
            Thumb::NoPicture => None,
        }
    }
}

/// The first word of the first line of the index file. An index file of another form
/// (one written before [`Thumb::NoPicture`], before a long cover got a thumbnail of its
/// own in [`thumbnail_size`], or before a small cover that the window cannot decode as it
/// is got one) gives no time, so the core checks each cover again.
const INDEX_FORM: &str = "thumbs-4";

/// The file with the known thumbnails of `folder`: `<folder>.index`. Its first line is
/// `INDEX_FORM` and the time the folder last changed, as seconds and nanoseconds. Each
/// other line is a cover stem, a tab, and the file name of the thumbnail: empty if the
/// cover is its own thumbnail, and `NO_PICTURE` if the UI gets no picture. The file is
/// outside the folder, so a write of it does not change the folder.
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

    /// Writes the index file. If the write fails, the next process checks the files.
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
        // A temporary file of this process, renamed over the index: on an error it goes,
        // and a file that a stopped process left goes with the sweep ([`sweep`]).
        let _ = ryn_api::fs_temp::replace(&index_file(folder), text.as_bytes());
    }
}

/// Removes the temporary files that a step of an earlier process left in the thumbnails
/// of a library (a kill or a power loss in the middle of a thumbnail or an index): in the
/// covers folder and in each folder of one size. The core calls it when a library opens.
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

/// What [`known_paths`] found for a row.
enum Found {
    NoCover,
    /// The thumbnail path of the row, from the index of the thumbnails.
    Known(Option<PathBuf>),
    /// A cover that the index does not know: the core checks or makes its thumbnail.
    Unknown,
}

/// From this number of rows, [`known_paths`] looks up the rows in parts at once.
const PARALLEL_LOOKUPS: usize = 2_000;

/// What the index of the thumbnails `thumbs` of `folder` knows of each row. A list of
/// [`PARALLEL_LOOKUPS`] rows or more is read in parts on threads at once. Reason: in the
/// macOS VM, after a pause, the lookups of 10,000 rows took 4 to 5 ms of the first list of
/// the library.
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
    // Each thread writes its part of one list: no list of a part, and no copy of the parts.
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

/// Sets `thumb_path` of each row with a cover to its grid thumbnail
/// ([`checked_thumbnail`]). A missing thumbnail is made in `folder`. If the core cannot
/// make one, the row gets no thumbnail. A thumbnail in `known` needs no check of its
/// file, unless the folder changed since (for example, a thumbnail was deleted).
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
            let picture = checked_thumbnail(folder, &cover, GRID);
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
                    // The system starts no more threads: this thread empties the queue.
                    run();
                    break;
                }
            }
        });
    }
    // The thumbnails made now changed the folder.
    let mut map = known.0.lock();
    if let Some(entry) = map.get_mut(folder) {
        entry.thumbs.extend(done.into_inner());
        entry.modified = modified(folder);
        entry.save(folder);
    }
}

/// The picture of `cover` that the UI can decode for `size`: its thumbnail in `folder`,
/// made if it is missing, or the cover itself if it is less than 1.5 times the box, its
/// header reads, and the window can decode it as it is (`raster::window_decodes_as_is`:
/// for example a PNG without a colour profile). The cover file is named by its content
/// hash, so a thumbnail of the same stem belongs to it.
///
/// `None` if the core cannot make a thumbnail: the cover is a link, a pipe, or a device,
/// the header of the cover does not read, the cover is over `MAX_COVER_PIXELS` or another
/// limit of [`decode_cover`], or it does not decode. The UI decodes a picture in full, without
/// these limits, so it never gets such a cover: a GIF header before other bytes can claim
/// gigapixels (`docs/security.md`).
pub fn checked_thumbnail(folder: &Path, cover: &Path, size: ThumbBox) -> Option<PathBuf> {
    let stem = cover.file_stem()?.to_string_lossy().into_owned();
    for extension in ["jpg", "png"] {
        let thumb = folder.join(format!("{stem}.{extension}"));
        if thumb.is_file() {
            return Some(thumb);
        }
    }
    make_thumbnail(folder, &stem, cover, size)
}

/// [`checked_thumbnail`], else the cover itself. A picture for the UI comes from
/// [`checked_thumbnail`]: the cover that this function gives can be over the limits.
pub fn thumbnail(folder: &Path, cover: &Path, size: ThumbBox) -> PathBuf {
    checked_thumbnail(folder, cover, size).unwrap_or_else(|| cover.to_owned())
}

/// The size of the thumbnail of a `width` x `height` image: scaled to cover the box
/// `size`, with the same aspect ratio. `None` if the image is less than 1.5 times the
/// box and each of its sides is at most `MAX_THUMB_FACTOR` times the side of the box:
/// then a thumbnail saves little memory, and the cover is its own. A cover of 400 x
/// 167,000 pixels is less than 1.5 times the grid box in its width, but the UI would
/// decode 267 MB of it. Each side of a thumbnail is at most `MAX_THUMB_FACTOR` times the
/// side of the box: a thumbnail that would be larger is scaled down until it fits, with
/// the same aspect ratio.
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
/// is such a cover that decodes when the file write fails. `None` if the header of the
/// cover does not read, if the cover is over the limits, if it does not decode, or if the
/// window cannot decode it as it is and the file write fails.
fn make_thumbnail(folder: &Path, stem: &str, cover: &Path, size: ThumbBox) -> Option<PathBuf> {
    // A cover blob that is a link, a pipe, or a device is no picture: its read would never
    // end, wait for ever, or read a file outside the library (`docs/security.md`, "Local
    // storage"). The UI then never gets it either.
    let bytes = read_cover(cover)?;
    // The size from the header alone: the header reader of the `image` crate inflates the
    // colour profile of a PNG and keeps its text chunks (`ryn_formats::raster`).
    let header = raster::header(&bytes)?;
    if header.pixels() > MAX_COVER_PIXELS {
        return None;
    }
    // The window decodes a picture in full with the `image` crate: it inflates the colour
    // profile of a PNG, keeps its text chunks, and keeps each frame of an animation. A
    // small cover that the window cannot decode as it is gets a thumbnail of its own size,
    // re-encoded from the checked decode.
    let as_is = raster::window_decodes_as_is(&bytes);
    let (w, h) = match thumbnail_size(header.width, header.height, size) {
        Some(thumb) => thumb,
        None if as_is => return Some(cover.to_owned()),
        None => (header.width, header.height),
    };
    let image = raster::decode_scaled(&bytes, w, h)?;
    let small = if (image.width(), image.height()) == (w, h) {
        image
    } else {
        image.resize_exact(w, h, FilterType::Lanczos3)
    };
    // A cover with transparency keeps it in a PNG; every other cover is a JPEG.
    let (extension, small) = if small.color().has_alpha() {
        ("png", small)
    } else {
        ("jpg", DynamicImage::ImageRgb8(small.into_rgb8()))
    };
    write_thumbnail(folder, stem, extension, &small).or_else(|| as_is.then(|| cover.to_owned()))
}

/// Writes the thumbnail `small` of the cover `stem` to `folder`, as a PNG if `extension`
/// is `png`, else as a JPEG. `None` if the write fails.
fn write_thumbnail(
    folder: &Path,
    stem: &str,
    extension: &str,
    small: &DynamicImage,
) -> Option<PathBuf> {
    // `covers/<size>`: the cache folder of the library stays if it went away.
    ryn_host::config::make_folders(folder, 2).ok()?;
    let thumb = folder.join(format!("{stem}.{extension}"));
    // Another list call can make the same thumbnail at the same time. Each one writes
    // its own temporary file, and the rename replaces the file in one step. The name of
    // the temporary file holds the ID of this process (`ryn_api::fs_temp`).
    let temp = folder.join(ryn_api::fs_temp::temporary_name(stem));
    let written = (|| {
        let mut out = BufWriter::new(fs::File::create(&temp).ok()?);
        match extension {
            "png" => small.write_to(&mut out, ImageFormat::Png).ok()?,
            _ => image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, JPEG_QUALITY)
                .encode_image(small)
                .ok()?,
        }
        out.into_inner().ok()?.sync_all().ok()?;
        fs::rename(&temp, &thumb).ok()
    })();
    if written.is_none() {
        let _ = fs::remove_file(&temp);
    }
    written.map(|()| thumb)
}

/// Reads a cover file for a decode: only a regular file of at most `MAX_COVER_FILE` bytes.
/// A cover blob that is a link, a pipe, or a device does not read, as in
/// [`make_thumbnail`].
fn read_cover(cover: &Path) -> Option<Vec<u8>> {
    if ryn_store::blob::is_not_regular(cover) {
        return None;
    }
    if fs::metadata(cover).ok()?.len() > MAX_COVER_FILE {
        return None;
    }
    ryn_store::blob::read_regular(cover).ok()
}

/// Decodes `cover` for an image of at least `width` x `height`
/// (`ryn_formats::raster::decode_scaled`): a JPEG at a scale, also a JPEG of CMYK, any
/// other image in full. A PNG decodes without its colour profile and its text chunks.
/// `None` if the cover does not decode, if it has more than [`MAX_COVER_PIXELS`] or
/// another limit of a cover, or if its decoder panics.
pub fn decode_cover(cover: &Path, width: u32, height: u32) -> Option<DynamicImage> {
    let bytes = read_cover(cover)?;
    raster::decode_scaled(&bytes, width, height)
}

/// Decodes the cover file in full, if its decoder allocates at most `max_alloc`
/// (`ryn_formats::raster::decode`).
#[cfg(test)]
fn decode_full_within(cover: &Path, max_alloc: u64) -> Option<DynamicImage> {
    raster::decode(&read_cover(cover)?, max_alloc)
}

/// The decode of a JPEG cover at a scale: `None` for another image.
#[cfg(test)]
fn decode_jpeg_scaled(cover: &Path, width: u32, height: u32) -> Option<DynamicImage> {
    let bytes = read_cover(cover)?;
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
