use std::path::Path;

use ryn_fixtures::books::{BookSpec, MobiCompression, cbz, epub, kepub, mobi, pdf, prose};

use crate::journey::{Book, BookFormat, Result};

const SENTENCES: usize = 5;

const BROKEN: &[u8] = b"PK\x03\x04this file is cut off and holds no book";

fn spec_of(book: &Book) -> BookSpec {
    let title = book.title.as_deref().unwrap_or_default();
    let author = book.author.as_deref().unwrap_or_default();
    let mut spec = BookSpec::new(title, author);
    spec.chapters = (0..book.chapters)
        .map(|c| prose(c * book.paragraphs, book.paragraphs, SENTENCES))
        .collect();
    spec.toc = (0..book.chapters)
        .map(|c| (c, format!("Chapter {}", c + 1)))
        .collect();
    if book.headings {
        spec.blocks = spec
            .toc
            .iter()
            .map(|(c, title)| (*c, 0, format!("<h1>{title}</h1>")))
            .collect();
    }
    spec
}

pub fn bytes_of(book: &Book) -> Vec<u8> {
    match book.format {
        BookFormat::Epub => epub(&spec_of(book)),
        BookFormat::Kepub => kepub(&spec_of(book), "OEBPS"),
        BookFormat::Mobi => mobi(&spec_of(book), MobiCompression::PalmDoc),
        BookFormat::Pdf => pdf(&spec_of(book)),
        BookFormat::Cbz => cbz(
            book.title.as_deref().unwrap_or_default(),
            book.author.as_deref().unwrap_or_default(),
            book.chapters,
        ),
        BookFormat::Broken => BROKEN.to_vec(),
    }
}

pub fn write(books: &[Book], folder: &Path) -> Result<()> {
    std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let entries = std::fs::read_dir(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    for entry in entries {
        let path = entry
            .map_err(|e| format!("{}: {e}", folder.display()))?
            .path();
        let removed = if path.is_dir() && !path.is_symlink() {
            std::fs::remove_dir_all(&path)
        } else {
            std::fs::remove_file(&path)
        };
        removed.map_err(|e| format!("{}: {e}", path.display()))?;
    }
    for book in books {
        let bytes = match &book.copy_of {
            Some(other) => {
                let original = books
                    .iter()
                    .find(|b| &b.file == other)
                    .ok_or_else(|| format!("no book {other:?}"))?;
                bytes_of(original)
            }
            None => bytes_of(book),
        };
        let path = folder.join(&book.file);
        std::fs::write(&path, bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}

pub fn write_calibre(folder: &Path) -> Result<Vec<String>> {
    if folder.exists() {
        return Err(format!("{} is there already", folder.display()));
    }
    let books = ryn_fixtures::calibre::write_standard_library(folder);
    Ok(books.into_iter().map(|b| b.spec.title).collect())
}

#[cfg(test)]
#[path = "books_tests.rs"]
mod tests;
