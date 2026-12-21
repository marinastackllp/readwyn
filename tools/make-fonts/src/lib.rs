//! Makes the static fonts of the UI (`crates/ryn-ui/assets/fonts/`) from the variable
//! fonts of Google Fonts, and the fonts of the scripts (`scripts`). `src/main.rs` lists the
//! faces; `docs/ui/design-assets.md`, "The fonts" and "The fonts of the scripts", tells how to
//! run this tool.

pub mod be;
pub mod compact;
pub mod compare;
pub mod finish;
pub mod glyphs;
pub mod instance;
pub mod layout;
pub mod names;
pub mod outline;
pub mod scripts;
pub mod sfnt;

pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Result<T> = std::result::Result<T, Error>;

pub fn err(message: impl Into<String>) -> Error {
    message.into().into()
}
