//! The downloads of the assets of the app: the fonts of the scripts, the fonts of the reader, the
//! accent icons, and the materials of the 3D library.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

pub mod accent_icons;
mod accent_icons_table;
pub mod library3d_materials;
pub mod reader_fonts;
pub mod script_fonts;
mod script_fonts_table;

#[derive(Default)]
pub struct AssetsFields {
    pub materials: library3d_materials::Materials,
    pub script_fonts: script_fonts::Downloads,
}
