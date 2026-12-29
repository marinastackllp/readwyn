//! Synthetic test fixtures.

pub mod book_server;
pub mod books;
pub mod calibre;
pub mod claims;
pub mod comics;
pub mod huff;
pub mod kindle;
pub mod kobo;
pub mod kobo_layouts;
pub mod locked_pdf;
pub mod mtp;
pub mod narration;
pub mod plain_book;
pub mod protection;
pub mod sqlite;
pub mod structure;

pub use books::{BookSpec, MobiCompression};

/// The zip crate names the system that writes the file (DOS on Windows). The bytes must be the same
/// on every system, because they key the caches of the tests.
pub fn zip_options() -> zip::write::SimpleFileOptions {
    zip::write::SimpleFileOptions::default().system(zip::System::Unix)
}

pub fn without_utf8_flags(mut zip: Vec<u8>) -> Vec<u8> {
    let u32_at =
        |zip: &[u8], at: usize| u32::from_le_bytes(zip[at..at + 4].try_into().unwrap()) as usize;
    let length_at = |zip: &[u8], at: usize| usize::from(u16::from_le_bytes([zip[at], zip[at + 1]]));
    let end = zip.windows(4).rposition(|w| w == b"PK\x05\x06").unwrap();
    let mut at = u32_at(&zip, end + 16);
    while zip[at..].starts_with(b"PK\x01\x02") {
        zip[at + 9] &= !0x08;
        let local = u32_at(&zip, at + 42);
        zip[local + 7] &= !0x08;
        at += 46 + length_at(&zip, at + 28) + length_at(&zip, at + 30) + length_at(&zip, at + 32);
    }
    zip
}
