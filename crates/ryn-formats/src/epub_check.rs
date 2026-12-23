//! The file checks of an EPUB for Library health (`docs/library/health.md`, "File
//! checks"): a broken package and DRM. The rules come from the EPUB specification (OCF
//! and the package document).

use ryn_text::text;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

use crate::FormatError;
use crate::epub::resolve_href;
use crate::first_entries::{is_link_entry, open_zip};
use crate::markup::{Element, parse_document};
use crate::meta::decode_text_file;

/// The version of the rules of [`check`]. A file checked with older rules is checked
/// again.
pub const CHECK_RULES: u32 = 1;

/// The largest entry that the check reads: the package, the container, the contents.
pub(crate) const MAX_READ: u64 = 16 * 1024 * 1024;

/// The most problems of one EPUB that the check keeps, each with its own line. A broken
/// real EPUB has a few. Without a bound, a manifest of many missing files gives a line
/// for each, which Library health keeps and shows (`docs/security.md`). The problems
/// after this many give one line with their count.
const MAX_PROBLEMS: usize = 100;

/// The encryption algorithms of font obfuscation: the IDPF algorithm of the OCF
/// specification and the Adobe algorithm. A file encrypted with one of them is a font,
/// not DRM.
const FONT_OBFUSCATION: [&str; 2] = [
    "http://www.idpf.org/2008/embedding",
    "http://ns.adobe.com/pdf/enc#RC",
];

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EpubHealth {
    /// Why the EPUB is broken: each problem in one short sentence, for example "The
    /// manifest lists OEBPS/text/ch9.xhtml, which is not in the EPUB." Empty if it is
    /// not broken.
    pub broken: Vec<String>,
    /// The EPUB has an encrypted file that is not an obfuscated font.
    pub drm: bool,
}

/// True if `encryption`, the document `META-INF/encryption.xml`, names an algorithm that is
/// not font obfuscation (`FONT_OBFUSCATION`).
pub(crate) fn names_drm(encryption: &Element) -> bool {
    encryption
        .descendants()
        .into_iter()
        .filter(|e| e.name == "encryptionmethod")
        .filter_map(|e| e.attr("algorithm"))
        .any(|algorithm| !FONT_OBFUSCATION.contains(&algorithm.trim()))
}

/// Checks the EPUB at `path`: the manifest against the files of the archive, the links of
/// the table of contents, and `META-INF/encryption.xml`.
///
/// - Broken EPUB: the manifest lists a file that is not in the EPUB, the EPUB holds a file
///   that the manifest does not list, or a link of the table of contents (the NCX or the
///   navigation document) points to a file that is not in it. `mimetype`, `META-INF/`, the
///   package file, hidden files, `__MACOSX/`, and iTunes files are not listed files.
/// - An EPUB without `META-INF/container.xml`, with a container that names no package
///   file, or with a package file that is not in it is broken, and the check stops there.
/// - The check compares file names without regard to case. A manifest item with `://` in
///   its `href` is a remote resource and counts as present. A link of the table of
///   contents that is empty, starts with `#`, or holds `://` does not count.
/// - DRM: `META-INF/encryption.xml` names an algorithm that is not font obfuscation
///   (`FONT_OBFUSCATION`).
/// - The check reads at most `MAX_READ` bytes of each entry that it opens:
///   `META-INF/encryption.xml`, the container, the package file, and the table of contents
///   (`docs/security.md`).
pub fn check(path: &Path) -> Result<EpubHealth, FormatError> {
    let file = File::open(path)?;
    // The first entry of each name counts, as in the reader (`open_zip`).
    let mut archive = open_zip(BufReader::new(file))
        // Not UI text: an error of the reader of the file format, for developers.
        .map_err(|e| FormatError::Malformed(format!("ZIP: {e}")))?;
    let names: Vec<String> = archive.file_names().map(str::to_owned).collect();
    let files: HashSet<String> = names
        .iter()
        .filter(|n| !n.ends_with('/'))
        .cloned()
        .collect();
    // Each name of the archive by its lowercase name: the first name in archive order
    // wins. A search of every name for each lookup takes quadratic time
    // (`docs/security.md`).
    let mut lower: HashMap<String, String> = HashMap::new();
    for name in names.iter().filter(|n| !n.ends_with('/')) {
        lower
            .entry(name.to_ascii_lowercase())
            .or_insert_with(|| name.clone());
    }
    let has = |name: &str| files.contains(name) || lower.contains_key(&name.to_ascii_lowercase());
    // The name of the archive entry that a name reads: the name, else the first name in
    // other ASCII case.
    let entry_name = |name: &str| -> Option<String> {
        if files.contains(name) {
            Some(name.to_owned())
        } else {
            lower.get(&name.to_ascii_lowercase()).cloned()
        }
    };
    let mut read = |name: &str| -> Option<Element> {
        let actual = entry_name(name)?;
        let entry = archive.by_name(&actual).ok()?;
        // A symbolic link is no file of the book (`docs/security.md`, "Files from outside").
        if is_link_entry(&entry) {
            return None;
        }
        let mut bytes = Vec::new();
        entry.take(MAX_READ).read_to_end(&mut bytes).ok()?;
        Some(parse_document(&decode_text_file(&bytes)))
    };
    let mut health = EpubHealth::default();
    if let Some(encryption) = read("META-INF/encryption.xml") {
        health.drm = names_drm(&encryption);
    }
    let Some(container) = read("META-INF/container.xml") else {
        health
            .broken
            .push(text!("formats-epub-no-container").into());
        return Ok(health);
    };
    let Some(opf_path) = container
        .descendants()
        .into_iter()
        .find(|e| e.name == "rootfile")
        .and_then(|e| e.attr("full-path"))
        .map(|p| resolve_href("", p))
    else {
        health.broken.push(text!("formats-epub-no-package").into());
        return Ok(health);
    };
    let Some(opf) = read(&opf_path) else {
        health.broken.push(text!(
            "formats-epub-package-missing",
            path = opf_path.as_str()
        ));
        return Ok(health);
    };
    let base = match opf_path.rfind('/') {
        Some(i) => opf_path[..=i].to_owned(),
        None => String::new(),
    };
    let items: Vec<&Element> = opf
        .find("manifest")
        .map(|m| {
            m.descendants()
                .into_iter()
                .filter(|e| e.name == "item")
                .collect()
        })
        .unwrap_or_default();
    let mut listed: HashSet<String> = HashSet::new();
    let mut missing = Vec::new();
    for item in &items {
        let Some(href) = item.attr("href") else {
            continue;
        };
        // A remote resource is not in the archive.
        if href.contains("://") {
            continue;
        }
        let full = resolve_href(&base, href);
        listed.insert(full.to_ascii_lowercase());
        if !has(&full) {
            missing.push(full);
        }
    }
    missing.sort();
    // The problems after the first `MAX_PROBLEMS` give one line with their count.
    let mut problems = Problems::default();
    for name in &missing {
        problems.push(|| text!("formats-epub-manifest-missing", name = name.as_str()));
    }
    let mut unlisted: Vec<&String> = files
        .iter()
        .filter(|name| {
            let lower = name.to_ascii_lowercase();
            let file = lower.rsplit('/').next().unwrap_or(&lower);
            lower != "mimetype"
                && !lower.starts_with("meta-inf/")
                && lower != opf_path.to_ascii_lowercase()
                && !file.starts_with('.')
                && !lower.starts_with("__macosx/")
                && !(file.starts_with("itunesmetadata") || file == "itunesartwork")
                && !listed.contains(&lower)
        })
        .collect();
    unlisted.sort();
    for name in unlisted {
        problems.push(|| text!("formats-epub-not-in-manifest", name = name.as_str()));
    }
    // The missing targets in the order of the links, each once. The set finds a repeat
    // in one lookup, so many links take linear time (`docs/security.md`).
    let mut targets: Vec<String> = Vec::new();
    let mut seen_targets: HashSet<String> = HashSet::new();
    // Each table of contents once, however many items name it, also in other ASCII case:
    // the key is the archive entry that the name reads.
    let mut toc_files: Vec<(String, bool)> = Vec::new();
    let mut seen_tocs: HashSet<(String, bool)> = HashSet::new();
    for item in &items {
        let media = item
            .attr("media-type")
            .unwrap_or_default()
            .to_ascii_lowercase();
        let properties = item.attr("properties").unwrap_or_default();
        let Some(href) = item.attr("href") else {
            continue;
        };
        let ncx = if media == "application/x-dtbncx+xml" {
            true
        } else if properties.split_whitespace().any(|p| p == "nav") {
            false
        } else {
            continue;
        };
        let full = resolve_href(&base, href);
        let toc = (entry_name(&full).unwrap_or(full), ncx);
        if seen_tocs.insert(toc.clone()) {
            toc_files.push(toc);
        }
    }
    for (toc, ncx) in toc_files {
        let Some(doc) = read(&toc) else {
            continue;
        };
        let toc_base = match toc.rfind('/') {
            Some(i) => toc[..=i].to_owned(),
            None => String::new(),
        };
        let links: Vec<&str> = if ncx {
            doc.descendants()
                .into_iter()
                .filter(|e| e.name == "content")
                .filter_map(|e| e.attr("src"))
                .collect()
        } else {
            let navs: Vec<&Element> = doc
                .descendants()
                .into_iter()
                .filter(|e| {
                    e.name == "nav"
                        && e.attr("type")
                            .is_some_and(|t| t.split_whitespace().any(|t| t == "toc"))
                })
                .collect();
            navs.iter()
                .flat_map(|nav| nav.descendants())
                .filter(|e| e.name == "a")
                .filter_map(|e| e.attr("href"))
                .collect()
        };
        for link in links {
            let link = link.trim();
            if link.is_empty() || link.starts_with('#') || link.contains("://") {
                continue;
            }
            let target = resolve_href(&toc_base, link);
            if !has(&target) && seen_targets.insert(target.clone()) {
                targets.push(target);
            }
        }
    }
    for target in targets {
        problems.push(|| text!("formats-epub-link-missing", target = target.as_str()));
    }
    health.broken.extend(problems.lines());
    Ok(health)
}

/// The problems of one EPUB that the check keeps: the first [`MAX_PROBLEMS`], then one
/// line with the count of the rest.
#[derive(Default)]
struct Problems {
    lines: Vec<String>,
    more: usize,
}

impl Problems {
    /// Adds a problem. Its line is made only if it is kept.
    fn push(&mut self, line: impl FnOnce() -> String) {
        if self.lines.len() < MAX_PROBLEMS {
            self.lines.push(line());
        } else {
            self.more += 1;
        }
    }

    fn lines(mut self) -> Vec<String> {
        if self.more > 0 {
            self.lines.push(text!(
                "formats-epub-more-problems",
                count = self.more,
                shown = ryn_api::group_digits(self.more as u64)
            ));
        }
        self.lines
    }
}

#[cfg(test)]
#[path = "epub_check_tests.rs"]
mod tests;
