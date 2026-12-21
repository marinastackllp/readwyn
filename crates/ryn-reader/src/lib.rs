//! The business logic of the reader. It has no UI dependency.
//!
//! [`ReaderDoc`] opens an EPUB and gives, for each chapter, a render tree: blocks with
//! styled runs of text. Each run carries the canonical-text offsets of its characters
//! (see `ryn_formats::ChapterText`), so a highlight anchor and a reading position are
//! offsets in the same text. It also gives the table of contents, the footnote text of
//! footnote references, and the highlights that can be placed in a chapter.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use ryn_api::{
    Annotation, AnnotationAnchor, AnnotationContext, AnnotationLocation, Bookmark, LinkTarget,
    PlacedHighlight, ReadingPosition, RenderChapter, Timestamp, TocEntry, toc::bounded_depth,
};
use ryn_formats::{
    BookText, ChapterText, Epub, FormatError, ReadBudget, Token, Tokenizer, local_name,
};

pub mod css;
mod image;
pub mod selector;
mod tree;

pub use tree::ImageInfo;

/// The largest image entry that the reader shows, after decompression
/// (`docs/security.md`). The largest image of the real books of `corpus/` is about
/// 0.9 MB. A larger entry gives no image block.
const MAX_IMAGE_SIZE: usize = 64 * 1024 * 1024;

/// The characters of the text that a bookmark keeps. Two lines of the list show about 90
/// of them; a narrow font shows more.
const BOOKMARK_TEXT: usize = 200;

/// The most bytes of image entries that the render of one chapter decompresses
/// (`docs/security.md`). The images of the whole of the largest real book of `corpus/`
/// are about 17 MB together. Once a chapter decompressed this many bytes, its further
/// images that were not read before give no image block.
const MAX_CHAPTER_IMAGE_BYTES: u64 = 1024 * 1024 * 1024;

/// The most bytes of style sheet entries that the render of one chapter decompresses
/// (`docs/security.md`). The largest style sheet of `corpus/` is about 16 KB, and a
/// [`css::Stylesheet`] reads at most [`css::MAX_CSS_BYTES`] of CSS. Once a chapter
/// decompressed this many bytes, its further sheets are not read.
const MAX_CHAPTER_CSS_BYTES: u64 = 512 * 1024 * 1024;

/// The most bytes that the reader writes into the image folder of one book
/// (`docs/security.md`), counted with the files that the folder already holds. The
/// images of the whole of the largest real book of `corpus/` are about 17 MB together.
/// Once the folder holds this many bytes, an image that is not in it yet gives no image
/// block.
const MAX_BOOK_IMAGE_BYTES: u64 = 4 * 1024 * 1024 * 1024;

/// The most files that the reader writes into the image folder of one book
/// (`docs/security.md`), counted with the files that the folder already holds. A file
/// takes at least one block of the disk (4 KiB on ext4 and APFS) whatever its length, so
/// 100,000 images of one pixel took about 410 MB. A comic of 2,000 pages has 2,000 images.
/// Once the folder holds this many files, an image that is not in it yet gives no image
/// block.
const MAX_BOOK_IMAGE_FILES: usize = 10_000;

/// What a read that fails takes from a budget of decompressed bytes. `Epub::read_entry`
/// can decompress up to its own limit of 256 MiB (`MAX_ENTRY_SIZE` of `ryn-formats`)
/// before it gives an error, for an entry that is too large or whose checksum is wrong.
/// A failed read is charged as if it decompressed all of that, so that many references
/// to too-large entries cannot get around the budget (`docs/security.md`).
const FAILED_READ_COST: u64 = 256 * 1024 * 1024;

/// The most steps of work that the render of one chapter spends on the text of its
/// footnotes (`ChapterText::note_within`; one note takes at most 64,000 steps). A real
/// footnote takes about one step for each character, so this is some ten thousand real
/// notes. Without a total, a chapter of many footnote references to one note that uses
/// all of its steps costs the steps of that note once for each reference
/// (`docs/security.md`). Once the steps are spent, a footnote reference shows without the
/// text of its note.
const MAX_CHAPTER_NOTE_STEPS: usize = 16_000_000;

/// The most entries of the table of contents that the reader keeps. A Bible with an
/// entry for each verse has about 31,000. The entries after this many are left out
/// (`docs/security.md`): each entry is resolved and becomes a row of the view.
const MAX_TOC_ENTRIES: usize = 100_000;

pub struct ReaderDoc {
    epub: RefCell<Epub>,
    text: BookText,
    spine: Vec<String>,
    /// The first spine index of each chapter path ([`BookText::chapter_path`]), so that a
    /// lookup does not read the whole spine (`docs/security.md`).
    chapter_indices: HashMap<String, usize>,
    toc: Vec<TocEntry>,
    image_dir: PathBuf,
    /// The image of each resolved path that a chapter asked for: `None` for an entry
    /// that the book does not have or that the reader does not show. An image is then
    /// decompressed once, not once for each reference.
    images: RefCell<HashMap<String, Option<ImageInfo>>>,
    /// The bytes that this doc may still write into `image_dir`, below
    /// [`MAX_BOOK_IMAGE_BYTES`]. `None` until the first write, which counts the files
    /// that the folder already holds.
    write_room: Cell<Option<u64>>,
    /// The files that this doc may still write into `image_dir`, below
    /// [`MAX_BOOK_IMAGE_FILES`]. `None` until the first write, which counts the files that
    /// the folder already holds.
    files_left: Cell<Option<usize>>,
    /// The text of each style sheet that a chapter read, by its resolved path: `None` for a
    /// sheet that does not read. A sheet then decompresses once for the book, not once for
    /// each chapter. The texts hold at most `css::MAX_CSS_BYTES` together; a sheet that does
    /// not fit is read again by each chapter that links it.
    sheets: RefCell<SheetCache>,
    /// The sheet of the style sheets of the last chapter: the next chapter with the same
    /// sheets does not read their CSS again.
    parsed_sheets: css::ParsedSheets,
}

/// The highlights of a chapter that the reader placed
/// ([`ReaderDoc::place_and_find_moved`]).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Placed {
    /// The highlights in the chapter, in the order of their places.
    pub highlights: Vec<PlacedHighlight>,
    /// The highlights that the reader found at another place than their anchor.
    pub moved: Vec<MovedHighlight>,
}

/// A highlight that the reader found at another place than its anchor. The core stores it
/// at that place (`docs/storage.md`, "Highlight anchors").
#[derive(Debug, Clone, PartialEq)]
pub struct MovedHighlight {
    pub id: String,
    /// The anchor that the highlight has.
    pub from: AnnotationAnchor,
    /// The anchor of the place where the reader found it.
    pub to: AnnotationAnchor,
    /// The location of that place, if the book gives one.
    pub location: Option<AnnotationLocation>,
}

/// The style sheets that [`ReaderDoc`] keeps.
#[derive(Default)]
struct SheetCache {
    texts: HashMap<String, Option<String>>,
    bytes: usize,
}

/// The bytes of the files directly in `dir`, or 0 if it cannot be read.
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

/// The count of the files directly in `dir`, or 0 if it cannot be read.
fn folder_files(dir: &Path) -> usize {
    fs::read_dir(dir).map_or(0, |entries| {
        entries
            .filter_map(Result::ok)
            .filter_map(|entry| entry.metadata().ok())
            .filter(fs::Metadata::is_file)
            .count()
    })
}

/// The directory of a path inside the archive, with a final `/`, or empty.
fn directory(path: &str) -> &str {
    path.rfind('/').map_or("", |i| &path[..=i])
}

/// True for an href with a URL scheme, for example `https:` or `mailto:`.
fn leaves_the_book(href: &str) -> bool {
    href.split(['/', '#', '?'])
        .next()
        .is_some_and(|first| first.contains(':'))
}

fn spaced(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The title of an entry of the table of contents, on one line and under the clean text
/// rule (`docs/security.md`, "Clean text"). A title of only such characters is empty, and
/// the entry does not show.
fn label(text: &str) -> String {
    spaced(&ryn_parse::clean::clean_text(text))
}

impl ReaderDoc {
    /// Opens the EPUB at `path`. Images go to `image_dir` when a chapter needs them.
    pub fn open(path: &Path, image_dir: &Path) -> Result<ReaderDoc, FormatError> {
        // The text first: its read of the package file is gone before the book opens, so
        // one parsed package file is in memory at a time (`docs/security.md`).
        let text = BookText::open_for_reading(path)?;
        let epub = Epub::open(path)?;
        let spine = epub.spine_documents();
        let mut chapter_indices = HashMap::new();
        let mut seen = HashSet::new();
        for (i, path) in spine.iter().enumerate() {
            // A path that the spine repeats is looked up once.
            if !seen.insert(path.as_str()) {
                continue;
            }
            if let Some(chapter) = text.chapter_path(path) {
                chapter_indices.entry(chapter.to_owned()).or_insert(i);
            }
        }
        let mut doc = ReaderDoc {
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
        // One open of the book: its package file can take some hundred MB as a tree
        // (`docs/security.md`).
        let toc = doc.read_toc(&mut doc.epub.borrow_mut());
        doc.toc = toc;
        Ok(doc)
    }

    /// The chapter paths in spine order.
    pub fn chapters(&self) -> &[String] {
        &self.spine
    }

    /// The canonical-text length of each chapter, in spine order.
    pub fn chapter_lengths(&self) -> Vec<u32> {
        self.spine
            .iter()
            .map(|p| self.text.chapter(p).map_or(0, |c| c.len() as u32))
            .collect()
    }

    pub fn toc(&self) -> &[TocEntry] {
        &self.toc
    }

    pub fn chapter_text(&self, index: usize) -> Option<&ChapterText> {
        self.text.chapter(self.spine.get(index)?)
    }

    /// The spine index of a chapter path. A path in another Unicode form or ASCII case
    /// matches.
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

    /// The target of a link of the chapter `from`. A link that leaves the book has its
    /// address and the chapter `from`.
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
            footnote: None,
            web: None,
        })
    }

    /// The text of the footnote of a link of the chapter `from`. `steps` holds the steps
    /// of work that the chapter may still spend on its notes ([`MAX_CHAPTER_NOTE_STEPS`]).
    fn footnote(
        &self,
        from: &str,
        href: &str,
        id: Option<&str>,
        steps: &Cell<usize>,
    ) -> Option<String> {
        if steps.get() == 0 {
            return None;
        }
        let (_, path, fragment) = self.target(from, href)?;
        let mut left = steps.get();
        let note = self
            .text
            .chapter(&path)?
            .note_within(&fragment?, id, &mut left);
        steps.set(left);
        note
    }

    fn read(&self, path: &str) -> Option<Vec<u8>> {
        self.epub.borrow_mut().read_entry(path).ok().flatten()
    }

    /// Like [`ReaderDoc::read`], for an entry of at most `limit` bytes, and takes the
    /// decompressed bytes from `budget`. A read that fails takes at least
    /// [`FAILED_READ_COST`]; an entry that the book does not have takes nothing.
    fn read_charged(&self, path: &str, limit: u64, budget: &Cell<u64>) -> Option<Vec<u8>> {
        let mut read = ReadBudget::new(budget.get());
        let result = self
            .epub
            .borrow_mut()
            .read_entry_charged(path, limit, &mut read);
        let (bytes, cost) = match result {
            Ok(Some(bytes)) => (Some(bytes), read.spent()),
            Ok(None) => (None, 0),
            Err(_) => (None, read.spent().max(FAILED_READ_COST)),
        };
        budget.set(budget.get().saturating_sub(cost));
        bytes
    }

    /// The text of the style sheet at `css_path`, from the sheets that the book read
    /// before, else read now with the bytes taken from `budget`. A sheet over
    /// `css::MAX_CSS_BYTES` does not read: a [`css::Stylesheet`] would read no more of it.
    fn style_sheet(&self, css_path: &str, budget: &Cell<u64>) -> Option<String> {
        if let Some(known) = self.sheets.borrow().texts.get(css_path) {
            return known.clone();
        }
        if budget.get() == 0 {
            return None;
        }
        let text = self
            .read_charged(css_path, css::MAX_CSS_BYTES as u64, budget)
            .map(|bytes| ryn_formats::decode_text_file(&bytes));
        let mut sheets = self.sheets.borrow_mut();
        let size = text.as_ref().map_or(0, String::len);
        if sheets.bytes.saturating_add(size) <= css::MAX_CSS_BYTES {
            sheets.bytes += size;
            sheets.texts.insert(css_path.to_owned(), text.clone());
        }
        text
    }

    /// The image file of `src` in the chapter at `from`. `budget` holds the bytes that
    /// the chapter may still decompress for its images.
    fn image(&self, from: &str, src: &str, budget: &Cell<u64>) -> Option<ImageInfo> {
        if leaves_the_book(src) {
            return None;
        }
        let resolved = ryn_formats::resolve_href(directory(from), src);
        // The cache and the copy in the image folder key on the entry that a read of the
        // path finds, not on the spelling of the reference: the spellings of one entry in
        // other ASCII cases are one image, read and written once (`docs/security.md`).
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
            // Not asked for yet, or its file in the image folder is gone.
            _ => {}
        }
        if budget.get() == 0 {
            return None;
        }
        let Some(bytes) = self.read_charged(&path, MAX_IMAGE_SIZE as u64, budget) else {
            self.images.borrow_mut().insert(path, None);
            return None;
        };
        // Only an image goes into the image folder: bytes that are no image would take
        // the disk for nothing. An image that takes more than
        // `ryn_formats::MAX_DECODED_IMAGE_BYTES` when it decodes does not go there either:
        // the window would decode it (`docs/security.md`). An SVG image goes there only
        // under a name of an SVG file, and if it passes the check of an SVG image: the
        // window draws it with resvg (`image::drawable`). A raster image goes there only
        // as the format that its name gives, and if all the frames that the window decodes
        // take at most `MAX_DECODED_IMAGE_BYTES` (`ryn_formats::raster::book_image_shows`).
        let drawable = (bytes.len() <= MAX_IMAGE_SIZE
            && image::is_image(&bytes)
            && !ryn_formats::image_too_large(&bytes)
            && ryn_formats::raster::book_image_shows(&path, &bytes))
        .then(|| image::drawable(&path, &bytes))
        .flatten();
        let (bytes, (width, height)) = match drawable {
            None => {
                self.images.borrow_mut().insert(path, None);
                return None;
            }
            // The window inflates the colour profile of a PNG and keeps each of its text
            // chunks: a PNG with a profile or many text chunks goes there without them
            // (`ryn_formats::raster::png_for_window`).
            Some(image::Drawable::Picture) => {
                let bytes = ryn_formats::raster::png_for_window(&bytes).unwrap_or(bytes);
                let size = image::dimensions(&bytes).unzip();
                (bytes, size)
            }
            Some(image::Drawable::Svg {
                bytes,
                width,
                height,
            }) => (bytes, (Some(width), Some(height))),
        };
        let name: String = path
            .chars()
            .map(|c| {
                if c.is_alphanumeric() || c == '.' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        let file = self.image_dir.join(name);
        if !file.is_file() {
            let room = self.write_room.get().unwrap_or_else(|| {
                MAX_BOOK_IMAGE_BYTES.saturating_sub(folder_size(&self.image_dir))
            });
            let files_left = self.files_left.get().unwrap_or_else(|| {
                MAX_BOOK_IMAGE_FILES.saturating_sub(folder_files(&self.image_dir))
            });
            let size = bytes.len() as u64;
            if size > room || files_left == 0 {
                // The image folder of the book is full: the room only gets smaller while
                // the doc is open, so the image is not read again.
                self.write_room.set(Some(room));
                self.files_left.set(Some(files_left));
                self.images.borrow_mut().insert(path, None);
                return None;
            }
            self.write_room.set(Some(room - size));
            self.files_left.set(Some(files_left - 1));
            fs::create_dir_all(&self.image_dir).ok()?;
            fs::write(&file, &bytes).ok()?;
        }
        let info = ImageInfo {
            path: file,
            width,
            height,
        };
        self.images.borrow_mut().insert(path, Some(info.clone()));
        Some(info)
    }

    /// The render tree of chapter `index`, without highlights.
    pub fn chapter(&self, index: usize) -> Result<RenderChapter, FormatError> {
        let path = self
            .spine
            .get(index)
            // Not UI text: an error for developers: the reader asks only for a chapter of the book.
            .ok_or_else(|| FormatError::Malformed(format!("no chapter {index}")))?
            .clone();
        // A spine document that is missing or does not read (too large, a wrong checksum)
        // shows as an empty chapter: the other chapters of the book still read.
        // A document whose bytes are another kind of file (a MOBI book named `.xhtml`)
        // shows as an empty chapter too (`is_binary_document`).
        let bytes = self
            .read(&path)
            .filter(|bytes| !ryn_formats::is_binary_document(bytes))
            .unwrap_or_default();
        let html = ryn_formats::decode_text_file(&bytes);
        drop(bytes);
        // Each style sheet is read once for the chapter, whatever the number of links and
        // their spellings (`docs/security.md`).
        // The sheets of a chapter decompress at most MAX_CHAPTER_CSS_BYTES, and a sheet
        // that fails to read counts too.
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
        let note_steps = Cell::new(MAX_CHAPTER_NOTE_STEPS);
        let footnote = |href: &str, id: Option<&str>| self.footnote(&path, href, id, &note_steps);
        let image_budget = Cell::new(MAX_CHAPTER_IMAGE_BYTES);
        let image = |src: &str| self.image(&path, src, &image_budget);
        let resolver = tree::Resolver {
            style_sheet: &style_sheet,
            link: &link,
            footnote: &footnote,
            image: &image,
        };
        let built = tree::build_chapter_with(&html, &resolver, Some(&self.parsed_sheets));
        Ok(RenderChapter {
            index: index as u32,
            length: self.text.chapter(&path).map_or(0, |c| c.len() as u32),
            path,
            blocks: built.blocks,
            highlights: Vec::new(),
            lang: built.lang,
            formulas: built.formulas,
        })
    }

    /// The highlights of chapter `index`, placed by their anchors. `group` holds the
    /// content hashes of the book's file group (the EPUB that the reader opened, and the
    /// original that it was converted from, if any).
    pub fn place_highlights(
        &self,
        index: usize,
        group: &[&str],
        annotations: &[Annotation],
    ) -> Vec<PlacedHighlight> {
        self.place(index, group, None, annotations).highlights
    }

    /// [`ReaderDoc::place_highlights`], with the highlights that the reader found at
    /// another place than their anchor (`ryn_formats::Placement::Found`): a new edition
    /// of the book, or new rules of the canonical text. `hash` is the content hash of the
    /// EPUB that the reader opened: the new anchor names it (`docs/storage.md`, "Highlight
    /// anchors").
    pub fn place_and_find_moved(
        &self,
        index: usize,
        group: &[&str],
        hash: &str,
        annotations: &[Annotation],
    ) -> Placed {
        self.place(index, group, Some(hash), annotations)
    }

    /// The highlights of chapter `index`, and with `hash`, the highlights at a new place.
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

    /// The context (with its footnotes) and the location of a range of chapter `index`:
    /// the same capture as for a Kobo highlight that is anchored in the library EPUB.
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

    /// The title of the table-of-contents entry that holds `offset` of chapter `index`:
    /// the entry with the greatest place at or before it, in any order of the list
    /// ([`ryn_api::toc::current_entry`], as the running head).
    pub fn chapter_title(&self, index: usize, offset: u32) -> Option<String> {
        let chapter = u32::try_from(index).ok()?;
        let entry = ryn_api::toc::current_entry(&self.toc, chapter, offset)?;
        self.toc.get(entry).map(|e| e.title.clone())
    }

    /// A bookmark of `position`, with the path of its chapter and the start of the text that
    /// the page shows at the place (without the readings of ruby and other hidden text).
    /// The bookmark keeps these texts for its row while the book is not laid out, and they
    /// do not change later. The core and the copy of a book that reads offline make them
    /// with this code. `None` for a chapter that the book does not have.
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

    /// The table of contents from the EPUB 3 navigation document, or from the NCX. Without
    /// either, each chapter is an entry.
    fn read_toc(&self, epub: &mut Epub) -> Vec<TocEntry> {
        let mut entries = Vec::new();
        if let Some(nav) = epub.nav_document()
            && let Ok(Some(bytes)) = epub.read_entry(&nav)
        {
            entries = self.resolve_toc(&nav, nav_toc(&ryn_formats::decode_text_file(&bytes)));
        }
        if entries.is_empty()
            && let Some(ncx) = epub.ncx_document()
            && let Ok(Some(bytes)) = epub.read_entry(&ncx)
        {
            entries = self.resolve_toc(&ncx, ncx_toc(&ryn_formats::decode_text_file(&bytes)));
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
        entries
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

/// The start of `text` for a bookmark: at most [`BOOKMARK_TEXT`] characters, on one line,
/// without a word that the end cuts.
fn bookmark_text(text: &str) -> String {
    let line = spaced(text);
    if line.chars().count() <= BOOKMARK_TEXT {
        return line;
    }
    let cut: String = line.chars().take(BOOKMARK_TEXT + 1).collect();
    match cut.rfind(' ') {
        Some(space) => cut[..space].to_owned(),
        None => cut.chars().take(BOOKMARK_TEXT).collect(),
    }
}

fn attribute<'a>(attrs: &'a [(&str, String)], name: &str) -> Option<&'a str> {
    attrs
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case(name))
        .map(|(_, v)| v.trim())
        .filter(|v| !v.is_empty())
}

/// `(href, title, depth)` of each link of the `toc` navigation of an EPUB 3 nav document.
/// A heading without a link (`<li><span>Part One</span><ol>…`, which EPUB 3 allows) is
/// an entry with the target of the first link in its list item, so its chapters stay
/// under it. A heading without a link after it makes no entry.
fn nav_toc(src: &str) -> Vec<(String, String, u32)> {
    let mut out: Vec<(String, String, u32)> = Vec::new();
    let mut nav_depth = 0usize;
    let mut toc_at: Option<usize> = None;
    let mut lists = 0u32;
    let mut link: Option<(String, String)> = None;
    // For each open `li` of the toc: the count of lists at its start, and the index in
    // `out` of its entry: its first link, or its heading without a link, whose target
    // is empty until a link gives it.
    let mut items: Vec<(u32, Option<usize>)> = Vec::new();
    // The text of a `span` heading of the innermost `li`, while it is open.
    let mut heading: Option<String> = None;
    // The entries of the headings that wait for the target of the next link, in order.
    // Each waits once, so the time stays linear (docs/security.md).
    let mut waiting: Vec<usize> = Vec::new();
    for token in Tokenizer::new(src) {
        if out.len() >= MAX_TOC_ENTRIES {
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
                "span"
                    if toc_at.is_some()
                        && !self_closing
                        && link.is_none()
                        && heading.is_none()
                        && items
                            .last()
                            .is_some_and(|(at, entry)| *at == lists && entry.is_none()) =>
                {
                    heading = Some(String::new());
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
                    // A heading without a link after it makes no entry. No entry
                    // follows it, because a link would have given it its target.
                    if let Some((_, Some(entry))) = items.pop()
                        && waiting.last() == Some(&entry)
                    {
                        waiting.pop();
                        out.truncate(entry);
                    }
                }
                "span" => {
                    if let Some(title) = heading.take() {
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
                        // The first link after a heading without a link is its target.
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
                } else if let Some(title) = &mut heading {
                    title.push_str(&text);
                }
            }
            Token::Raw(_) => {}
        }
    }
    out.retain(|(href, ..)| !href.is_empty());
    out
}

/// `(src, title, depth)` of each `navPoint` of an NCX `navMap`.
fn ncx_toc(src: &str) -> Vec<(String, String, u32)> {
    let mut out = Vec::new();
    // For each open navPoint: its title and source, filled as they come.
    let mut open: Vec<(usize, String, Option<String>)> = Vec::new();
    // The navPoints that are open past `MAX_TOC_ENTRIES`: they get no entry and no frame,
    // so the frames stay as few as the entries.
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
                    if skipped > 0 || out.len() >= MAX_TOC_ENTRIES {
                        skipped += 1;
                    } else {
                        // Reserve the entry now, so a parent comes before its children.
                        let depth = bounded_depth(u32::try_from(open.len()).unwrap_or(u32::MAX));
                        out.push((String::new(), String::new(), depth));
                        open.push((out.len() - 1, String::new(), None));
                    }
                }
                "text" if !open.is_empty() && skipped == 0 => in_text = true,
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
                if let Some((_, title, _)) = open.last_mut()
                    && title.is_empty()
                {
                    title.push_str(&text);
                }
            }
            _ => {}
        }
    }
    out.retain(|(src, _, _)| !src.is_empty());
    out
}

// fuzz_api start
/// The parsers that the fuzz targets of `fuzz/` call (`docs/fuzzing.md`, "Fuzzing"). Not an API.
#[doc(hidden)]
pub mod fuzz_api {
    pub use crate::tree::build_chapter as tree_build_chapter;
    pub use crate::tree::{ImageInfo, Resolver};
    pub use ryn_formats::make_anchor;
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
#[path = "lib_image_folder_tests.rs"]
mod lib_image_folder_tests;

#[cfg(test)]
#[path = "lib_png_for_window_tests.rs"]
mod png_for_window_tests;
