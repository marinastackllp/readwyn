use std::io;
use std::path::{Path, PathBuf};
use std::thread;

use image::imageops::FilterType;
use ryn_covers::{ThumbBox, decode_cover};

use crate::MAX_THREADS;

const SAMPLE: ThumbBox = ThumbBox {
    width: 36,
    height: 54,
};

/// The spine colour of each cover ([`ryn_library3d::cover_color`] of a sample of 36 × 54
/// pixels), by the file name of its blob: `None` for a cover that does not decode. A cover
/// whose file does not read is left out, so that the next call samples it again. Each cover
/// is read from its grid thumbnail in `folder` if there is one, else from the cover file; the
/// function makes no thumbnail.
pub(crate) fn spine_colors(
    folder: &Path,
    covers: &[(String, PathBuf)],
) -> Vec<(String, Option<ryn_api::Rgb>)> {
    if covers.is_empty() {
        return Vec::new();
    }
    let threads = thread::available_parallelism()
        .map_or(1, |n| n.get())
        .min(MAX_THREADS)
        .min(covers.len());
    let chunk = covers.len().div_ceil(threads);
    thread::scope(|scope| {
        let started: Vec<_> = covers
            .chunks(chunk)
            .map(|part| {
                let thread = thread::Builder::new()
                    .spawn_scoped(scope, move || spine_colors_of(folder, part));
                (part, thread)
            })
            .collect();
        started
            .into_iter()
            .flat_map(|(part, thread)| match thread {
                Ok(handle) => handle.join().unwrap_or_default(),
                Err(_) => spine_colors_of(folder, part),
            })
            .collect()
    })
}

fn spine_colors_of(
    folder: &Path,
    covers: &[(String, PathBuf)],
) -> Vec<(String, Option<ryn_api::Rgb>)> {
    covers
        .iter()
        .filter_map(|(name, cover)| Some((name.clone(), spine_color(folder, cover).ok()?)))
        .collect()
}

fn spine_color(folder: &Path, cover: &Path) -> io::Result<Option<ryn_api::Rgb>> {
    let Some(stem) = cover.file_stem() else {
        return Ok(None);
    };
    let stem = stem.to_string_lossy().into_owned();
    let source = ["jpg", "png"]
        .iter()
        .map(|extension| folder.join(format!("{stem}.{extension}")))
        .find(|thumb| thumb.is_file())
        .unwrap_or_else(|| cover.to_owned());
    let Some(image) = decode_cover(&source, SAMPLE.width, SAMPLE.height)? else {
        return Ok(None);
    };
    let small = image
        .resize_exact(SAMPLE.width, SAMPLE.height, FilterType::Triangle)
        .into_rgb8();
    let pixels: Vec<[u8; 3]> = small.pixels().map(|p| p.0).collect();
    Ok(ryn_library3d::cover_color(&pixels))
}

#[cfg(all(test, unix))]
#[path = "colors_links_and_pipes_tests.rs"]
mod links_and_pipes_tests;
