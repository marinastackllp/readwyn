//! The cover thumbnails of the library (their files, their sizes, and their index), and the check
//! of a cover image that the library keeps.
//!
//! `covers.rs` gives the reasons. `ryn-core` holds one [`KnownThumbs`] (the field
//! `known_thumbs` of `Core`) and re-exports the items of this crate that other crates use
//! at their old path `ryn_core::covers`.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

mod chosen;
mod covers;

pub use chosen::checked_image;

pub use covers::{
    BOOK, GRID, KnownThumbs, MAX_COVER_FILE, ThumbBox, add_thumbnails, checked_thumbnail,
    decode_cover, sweep, thumbnail, thumbnail_size,
};

/// The most pixels of a cover or a spine image that the user chooses, pastes, or fetches, as
/// the library keeps it: 16 Mi pixels, for example 4096 x 4096. A larger JPEG or PNG is
/// scaled down while it decodes ([`checked_image`]). The window decodes a cover in
/// full: 64 MiB of RGBA at this size. A copy of `MAX_COVER_PIXELS` would take 256 MiB. The
/// largest cover of `corpus/` has 2560 x 4093 pixels (`docs/security.md`).
pub(crate) const MAX_CHOSEN_COVER_PIXELS: u64 = 16 * 1024 * 1024;
