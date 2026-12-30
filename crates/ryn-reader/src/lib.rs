//! The business logic of the reader.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use ryn_api::language_code::full_tag;
use ryn_api::{
    Annotation, AnnotationAnchor, AnnotationContext, AnnotationLocation, Bookmark, LinkTarget,
    PlacedHighlight, ReadingPosition, RenderChapter, Timestamp, TocEntry, fs_temp,
    toc::bounded_depth,
};
use ryn_formats::{
    BookText, ChapterText, Epub, FormatError, NoteText, ReadBudget, Token, Tokenizer, local_name,
    unless_damaged,
};

pub mod css;
mod image;
pub mod selector;
#[cfg(test)]
mod test_book;
#[cfg(test)]
mod test_tree;
mod tree;

pub use tree::ImageInfo;

/// A larger entry, after decompression, gives no image block. The largest real image of `corpus/`
/// is about 0.9 MB.
const MAX_IMAGE_SIZE: usize = 64 * 1024 * 1024;

/// Two lines of the list show about 90 characters; a narrow font shows more.
const BOOKMARK_TEXT: usize = 200;

/// After this many decompressed bytes, new images of the chapter do not show. All images of the
/// largest real book of `corpus/` are about 17 MB.
const MAX_CHAPTER_IMAGE_BYTES: u64 = 1024 * 1024 * 1024;

/// The conversion of the SVG images of a chapter takes 30 seconds at most, and one image more.
const IMAGE_BYTES_FOR_A_MILLISECOND: u64 = MAX_CHAPTER_IMAGE_BYTES / 30_000;

/// After this many decompressed bytes, the further sheets of the chapter are not read. The largest
/// real sheet of `corpus/` is about 16 KB.
const MAX_CHAPTER_CSS_BYTES: u64 = 512 * 1024 * 1024;

/// Counts the files that the folder already holds. A new image over this does not show. All images
/// of the largest real book are about 17 MB.
const MAX_BOOK_IMAGE_BYTES: u64 = 4 * 1024 * 1024 * 1024;

/// Each file takes at least one block of the disk (4 KiB on ext4 and APFS), whatever its length. A
/// comic of 2,000 pages has 2,000 images.
const MAX_BOOK_IMAGE_FILES: usize = 10_000;

/// `Epub::read_entry` can decompress 256 MiB (`MAX_ENTRY_SIZE` of `ryn-formats`) before it gives an
/// error, so a failed read costs all of that.
const FAILED_READ_COST: u64 = 256 * 1024 * 1024;

/// A real footnote takes about one step for each character; one note takes at most 64,000. After
/// this, a reference shows without the text of its note.
const MAX_CHAPTER_NOTE_STEPS: usize = 16_000_000;

/// The entries after this many are left out. A Bible with an entry for each verse has about 31,000.
const MAX_TOC_ENTRIES: usize = 100_000;

/// The app uses the default; a test can use smaller limits.
#[derive(Debug, Clone, Copy)]
struct Limits {
    sheet_bytes: usize,
    image_bytes: u64,
    image_files: usize,
    note_steps: usize,
}

impl Default for Limits {
    fn default() -> Limits {
        Limits {
            sheet_bytes: css::MAX_CSS_BYTES,
            image_bytes: MAX_BOOK_IMAGE_BYTES,
            image_files: MAX_BOOK_IMAGE_FILES,
            note_steps: MAX_CHAPTER_NOTE_STEPS,
        }
    }
}

pub struct ReaderDoc {
    limits: Limits,
    file: PathBuf,
    epub: RefCell<Epub>,
    text: BookText,
    spine: Vec<String>,
    chapter_indices: HashMap<String, usize>,
    toc: Vec<TocEntry>,
    image_dir: PathBuf,
    images: RefCell<HashMap<String, Option<ImageInfo>>>,
    write_room: Cell<Option<u64>>,
    files_left: Cell<Option<usize>>,
    sheets: RefCell<SheetCache>,
    parsed_sheets: css::ParsedSheets,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Placed {
    pub highlights: Vec<PlacedHighlight>,
    pub moved: Vec<MovedHighlight>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MovedHighlight {
    pub id: String,
    pub from: AnnotationAnchor,
    pub to: AnnotationAnchor,
    pub location: Option<AnnotationLocation>,
}

#[derive(Default)]
struct SheetCache {
    texts: HashMap<String, Option<String>>,
    bytes: usize,
}

fn folder_size(dir: &Path) -> u64 {
    fs::read_dir(dir).map_or(0, |entries| {
        entries
            .filter_map(Result::ok)
            .filter_map(|entry| entry.metadata().ok())
            .filter(fs::Metadata::is_file)
            .map(|metadata| metadata.len())
            .sum()
    })
}

fn folder_files(dir: &Path) -> usize {
    fs::read_dir(dir).map_or(0, |entries| {
        entries
            .filter_map(Result::ok)
            .filter_map(|entry| entry.metadata().ok())
            .filter(fs::Metadata::is_file)
            .count()
    })
}

fn directory(path: &str) -> &str {
    path.rfind('/').map_or("", |i| &path[..=i])
}

fn leaves_the_book(href: &str) -> bool {
    href.split(['/', '#', '?'])
        .next()
        .is_some_and(|first| first.contains(':'))
}

fn spaced(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn label(text: &str) -> String {
    spaced(&ryn_parse::clean::clean_text(text))
}

impl ReaderDoc {
    pub fn open(path: &Path, image_dir: &Path) -> Result<ReaderDoc, FormatError> {
        // The text first: its read of the package file is gone before the book opens, so one parsed
        // package file is in memory at a time.
        let text = BookText::open_for_reading(path)?;
        let epub = Epub::open(path)?;
        let spine = epub.spine_documents();
        let mut chapter_indices = HashMap::new();
        let mut seen = HashSet::new();
        for (i, path) in spine.iter().enumerate() {
            if !seen.insert(path.as_str()) {
                continue;
            }
            if let Some(chapter) = text.chapter_path(path) {
                chapter_indices.entry(chapter.to_owned()).or_insert(i);
            }
        }
        let mut doc = ReaderDoc {
            limits: Limits::default(),
            file: path.to_owned(),
            epub: RefCell::new(epub),
            text,
            spine,
            chapter_indices,
            toc: Vec::new(),
            image_dir: image_dir.to_owned(),
            images: RefCell::new(HashMap::new()),
            write_room: Cell::new(None),
            files_left: Cell::new(None),
            sheets: RefCell::new(SheetCache::default()),
            parsed_sheets: css::ParsedSheets::default(),
        };
        let toc = doc.read_toc(&mut doc.epub.borrow_mut())?;
        doc.toc = toc;
        Ok(doc)
    }

    pub fn file(&self) -> &Path {
        &self.file
    }

    /// Only for Chinese, whose region names its script. The region of another language would choose
    /// another voice here than for the audiobook, which knows only the stored code.
    pub fn language(&self, stored: String) -> String {
        match stored.as_str() {
            "zho" | "cmn" | "yue" => full_tag(&stored, &self.epub.borrow().languages()),
            _ => stored,
        }
    }

    pub fn chapters(&self) -> &[String] {
        &self.spine
    }

    /// The offset of the end of each chapter. A chapter without text and pictures has the end 1: at
    /// 0, its end would be its start.
    pub fn chapter_lengths(&self) -> Vec<u32> {
        self.spine
            .iter()
            .map(|p| self.text.chapter(p).map_or(0, |c| c.end().max(1) as u32))
            .collect()
    }

    pub fn toc(&self) -> &[TocEntry] {
        &self.toc
    }

    pub fn chapter_text(&self, index: usize) -> Option<&ChapterText> {
        self.text.chapter(self.spine.get(index)?)
    }

    pub fn chapter_index(&self, path: &str) -> Option<usize> {
        let path = self.text.chapter_path(path)?;
        self.chapter_indices.get(path).copied()
    }

    fn target(&self, from: &str, href: &str) -> Option<(usize, String, Option<String>)> {
        if leaves_the_book(href) {
            return None;
        }
        let fragment = href
            .split_once('#')
            .map(|(_, f)| ryn_parse::percent::decode(f))
            .filter(|f| !f.is_empty());
        let path = if href.starts_with('#') {
            from.to_owned()
        } else {
            ryn_formats::resolve_href(directory(from), href)
        };
        let index = self.chapter_index(&path)?;
        Some((index, self.spine[index].clone(), fragment))
    }

    fn link(&self, from: &str, href: &str) -> Option<LinkTarget> {
        if leaves_the_book(href) {
            let address = ryn_api::web_link_address(href)?;
            return Some(LinkTarget {
                chapter: self.chapter_index(from)? as u32,
                web: Some(address.to_owned()),
                ..LinkTarget::default()
            });
        }
        let (index, path, fragment) = self.target(from, href)?;
        let offset = fragment
            .and_then(|id| self.text.chapter(&path)?.element(&id))
            .map_or(0, |range| range.start as u32);
        Some(LinkTarget {
            chapter: index as u32,
            offset,
            ..LinkTarget::default()
        })
    }

    fn footnote(
        &self,
        from: &str,
        href: &str,
        id: Option<&str>,
        noteref: bool,
        steps: &Cell<usize>,
    ) -> Option<NoteText> {
        if steps.get() == 0 {
            return None;
        }
        let (index, path, fragment) = self.target(from, href)?;
        let fragment = fragment?;
        let chapter = self.text.chapter(&path)?;
        if !noteref
            && (chapter.is_heading_or_page_break(&fragment)
                || self.is_reference(from, index, &path, &fragment)
                || chapter.is_in_body_text(&fragment)
                    && !self.links_back(from, href, (&path, &fragment), steps))
        {
            return None;
        }
        let mut left = steps.get();
        let note = chapter.note_within(&fragment, id, &mut left);
        steps.set(left);
        note
    }

    /// A note with a link back has the same links as its reference. Only the reference is inside a
    /// paragraph and points to a later place.
    fn is_reference(&self, notes: &str, index: usize, path: &str, id: &str) -> bool {
        let Some(link) = self
            .text
            .chapter(path)
            .and_then(|chapter| chapter.link_inside_paragraph(id))
        else {
            return false;
        };
        if link.noteref {
            return true;
        }
        let Some((to, to_path, Some(to_id))) = self.target(path, &link.href) else {
            return false;
        };
        let place = self
            .text
            .chapter(&to_path)
            .and_then(|chapter| chapter.element(&to_id));
        to_path == notes && place.is_some_and(|place| (to, place.start) > (index, link.range.start))
    }

    /// A verse of a Bible and a note of an old book have the same anchor. Only the note has a link
    /// to the paragraph of its reference.
    fn links_back(
        &self,
        from: &str,
        href: &str,
        (path, id): (&str, &str),
        steps: &Cell<usize>,
    ) -> bool {
        let charge = |cost: usize| {
            let left = steps.get().checked_sub(cost);
            steps.set(left.unwrap_or(0));
            left.is_some()
        };
        let (Some(source), Some(chapter)) = (self.text.chapter(from), self.text.chapter(path))
        else {
            return false;
        };
        let Some(note) = chapter.paragraphs_of(id) else {
            return false;
        };
        for back in chapter.links_from(note.clone()) {
            if !charge(back.href.len() + 1) {
                return false;
            }
            if back.backlink {
                return true;
            }
            let Some((_, to, Some(place))) = self.target(path, &back.href) else {
                continue;
            };
            let Some(place) = source.paragraphs_of(&place).filter(|_| to == from) else {
                continue;
            };
            if path == from && place.start < note.end && note.start < place.end {
                continue;
            }
            let references = source.links_from(place);
            if !charge(references.len()) {
                return false;
            }
            if references.iter().any(|link| link.href == href) {
                return true;
            }
        }
        false
    }

    fn read_charged(
        &self,
        path: &str,
        limit: u64,
        budget: &Cell<u64>,
    ) -> Result<Option<Vec<u8>>, FormatError> {
        let mut read = ReadBudget::new(budget.get());
        let result = self
            .epub
            .borrow_mut()
            .read_entry_charged(path, limit, &mut read);
        let cost = match &result {
            Ok(Some(_)) => read.spent(),
            Ok(None) => 0,
            Err(_) => read.spent().max(FAILED_READ_COST),
        };
        budget.set(budget.get().saturating_sub(cost));
        unless_damaged(result)
    }

    fn style_sheet(&self, css_path: &str, budget: &Cell<u64>) -> Option<String> {
        if let Some(known) = self.sheets.borrow().texts.get(css_path) {
            return known.clone();
        }
        if budget.get() == 0 {
            return None;
        }
        let text = self
            .read_charged(css_path, self.limits.sheet_bytes as u64, budget)
            .ok()?
            .map(|bytes| ryn_formats::decode_text_file(&bytes));
        let mut sheets = self.sheets.borrow_mut();
        let size = text.as_ref().map_or(0, String::len);
        if sheets.bytes.saturating_add(size) <= self.limits.sheet_bytes {
            sheets.bytes += size;
            sheets.texts.insert(css_path.to_owned(), text.clone());
        }
        text
    }

    fn image(&self, from: &str, src: &str, budget: &Cell<u64>) -> Option<ImageInfo> {
        if leaves_the_book(src) {
            return None;
        }
        let resolved = ryn_formats::resolve_href(directory(from), src);
        // The key is the entry that a read finds, not the spelling of the reference: other ASCII
        // cases of one entry are one image.
        let path = if self.images.borrow().contains_key(&resolved) {
            resolved
        } else {
            self.epub
                .borrow_mut()
                .entry_name(&resolved)
                .unwrap_or(resolved)
        };
        let known = self.images.borrow().get(&path).cloned();
        match known {
            Some(None) => return None,
            Some(Some(info)) if info.path.is_file() => return Some(info),
            _ => {}
        }
        if budget.get() == 0 {
            return None;
        }
        let read = self.read_charged(&path, MAX_IMAGE_SIZE as u64, budget);
        let Some(bytes) = read.ok()? else {
            self.images.borrow_mut().insert(path, None);
            return None;
        };
        let start = std::time::Instant::now();
        // The window decodes each file of the image folder, so an image that it must not decode
        // does not go there.
        let drawable = (bytes.len() <= MAX_IMAGE_SIZE
            && image::is_image(&bytes)
            && !ryn_formats::image_too_large(&bytes)
            && ryn_formats::raster::book_image_shows(&path, &bytes))
        .then(|| image::drawable(&path, &bytes))
        .flatten();
        if ryn_formats::raster::format_of(&bytes).is_none() {
            let milliseconds = u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX);
            let cost = milliseconds.saturating_mul(IMAGE_BYTES_FOR_A_MILLISECOND);
            budget.set(budget.get().saturating_sub(cost));
        }
        let drawn = match drawable {
            None => None,
            // The window inflates the colour profile of a PNG and keeps each of its text chunks.
            Some(image::Drawable::Picture) => {
                let header = ryn_formats::raster::header(&bytes);
                let size = header.map(|h| (h.width, h.height)).unzip();
                // A picture of a few kilobytes can take a second to scale.
                if let Some(header) = header
                    && header.width.max(header.height) > ryn_formats::raster::MAX_WINDOW_SIDE
                {
                    budget.set(budget.get().saturating_sub(header.pixels()));
                }
                ryn_formats::raster::picture_for_window(bytes, ryn_formats::MAX_COVER_PIXELS)
                    .map(|bytes| (bytes, size))
            }
            Some(image::Drawable::Svg {
                bytes,
                width,
                height,
            }) => Some((bytes, (Some(width), Some(height)))),
        };
        let Some((bytes, (width, height))) = drawn else {
            self.images.borrow_mut().insert(path, None);
            return None;
        };
        let hash = ryn_hash::sha256_hex(path.as_bytes());
        let extension =
            ryn_formats::raster::format_of(&bytes).map_or("svg", ryn_formats::raster::extension);
        let file = self.image_dir.join(format!("{}.{extension}", &hash[..40]));
        if !fs_temp::holds(&file, &bytes) {
            let room = self.write_room.get().unwrap_or_else(|| {
                fs_temp::sweep(&self.image_dir);
                self.limits
                    .image_bytes
                    .saturating_sub(folder_size(&self.image_dir))
            });
            let files_left = self.files_left.get().unwrap_or_else(|| {
                self.limits
                    .image_files
                    .saturating_sub(folder_files(&self.image_dir))
            });
            self.write_room.set(Some(room));
            self.files_left.set(Some(files_left));
            let (damaged_size, damaged_files) =
                fs::metadata(&file).map_or((0, 0), |damaged| (damaged.len(), 1));
            let room = room + damaged_size;
            let files_left = files_left + damaged_files;
            let size = bytes.len() as u64;
            if size > room || files_left == 0 {
                self.images.borrow_mut().insert(path, None);
                return None;
            }
            fs::create_dir_all(&self.image_dir).ok()?;
            fs_temp::replace_without_sync(&file, &bytes).ok()?;
            self.write_room.set(Some(room - size));
            self.files_left.set(Some(files_left - 1));
        }
        let info = ImageInfo {
            path: file,
            width,
            height,
        };
        self.images.borrow_mut().insert(path, Some(info.clone()));
        Some(info)
    }

    pub fn chapter(&self, index: usize) -> Result<RenderChapter, FormatError> {
        let path = self
            .spine
            .get(index)
            // Not UI text: an error for developers: the reader asks only for a chapter of the book.
            .ok_or_else(|| FormatError::Malformed(format!("no chapter {index}")))?
            .clone();
        // A document that is damaged, or that is another kind of file, is an empty chapter: the
        // other chapters of the book still read.
        let read = self.epub.borrow_mut().read_entry(&path);
        let bytes = unless_damaged(read)?
            .filter(|bytes| !ryn_formats::is_binary_document(bytes))
            .unwrap_or_default();
        let html = ryn_formats::decode_text_file(&bytes);
        drop(bytes);
        let sheets_read: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
        let css_budget = Cell::new(MAX_CHAPTER_CSS_BYTES);
        let style_sheet = |href: &str| {
            let css_path = ryn_formats::resolve_href(directory(&path), href);
            if !sheets_read.borrow_mut().insert(css_path.clone()) {
                return None;
            }
            self.style_sheet(&css_path, &css_budget)
        };
        let link = |href: &str| self.link(&path, href);
        let note_steps = Cell::new(self.limits.note_steps);
        let noterefs: HashSet<&str> = self
            .text
            .chapter(&path)
            .into_iter()
            .flat_map(|chapter| chapter.links())
            .filter(|link| link.noteref)
            .map(|link| link.href.as_str())
            .collect();
        let footnote = |href: &str, id: Option<&str>| {
            self.footnote(&path, href, id, noterefs.contains(href), &note_steps)
        };
        let text = self.text.chapter(&path);
        let image_budget = Cell::new(MAX_CHAPTER_IMAGE_BYTES);
        let image = |src: &str| self.image(&path, src, &image_budget);
        let resolver = tree::Resolver {
            style_sheet: &style_sheet,
            link: &link,
            footnote: &footnote,
            image: &image,
        };
        let built = tree::build_chapter_with(&html, &resolver, Some(&self.parsed_sheets), text);
        Ok(RenderChapter {
            index: index as u32,
            length: text.map_or(0, |c| c.len() as u32),
            path,
            blocks: built.blocks,
            highlights: Vec::new(),
            lang: built.lang,
            formulas: built.formulas,
        })
    }

    pub fn place_highlights(
        &self,
        index: usize,
        group: &[&str],
        annotations: &[Annotation],
    ) -> Vec<PlacedHighlight> {
        self.place(index, group, None, annotations).highlights
    }

    /// `hash` is of the EPUB that the reader opened: the new anchor names it.
    pub fn place_and_find_moved(
        &self,
        index: usize,
        group: &[&str],
        hash: &str,
        annotations: &[Annotation],
    ) -> Placed {
        self.place(index, group, Some(hash), annotations)
    }

    fn place(
        &self,
        index: usize,
        group: &[&str],
        hash: Option<&str>,
        annotations: &[Annotation],
    ) -> Placed {
        let mut placed = Placed::default();
        let Some(path) = self.spine.get(index) else {
            return placed;
        };
        let Some(chapter) = self.text.chapter(path) else {
            return placed;
        };
        for annotation in annotations {
            let Some(anchor) = annotation.anchor.as_ref() else {
                continue;
            };
            if self.chapter_index(&anchor.chapter) != Some(index) {
                continue;
            }
            let placement = ryn_formats::place_in_group(chapter, group, anchor, &annotation.text);
            let Some(range) = placement.range() else {
                continue;
            };
            if let (ryn_formats::Placement::Found(_), Some(hash)) = (&placement, hash) {
                let to = ryn_formats::make_anchor(path, chapter, range.clone(), hash);
                if to != *anchor {
                    placed.moved.push(MovedHighlight {
                        id: annotation.id.clone(),
                        from: anchor.clone(),
                        to,
                        location: self.text.location(path, range.start),
                    });
                }
            }
            placed.highlights.push(PlacedHighlight {
                id: annotation.id.clone(),
                start: range.start as u32,
                end: range.end as u32,
                color: annotation.color,
                note: annotation.note.clone(),
            });
        }
        placed.highlights.sort_by_key(|h| (h.start, h.end));
        placed
    }

    pub fn capture(
        &self,
        index: usize,
        range: std::ops::Range<usize>,
    ) -> Option<(AnnotationContext, AnnotationLocation)> {
        let path = self.spine.get(index)?;
        Some((
            self.text.context(path, range.clone())?,
            self.text.location(path, range.start)?,
        ))
    }

    pub fn chapter_title(&self, index: usize, offset: u32) -> Option<String> {
        let chapter = u32::try_from(index).ok()?;
        let entry = ryn_api::toc::current_entry(&self.toc, chapter, offset)?;
        self.toc.get(entry).map(|e| e.title.clone())
    }

    pub fn bookmark(
        &self,
        position: &ReadingPosition,
        id: String,
        created: Timestamp,
    ) -> Option<Bookmark> {
        let index = self.chapter_index(&position.chapter)?;
        let chapter = self.chapter_text(index)?;
        let start = (position.offset as usize).min(chapter.len());
        Some(Bookmark {
            id,
            position: position.clone(),
            title: ryn_api::toc::chapter_path(&self.toc, index as u32, position.offset),
            text: bookmark_text(&chapter.shown_from(start, BOOKMARK_TEXT * 2)),
            created,
        })
    }

    pub fn carry_bookmark(&self, bookmark: &mut Bookmark) {
        ryn_formats::carry_bookmarks(&self.text, std::slice::from_mut(bookmark));
    }

    fn read_toc(&self, epub: &mut Epub) -> Result<Vec<TocEntry>, FormatError> {
        let mut entries = Vec::new();
        if let Some(nav) = epub.nav_document()
            && let Some(bytes) = unless_damaged(epub.read_entry(&nav))?
        {
            entries = self.resolve_toc(
                &nav,
                nav_toc(&ryn_formats::decode_text_file(&bytes), MAX_TOC_ENTRIES),
            );
        }
        if entries.is_empty()
            && let Some(ncx) = epub.ncx_document()
            && let Some(bytes) = unless_damaged(epub.read_entry(&ncx))?
        {
            entries = self.resolve_toc(
                &ncx,
                ncx_toc(&ryn_formats::decode_text_file(&bytes), MAX_TOC_ENTRIES),
            );
        }
        if entries.is_empty() {
            entries = (0..self.spine.len())
                .map(|i| TocEntry {
                    title: ryn_text::text!("reader-toc-section", number = i + 1),
                    depth: 0,
                    chapter: i as u32,
                    offset: 0,
                })
                .collect();
        }
        Ok(entries)
    }

    fn resolve_toc(&self, document: &str, raw: Vec<(String, String, u32)>) -> Vec<TocEntry> {
        raw.into_iter()
            .filter(|(_, title, _)| !title.is_empty())
            .filter_map(|(href, title, depth)| {
                let target = self.link(document, &href)?;
                Some(TocEntry {
                    title,
                    depth,
                    chapter: target.chapter,
                    offset: target.offset,
                })
            })
            .collect()
    }
}

fn bookmark_text(text: &str) -> String {
    ryn_parse::cut::cut_at_word(&spaced(text), BOOKMARK_TEXT).to_owned()
}

fn attribute<'a>(attrs: &'a [(&str, String)], name: &str) -> Option<&'a str> {
    attrs
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case(name))
        .map(|(_, v)| v.trim())
        .filter(|v| !v.is_empty())
}

/// EPUB 3 allows a heading without a link (`<li><span>Part One</span><ol>`): it takes the target of
/// the next link in its item.
fn nav_toc(src: &str, max_entries: usize) -> Vec<(String, String, u32)> {
    let mut out: Vec<(String, String, u32)> = Vec::new();
    let mut nav_depth = 0usize;
    let mut toc_at: Option<usize> = None;
    let mut lists = 0u32;
    let mut link: Option<(String, String)> = None;
    // For each open `li`: the count of open lists at its start, and the index of its entry in
    // `out`.
    let mut items: Vec<(u32, Option<usize>)> = Vec::new();
    let mut heading: Option<(String, usize)> = None;
    let mut waiting: Vec<usize> = Vec::new();
    for token in Tokenizer::new(src) {
        if out.len() >= max_entries {
            break;
        }
        match token {
            Token::Start {
                name,
                attrs,
                self_closing,
            } => match local_name(name).as_str() {
                "nav" if !self_closing => {
                    nav_depth += 1;
                    let toc = attribute(&attrs, "epub:type")
                        .is_some_and(|t| t.split_whitespace().any(|t| t == "toc"));
                    if toc && toc_at.is_none() {
                        toc_at = Some(nav_depth);
                    }
                }
                "ol" | "ul" if toc_at.is_some() && !self_closing => lists += 1,
                "li" if toc_at.is_some() && !self_closing => items.push((lists, None)),
                "span" if toc_at.is_some() && !self_closing => {
                    if let Some((_, spans)) = &mut heading {
                        *spans += 1;
                    } else if link.is_none()
                        && items
                            .last()
                            .is_some_and(|(at, entry)| *at == lists && entry.is_none())
                    {
                        heading = Some((String::new(), 0));
                    }
                }
                "br" => {
                    let title = link.as_mut().map(|(_, title)| title);
                    if let Some(title) = title.or(heading.as_mut().map(|(title, _)| title)) {
                        title.push(' ');
                    }
                }
                "a" if toc_at.is_some() => {
                    if let Some(href) = attribute(&attrs, "href") {
                        link = Some((href.to_owned(), String::new()));
                    }
                }
                _ => {}
            },
            Token::End { name } => match local_name(name).as_str() {
                "nav" => {
                    if toc_at == Some(nav_depth) {
                        toc_at = None;
                    }
                    nav_depth = nav_depth.saturating_sub(1);
                }
                "ol" | "ul" if toc_at.is_some() => lists = lists.saturating_sub(1),
                "li" if toc_at.is_some() => {
                    heading = None;
                    if let Some((_, Some(entry))) = items.pop()
                        && waiting.last() == Some(&entry)
                    {
                        waiting.pop();
                        out.truncate(entry);
                    }
                }
                "span" => {
                    if let Some((_, spans @ 1..)) = &mut heading {
                        *spans -= 1;
                    } else if let Some((title, _)) = heading.take() {
                        let title = label(&title);
                        if let Some((_, entry)) = items.last_mut()
                            && !title.is_empty()
                        {
                            *entry = Some(out.len());
                            waiting.push(out.len());
                            let depth = bounded_depth(lists.saturating_sub(1));
                            out.push((String::new(), title, depth));
                        }
                    }
                }
                "a" => {
                    if let Some((href, title)) = link.take() {
                        for entry in waiting.drain(..) {
                            if let Some((target, ..)) = out.get_mut(entry) {
                                target.clone_from(&href);
                            }
                        }
                        if let Some((at, entry @ None)) = items.last_mut()
                            && *at == lists
                        {
                            *entry = Some(out.len());
                        }
                        let depth = bounded_depth(lists.saturating_sub(1));
                        out.push((href, label(&title), depth));
                    }
                }
                _ => {}
            },
            Token::Text(text) => {
                if let Some((_, title)) = &mut link {
                    title.push_str(&text);
                } else if let Some((title, _)) = &mut heading {
                    title.push_str(&text);
                }
            }
            Token::Raw(_) => {}
        }
    }
    out.retain(|(href, ..)| !href.is_empty());
    out
}

fn ncx_toc(src: &str, max_entries: usize) -> Vec<(String, String, u32)> {
    let mut out = Vec::new();
    let mut open: Vec<(usize, String, Option<String>)> = Vec::new();
    let mut skipped = 0usize;
    let mut in_map = false;
    let mut in_text = false;
    for token in Tokenizer::new(src) {
        match token {
            Token::Start {
                name,
                attrs,
                self_closing,
            } => match local_name(name).as_str() {
                "navmap" => in_map = true,
                "navpoint" if in_map && !self_closing => {
                    if skipped > 0 || out.len() >= max_entries {
                        skipped += 1;
                    } else {
                        let depth = bounded_depth(u32::try_from(open.len()).unwrap_or(u32::MAX));
                        out.push((String::new(), String::new(), depth));
                        open.push((out.len() - 1, String::new(), None));
                    }
                }
                "text" if skipped == 0 => {
                    in_text = open.last().is_some_and(|(_, title, _)| title.is_empty());
                }
                "content" if skipped == 0 => {
                    if let Some((_, _, source)) = open.last_mut()
                        && source.is_none()
                    {
                        *source = attribute(&attrs, "src").map(str::to_owned);
                    }
                }
                _ => {}
            },
            Token::End { name } => match local_name(name).as_str() {
                "navmap" => in_map = false,
                "text" => in_text = false,
                "navpoint" if skipped > 0 => skipped -= 1,
                "navpoint" => {
                    if let Some((index, title, source)) = open.pop() {
                        out[index].0 = source.unwrap_or_default();
                        out[index].1 = label(&title);
                    }
                }
                _ => {}
            },
            Token::Text(text) if in_text => {
                if let Some((_, title, _)) = open.last_mut() {
                    title.push_str(if title.is_empty() {
                        text.trim_start()
                    } else {
                        &text
                    });
                }
            }
            _ => {}
        }
    }
    out.retain(|(src, _, _)| !src.is_empty());
    out
}

// fuzz_api start
#[doc(hidden)]
pub mod fuzz_api {
    pub use crate::tree::build_chapter as tree_build_chapter;
    pub use crate::tree::{ImageInfo, Resolver};
    pub use ryn_formats::{NoteText, make_anchor};
}
// fuzz_api end

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "lib_clean_text_tests.rs"]
mod clean_text_tests;

#[cfg(test)]
#[path = "lib_limits_tests.rs"]
mod limits_tests;

#[cfg(test)]
#[path = "lib_large_image_tests.rs"]
mod large_image_tests;

#[cfg(test)]
#[path = "lib_binary_chapter_tests.rs"]
mod binary_chapter_tests;

#[cfg(test)]
#[path = "lib_svg_image_tests.rs"]
mod svg_image_tests;

#[cfg(test)]
#[path = "lib_image_size_tests.rs"]
mod image_size_tests;

#[cfg(test)]
#[path = "lib_image_folder_tests.rs"]
mod lib_image_folder_tests;

#[cfg(test)]
#[path = "lib_png_for_window_tests.rs"]
mod png_for_window_tests;

#[cfg(test)]
#[path = "lib_read_faults_tests.rs"]
mod read_faults_tests;

#[cfg(test)]
#[path = "lib_picture_places_tests.rs"]
mod picture_places_tests;
