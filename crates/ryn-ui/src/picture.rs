//! A picture that is cut and scaled before GPUI draws it: the covers of the books, the
//! previews of the spines, and the pictures of the pages in the bookmarks of a comic.
//!
//! GPUI draws a picture without mipmaps, and rounds the corners of the whole picture, not of
//! the part that shows. So a picture that is much larger than its box breaks into noise, and a
//! picture that its box clips has square corners (`docs/ui/gpui.md`, "Pictures").
//! [`Picture`] names the file and the fit, and GPUI gets a picture with the shape of its box.
//! The work runs off the UI thread.

use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{
    App, Asset, Entity, ImageAssetLoader, ImageCacheError, ImageSource, RenderImage, Resource,
    Window,
};
use image::imageops::{self, FilterType};

use crate::images::RecentImages;

/// Where the bytes of a picture come from.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PictureFile {
    Path(PathBuf),
    /// A picture that the app holds, for example the chosen cover of an open edit sheet.
    Image(Arc<gpui::Image>),
}

/// The part and the size of the picture that GPUI gets. The sizes are in pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Fit {
    /// The largest part of the shape `width` to `height` at the centre, in the pixels of the
    /// file. The picture does not depend on the size of its box, so a box that changes its
    /// size (a tile of the grid) keeps its picture.
    Crop { width: u32, height: u32 },
    /// The same part, scaled to `width` by `height`.
    Fill { width: u32, height: u32 },
    /// The whole picture, scaled down to fit into `width` by `height`.
    Contain { width: u32, height: u32 },
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Picture {
    pub file: PictureFile,
    pub fit: Fit,
}

impl Fit {
    /// The shape of a cover (`.cover`, `aspect-ratio: 2/3`).
    pub const COVER: Fit = Fit::Crop {
        width: 2,
        height: 3,
    };
}

impl Picture {
    pub fn path(&self) -> Option<&Path> {
        match &self.file {
            PictureFile::Path(path) => Some(path),
            PictureFile::Image(_) => None,
        }
    }
}

/// The number of pixels of the window that GPUI gives to `length` points
/// (`Window::paint_image` rounds the size of a picture up).
pub fn pixels(length: f32, scale: f32) -> u32 {
    ((length * scale).ceil() as u32).max(1)
}

/// The source of the picture of `file` with the fit that `fit` gives for the scale of the
/// window. With `cache`, the picture goes when the cache drops it. Without one, GPUI keeps it
/// as long as the app runs.
pub fn source(
    file: PictureFile,
    cache: Option<Entity<RecentImages>>,
    fit: impl Fn(f32) -> Fit + 'static,
) -> ImageSource {
    ImageSource::Custom(Arc::new(move |window: &mut Window, cx: &mut App| {
        let picture = Picture {
            file: file.clone(),
            fit: fit(window.scale_factor()),
        };
        match &cache {
            Some(cache) => cache.update(cx, |cache, cx| cache.load_picture(picture, window, cx)),
            None => window.use_asset::<PictureLoader>(&picture, cx),
        }
    }))
}

/// The loader of a [`Picture`]. GPUI decodes the file, as it decodes each other picture.
pub enum PictureLoader {}

impl Asset for PictureLoader {
    type Source = Picture;
    type Output = Result<Arc<RenderImage>, ImageCacheError>;

    fn load(
        source: Self::Source,
        cx: &mut App,
    ) -> impl Future<Output = Self::Output> + Send + 'static {
        let Picture { file, fit } = source;
        let svg = cx.svg_renderer();
        let decode = match file {
            PictureFile::Path(path) => Ok(ImageAssetLoader::load(Resource::Path(path.into()), cx)),
            PictureFile::Image(image) => Err(image),
        };
        async move {
            let decoded = match decode {
                Ok(load) => load.await?,
                Err(image) => image.to_image_data(svg)?,
            };
            Ok(fitted(decoded, fit))
        }
    }
}

/// The largest part of a picture of `width` by `height` with the shape `shape`, at its
/// centre: its left, top, width, and height.
fn centre_part(width: u32, height: u32, shape: (u32, u32)) -> (u32, u32, u32, u32) {
    let (w, h) = (u64::from(width), u64::from(height));
    let (sw, sh) = (u64::from(shape.0.max(1)), u64::from(shape.1.max(1)));
    // Rounded to the nearest pixel.
    let of = |a: u64, b: u64, c: u64| ((a * b + c / 2) / c).max(1) as u32;
    let (part_w, part_h) = if w * sh > h * sw {
        (of(h, sw, sh).min(width), height)
    } else {
        (width, of(w, sh, sw).min(height))
    };
    ((width - part_w) / 2, (height - part_h) / 2, part_w, part_h)
}

/// `decoded` with the fit `fit`. The first frame counts: a moving picture stands still.
fn fitted(decoded: Arc<RenderImage>, fit: Fit) -> Arc<RenderImage> {
    let size = decoded.size(0);
    let (width, height) = (size.width.0.max(0) as u32, size.height.0.max(0) as u32);
    let Some(bytes) = decoded.as_bytes(0) else {
        return decoded;
    };
    if width == 0 || height == 0 || bytes.len() < width as usize * height as usize * 4 {
        return decoded;
    }
    let (part, (to_w, to_h)) = match fit {
        Fit::Crop {
            width: w,
            height: h,
        } => {
            let part = centre_part(width, height, (w, h));
            (part, (part.2, part.3))
        }
        Fit::Fill {
            width: w,
            height: h,
        } => (centre_part(width, height, (w, h)), (w.max(1), h.max(1))),
        Fit::Contain {
            width: w,
            height: h,
        } => {
            let scale = (f64::from(w) / f64::from(width))
                .min(f64::from(h) / f64::from(height))
                .min(1.);
            let of = |side: u32| ((f64::from(side) * scale).round() as u32).max(1);
            ((0, 0, width, height), (of(width), of(height)))
        }
    };
    let (x, y, part_w, part_h) = part;
    if part == (0, 0, width, height) && (to_w, to_h) == (width, height) {
        return decoded;
    }
    let (row_from, row_bytes) = (x as usize * 4, part_w as usize * 4);
    let cut: Vec<u8> = bytes
        .chunks_exact(width as usize * 4)
        .skip(y as usize)
        .take(part_h as usize)
        .flat_map(|row| &row[row_from..row_from + row_bytes])
        .copied()
        .collect();
    let Some(cut) = image::RgbaImage::from_raw(part_w, part_h, cut) else {
        return decoded;
    };
    let picture = if (to_w, to_h) == (part_w, part_h) {
        cut
    } else {
        // The triangle filter of `image` widens with the scale: each pixel takes the pixels
        // of its whole area, as the saved image of year in review does.
        imageops::resize(&cut, to_w, to_h, FilterType::Triangle)
    };
    Arc::new(RenderImage::new(smallvec::smallvec![image::Frame::new(
        picture
    )]))
}

#[cfg(test)]
#[path = "picture_tests.rs"]
mod tests;
