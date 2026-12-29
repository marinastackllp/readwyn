//! The cover thumbnails of the library (their files, their sizes, and their index), and the check
//! of a cover image that the library keeps.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

mod chosen;
mod covers;
mod image_file;
#[cfg(test)]
mod test_files;

pub use chosen::{checked_image, image_within, jpeg_of_width, picture_within};

pub use covers::{
    BOOK, GRID, KnownThumbs, MAX_COVER_FILE, ThumbBox, add_thumbnails, checked_thumbnail,
    decode_cover, sweep, thumbnail, thumbnail_size,
};
pub use image_file::read_image_file;

/// A larger cover is scaled down. The window decodes a cover in full: 64 MiB of RGBA at this size.
pub(crate) const MAX_CHOSEN_COVER_PIXELS: u64 = 16 * 1024 * 1024;
