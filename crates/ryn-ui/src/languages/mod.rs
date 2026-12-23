//! The languages of the app and the fonts of their scripts: the choice of the language at
//! the start, Settings › Language, and the offers of a language and of a font.

pub mod fonts;
pub mod system_fonts;
mod window;

/// The small fonts of the names of the languages and of the offers, one for each script.
#[cfg(test)]
#[path = "names_font_tests.rs"]
mod names_font_tests;
