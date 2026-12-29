//! The Kobo reader uses the span IDs for highlight positions. The conversion changes no text: the
//! canonical text of each chapter stays the same, so anchors carry over.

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
use ryn_text::text;
use zip::write::SimpleFileOptions;

/// The largest ZIP entry that the conversion reads: the limit of the EPUB reader
/// (`crates/ryn-formats/src/epub.rs`), so a book that the library can read converts.
pub const MAX_ENTRY_SIZE: u64 = 256 * 1024 * 1024;

/// For one book, about 1.3 million sentences: with 128 MiB, a crafted chapter of 170 MiB takes more
/// than 1 GiB of memory.
const MAX_SPAN_TAGS: usize = 64 * 1024 * 1024;

#[derive(Clone, Copy)]
struct Limits {
    entry: u64,
    book: u64,
    span_tags: usize,
}

const LIMITS: Limits = Limits {
    entry: MAX_ENTRY_SIZE,
    book: MAX_BOOK_SIZE,
    span_tags: MAX_SPAN_TAGS,
};

const NO_SPANS: [&str; 10] = [
    "head", "title", "script", "style", "svg", "math", "textarea", "select", "option", "noscript",
];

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

const SPAN_END: &str = "</span>";

fn sentence_end(text: &str) -> usize {
    let mut chars = text.char_indices().peekable();
    while let Some((_, c)) = chars.next() {
        if !matches!(c, '.' | '!' | '?' | '…') {
            continue;
        }
        while chars
            .next_if(|(_, c)| matches!(c, '"' | '\'' | '”' | '’' | ')' | ']'))
            .is_some()
        {}
        if chars.next_if(|(_, c)| c.is_whitespace()).is_some() {
            while chars.next_if(|(_, c)| c.is_whitespace()).is_some() {}
            return chars.peek().map_or(text.len(), |(at, _)| *at);
        }
    }
    text.len()
}

fn sentences(mut text: &str) -> impl Iterator<Item = &str> {
    std::iter::from_fn(move || {
        let (sentence, rest) = text.split_at(sentence_end(text));
        text = rest;
        (!sentence.is_empty()).then_some(sentence)
    })
}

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

pub fn convert_chapter(html: &str) -> String {
    let mut left = MAX_SPAN_TAGS;
    with_spans(html, &mut left).unwrap_or_else(|| html.to_owned())
}

/// A chapter with spans stays unchanged: a second span would put each `kobo.*` ID on two elements.
/// `None` if the tags need more than `left` bytes.
fn with_spans(html: &str, left: &mut usize) -> Option<String> {
    if has_kobo_spans(html) {
        return Some(html.to_owned());
    }
    let mut out = String::with_capacity(html.len() + (html.len() / 2).min(*left));
    let mut tokenizer = Tokenizer::new(html);
    let mut skip = 0usize;
    let mut in_body = false;
    let mut paragraph = 0u32;
    let mut sentence = 0u32;
    let mut new_paragraph = true;
    // The tokenizer returns no token for a comment, a `<!...>` declaration, a `<?...?>`
    // instruction, an empty end tag, or a start tag that does not end: the conversion copies them
    // from the source.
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
                if name == "body" && !in_body {
                    // The `body` ends a head without its end tag.
                    skip = 0;
                }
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
                let trimmed = raw.trim_start();
                out.push_str(&raw[..raw.len() - trimmed.len()]);
                for segment in sentences(trimmed) {
                    sentence += 1;
                    let start =
                        format!("<span class=\"koboSpan\" id=\"kobo.{paragraph}.{sentence}\">");
                    let Some(rest) = left.checked_sub(start.len() + SPAN_END.len()) else {
                        *left = 0;
                        return None;
                    };
                    *left = rest;
                    out.push_str(&start);
                    out.push_str(segment);
                    out.push_str(SPAN_END);
                }
            }
            Token::Text(_) | Token::Raw(_) => out.push_str(raw),
        }
    }
    out.push_str(&html[copied..]);
    Some(out)
}

fn cleaned_entry(bytes: Vec<u8>, clean: impl FnOnce(&str) -> String) -> Vec<u8> {
    let text = ryn_formats::decode_text_file(&bytes);
    let cleaned = clean(&text);
    if cleaned == text {
        bytes
    } else {
        encode_text_file(cleaned)
    }
}

/// The files of `META-INF/` and the package files keep their paths: the container names them.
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

#[derive(Default)]
struct Contents {
    packages: HashSet<String>,
    media_types: HashMap<String, HashSet<String>>,
}

impl Contents {
    fn of(book: &ryn_formats::Epub, files: &HashSet<String>) -> Contents {
        let package = ryn_formats::archive_path(book.package_path());
        Contents {
            packages: HashSet::from([package.to_ascii_lowercase()]),
            media_types: book.media_types(|path| files.contains(path)),
        }
    }

    fn is_package(&self, path: &str) -> bool {
        let lower = path.to_ascii_lowercase();
        lower.ends_with(".opf") || self.packages.contains(&lower)
    }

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

fn read_error(path: &Path) -> impl Fn(std::io::Error) -> String + '_ {
    move |error| ryn_api::fault::io_error(path, &error).message
}

fn zip_error(path: &Path) -> impl Fn(zip::result::ZipError) -> String + '_ {
    move |error| match error {
        zip::result::ZipError::Io(error) => read_error(path)(error),
        other => other.to_string(),
    }
}

fn is_fault(path: &Path, error: &std::io::Error) -> bool {
    ryn_api::fault::Fault::of_io(path, error).is_some()
}

pub fn convert(path: &Path) -> Result<Vec<u8>, String> {
    rebuild(path, true, None, LIMITS)
}

pub fn device_book(path: &Path, kepub: bool, details: &PackageDetails) -> Result<Vec<u8>, String> {
    rebuild(path, kepub, Some(details), LIMITS)
}

/// The most times that [`rebuild`] writes a book. An honest book takes one.
const MAX_PASSES: usize = 4;

/// The written book can name other files than the EPUB: the paths of the EPUB are not clean yet,
/// and two of its entries can get one path. So the rules go by the written book, as the e-reader
/// reads it.
fn rebuild(
    path: &Path,
    kepub: bool,
    details: Option<&PackageDetails>,
    limits: Limits,
) -> Result<Vec<u8>, String> {
    let epub = match ryn_formats::Epub::open(path) {
        Err(ryn_formats::FormatError::Io(error)) if is_fault(path, &error) => {
            return Err(read_error(path)(error));
        }
        epub => epub.ok(),
    };
    let opens = epub.is_some();
    let file = std::fs::File::open(path).map_err(read_error(path))?;
    let mut archive = ryn_formats::open_zip(BufReader::new(file)).map_err(zip_error(path))?;
    let files = archive
        .file_names()
        .map(|name| ryn_formats::archive_path(name).to_ascii_lowercase())
        .collect();
    let mut contents = epub.map_or_else(Contents::default, |epub| Contents::of(&epub, &files));
    for _ in 0..MAX_PASSES {
        let how = (kepub, details, limits);
        let (book, files) = write_book(path, &mut archive, how, opens, &mut contents)?;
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

fn write_book<R: Read + Seek>(
    path: &Path,
    archive: &mut zip::ZipArchive<R>,
    (kepub, details, limits): (bool, Option<&PackageDetails>, Limits),
    opens: bool,
    contents: &mut Contents,
) -> Result<(Vec<u8>, HashSet<String>), String> {
    // If the book opens, the damaged file is not the one that the reader uses.
    let needed = |name: &str| {
        let lower = name.to_ascii_lowercase();
        !opens && (lower == "meta-inf/container.xml" || lower.ends_with(".opf"))
    };
    let damaged = || text!("core-file-does-not-read").to_owned();
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    // Fixed, so that one book gives the same bytes on every computer.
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
    let mut span_tags_left = limits.span_tags;
    for index in 0..archive.len() {
        let name = ryn_formats::archive_path(archive.name_for_index(index).unwrap_or_default());
        let mut entry = match archive.by_index(index) {
            Ok(entry) => entry,
            Err(zip::result::ZipError::Io(error)) if is_fault(path, &error) => {
                return Err(read_error(path)(error));
            }
            Err(_) if needed(&name) => return Err(damaged()),
            Err(_) => continue,
        };
        if entry.is_dir() || name.is_empty() || written.contains(&name) {
            continue;
        }
        // A later entry of the path of a link does not take its place, as in the reader.
        if ryn_formats::is_link_entry(&entry) {
            written.insert(name);
            continue;
        }
        let out = renamed.get_exact(&name).unwrap_or(&name).clone();
        let paths = [name.as_str(), out.as_str()];
        let package = paths.iter().any(|path| contents.is_package(path));
        let required = name.to_ascii_lowercase().starts_with("meta-inf/") || package;
        if !required && entry.size() > limits.entry {
            written.insert(name);
            continue;
        }
        // The archive can give a false size, so the read stops after the limit.
        let mut bytes = Vec::new();
        let read = entry
            .by_ref()
            .take(limits.entry + 1)
            .read_to_end(&mut bytes);
        if let Err(error) = &read
            && is_fault(path, error)
        {
            return Err(ryn_api::fault::io_error(path, error).message);
        }
        total += bytes.len() as u64;
        if total > limits.book {
            return Err(format!(
                // Not UI text: an error for developers: a limit of the book file.
                "the entries of the EPUB are larger than {} bytes together",
                limits.book
            ));
        }
        if bytes.len() as u64 > limits.entry {
            if required {
                return Err(format!(
                    // Not UI text: the same error.
                    "the ZIP entry {name} is larger than {} bytes",
                    limits.entry
                ));
            }
            written.insert(name);
            continue;
        }
        if read.is_err() {
            if needed(&name) {
                return Err(damaged());
            }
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
        // The details go in before the rules of `ryn_formats::safe_markup` apply.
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
            let mut converted = |html: &str| {
                let clean = rules.clean(html, &out);
                let spans = kepub.then(|| with_spans(&clean, &mut span_tags_left));
                spans.flatten().unwrap_or(clean)
            };
            // UTF-16 without a byte order mark can be valid UTF-8 with NULs.
            let utf8 = std::str::from_utf8(&bytes)
                .ok()
                .filter(|html| !html.contains('\0'));
            bytes = match utf8.map(&mut converted) {
                Some(html) if kepub => encode_text_file(html),
                Some(html) => html.into_bytes(),
                None => cleaned_entry(bytes, converted),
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
#[path = "kepubify_limits_tests.rs"]
mod limits_tests;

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

#[cfg(test)]
#[path = "kepubify_damaged_package_tests.rs"]
mod damaged_package_tests;
