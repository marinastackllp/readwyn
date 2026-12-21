//! The downloads of the assets of the app: the fonts of the scripts, the fonts of the reader,
//! the accent icons, and the materials of the 3D library.
//!
//! `ryn-core` keeps the state of the downloads in one field of `Core` ([`AssetsFields`]), and
//! gives each call the paths and the HTTP client of the app through [`ryn_host::Host`]. The calls of `crates/ryn-core/src/calls/app.rs` and
//! `crates/ryn-core/src/calls/library3d.rs` call this crate.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

pub mod accent_icons;
mod accent_icons_table;
pub mod library3d_materials;
pub mod reader_fonts;
pub mod script_fonts;
mod script_fonts_table;

/// The state of the downloads of the assets. `Core` holds it as one field.
#[derive(Default)]
pub struct AssetsFields {
    /// The download of the materials of the 3D library.
    pub materials: library3d_materials::Materials,
    /// The downloads of the Readwyn fonts of the scripts.
    pub script_fonts: script_fonts::Downloads,
}
