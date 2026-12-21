//! The real covers and the spine images of the 3D library (`docs/library/3d.md`, "Real
//! covers and spines"): the images of the backend, decoded for the renderer. The backend
//! makes the images; the view only decodes them, which is display work.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use ryn_api::{ApiResult, Backend, BookId, Library3dSpine, LibraryId, Rgb, SpineKind};
use ryn_render3d::{ColorSpace, SpineImage, SpineImageKind, SpineImages, Texture};

pub const SPINE_BATCH: usize = 32;

/// Decodes an encoded image (JPEG, PNG, or another format of the `image` crate) into an
/// RGBA8 sRGB texture, rows from the top. `None` if it does not decode.
pub fn decode(bytes: &[u8]) -> Option<Texture> {
    let image = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (width, height) = image.dimensions();
    Some(Texture::rgba(
        width,
        height,
        image.into_raw(),
        ColorSpace::Srgb,
    ))
}

pub fn linear(rgb: Rgb) -> [f32; 3] {
    ryn_scene3d::look::linear(rgb.to_u32())
}

pub fn spine_image(spine: Library3dSpine) -> Option<SpineImage> {
    let image = decode(&spine.image)?;
    Some(SpineImage {
        kind: match spine.kind {
            SpineKind::Printed => SpineImageKind::Printed,
            SpineKind::Ground => SpineImageKind::Ground,
        },
        image,
        // A printed image has no ink: the renderer draws no title over it.
        ink: spine.ink.map_or([0.0; 3], linear),
        panel: spine.panel.map(linear),
    })
}

type Fetch = dyn Fn(&[BookId]) -> ApiResult<Vec<Option<Library3dSpine>>> + Send + Sync;

/// The source of the spine images of the renderer (`Renderer::set_spine_images`): the
/// worker thread of the spines asks it by the book index of the scene, and it asks the
/// backend by book ID, in batches of [`SPINE_BATCH`].
pub struct Spines {
    books: Vec<BookId>,
    fetch: Box<Fetch>,
    logged: AtomicBool,
}

impl Spines {
    pub fn new(backend: Arc<dyn Backend>, library: LibraryId, books: Vec<BookId>) -> Spines {
        Spines::with_fetch(books, move |ids| {
            ryn_view::library3d::actions::spines(&*backend, &library, ids)
        })
    }

    pub fn with_fetch(
        books: Vec<BookId>,
        fetch: impl Fn(&[BookId]) -> ApiResult<Vec<Option<Library3dSpine>>> + Send + Sync + 'static,
    ) -> Spines {
        Spines {
            books,
            fetch: Box::new(fetch),
            logged: AtomicBool::new(false),
        }
    }

    fn log_once(&self, text: impl FnOnce() -> String) {
        if !self.logged.swap(true, Ordering::Relaxed) {
            eprintln!("3D library: spine images: {}", text());
        }
    }

    fn batch(&self, books: &[u32]) -> Vec<Option<SpineImage>> {
        let mut out = vec![None; books.len()];
        let known: Vec<(usize, BookId)> = books
            .iter()
            .enumerate()
            .filter_map(|(i, &b)| self.books.get(b as usize).map(|id| (i, *id)))
            .collect();
        if known.is_empty() {
            return out;
        }
        let ids: Vec<BookId> = known.iter().map(|(_, id)| *id).collect();
        match (self.fetch)(&ids) {
            Ok(spines) => {
                for ((i, id), spine) in known.into_iter().zip(spines) {
                    let Some(spine) = spine else { continue };
                    out[i] = spine_image(spine);
                    if out[i].is_none() {
                        // Not UI text: a line of the log for developers.
                        self.log_once(|| format!("the image of book {} does not decode", id.0));
                    }
                }
            }
            Err(e) => self.log_once(|| e.message.clone()),
        }
        out
    }
}

impl SpineImages for Spines {
    fn images(&self, books: &[u32]) -> Vec<Option<SpineImage>> {
        books
            .chunks(SPINE_BATCH)
            .flat_map(|batch| self.batch(batch))
            .collect()
    }
}

#[cfg(test)]
#[path = "covers_tests.rs"]
mod tests;
