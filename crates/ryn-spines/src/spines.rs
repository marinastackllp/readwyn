use ryn_text::text;
use std::fs;
use std::io::{self, Cursor};
use std::path::{Path, PathBuf};
use std::thread;

use image::DynamicImage;
use image::imageops::FilterType;
use parking_lot::Mutex;
use ryn_api::{
    ApiError, ApiResult, BookDetail, BookId, Format, Library3dSpine, LibraryId, Rgb,
    SPINE_IMAGE_HEIGHT, SPINE_IMAGE_WIDTH, SpineKind, SpineOrigin, SpinePreview,
};
use ryn_formats::FormatError;
use ryn_store::{BlobRef, BlobStore, Event};

use crate::{MAX_THREADS, SpinesHost, blobs, config, covers, store_error, with_store};

/// The renderer asks for 32 at a time. An image has at most about 130 KB, and the answer goes over
/// the protocol.
pub(crate) const MAX_SPINES_PER_CALL: usize = 64;

const PRINTED_QUALITY: u8 = 90;

const INK_KEY: &str = "readwyn-ink";
const PANEL_KEY: &str = "readwyn-panel";

pub fn book_file_spine(path: &Path, format: Format) -> Option<SpinePreview> {
    read_file_spine(path, format).ok().flatten()
}

/// [`book_file_spine`], with an error if the system could not read the file.
fn read_file_spine(path: &Path, format: Format) -> io::Result<Option<SpinePreview>> {
    let found = match std::panic::catch_unwind(|| ryn_formats::read_spine(path, format)) {
        Ok(Ok(found)) => found,
        // An I/O error without a code of the system is a damaged archive.
        Ok(Err(FormatError::Io(e))) if e.raw_os_error().is_some() => return Err(e),
        Ok(Err(_)) | Err(_) => None,
    };
    Ok(found
        .and_then(|found| checked_spine(&found.bytes).ok())
        .map(|preview| SpinePreview {
            origin: SpineOrigin::BookFile,
            ..preview
        }))
}

pub fn blob_file_spine(path: &Path, format: Format) -> Option<SpinePreview> {
    read_blob_spine(path, format).ok().flatten()
}

/// [`blob_file_spine`], with an error if the system could not read the blob.
fn read_blob_spine(path: &Path, format: Format) -> io::Result<Option<SpinePreview>> {
    match blobs::check(path) {
        Ok(()) => read_file_spine(path, format),
        Err(_) => Ok(None),
    }
}

/// The spine image of the first file of `detail` that has one. If no file gives one and a
/// file did not read, the error is the fault of that read.
pub fn spine_of_files(detail: &BookDetail) -> ApiResult<SpinePreview> {
    let mut fault = None;
    for file in &detail.files {
        match read_blob_spine(&file.path, file.format) {
            Ok(Some(spine)) => return Ok(spine),
            Ok(None) => {}
            Err(e) => {
                fault.get_or_insert_with(|| config::io_error(&file.path, e));
            }
        }
    }
    Err(fault.unwrap_or_else(|| ApiError::not_found(text!("core-spine-none"))))
}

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

/// The cache never lets a spine of the book file replace a chosen spine: an event removes the
/// chosen one first.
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

/// Whether the book file of `detail` has a spine image. The answer of each file that reads
/// is kept by its content hash, so a book screen reads each file once.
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
        let Ok(found) = read_blob_spine(&file.path, file.format) else {
            return false;
        };
        let found = found.is_some();
        host.spines_fields()
            .file_spines
            .lock()
            .insert(file.content_hash.clone(), found);
        found
    })
}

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
            .ok_or_else(|| ApiError::not_found(text!("core-book-gone")))?;
        Ok(row.cover_path)
    })?;
    let Some(cover) = cover else {
        return Ok(None);
    };
    let Some(thumb) = covers::checked_thumbnail(
        &host.paths().cover_thumbs(library, covers::BOOK),
        &cover,
        covers::BOOK,
    ) else {
        return Ok(None);
    };
    match fs::read(&thumb) {
        Ok(bytes) => Ok(Some(bytes)),
        // A compaction removed the cover blob meanwhile.
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(config::io_error(&thumb, e)),
    }
}

enum Source {
    Printed(PathBuf, BlobRef),
    Ground(PathBuf, BlobRef),
}

impl Source {
    fn kind(&self) -> SpineKind {
        match self {
            Source::Printed(..) => SpineKind::Printed,
            Source::Ground(..) => SpineKind::Ground,
        }
    }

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

/// It makes `spines/<size>`, never the cache root: a cache root that went away stays away.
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

pub fn printed_image(spine: &Path) -> Option<Vec<u8>> {
    let image = covers::decode_cover(spine, SPINE_IMAGE_WIDTH, SPINE_IMAGE_HEIGHT).ok()??;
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

pub fn ground_image(cover: &Path) -> Option<(Vec<u8>, Rgb, Option<Rgb>)> {
    let image = covers::decode_cover(cover, covers::GRID.width, covers::GRID.height).ok()??;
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

#[cfg(test)]
#[path = "spines_keep_tests.rs"]
mod keep_tests;

#[cfg(all(test, unix))]
#[path = "spines_blob_links_and_pipes_tests.rs"]
mod blob_links_and_pipes_tests;
