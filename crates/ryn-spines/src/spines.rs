//! The real covers and spines of the 3D library (`docs/storage.md`, "The spine image of a book"):
//! the spine image of a book file, the spine that the user chooses, the spine images for the
//! renderer, and the cover of a book that the user takes out.
//!
//! The renderer gets one image of [`SPINE_IMAGE_WIDTH`] × [`SPINE_IMAGE_HEIGHT`] pixels for each
//! spine. The core makes each image once and keeps it in `<cache root>/spines/64x512/`.
//!
//! The spine of a book comes from the first of three sources: the spine image that the user chose
//! in Edit details, the spine image of the book file, and the cover. A book without the three has
//! no spine image and keeps the made-up spine of the renderer.
//!
//! - If the book has a stored spine (chosen, else `book-file`), the core makes a printed image: the
//!   image scaled to fill the size, on white where it is transparent, as a JPEG of quality 90. A
//!   stored spine that does not decode counts as no spine.
//! - If the book has no stored spine and has a cover, the core makes a ground:
//!   `ryn_library3d::ground::ground` of the grid thumbnail of the cover. The core makes the grid
//!   thumbnail if it is missing. If the core has no grid thumbnail, it uses the cover. The PNG is
//!   RGBA. It keeps the ink and the panel of the ground in the PNG text chunks `readwyn-ink` and
//!   `readwyn-panel` (`rrggbb`), so a kept ground needs no second run of the rules.
//! - If the book has neither, the book has no spine image.
//! - The name of a file is the SHA-256 of the kind, the file name of the source blob, and
//!   `ryn_library3d::ground::RULES_VERSION`. The name does not depend on the library: the same blob
//!   in two libraries gives one file. A new version of the rules makes new files. The app does not
//!   delete the files of an older version.
//! - [`MAX_SPINES_PER_CALL`] limits the books of one call (`docs/security.md`). The core makes the
//!   missing images of a call on up to 4 threads, without the library lock.

use ryn_text::text;
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::thread;

use image::DynamicImage;
use image::imageops::FilterType;
use parking_lot::Mutex;
use ryn_api::{
    ApiError, ApiResult, BookDetail, BookId, Format, Library3dSpine, LibraryId, Rgb,
    SPINE_IMAGE_HEIGHT, SPINE_IMAGE_WIDTH, SpineKind, SpineOrigin, SpinePreview,
};
use ryn_store::{BlobRef, BlobStore, Event};

use crate::{MAX_THREADS, SpinesHost, blobs, config, covers, store_error, with_store};

/// The most books of one call of `library_3d_spines`. The renderer asks for 32 at a time.
/// A spine image has at most about 130 KB (an RGBA PNG of 64 × 512 pixels), so the answer
/// of a call stays within some tens of MB over the protocol (`docs/security.md`).
pub(crate) const MAX_SPINES_PER_CALL: usize = 64;

const PRINTED_QUALITY: u8 = 90;

/// The keywords of the PNG text chunks of a ground that hold its ink and its panel, as
/// `rrggbb`. A kept ground then needs no second run of the rules.
const INK_KEY: &str = "readwyn-ink";
const PANEL_KEY: &str = "readwyn-panel";

/// The spine image of a book file, as a stored spine: the bytes that a blob keeps (a
/// TIFF, WebP, or BMP image becomes a PNG), with the origin `book_file`. `None` if the file
/// has no spine image, or if its reader fails on the file.
pub fn book_file_spine(path: &Path, format: Format) -> Option<SpinePreview> {
    let found = std::panic::catch_unwind(|| ryn_formats::read_spine(path, format))
        .ok()?
        .ok()??;
    let mut preview = checked_spine(&found.bytes).ok()?;
    preview.origin = SpineOrigin::BookFile;
    Some(preview)
}

/// [`book_file_spine`] of a blob of the library: `None` if the blob is a link, a pipe, or
/// a device, which is not read (`ryn_host::blobs`).
pub fn blob_file_spine(path: &Path, format: Format) -> Option<SpinePreview> {
    blobs::check(path).ok()?;
    book_file_spine(path, format)
}

/// The spine image of the first file of `detail` that has one.
pub fn spine_of_files(detail: &BookDetail) -> ApiResult<SpinePreview> {
    detail
        .files
        .iter()
        .find_map(|file| blob_file_spine(&file.path, file.format))
        .ok_or_else(|| ApiError::not_found(text!("core-spine-none")))
}

/// The bytes as a spine image, if they are an image that decodes: the rules of
/// [`covers::checked_image`]. The image counts as chosen by the user; the caller sets
/// another origin.
pub fn checked_spine(bytes: &[u8]) -> ApiResult<SpinePreview> {
    let image = covers::checked_image(bytes)
        .map_err(|_| ApiError::invalid(text!("core-spine-not-image")))?;
    Ok(SpinePreview {
        bytes: image.bytes,
        extension: image.extension,
        width: image.width,
        height: image.height,
        origin: SpineOrigin::Chosen,
    })
}

/// The `spine_set` record of `preview` for `book`, with its blob stored in `blobs`.
pub fn spine_event(blobs: &BlobStore, book: BookId, preview: &SpinePreview) -> ApiResult<Event> {
    let blob = blobs
        .put_bytes(&preview.bytes, &preview.extension)
        .map_err(store_error)?;
    Ok(Event::SpineSet {
        book,
        spine: Some(blob),
        origin: Some(preview.origin),
        width: preview.width,
        height: preview.height,
    })
}

/// The records of the new spine `preview` of an edit against the `current` details. The
/// same spine again gives no record. A spine of the book file over a chosen spine first
/// removes the chosen spine: the cache never lets a spine of the book file replace a
/// chosen spine (`docs/storage.md`, "The spine image of a book").
pub fn edit_events(
    store: &ryn_store::Store,
    book: BookId,
    current: &BookDetail,
    preview: Option<Option<SpinePreview>>,
    events: &mut Vec<Event>,
    changed: &mut Vec<String>,
) -> ApiResult<()> {
    let Some(preview) = preview else {
        return Ok(());
    };
    let now = current.spine.as_ref();
    let event = match &preview {
        None if now.is_none() => return Ok(()),
        None => Event::SpineSet {
            book,
            spine: None,
            origin: None,
            width: 0,
            height: 0,
        },
        Some(preview) => {
            let event = spine_event(store.blobs(), book, preview)?;
            let Event::SpineSet {
                spine: Some(blob), ..
            } = &event
            else {
                unreachable!("spine_event gives SpineSet with a spine");
            };
            if now.is_some_and(|now| {
                now.thumb_path == store.blobs().path(blob) && now.origin == preview.origin
            }) {
                return Ok(());
            }
            if preview.origin == SpineOrigin::BookFile
                && now.is_some_and(|now| now.origin == SpineOrigin::Chosen)
            {
                events.push(Event::SpineSet {
                    book,
                    spine: None,
                    origin: None,
                    width: 0,
                    height: 0,
                });
            }
            event
        }
    };
    events.push(event);
    changed.push("spine".to_owned());
    Ok(())
}

/// Whether the book file of `detail` has a spine image. The answer of each file is kept
/// by its content hash, so a book screen reads each file once.
pub fn file_has_spine(host: &dyn SpinesHost, detail: &BookDetail) -> bool {
    detail.files.iter().any(|file| {
        if !matches!(file.format, Format::Epub | Format::Oeb) {
            return false;
        }
        if let Some(known) = host
            .spines_fields()
            .file_spines
            .lock()
            .get(&file.content_hash)
        {
            return *known;
        }
        let found = blob_file_spine(&file.path, file.format).is_some();
        host.spines_fields()
            .file_spines
            .lock()
            .insert(file.content_hash.clone(), found);
        found
    })
}

/// The encoded book-screen thumbnail of the cover of `book` (580 × 870, made if missing).
/// `None` if the book has no cover, or if the core cannot make a thumbnail of it
/// (`covers::checked_thumbnail`).
pub fn library_3d_cover(
    host: &dyn SpinesHost,
    library: &LibraryId,
    book: BookId,
) -> ApiResult<Option<Vec<u8>>> {
    let cover = with_store(host, library, |store| {
        let row = store
            .cache()
            .book_row(book, store.blobs())
            .map_err(store_error)?
            // Another window or another copy of the app can remove the book that this one shows.
            .ok_or_else(|| ApiError::not_found(text!("core-book-gone")))?;
        Ok(row.cover_path)
    })?;
    let Some(cover) = cover else {
        return Ok(None);
    };
    // Outside the store lock: the thumbnail is made if it is missing, as `book` does.
    let Some(thumb) = covers::checked_thumbnail(
        &host.paths().cover_thumbs(library, covers::BOOK),
        &cover,
        covers::BOOK,
    ) else {
        return Ok(None);
    };
    match fs::read(&thumb) {
        Ok(bytes) => Ok(Some(bytes)),
        // The cover blob went away meanwhile (a compaction): no cover.
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(config::io_error(&thumb, e)),
    }
}

enum Source {
    /// A stored spine: a printed image.
    Printed(PathBuf, BlobRef),
    /// A cover: a ground. The path is the cover blob.
    Ground(PathBuf, BlobRef),
}

impl Source {
    fn kind(&self) -> SpineKind {
        match self {
            Source::Printed(..) => SpineKind::Printed,
            Source::Ground(..) => SpineKind::Ground,
        }
    }

    /// The file of the kept image in `folder`: the hash of the source blob, the kind, and
    /// the version of the rules of the ground.
    fn kept(&self, folder: &Path) -> PathBuf {
        let (kind, blob, extension) = match self {
            Source::Printed(_, blob) => ("printed", blob, "jpg"),
            Source::Ground(_, blob) => ("ground", blob, "png"),
        };
        let key = format!(
            "{kind}\n{}\n{}",
            blob.file_name(),
            ryn_library3d::ground::RULES_VERSION
        );
        folder.join(format!(
            "{}.{extension}",
            ryn_hash::sha256_hex(key.as_bytes())
        ))
    }
}

/// The spine image of each of `books`, in the same order: a stored spine gives a printed
/// image, else a cover gives a ground, else `None`. Each image is made once and kept in
/// `<cache root>/spines/64x512/`.
pub fn library_3d_spines(
    host: &dyn SpinesHost,
    library: &LibraryId,
    books: &[BookId],
) -> ApiResult<Vec<Option<Library3dSpine>>> {
    if books.len() > MAX_SPINES_PER_CALL {
        return Err(ApiError::invalid(format!(
            // Not UI text: an error for developers: a limit of the call.
            "A call asks for at most {MAX_SPINES_PER_CALL} spines."
        )));
    }
    // For each book: the stored spine, and the cover for a ground.
    let work: Vec<(usize, Option<Source>, Option<Source>)> = with_store(host, library, |store| {
        let found = store.cache().spine_sources(books).map_err(store_error)?;
        let blobs = store.blobs();
        Ok(found
            .into_iter()
            .enumerate()
            .filter_map(|(index, row)| {
                let (spine, cover) = row?;
                let printed = spine.map(|s| Source::Printed(blobs.path(&s), s));
                let ground = cover.map(|c| Source::Ground(blobs.path(&c), c));
                (printed.is_some() || ground.is_some()).then_some((index, printed, ground))
            })
            .collect())
    })?;
    // Outside the store lock: the images are read or made from the files.
    let folder = host.paths().spine_images();
    let grid = host.paths().cover_thumbs(library, covers::GRID);
    let mut out: Vec<Option<Library3dSpine>> = vec![None; books.len()];
    let done = Mutex::new(Vec::new());
    let queue = Mutex::new(work);
    let run = || {
        loop {
            let Some((index, printed, ground)) = queue.lock().pop() else {
                break;
            };
            // A stored spine that does not decode counts as no spine.
            let spine = printed
                .and_then(|source| spine_image(&folder, &grid, &source))
                .or_else(|| spine_image(&folder, &grid, &ground?));
            done.lock().push((index, spine));
        }
    };
    let threads = thread::available_parallelism()
        .map_or(1, |n| n.get())
        .min(MAX_THREADS)
        .min(queue.lock().len());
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
    for (index, spine) in done.into_inner() {
        out[index] = spine;
    }
    Ok(out)
}

/// The spine image of `source`: the kept file in `folder` if there is one, else made and
/// kept. `grid` is the folder of the grid thumbnails. `None` if the source does not
/// decode.
fn spine_image(folder: &Path, grid: &Path, source: &Source) -> Option<Library3dSpine> {
    let kept = source.kept(folder);
    if let Ok(bytes) = fs::read(&kept)
        && let Some(spine) = from_kept(source.kind(), bytes)
    {
        return Some(spine);
    }
    let spine = match source {
        Source::Printed(path, _) => Library3dSpine {
            kind: SpineKind::Printed,
            ink: None,
            panel: None,
            image: printed_image(path)?,
        },
        Source::Ground(cover, _) => {
            // The grid thumbnail of the cover, made if it is missing, else the cover. A
            // cover that the core cannot make a thumbnail of does not decode.
            let input = covers::checked_thumbnail(grid, cover, covers::GRID)?;
            let (image, ink, panel) = ground_image(&input)?;
            Library3dSpine {
                kind: SpineKind::Ground,
                ink: Some(ink),
                panel,
                image,
            }
        }
    };
    keep(&kept, &spine.image);
    Some(spine)
}

/// The spine of a kept file: a printed image as it is, a ground with the ink and the
/// panel of its text chunks. `None` if a ground has no ink.
fn from_kept(kind: SpineKind, image: Vec<u8>) -> Option<Library3dSpine> {
    match kind {
        SpineKind::Printed => Some(Library3dSpine {
            kind,
            ink: None,
            panel: None,
            image,
        }),
        SpineKind::Ground => {
            let (ink, panel) = ground_colors(&image)?;
            Some(Library3dSpine {
                kind,
                ink: Some(ink),
                panel,
                image,
            })
        }
    }
}

/// Writes `bytes` to `file` through a temporary file, so another call never reads half a
/// file. A failed write keeps nothing: the next call makes the image again. The call makes
/// `spines/<size>` of the cache root, never the cache root: a cache root that went away
/// stays away (`docs/storage.md`, "A folder that is gone"). The name of the temporary file
/// holds the ID of this process, so that the start of the core removes a file that a stopped
/// write left (`ryn_api::fs_temp::sweep`).
fn keep(file: &Path, bytes: &[u8]) {
    let (Some(folder), Some(name)) = (file.parent(), file.file_name()) else {
        return;
    };
    if config::make_folders(folder, 2).is_err() {
        return;
    }
    let temp = folder.join(ryn_api::fs_temp::temporary_name(&name.to_string_lossy()));
    let written = fs::File::create(&temp)
        .and_then(|mut out| {
            std::io::Write::write_all(&mut out, bytes)?;
            out.sync_all()
        })
        .and_then(|()| fs::rename(&temp, file));
    if written.is_err() {
        let _ = fs::remove_file(&temp);
    }
}

/// The printed spine image of the stored spine `spine`: the image scaled to fill
/// [`SPINE_IMAGE_WIDTH`] × [`SPINE_IMAGE_HEIGHT`], on white where it is transparent, as a
/// JPEG of quality 90. `None` if the image does not decode.
pub fn printed_image(spine: &Path) -> Option<Vec<u8>> {
    let image = covers::decode_cover(spine, SPINE_IMAGE_WIDTH, SPINE_IMAGE_HEIGHT)?;
    let image = image.resize_exact(SPINE_IMAGE_WIDTH, SPINE_IMAGE_HEIGHT, FilterType::Lanczos3);
    let rgb = on_white(image);
    let mut out = Cursor::new(Vec::new());
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, PRINTED_QUALITY)
        .encode_image(&rgb)
        .ok()?;
    Some(out.into_inner())
}

fn on_white(image: DynamicImage) -> image::RgbImage {
    if !image.color().has_alpha() {
        return image.into_rgb8();
    }
    let rgba = image.into_rgba8();
    image::RgbImage::from_fn(rgba.width(), rgba.height(), |x, y| {
        let [r, g, b, a] = rgba.get_pixel(x, y).0;
        let over = |c: u8| ((u16::from(c) * u16::from(a) + 255 * (255 - u16::from(a))) / 255) as u8;
        image::Rgb([over(r), over(g), over(b)])
    })
}

/// The ground of the spine made from the cover image `cover` (the grid thumbnail, or the
/// cover): the PNG of [`SPINE_IMAGE_WIDTH`] × [`SPINE_IMAGE_HEIGHT`] pixels, the ink, and
/// the panel (`ryn_library3d::ground::ground`). The PNG keeps the ink and the panel in its
/// text chunks. `None` if the cover does not decode.
pub fn ground_image(cover: &Path) -> Option<(Vec<u8>, Rgb, Option<Rgb>)> {
    let image = covers::decode_cover(cover, covers::GRID.width, covers::GRID.height)?;
    let rgb = image.into_rgb8();
    let ground = std::panic::catch_unwind(|| {
        ryn_library3d::ground::ground(rgb.width(), rgb.height(), rgb.as_raw())
    })
    .ok()??;
    let expected = (SPINE_IMAGE_WIDTH * SPINE_IMAGE_HEIGHT * 4) as usize;
    if ground.rgba.len() != expected {
        return None;
    }
    let png = ground_png(&ground.rgba, ground.ink, ground.panel)?;
    Some((png, ground.ink, ground.panel))
}

/// The PNG of a ground, with its ink and its panel in text chunks.
fn ground_png(rgba: &[u8], ink: Rgb, panel: Option<Rgb>) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, SPINE_IMAGE_WIDTH, SPINE_IMAGE_HEIGHT);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.add_text_chunk(INK_KEY.to_owned(), hex(ink)).ok()?;
        if let Some(panel) = panel {
            encoder
                .add_text_chunk(PANEL_KEY.to_owned(), hex(panel))
                .ok()?;
        }
        let mut writer = encoder.write_header().ok()?;
        writer.write_image_data(rgba).ok()?;
        writer.finish().ok()?;
    }
    Some(out)
}

/// The ink and the panel of a kept ground, from its text chunks. `None` if it has no ink.
fn ground_colors(png_bytes: &[u8]) -> Option<(Rgb, Option<Rgb>)> {
    let reader = png::Decoder::new(Cursor::new(png_bytes)).read_info().ok()?;
    let info = reader.info();
    if (info.width, info.height) != (SPINE_IMAGE_WIDTH, SPINE_IMAGE_HEIGHT) {
        return None;
    }
    let text = |key: &str| {
        info.uncompressed_latin1_text
            .iter()
            .find(|chunk| chunk.keyword == key)
            .and_then(|chunk| from_hex(&chunk.text))
    };
    Some((text(INK_KEY)?, text(PANEL_KEY)))
}

fn hex(color: Rgb) -> String {
    format!("{:02x}{:02x}{:02x}", color.0, color.1, color.2)
}

fn from_hex(text: &str) -> Option<Rgb> {
    let value = u32::from_str_radix(text, 16)
        .ok()
        .filter(|_| text.len() == 6)?;
    Some(Rgb((value >> 16) as u8, (value >> 8) as u8, value as u8))
}

#[cfg(test)]
#[path = "spines_tests.rs"]
mod tests;

/// A kept spine image and its temporary file.
#[cfg(test)]
#[path = "spines_keep_tests.rs"]
mod keep_tests;

#[cfg(all(test, unix))]
#[path = "spines_blob_links_and_pipes_tests.rs"]
mod blob_links_and_pipes_tests;
