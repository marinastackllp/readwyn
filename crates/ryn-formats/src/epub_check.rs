use ryn_text::text;
use std::collections::HashSet;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use ryn_parse::clean::clean_text;

use crate::FormatError;
use crate::booktext::unless_damaged;
use crate::epub::{Book, Source, entry_key, resolve_href, rootfile_of};
use crate::markup::{Element, parse_document};
use crate::meta::decode_text_file;

/// Raise it if a rule of [`check`] changes: only then is a file checked again.
pub const CHECK_RULES: u32 = 5;

/// The most bytes that the check reads of one entry.
pub(crate) const MAX_READ: u64 = if cfg!(test) { 1 << 20 } else { 16 << 20 };

/// The most problems of one EPUB with a line of their own. The rest give one line with their count.
const MAX_PROBLEMS: usize = 100;

/// A file encrypted with one of these is an obfuscated font, not DRM: the algorithms of IDPF and of
/// Adobe.
const FONT_OBFUSCATION: [&str; 2] = [
    "http://www.idpf.org/2008/embedding",
    "http://ns.adobe.com/pdf/enc#RC",
];

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EpubHealth {
    pub broken: Vec<String>,
    pub drm: bool,
}

pub(crate) fn names_drm(encryption: &Element) -> bool {
    encryption
        .descendants()
        .into_iter()
        .filter(|e| e.name == "encryptionmethod")
        .filter_map(|e| e.attr("algorithm"))
        .any(|algorithm| !FONT_OBFUSCATION.contains(&algorithm.trim()))
}

pub fn check(path: &Path) -> Result<EpubHealth, FormatError> {
    check_source(Box::new(BufReader::new(File::open(path)?)))
}

fn check_source(source: Box<dyn Source>) -> Result<EpubHealth, FormatError> {
    let mut book = Book::entries_of(source)?;
    let files: Vec<String> = book
        .file_names()
        .filter(|n| entry_key(n).is_some())
        .map(str::to_owned)
        .collect();
    let parse = |bytes: Vec<u8>| parse_document(&decode_text_file(&bytes));
    let mut health = EpubHealth::default();
    let encryption = book.read_entry_limited("META-INF/encryption.xml", MAX_READ);
    if let Some(encryption) = unless_damaged(encryption)?.map(parse) {
        health.drm = names_drm(&encryption);
    }
    let container = book.read_entry_limited("META-INF/container.xml", MAX_READ)?;
    let Some(container) = container.map(parse) else {
        health
            .broken
            .push(text!("formats-epub-no-container").into());
        return Ok(health);
    };
    let Some(opf_path) = rootfile_of(&container) else {
        health.broken.push(text!("formats-epub-no-package").into());
        return Ok(health);
    };
    let opf = book.read_entry_limited(&opf_path, MAX_READ)?;
    let Some(opf) = opf.map(parse) else {
        health.broken.push(text!(
            "formats-epub-package-missing",
            path = clean_text(&opf_path)
        ));
        return Ok(health);
    };
    let rootfiles: HashSet<String> = container
        .descendants()
        .into_iter()
        .filter(|e| e.name == "rootfile")
        .filter_map(|e| e.attr("full-path"))
        .filter_map(|path| entry_key(&resolve_href("", path)))
        .collect();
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
        if href.contains("://") {
            continue;
        }
        let full = resolve_href(&base, href);
        listed.extend(entry_key(&full));
        if book.entry_index(&full).is_none() {
            missing.push(full);
        }
    }
    missing.sort();
    let mut problems = Problems::default();
    for name in &missing {
        problems.push(|| text!("formats-epub-manifest-missing", name = clean_text(name)));
    }
    let mut unlisted: Vec<&String> = files
        .iter()
        .filter(|name| {
            let lower = entry_key(name).unwrap_or_default();
            let file = lower.rsplit('/').next().unwrap_or(&lower);
            lower != "mimetype"
                && !lower.starts_with("meta-inf/")
                && !rootfiles.contains(&lower)
                && !file.starts_with('.')
                && !lower.starts_with("__macosx/")
                && !(file.starts_with("itunesmetadata") || file == "itunesartwork")
                && !listed.contains(&lower)
        })
        .collect();
    unlisted.sort();
    for name in unlisted {
        problems.push(|| text!("formats-epub-not-in-manifest", name = clean_text(name)));
    }
    let mut targets = DistinctPaths::default();
    let mut toc_files: Vec<(String, bool)> = Vec::new();
    // The key is the archive entry, so that items that name it in other ASCII cases read it once.
    let mut seen_tocs: HashSet<(usize, bool)> = HashSet::new();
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
        if let Some(entry) = book.entry_index(&full)
            && seen_tocs.insert((entry, ncx))
        {
            toc_files.push((full, ncx));
        }
    }
    for (toc, ncx) in toc_files {
        let doc = unless_damaged(book.read_entry_limited(&toc, MAX_READ))?;
        let Some(doc) = doc.map(parse) else {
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
            if book.entry_index(&target).is_none() {
                targets.push(target);
            }
        }
    }
    for target in targets.paths {
        problems.push(|| text!("formats-epub-link-missing", target = clean_text(&target)));
    }
    health.broken.extend(problems.lines());
    Ok(health)
}

#[derive(Default)]
struct DistinctPaths {
    paths: Vec<String>,
    seen: HashSet<String>,
}

impl DistinctPaths {
    fn push(&mut self, path: String) {
        if self.seen.insert(path.clone()) {
            self.paths.push(path);
        }
    }
}

#[derive(Default)]
struct Problems {
    lines: Vec<String>,
    more: usize,
}

impl Problems {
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

#[cfg(test)]
#[path = "epub_check_clean_text_tests.rs"]
mod clean_text_tests;

#[cfg(test)]
#[path = "epub_check_read_faults_tests.rs"]
mod read_faults_tests;
