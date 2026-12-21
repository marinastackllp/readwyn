//! The spine colour of each cover of the 3D library (`docs/library/3d.md`): a sample of the
//! grid thumbnail of the cover, or of the cover.

use std::path::{Path, PathBuf};
use std::thread;

use image::imageops::FilterType;
use ryn_covers::{ThumbBox, decode_cover};

use crate::MAX_THREADS;

/// The size of the image that the spine colour of a cover is sampled from.
const SAMPLE: ThumbBox = ThumbBox {
    width: 36,
    height: 54,
};

/// The spine colour of each cover ([`ryn_library3d::cover_color`] of a sample of 36 × 54
/// pixels), by the file name of its blob: `None` for a cover that does not decode. Each cover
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
                // The system started no thread for this part: this thread samples it.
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
        .map(|(name, cover)| (name.clone(), spine_color(folder, cover)))
        .collect()
}

fn spine_color(folder: &Path, cover: &Path) -> Option<ryn_api::Rgb> {
    let stem = cover.file_stem()?.to_string_lossy().into_owned();
    let source = ["jpg", "png"]
        .iter()
        .map(|extension| folder.join(format!("{stem}.{extension}")))
        .find(|thumb| thumb.is_file())
        .unwrap_or_else(|| cover.to_owned());
    let image = decode_cover(&source, SAMPLE.width, SAMPLE.height)?;
    let small = image
        .resize_exact(SAMPLE.width, SAMPLE.height, FilterType::Triangle)
        .into_rgb8();
    let pixels: Vec<[u8; 3]> = small.pixels().map(|p| p.0).collect();
    ryn_library3d::cover_color(&pixels)
}

#[cfg(all(test, unix))]
#[path = "colors_links_and_pipes_tests.rs"]
mod links_and_pipes_tests;
