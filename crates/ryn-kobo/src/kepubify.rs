//! Converts an EPUB to a KEPUB for a Kobo.
//!
//! A KEPUB is an EPUB whose chapters wrap each sentence in
//! `<span class="koboSpan" id="kobo.<paragraph>.<sentence>">`. The Kobo reader uses the
//! span IDs for highlight positions. The conversion adds the spans and two wrapper
//! `div`s inside `body`; it changes no text, so the canonical text of each chapter
//! (`ryn_formats::ChapterText`) stays the same, and anchors carry over unchanged.

use std::collections::{HashMap, HashSet};
use std::io::{BufReader, Cursor, Read, Seek, Write};
use std::path::Path;

use ryn_device::MAX_BOOK_SIZE;
use ryn_formats::refs::{Renamed, rewrite_css, rewrite_markup};
use ryn_formats::safe_markup::{FileRules, clean_package};
use ryn_formats::{
    PackageDetails, Token, Tokenizer, encode_text_file, is_html_document, local_name,
    set_package_details,
};
use zip::write::SimpleFileOptions;

/// The largest ZIP entry that the conversion reads, after decompression. It is the limit
/// of the EPUB reader of `ryn_formats` (`crates/ryn-formats/src/epub.rs`): a book that
/// the library can read converts. The largest entry of `corpus/` has about 230 KB.
pub const MAX_ENTRY_SIZE: u64 = 256 * 1024 * 1024;

const NO_SPANS: [&str; 10] = [
    "head", "title", "script", "style", "svg", "math", "textarea", "select", "option", "noscript",
];

/// Elements that start a new paragraph number.
const BLOCKS: [&str; 26] = [
    "address",
    "article",
    "aside",
    "blockquote",
    "body",
    "br",
    "caption",
    "dd",
    "div",
    "dt",
    "figcaption",
    "footer",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "header",
    "hr",
    "li",
    "p",
    "pre",
    "section",
    "td",
    "th",
];

/// The segments of a text: sentences, each with the whitespace after it. A sentence ends
/// after `.`, `!`, `?`, or `…` (and closing quotes or brackets) before whitespace.
fn sentences(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut i = 0;
    while i < chars.len() {
        let (_, c) = chars[i];
        if matches!(c, '.' | '!' | '?' | '…') {
            let mut j = i + 1;
            while j < chars.len() && matches!(chars[j].1, '"' | '\'' | '”' | '’' | ')' | ']') {
                j += 1;
            }
            if j < chars.len() && chars[j].1.is_whitespace() {
                while j < chars.len() && chars[j].1.is_whitespace() {
                    j += 1;
                }
                let end = chars.get(j).map_or(text.len(), |(b, _)| *b);
                out.push(&text[start..end]);
                start = end;
                i = j;
                continue;
            }
        }
        i += 1;
    }
    if start < text.len() {
        out.push(&text[start..]);
    }
    out
}

/// True if a start tag of the chapter has the class `koboSpan`: the chapter comes from a
/// KEPUB and already wraps its sentences.
fn has_kobo_spans(html: &str) -> bool {
    Tokenizer::new(html).any(|token| {
        let Token::Start { attrs, .. } = token else {
            return false;
        };
        attrs.iter().any(|(name, value)| {
            *name == "class" && value.split_ascii_whitespace().any(|c| c == "koboSpan")
        })
    })
}

/// The chapter with a `koboSpan` around each sentence. A chapter that already has such spans
/// (the book is a KEPUB) stays unchanged: a second span with the same ID would put each
/// `kobo.*` ID on two elements, and no highlight could be placed by it.
pub fn convert_chapter(html: &str) -> String {
    if has_kobo_spans(html) {
        return html.to_owned();
    }
    let mut out = String::with_capacity(html.len() * 3 / 2);
    let mut tokenizer = Tokenizer::new(html);
    let mut skip = 0usize;
    let mut in_body = false;
    let mut paragraph = 0u32;
    let mut sentence = 0u32;
    let mut new_paragraph = true;
    // The end of the source that `out` holds. The tokenizer returns no token for a
    // comment, a `<!...>` declaration, a `<?...?>` instruction, an empty end tag, or a
    // start tag that does not end; the conversion copies them unchanged, so that the
    // chapter keeps its DOCTYPE and its canonical text.
    let mut copied = 0usize;
    while let Some(token) = tokenizer.next() {
        let range = tokenizer.token_range();
        out.push_str(&html[copied..range.start]);
        copied = range.end;
        let raw = &html[range];
        match token {
            Token::Start {
                name, self_closing, ..
            } => {
                let name = local_name(name);
                out.push_str(raw);
                if NO_SPANS.contains(&name.as_str()) && !self_closing {
                    skip += 1;
                }
                if name == "body" && !self_closing {
                    in_body = true;
                    out.push_str("<div id=\"book-columns\"><div id=\"book-inner\">");
                }
                if BLOCKS.contains(&name.as_str()) {
                    new_paragraph = true;
                }
            }
            Token::End { name } => {
                let name = local_name(name);
                if name == "body" && in_body {
                    in_body = false;
                    out.push_str("</div></div>");
                }
                out.push_str(raw);
                if NO_SPANS.contains(&name.as_str()) {
                    skip = skip.saturating_sub(1);
                }
                if BLOCKS.contains(&name.as_str()) {
                    new_paragraph = true;
                }
            }
            Token::Text(text)
                if in_body
                    && skip == 0
                    && !text.trim().is_empty()
                    && !raw.starts_with("<![CDATA[") =>
            {
                if new_paragraph {
                    paragraph += 1;
                    sentence = 0;
                    new_paragraph = false;
                }
                // Whitespace before the first word stays outside the spans.
                let trimmed = raw.trim_start();
                out.push_str(&raw[..raw.len() - trimmed.len()]);
                for segment in sentences(trimmed) {
                    sentence += 1;
                    out.push_str(&format!(
                        "<span class=\"koboSpan\" id=\"kobo.{paragraph}.{sentence}\">{segment}</span>"
                    ));
                }
            }
            Token::Text(_) | Token::Raw(_) => out.push_str(raw),
        }
    }
    out.push_str(&html[copied..]);
    out
}

/// A text entry after the rules of `ryn_formats::safe_markup`. The entry keeps its bytes if
/// the rules change nothing; else it becomes the cleaned text in UTF-8.
fn cleaned_entry(bytes: Vec<u8>, clean: impl FnOnce(&str) -> String) -> Vec<u8> {
    let text = ryn_formats::decode_text_file(&bytes);
    let cleaned = clean(&text);
    if cleaned == text {
        bytes
    } else {
        encode_text_file(cleaned)
    }
}

/// The new path of each entry of `archive` whose path is not clean
/// (`ryn_formats::clean_archive_path`), so that no name of a file of the KEPUB hides
/// letters, shows them in a false order, or breaks a line. The files of `META-INF/` and
/// the package files keep their paths: the container names them.
fn clean_paths<R: Read + Seek>(archive: &zip::ZipArchive<R>, contents: &Contents) -> Renamed {
    let paths: Vec<String> = (0..archive.len())
        .filter_map(|index| archive.name_for_index(index))
        .filter(|name| !name.ends_with('/'))
        .map(ryn_formats::archive_path)
        .filter(|path| !path.is_empty())
        .collect();
    let mut taken: HashSet<String> = paths.iter().map(|p| p.to_ascii_lowercase()).collect();
    taken.insert("mimetype".to_owned());
    let movable = paths.iter().map(String::as_str).filter(|path| {
        !path.to_ascii_lowercase().starts_with("meta-inf/") && !contents.is_package(path)
    });
    Renamed::clean(movable, &mut taken)
}

/// The bytes of the entry at `old`, which the KEPUB holds at `new`, with each reference
/// to a renamed file changed (`ryn_formats::refs`), if its `rules` are those of markup or
/// of a style sheet. Another entry keeps its bytes, and so does a text that does not
/// change.
fn moved_entry(
    bytes: Vec<u8>,
    old: &str,
    new: &str,
    renamed: &Renamed,
    rules: FileRules,
) -> Vec<u8> {
    if !rules.css && !rules.markup {
        return bytes;
    }
    let mut resolve = |path: &str, fragment: Option<&str>| renamed.target(path, fragment);
    cleaned_entry(bytes, |text| {
        if rules.markup {
            rewrite_markup(text, old, new, &mut resolve)
        } else {
            rewrite_css(text, old, new, &mut resolve)
        }
    })
}

/// What the container and the manifest of a book say of its files, by their paths
/// ([`ryn_formats::archive_path`]) in ASCII lowercase.
#[derive(Default)]
struct Contents {
    packages: HashSet<String>,
    media_types: HashMap<String, HashSet<String>>,
}

impl Contents {
    /// `files` are the paths of the files of the book in the same form.
    fn of(book: &ryn_formats::Epub, files: &HashSet<String>) -> Contents {
        let package = ryn_formats::archive_path(book.package_path());
        Contents {
            packages: HashSet::from([package.to_ascii_lowercase()]),
            media_types: book.media_types(|path| files.contains(path)),
        }
    }

    /// Whether the file at `path` is the package file that the container names, or another
    /// one by its extension.
    fn is_package(&self, path: &str) -> bool {
        let lower = path.to_ascii_lowercase();
        lower.ends_with(".opf") || self.packages.contains(&lower)
    }

    /// The media types of the files at `paths`.
    fn types_of(&self, paths: [&str; 2]) -> HashSet<String> {
        paths
            .iter()
            .filter_map(|path| self.media_types.get(&path.to_ascii_lowercase()))
            .flatten()
            .cloned()
            .collect()
    }

    fn holds(&self, other: &Contents) -> bool {
        other.packages.is_subset(&self.packages)
            && other.media_types.iter().all(|(path, types)| {
                self.media_types
                    .get(path)
                    .is_some_and(|known| types.is_subset(known))
            })
    }

    fn add(&mut self, other: Contents) {
        self.packages.extend(other.packages);
        for (path, types) in other.media_types {
            self.media_types.entry(path).or_default().extend(types);
        }
    }
}

/// The words of an error of a read of the book `path` of the library: the message of its
/// fault of the computer (a folder that is gone, a disk that cannot read the file), else
/// the words of the error (`ryn_api::fault::io_error`). The book is a file of the Mac, not
/// of the e-reader.
fn read_error(path: &Path) -> impl Fn(std::io::Error) -> String + '_ {
    move |error| ryn_api::fault::io_error(path, &error).message
}

/// As [`read_error`], for an error of the reader of the ZIP archive.
fn zip_error(path: &Path) -> impl Fn(zip::result::ZipError) -> String + '_ {
    move |error| match error {
        zip::result::ZipError::Io(error) => read_error(path)(error),
        other => other.to_string(),
    }
}

/// True if `error` of a read of the book `path` is a fault of the computer (a disk that
/// cannot read the file), not a damaged entry ([`ryn_api::fault::Fault::of_io`]).
fn is_fault(path: &Path, error: &std::io::Error) -> bool {
    ryn_api::fault::Fault::of_io(path, error).is_some()
}

/// Converts the EPUB at `path` to KEPUB bytes. The chapters, the SVG files, the NCX, the
/// SMIL files of the media overlays, the package file, and the style sheets go through the
/// rules of `ryn_formats::safe_markup`, so the Kobo runs no script and loads nothing from
/// outside the book; the chapters then get spans. A text of another or no media type gets
/// the rules that its content needs ([`FileRules::of`]). Every other entry is copied
/// unchanged. The result is the same for the same input.
///
/// - Each entry gets the path of `ryn_formats::archive_path`: no path of the KEPUB starts
///   with `/`, names a drive, holds `\`, or climbs out of the book. If two entries get one
///   path, the first one in the archive counts, as it does when two entries have one name
///   (`ryn_formats::open_zip`).
/// - An entry that does not read (a wrong checksum, a broken stream, a false size) is left
///   out, and the book keeps its other files, as in the reader.
/// - An entry of more than [`MAX_ENTRY_SIZE`] bytes after decompression is left out, as
///   in the reader: an unused font or image does not stop the send. The read stops at the
///   limit, and an entry whose header gives a larger size is not read. Such a file of
///   `META-INF/` or package file fails the conversion.
/// - Entries of more than [`MAX_BOOK_SIZE`] bytes together, after decompression, fail the
///   conversion. A read that fails, or that stops at the limit, counts the bytes that it
///   decompressed.
/// - An error of a read of the book that is a fault of the computer fails the conversion
///   with the message of its fault ([`read_error`]); a damaged entry is left out.
pub fn convert(path: &Path) -> Result<Vec<u8>, String> {
    rebuild(path, true, None)
}

/// The book file that "Send to device" writes to a Kobo: the EPUB at `path` with
/// `details` in its package document, and with the spans of a KEPUB if `kepub` is true.
/// The entries otherwise get what [`convert`] does to them (the rules of
/// `ryn_formats::safe_markup` and the clean paths), so the chapters of two sends of one
/// book differ only if the library file differs. The result is the same for the same
/// input. A package document that is not UTF-8, or that has no `metadata` element, keeps
/// its details. The limits of [`convert`] apply.
pub fn device_book(path: &Path, kepub: bool, details: &PackageDetails) -> Result<Vec<u8>, String> {
    rebuild(path, kepub, Some(details))
}

/// The most times that [`rebuild`] writes a book. An honest book takes one.
const MAX_PASSES: usize = 4;

/// Writes the book, and reads the container and the manifest of the written book as the
/// e-reader does. The EPUB can name other files there: its paths are not clean yet, and two
/// of its entries can get one path. If the written book names a package file or a media type
/// that its files did not get the rules of, the book is written again with it.
fn rebuild(path: &Path, kepub: bool, details: Option<&PackageDetails>) -> Result<Vec<u8>, String> {
    // A fault of the computer at the read of the book fails the send with the message of
    // its fault ([`read_error`]).
    let epub = match ryn_formats::Epub::open(path) {
        Err(ryn_formats::FormatError::Io(error)) if is_fault(path, &error) => {
            return Err(read_error(path)(error));
        }
        epub => epub.ok(),
    };
    let file = std::fs::File::open(path).map_err(read_error(path))?;
    let mut archive = ryn_formats::open_zip(BufReader::new(file)).map_err(zip_error(path))?;
    let files = archive
        .file_names()
        .map(|name| ryn_formats::archive_path(name).to_ascii_lowercase())
        .collect();
    let mut contents = epub.map_or_else(Contents::default, |epub| Contents::of(&epub, &files));
    for _ in 0..MAX_PASSES {
        let (book, files) = write_book(path, &mut archive, kepub, details, &mut contents)?;
        let written = ryn_formats::epub_package_head(Cursor::new(&book))
            .and_then(ryn_formats::Epub::from_bytes);
        let Ok(written) = written.map(|written| Contents::of(&written, &files)) else {
            return Ok(book);
        };
        if contents.holds(&written) {
            return Ok(book);
        }
        contents.add(written);
    }
    // Not UI text: an error for developers: a crafted book.
    Err("the package of the EPUB names other files after each write".to_owned())
}

/// The book of `archive`, the file at `path`, with the rules for the files that `contents`
/// names, and the paths of its files in ASCII lowercase. `contents` gets the media types of
/// each file also at its clean path.
fn write_book<R: Read + Seek>(
    path: &Path,
    archive: &mut zip::ZipArchive<R>,
    kepub: bool,
    details: Option<&PackageDetails>,
    contents: &mut Contents,
) -> Result<(Vec<u8>, HashSet<String>), String> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    // The time and the system are fixed, so one book gives the same bytes on every computer.
    let stored = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Stored)
        .last_modified_time(zip::DateTime::default())
        .system(zip::System::Unix);
    let deflated = SimpleFileOptions::default()
        .last_modified_time(zip::DateTime::default())
        .system(zip::System::Unix);
    // `mimetype` comes first and is stored.
    writer
        .start_file("mimetype", stored)
        .map_err(|e| e.to_string())?;
    writer
        .write_all(b"application/epub+zip")
        .map_err(|e| e.to_string())?;
    let renamed = clean_paths(archive, contents);
    let mut written: HashSet<String> = HashSet::from(["mimetype".to_owned()]);
    let mut files: HashSet<String> = HashSet::new();
    let mut total = 0u64;
    for index in 0..archive.len() {
        let mut entry = match archive.by_index(index) {
            Ok(entry) => entry,
            // A fault of the computer at the read of the book fails the conversion.
            Err(zip::result::ZipError::Io(error)) if is_fault(path, &error) => {
                return Err(read_error(path)(error));
            }
            Err(_) => continue,
        };
        let name = ryn_formats::archive_path(entry.name());
        if entry.is_dir() || name.is_empty() || written.contains(&name) {
            continue;
        }
        // A symbolic link is no file of the book: its data is the path that it names.
        // A later entry of its path does not take its place, as in the reader.
        if ryn_formats::is_link_entry(&entry) {
            written.insert(name);
            continue;
        }
        // The path of the entry in the KEPUB: a path that is not clean gets a clean one,
        // and the references to it follow (`clean_paths`).
        let out = renamed.get_exact(&name).unwrap_or(&name).clone();
        let paths = [name.as_str(), out.as_str()];
        let package = paths.iter().any(|path| contents.is_package(path));
        // The container, the other files of `META-INF/`, and the package file: the KEPUB
        // is no book without them.
        let required = name.to_ascii_lowercase().starts_with("meta-inf/") || package;
        // An entry whose header gives a size over the limit is not decompressed. A later
        // entry of its path does not take its place, as in the reader.
        if !required && entry.size() > MAX_ENTRY_SIZE {
            written.insert(name);
            continue;
        }
        // The size in the archive is what the archive says; the read stops after the
        // limit whatever it says.
        let mut bytes = Vec::new();
        let read = entry
            .by_ref()
            .take(MAX_ENTRY_SIZE + 1)
            .read_to_end(&mut bytes);
        // A fault of the computer at the read (a disk that cannot read the book) fails the
        // conversion with the message of its fault; a damaged entry is left out below.
        if let Err(error) = &read
            && is_fault(path, error)
        {
            return Err(ryn_api::fault::io_error(path, error).message);
        }
        total += bytes.len() as u64;
        if total > MAX_BOOK_SIZE {
            return Err(format!(
                // Not UI text: an error for developers: a limit of the book file.
                "the entries of the EPUB are larger than {MAX_BOOK_SIZE} bytes together"
            ));
        }
        if bytes.len() as u64 > MAX_ENTRY_SIZE {
            if required {
                return Err(format!(
                    // Not UI text: the same error.
                    "the ZIP entry {name} is larger than {MAX_ENTRY_SIZE} bytes"
                ));
            }
            written.insert(name);
            continue;
        }
        if read.is_err() {
            continue;
        }
        let types = contents.types_of(paths);
        let mut rules = FileRules {
            css: false,
            markup: package,
        };
        for path in paths {
            let of_path = FileRules::of(types.iter().map(String::as_str), path, &bytes);
            rules.css |= of_path.css;
            rules.markup |= of_path.markup;
        }
        let chapter = rules.markup
            && paths.iter().any(|path| {
                is_html_document("", path) || types.iter().any(|t| is_html_document(t, path))
            });
        if !renamed.is_empty() {
            bytes = moved_entry(bytes, &name, &out, &renamed, rules);
        }
        // The container names this package file. Another `.opf` file can be a chapter.
        let named = paths
            .iter()
            .any(|path| contents.packages.contains(&path.to_ascii_lowercase()));
        // The details of the library go into the package document before the rules of
        // `ryn_formats::safe_markup` apply to it.
        if let Some(details) = details
            && named
            && let Some(opf) = std::str::from_utf8(&bytes)
                .ok()
                .and_then(|opf| set_package_details(opf, details))
        {
            bytes = encode_text_file(opf);
        }
        if named || (package && !chapter) {
            bytes = cleaned_entry(bytes, |text| {
                let text = clean_package(text, &out);
                if rules.css {
                    rules.clean(&text, &out)
                } else {
                    text
                }
            });
        } else if chapter {
            bytes = match String::from_utf8(bytes) {
                Ok(html) if kepub => encode_text_file(convert_chapter(&rules.clean(&html, &out))),
                Ok(html) => rules.clean(&html, &out).into_bytes(),
                Err(e) => cleaned_entry(e.into_bytes(), |text| rules.clean(text, &out)),
            };
        } else if rules.css || rules.markup {
            bytes = cleaned_entry(bytes, |text| rules.clean(text, &out));
        }
        writer
            .start_file(out.as_str(), deflated)
            .map_err(|e| e.to_string())?;
        writer.write_all(&bytes).map_err(|e| e.to_string())?;
        files.insert(out.to_ascii_lowercase());
        if out != name && !types.is_empty() {
            contents
                .media_types
                .entry(out.to_ascii_lowercase())
                .or_default()
                .extend(types);
        }
        written.insert(name);
    }
    let book = writer.finish().map_err(|e| e.to_string())?.into_inner();
    Ok((book, files))
}

#[cfg(test)]
#[path = "kepubify_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "kepubify_library_faults_tests.rs"]
mod library_faults_tests;

#[cfg(test)]
#[path = "kepubify_active_content_tests.rs"]
mod active_content_tests;

#[cfg(test)]
#[path = "kepubify_hostile_archives_tests.rs"]
mod hostile_archives_tests;

#[cfg(test)]
#[path = "kepubify_written_names_tests.rs"]
mod written_names_tests;
