use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};

use crate::{ImageInfo, MAX_CHAPTER_IMAGE_BYTES, ReaderDoc, folder_files};

/// A book of the given files (`ryn_fixtures::plain_book`), open in the reader.
pub struct Book {
    pub doc: ReaderDoc,
    pub dir: tempfile::TempDir,
}

impl Book {
    pub fn open<N: AsRef<str>, C: AsRef<[u8]>>(files: &[(N, C)]) -> Book {
        Book::of(&ryn_fixtures::plain_book::epub(files))
    }

    /// A book of one empty chapter, `c0.xhtml`, and one picture.
    pub fn of_picture(name: &str, picture: &[u8]) -> Book {
        Book::open(&[("c0.xhtml", b"<p>Text</p>".as_slice()), (name, picture)])
    }

    pub fn of(epub: &[u8]) -> Book {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("book.epub"), epub).unwrap();
        Book {
            doc: Book::open_in(dir.path()),
            dir,
        }
    }

    fn open_in(dir: &Path) -> ReaderDoc {
        ReaderDoc::open(&dir.join("book.epub"), &dir.join("img")).unwrap()
    }

    pub fn open_again(&mut self) {
        self.doc = Book::open_in(self.dir.path());
    }

    pub fn images(&self) -> PathBuf {
        self.dir.path().join("img")
    }

    pub fn image_files(&self) -> usize {
        folder_files(&self.images())
    }

    pub fn image(&self, src: &str) -> Option<ImageInfo> {
        let budget = Cell::new(MAX_CHAPTER_IMAGE_BYTES);
        self.doc.image("c0.xhtml", src, &budget)
    }
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

pub const EMPTY_ZLIB: [u8; 8] = [0x78, 0x9C, 0x03, 0x00, 0x00, 0x00, 0x00, 0x01];

/// A PNG file without its pixels. `format` holds the bit depth and the colour type of the header,
/// and `chunks` go between the header and the data.
pub fn png(size: (u32, u32), format: [u8; 2], chunks: &[(&[u8; 4], &[u8])]) -> Vec<u8> {
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut add = |kind: &[u8; 4], data: &[u8]| {
        out.extend((data.len() as u32).to_be_bytes());
        let body = [kind, data].concat();
        out.extend(&body);
        out.extend(crc32(&body).to_be_bytes());
    };
    let header = [
        &size.0.to_be_bytes()[..],
        &size.1.to_be_bytes(),
        &format,
        &[0, 0, 0],
    ];
    add(b"IHDR", &header.concat());
    for (kind, data) in chunks {
        add(kind, data);
    }
    add(b"IDAT", &EMPTY_ZLIB);
    add(b"IEND", &[]);
    out
}
