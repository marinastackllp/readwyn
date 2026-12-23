//! The conversion changes no text: the canonical text of each chapter stays the same, so anchors
//! carry over.

use std::collections::HashSet;
use std::io::{BufReader, Cursor, Read, Seek, Write};
use std::path::Path;

use ryn_device::MAX_BOOK_SIZE;
use ryn_formats::refs::{Renamed, rewrite_css, rewrite_markup};
use ryn_formats::safe_markup::{clean_css, clean_document, clean_package};
use ryn_formats::{PackageDetails, Token, Tokenizer, local_name, set_package_details};
use ryn_text::text;
use zip::write::SimpleFileOptions;

/// The largest ZIP entry that the conversion reads: the limit of the EPUB reader
/// (`crates/ryn-formats/src/epub.rs`), so a book that the library can read converts.
pub const MAX_ENTRY_SIZE: u64 = 256 * 1024 * 1024;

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

/// A chapter with spans stays unchanged: a second span would put each `kobo.*` ID on two elements,
/// and no highlight could be placed by it.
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

fn cleaned_entry(bytes: Vec<u8>, clean: impl FnOnce(&str) -> String) -> Vec<u8> {
    let text = ryn_formats::decode_text_file(&bytes);
    let cleaned = clean(&text);
    if cleaned == text {
        bytes
    } else {
        ryn_formats::declare_utf8(&cleaned).into_bytes()
    }
}

/// The files of `META-INF/` and the package files keep their paths: the container names them.
fn clean_paths<R: Read + Seek>(archive: &zip::ZipArchive<R>) -> Renamed {
    let paths: Vec<String> = (0..archive.len())
        .filter_map(|index| archive.name_for_index(index))
        .filter(|name| !name.ends_with('/'))
        .map(ryn_formats::archive_path)
        .filter(|path| !path.is_empty())
        .collect();
    let mut taken: HashSet<String> = paths.iter().map(|p| p.to_ascii_lowercase()).collect();
    taken.insert("mimetype".to_owned());
    let movable = paths.iter().map(String::as_str).filter(|path| {
        let lower = path.to_ascii_lowercase();
        !lower.starts_with("meta-inf/") && !lower.ends_with(".opf")
    });
    Renamed::clean(movable, &mut taken)
}

fn moved_entry(bytes: Vec<u8>, old: &str, new: &str, renamed: &Renamed) -> Vec<u8> {
    let lower = old.to_ascii_lowercase();
    let css = lower.ends_with(".css");
    let markup = is_chapter(old)
        || [".svg", ".ncx", ".smil", ".opf"]
            .iter()
            .any(|e| lower.ends_with(e));
    if !css && !markup {
        return bytes;
    }
    let mut resolve = |path: &str, fragment: Option<&str>| renamed.target(path, fragment);
    cleaned_entry(bytes, |text| {
        if css {
            rewrite_css(text, old, new, &mut resolve)
        } else {
            rewrite_markup(text, old, new, &mut resolve)
        }
    })
}

fn is_chapter(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    [".xhtml", ".html", ".htm"]
        .iter()
        .any(|e| lower.ends_with(e))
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
    rebuild(path, true, None)
}

pub fn device_book(path: &Path, kepub: bool, details: &PackageDetails) -> Result<Vec<u8>, String> {
    rebuild(path, kepub, Some(details))
}

fn rebuild(path: &Path, kepub: bool, details: Option<&PackageDetails>) -> Result<Vec<u8>, String> {
    let package = match ryn_formats::Epub::open(path) {
        Ok(book) => Some(book.package_path().to_owned()),
        Err(ryn_formats::FormatError::Io(error)) if is_fault(path, &error) => {
            return Err(read_error(path)(error));
        }
        Err(_) => None,
    };
    // If the book opens, the damaged file is not the one that the reader uses.
    let needed = |name: &str| {
        let lower = name.to_ascii_lowercase();
        package.is_none() && (lower == "meta-inf/container.xml" || lower.ends_with(".opf"))
    };
    let damaged = || text!("core-file-does-not-read").to_owned();
    let file = std::fs::File::open(path).map_err(read_error(path))?;
    let mut archive = ryn_formats::open_zip(BufReader::new(file)).map_err(zip_error(path))?;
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
    let renamed = clean_paths(&archive);
    let mut written: HashSet<String> = HashSet::from(["mimetype".to_owned()]);
    let mut total = 0u64;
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
        let lower = name.to_ascii_lowercase();
        // The KEPUB is no book without the container and the package file.
        let required = lower.starts_with("meta-inf/") || lower.ends_with(".opf");
        if !required && entry.size() > MAX_ENTRY_SIZE {
            written.insert(name);
            continue;
        }
        // The archive can give a false size, so the read stops after the limit.
        let mut bytes = Vec::new();
        let read = entry
            .by_ref()
            .take(MAX_ENTRY_SIZE + 1)
            .read_to_end(&mut bytes);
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
            if needed(&name) {
                return Err(damaged());
            }
            continue;
        }
        let out = renamed.get_exact(&name).unwrap_or(&name).clone();
        if !renamed.is_empty() {
            bytes = moved_entry(bytes, &name, &out, &renamed);
        }
        // Before `clean_package`, so that the rules apply to the details too.
        if let (Some(details), Some(package)) = (details, &package)
            && name.eq_ignore_ascii_case(package)
            && let Some(opf) = std::str::from_utf8(&bytes)
                .ok()
                .and_then(|opf| set_package_details(opf, details))
        {
            bytes = opf.into_bytes();
        }
        if is_chapter(&name) {
            let chapter = |html: &str| {
                let clean = clean_document(html, &out);
                if kepub {
                    convert_chapter(&clean)
                } else {
                    clean
                }
            };
            // UTF-16 without a byte order mark can be valid UTF-8 with NULs.
            let utf8 = std::str::from_utf8(&bytes)
                .ok()
                .filter(|html| !html.contains('\0'));
            bytes = match utf8.map(chapter) {
                Some(html) => html.into_bytes(),
                None => cleaned_entry(bytes, chapter),
            };
        } else if [".svg", ".ncx", ".smil"].iter().any(|e| lower.ends_with(e)) {
            bytes = cleaned_entry(bytes, |text| clean_document(text, &out));
        } else if lower.ends_with(".opf") {
            bytes = cleaned_entry(bytes, |text| clean_package(text, &out));
        } else if lower.ends_with(".css") {
            bytes = cleaned_entry(bytes, |text| clean_css(text, &out).into_owned());
        }
        writer
            .start_file(out.as_str(), deflated)
            .map_err(|e| e.to_string())?;
        writer.write_all(&bytes).map_err(|e| e.to_string())?;
        written.insert(name);
    }
    Ok(writer.finish().map_err(|e| e.to_string())?.into_inner())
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

#[cfg(test)]
#[path = "kepubify_damaged_package_tests.rs"]
mod damaged_package_tests;
