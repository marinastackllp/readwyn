//! The book that a converter builds, before it becomes an EPUB 3 package, and the
//! metadata of MOBI books.

// `split_unique` splits the EXTH values into authors, languages, and subjects, in linear
// time and into a bounded list: the rule of the MOBI metadata reader, which is its home.
use ryn_formats::palm::{locale_language, split_unique};
use sha2::{Digest, Sha256};

use crate::epub_out::{
    Dc, GuideRef, Item, Landmark, Metadata, Package, SpineRef, TocEntry, media_type,
};
use crate::html::{CLEANER_CSS, Document};
use crate::mobi::Section;

/// The folder of the package in a converted book.
pub const DIR: &str = "OEBPS/";
/// The folder of the chapters, relative to [`DIR`].
pub const TEXT: &str = "text/";
pub const IMAGES: &str = "images/";
pub const FONTS: &str = "fonts/";
pub const STYLES: &str = "styles/";
/// The style sheet of the classes that the cleaner adds.
pub const CLEANER_SHEET: &str = "styles/readwyn.css";

pub struct Chapter {
    /// The path relative to [`DIR`], for example `text/part0001.xhtml`.
    pub path: String,
    pub doc: Document,
    pub has_svg: bool,
    pub has_mathml: bool,
    pub linear: bool,
}

pub struct Resource {
    /// The path relative to [`DIR`].
    pub path: String,
    pub bytes: Vec<u8>,
    /// The media type, if the bytes do not show it (CSS, SVG).
    pub media_type: Option<String>,
}

#[derive(Default)]
pub struct Book {
    pub metadata: Metadata,
    pub chapters: Vec<Chapter>,
    pub resources: Vec<Resource>,
    /// Hrefs relative to [`DIR`].
    pub toc: Vec<TocEntry>,
    pub landmarks: Vec<Landmark>,
    pub guide: Vec<GuideRef>,
    /// The path of the cover image, relative to [`DIR`].
    pub cover: Option<String>,
    pub page_list: Vec<(String, String)>,
    pub page_progression: Option<String>,
}

impl Book {
    pub fn into_package(mut self) -> Package {
        let mut items = Vec::new();
        let mut spine = Vec::new();
        let mut cover = None;
        // The chapters are independent, so they become XHTML on several threads. The
        // documents are then freed on another thread. The drop of a tree recurses once
        // for each level, so that thread has the stack of the conversion thread (`STACK`
        // of `lib.rs`; docs/security.md). If the thread cannot start, the closure and the
        // documents are dropped here, on the conversion thread.
        let docs: Vec<crate::html::Document> = self
            .chapters
            .iter_mut()
            .map(|c| std::mem::take(&mut c.doc))
            .collect();
        let xhtml = crate::parallel::parallel_map(&docs, crate::html::Document::to_xhtml);
        let _ = std::thread::Builder::new()
            .stack_size(crate::STACK)
            .spawn(move || drop(docs));
        for ((index, chapter), xhtml) in self.chapters.iter().enumerate().zip(xhtml) {
            // Not UI text: a name or a key inside the converted book file.
            let id = format!("part{index:04}");
            let mut properties = Vec::new();
            if chapter.has_svg {
                properties.push("svg".to_owned());
            }
            if chapter.has_mathml {
                properties.push("mathml".to_owned());
            }
            items.push(Item {
                id: id.clone(),
                href: chapter.path.clone(),
                media_type: "application/xhtml+xml".into(),
                properties,
                fallback: None,
                data: xhtml.into_bytes(),
            });
            spine.push(SpineRef {
                idref: id,
                linear: chapter.linear,
                properties: None,
            });
        }
        let mut seen = std::collections::HashSet::new();
        for (index, resource) in self.resources.into_iter().enumerate() {
            if !seen.insert(resource.path.to_ascii_lowercase()) {
                continue;
            }
            // Not UI text: a name or a key inside the converted book file.
            let id = format!("res{index:04}");
            if self.cover.as_deref() == Some(resource.path.as_str()) {
                cover = Some(id.clone());
            }
            let media = resource
                .media_type
                .clone()
                .unwrap_or_else(|| media_type(&resource.path, &resource.bytes));
            items.push(Item {
                id,
                href: resource.path,
                media_type: media,
                properties: Vec::new(),
                fallback: None,
                data: resource.bytes,
            });
        }
        Package {
            dir: DIR.to_owned(),
            opf_name: "content.opf".to_owned(),
            metadata: self.metadata,
            items,
            overlays: Vec::new(),
            spine,
            toc: self.toc,
            landmarks: self.landmarks,
            page_list: self.page_list,
            guide: self.guide,
            cover,
            extra_files: Vec::new(),
            page_progression: self.page_progression,
        }
    }
}

pub fn cleaner_sheet() -> Resource {
    Resource {
        path: CLEANER_SHEET.to_owned(),
        bytes: CLEANER_CSS.as_bytes().to_vec(),
        media_type: Some("text/css".into()),
    }
}

/// A `urn:uuid:` identifier made from the bytes of the original file, so the same file
/// always gets the same identifier.
pub fn uuid_for(bytes: &[u8]) -> String {
    let hash = Sha256::digest(bytes);
    let mut b: [u8; 16] = hash[..16]
        .try_into()
        .expect("`..16` is the length of the array");
    // Version 5 style and the RFC 4122 variant.
    b[6] = (b[6] & 0x0F) | 0x50;
    b[8] = (b[8] & 0x3F) | 0x80;
    format!(
        "urn:uuid:{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        b[0],
        b[1],
        b[2],
        b[3],
        b[4],
        b[5],
        b[6],
        b[7],
        b[8],
        b[9],
        b[10],
        b[11],
        b[12],
        b[13],
        b[14],
        b[15]
    )
}

/// The package metadata of a MOBI book, from its EXTH block and its header. Each field
/// that the MOBI metadata reader of `ryn_formats` reads gets the element that the EPUB
/// metadata reader reads back as the same value.
pub fn mobi_metadata(section: &Section, file: &[u8]) -> Metadata {
    let strings = |kind: u32| -> Vec<String> {
        section
            .header
            .exth_values(kind)
            .map(|v| section.decode(v).trim().to_owned())
            .filter(|s| !s.is_empty())
            .collect()
    };
    let title = strings(503)
        .into_iter()
        .next()
        .or_else(|| section.full_name())
        // Not UI text: a text of the converted book file, not of the UI.
        .unwrap_or_else(|| "Untitled".to_owned());
    let mut dc = vec![Dc::new("title", title)];
    let authors = split_unique(strings(100).into_iter(), &['&', ';']);
    for author in &authors {
        dc.push(Dc::new("creator", author.clone()).refine("role", "aut", Some("marc:relators")));
    }
    let mut languages = split_unique(strings(524).into_iter(), &[]);
    if languages.is_empty()
        && let Some(language) = section
            .header
            .mobi
            .as_ref()
            .and_then(|m| locale_language(m.locale))
    {
        languages.push(language.to_owned());
    }
    for language in &languages {
        dc.push(Dc::new("language", language.clone()));
    }
    if let Some(publisher) = strings(101).into_iter().next() {
        dc.push(Dc::new("publisher", publisher));
    }
    if let Some(description) = strings(103).into_iter().next() {
        dc.push(Dc::new("description", description));
    }
    for subject in split_unique(strings(105).into_iter(), &[';']) {
        dc.push(Dc::new("subject", subject));
    }
    if let Some(date) = strings(106)
        .iter()
        .find_map(|d| ryn_formats::normalize_date(d))
    {
        dc.push(Dc::new("date", date));
    }
    let isbn = strings(104)
        .iter()
        .find_map(|v| ryn_formats::normalize_isbn(v));
    let asin = strings(113).into_iter().chain(strings(504)).next();
    let mut identifiers = Vec::new();
    if let Some(isbn) = &isbn {
        identifiers.push(format!("urn:isbn:{isbn}"));
    }
    if let Some(asin) = &asin {
        // Not UI text: a name or a key inside the converted book file.
        identifiers.push(format!("mobi-asin:{asin}"));
    }
    let uid = if identifiers.is_empty() {
        uuid_for(file)
    } else {
        identifiers.remove(0)
    };
    for id in identifiers {
        dc.push(Dc::new("identifier", id));
    }
    Metadata {
        uid,
        dc,
        lang: languages.first().cloned(),
        ..Metadata::default()
    }
}

pub fn title_of(metadata: &Metadata) -> String {
    metadata
        .dc
        .iter()
        .find(|d| d.name == "title")
        .map(|d| d.value.clone())
        // Not UI text: a text of the converted book file, not of the UI.
        .unwrap_or_else(|| "Untitled".to_owned())
}

/// The image records of a MOBI book: `(index counted from 1, bytes)`. The index is the
/// `recindex` of the text. Records that are not images (fonts, `FLIS`, `FCIS`, `SRCS`,
/// `RESC`, ...) keep their number but are not images.
pub fn image_records<'a>(section: &Section<'a>, first: usize) -> Vec<(usize, &'a [u8])> {
    let mut out = Vec::new();
    let mut index = first;
    while let Some(record) = section.absolute_record(index) {
        if record.starts_with(crate::pdb::BOUNDARY) || ryn_formats::palm::is_end_of_file(record) {
            break;
        }
        // A record with an image signature that does not read as an image, or that claims
        // more pixels than a cover may have, is no image: a viewer could take its bytes
        // for another type (`ryn_formats::checked_image_extension`).
        if ryn_formats::checked_image_extension(record).is_some() {
            out.push((index - first + 1, record));
        }
        index += 1;
    }
    out
}

/// The path of an image record, relative to [`DIR`].
pub fn image_path(index: usize, bytes: &[u8]) -> String {
    let ext = ryn_formats::image_extension(bytes).unwrap_or("bin");
    // Not UI text: a name or a key inside the converted book file.
    format!("{IMAGES}image{index:05}.{ext}")
}

#[cfg(test)]
#[path = "book_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "book_hostile_records_tests.rs"]
mod book_hostile_records_tests;
