//! Reads what a book holds, for the checks of a conversion: the canonical text, the
//! internal links and the table of contents as text positions, the images and fonts, and
//! the cover.
//!
//! [`original`] reads the original file without the converter's chapter split, cleaning,
//! or EPUB writer; [`epub`] reads an EPUB the way Readwyn reads books. A conversion is
//! right if both give the same result.
//!
//! A text position is an offset in the canonical text of the whole book: the canonical
//! texts of the documents with text, in reading order, joined by one space. A position
//! that falls on a space (a block boundary or the end of a chapter) counts as the position
//! of the next character.

use std::collections::HashMap;
use std::io::Read;
use std::path::Path;

use ryn_formats::{ChapterText, Token, Tokenizer, decode_text_file, local_name};
use ryn_parse::{escape, percent};

use crate::ConvertError;
use crate::html::xml_text;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Inspection {
    /// The canonical text of the whole book.
    pub text: String,
    /// The canonical text of each document with text, by path (for formats whose
    /// documents carry over one to one).
    pub chapters: Vec<(String, String)>,
    /// Each internal link: the position of its text and the position of its target.
    pub links: Vec<(usize, usize)>,
    /// Each table-of-contents entry, in order: its label and its position.
    pub toc: Vec<(String, usize)>,
    pub images: Vec<Vec<u8>>,
    pub fonts: Vec<Vec<u8>>,
    pub cover: Option<Vec<u8>>,
}

/// Moves a position on a space to the next character.
pub fn normalize(text: &[char], position: usize) -> usize {
    if text.get(position) == Some(&' ') {
        position + 1
    } else {
        position
    }
}

/// Rewrites start tags with `f`, which gets the local name and the attributes and returns
/// new attributes if the tag changes.
pub(crate) type TagRewrite<'f> =
    &'f mut dyn FnMut(&str, &[(&str, String)]) -> Option<Vec<(String, String)>>;

pub(crate) fn rewrite_tags(html: &str, f: TagRewrite<'_>) -> String {
    let mut out = String::with_capacity(html.len() + 1024);
    let mut tokens = Tokenizer::new(html);
    let mut last = 0;
    while let Some(token) = tokens.next() {
        let range = tokens.token_range();
        if let Token::Start {
            name,
            attrs,
            self_closing,
        } = &token
            && let Some(new) = f(&local_name(name), attrs)
        {
            out.push_str(&html[last..range.start]);
            out.push('<');
            out.push_str(name);
            for (n, v) in new {
                out.push(' ');
                out.push_str(&n);
                out.push_str("=\"");
                escape::write_attr(&v, &mut out);
                out.push('"');
            }
            out.push_str(if *self_closing { "/>" } else { ">" });
            last = range.end;
        }
    }
    out.push_str(&html[last..]);
    out
}

/// The canonical text of one HTML document with links and named targets: `filepos`
/// becomes an `href` to the converter's anchor, and the `name` of an `a` becomes its ID.
fn mobi_document(html: &str) -> ChapterText {
    let html = rewrite_tags(&xml_text(html), &mut |name, attrs| {
        let has = |n: &str| attrs.iter().any(|(a, _)| a.eq_ignore_ascii_case(n));
        let changes = has("filepos") || (name == "a" && has("name") && !has("id"));
        if !changes {
            return None;
        }
        Some(
            attrs
                .iter()
                .map(|(a, v)| {
                    let lower = a.to_ascii_lowercase();
                    if lower == "filepos" {
                        let n = v
                            .trim()
                            .trim_matches(['"', '\''])
                            .parse::<usize>()
                            .unwrap_or(0);
                        ("href".to_owned(), format!("#{}{n}", crate::mobi6::ANCHOR))
                    } else if lower == "name" && name == "a" && !has("id") {
                        ("id".to_owned(), v.clone())
                    } else {
                        ((*a).to_owned(), v.clone())
                    }
                })
                .collect(),
        )
    });
    ChapterText::parse(&html)
}

/// Positions of the links and the targets of one document whose links name IDs of the
/// same document.
fn links_in(chapter: &ChapterText, chars: &[char]) -> Vec<(usize, usize)> {
    chapter
        .links()
        .iter()
        .filter_map(|link| {
            let id = link.href.strip_prefix('#')?;
            let target = chapter.element(&percent::decode(id))?.start;
            Some((normalize(chars, link.range.start), normalize(chars, target)))
        })
        .collect()
}

pub fn original(bytes: &[u8]) -> Result<Inspection, ConvertError> {
    use crate::SourceKind;
    match crate::classify(bytes)? {
        SourceKind::PalmDoc => {
            let pdb = crate::pdb::Pdb::parse(bytes)?;
            let section = crate::mobi::Section::new(&pdb, 0, pdb.record_count())?;
            palmdoc(&section)
        }
        SourceKind::Mobi(_) => {
            let pdb = crate::pdb::Pdb::parse(bytes)?;
            let section = crate::mobi::Section::new(&pdb, 0, pdb.record_count())?;
            mobi(&section)
        }
        SourceKind::Epub2(_) | SourceKind::Oeb(_) | SourceKind::Epub3 => package(bytes, true),
        SourceKind::Azw3 => {
            let pdb = crate::pdb::Pdb::parse(bytes)?;
            let section = crate::mobi::Section::new(&pdb, 0, pdb.record_count())?;
            kf8(&section)
        }
        SourceKind::Combo => {
            let pdb = crate::pdb::Pdb::parse(bytes)?;
            let boundary = pdb
                .boundary()
                // Not UI text: a detail of the converter, for developers.
                .ok_or_else(|| ConvertError::corrupt("a combo file has no boundary record"))?;
            let section = crate::mobi::Section::new(&pdb, boundary + 1, pdb.record_count())?;
            kf8(&section)
        }
        SourceKind::Pdf => Err(ConvertError::Unsupported(
            // Not UI text: a detail of the converter, for developers.
            "a PDF has no canonical text of its own".into(),
        )),
    }
}

pub(crate) fn mobi(section: &crate::mobi::Section) -> Result<Inspection, ConvertError> {
    mobi_with(section, crate::mobi6::read_ncx(section).unwrap_or_default())
}

pub(crate) fn mobi_with(
    section: &crate::mobi::Section,
    ncx: Vec<crate::mobi6::NcxEntry>,
) -> Result<Inspection, ConvertError> {
    use crate::mobi6::{ANCHOR, filepos_targets, insert_anchors};
    let text = section.text()?;
    let mut targets = filepos_targets(&text);
    targets.extend(ncx.iter().map(|e| e.offset));
    let html = section.decode(&insert_anchors(&text, &targets));
    let chapter = mobi_document(&html);
    let chars: Vec<char> = chapter.text().chars().collect();
    let links = links_in(&chapter, &chars);
    let toc = ncx
        .iter()
        .filter_map(|e| {
            let position = chapter.element(&format!("{ANCHOR}{}", e.offset))?.start;
            Some((e.label.clone(), normalize(&chars, position)))
        })
        .collect();
    let mut inspection = Inspection {
        text: chapter.text(),
        chapters: Vec::new(),
        links,
        toc,
        ..Inspection::default()
    };
    let first = section
        .header
        .mobi
        .as_ref()
        .map(|m| m.first_image)
        .filter(|&f| f != crate::mobi::NO_INDEX && f != 0)
        .map(|f| section.base + f as usize);
    if let Some(first) = first {
        let images = crate::book::image_records(section, first);
        inspection.cover = [201, 202].into_iter().find_map(|kind| {
            let offset = section.header.exth_u32(kind)? as usize;
            images
                .iter()
                .find(|(i, _)| *i == offset + 1)
                .map(|(_, b)| b.to_vec())
        });
        inspection.images = images.into_iter().map(|(_, b)| b.to_vec()).collect();
    }
    Ok(inspection)
}

/// Reads a KF8 book: the assembled parts, with `kindle:pos` links as links to anchors.
pub(crate) fn kf8(section: &crate::mobi::Section) -> Result<Inspection, ConvertError> {
    use crate::kf8::{ANCHOR, ResourceFile, base32, parts_for_inspection, resource_files};
    let (assembled, ncx, marked) = parts_for_inspection(section)?;
    let mut chapters = Vec::new();
    for (i, html) in marked.iter().enumerate() {
        let html = section.decode(html);
        let html = rewrite_tags(&xml_text(&html), &mut |_, attrs| {
            let pos = attrs.iter().position(|(a, v)| {
                a.eq_ignore_ascii_case("href") && v.trim_start().starts_with("kindle:pos:")
            })?;
            let v = attrs[pos].1.trim();
            let rest = v.strip_prefix("kindle:pos:fid:")?;
            let (fid, off) = rest.split_once(":off:")?;
            let off: String = off
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric())
                .collect();
            let p = assembled.position(base32(fid)?, base32(&off)?)?;
            let mut out: Vec<(String, String)> = attrs
                .iter()
                .map(|(a, v)| ((*a).to_owned(), v.clone()))
                .collect();
            out[pos].1 = format!("#{ANCHOR}{p}");
            Some(out)
        });
        // Not UI text: a name or a key inside the converted book file.
        chapters.push((format!("part{i:04}"), ChapterText::parse(&html)));
    }
    let mut text = String::new();
    let mut starts = Vec::new();
    for (_, c) in &chapters {
        if c.is_empty() {
            starts.push(text.chars().count() + usize::from(!text.is_empty()));
            continue;
        }
        if !text.is_empty() {
            text.push(' ');
        }
        starts.push(text.chars().count());
        text.push_str(&c.text());
    }
    let chars: Vec<char> = text.chars().collect();
    let find = |id: &str| -> Option<usize> {
        chapters.iter().enumerate().find_map(|(i, (_, c))| {
            c.element(id)
                .map(|r| normalize(&chars, starts[i] + r.start))
        })
    };
    let mut links = Vec::new();
    for (i, (_, c)) in chapters.iter().enumerate() {
        for link in c.links() {
            let Some(id) = link.href.strip_prefix('#') else {
                continue;
            };
            let target = match c.element(id) {
                Some(r) => Some(normalize(&chars, starts[i] + r.start)),
                None => find(id),
            };
            if let Some(t) = target {
                links.push((normalize(&chars, starts[i] + link.range.start), t));
            }
        }
    }
    let toc = ncx
        .iter()
        .filter_map(|e| Some((e.label.clone(), find(&format!("{ANCHOR}{}", e.position))?)))
        .collect();
    let files = resource_files(section);
    let cover = [201, 202].into_iter().find_map(|kind| {
        let offset = section.header.exth_u32(kind)? as usize;
        files.iter().find_map(|(n, f)| match f {
            ResourceFile::Image(b) if *n == offset + 1 => Some(b.clone()),
            _ => None,
        })
    });
    let mut images = Vec::new();
    let mut fonts = Vec::new();
    for (_, f) in files {
        match f {
            ResourceFile::Image(b) => images.push(b),
            ResourceFile::Font(b) => fonts.push(b),
        }
    }
    Ok(Inspection {
        text,
        chapters: chapters
            .iter()
            .filter(|(_, c)| !c.is_empty())
            .map(|(p, c)| (p.clone(), c.text()))
            .collect(),
        links,
        toc,
        images,
        fonts,
        cover,
    })
}

/// Reads a PalmDOC book: the text as one paragraph, and the bookmarks.
pub(crate) fn palmdoc(section: &crate::mobi::Section) -> Result<Inspection, ConvertError> {
    let decoded = crate::palmdoc::text(section)?;
    if crate::palmdoc::is_html(&decoded) {
        return mobi_with(section, crate::palmdoc::bookmark_entries(section));
    }
    let text: Vec<char> = decoded.chars().collect();
    let marks = crate::palmdoc::bookmarks(section);
    let mut html = String::from("<p>");
    let mut buffer = String::new();
    for i in 0..=text.len() {
        for (k, m) in marks.iter().enumerate() {
            if m.offset.min(text.len()) == i {
                html.push_str(&format!("<a id=\"bookmark{k}\"></a>"));
            }
        }
        if let Some(&c) = text.get(i) {
            buffer.clear();
            buffer.push(c);
            escape::write_text(&xml_text(&buffer), &mut html);
        }
    }
    html.push_str("</p>");
    let chapter = ChapterText::parse(&html);
    let chars: Vec<char> = chapter.text().chars().collect();
    let toc = marks
        .iter()
        .enumerate()
        .filter_map(|(k, m)| {
            // Not UI text: a name or a key inside the converted book file.
            let p = chapter.element(&format!("bookmark{k}"))?.start;
            Some((m.name.clone(), normalize(&chars, p)))
        })
        .collect();
    Ok(Inspection {
        text: chapter.text(),
        toc,
        ..Inspection::default()
    })
}

/// A file of an EPUB, read by its full path.
struct Archive {
    /// The first entry of each name counts (`ryn_formats::open_zip`).
    zip: zip::ZipArchive<ryn_formats::FirstEntries<std::io::Cursor<Vec<u8>>>>,
}

impl Archive {
    fn read(&mut self, name: &str) -> Option<Vec<u8>> {
        let mut file = self.zip.by_name(name).ok()?;
        // A symbolic link is no file of the book (`docs/security.md`, "Files from outside").
        if ryn_formats::is_link_entry(&file) {
            return None;
        }
        let mut out = Vec::new();
        file.read_to_end(&mut out).ok()?;
        Some(out)
    }
}

struct ManifestItem {
    id: String,
    href: String,
    media_type: String,
    properties: String,
}

fn directory(path: &str) -> &str {
    path.rfind('/').map_or("", |i| &path[..=i])
}

fn attr<'a>(attrs: &'a [(&str, String)], name: &str) -> Option<&'a str> {
    attrs
        .iter()
        .find(|(n, _)| local_name(n) == name)
        .map(|(_, v)| v.as_str())
}

/// Reads an EPUB file the way Readwyn reads books.
pub fn epub(path: &Path) -> Result<Inspection, ConvertError> {
    package(&std::fs::read(path)?, false)
}

/// The block structure of a book, as text positions of [`Inspection::text`].
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Structure {
    pub inspection: Inspection,
    /// The positions where a new block (paragraph) starts: each start or end of a block
    /// element, and each start of a document, except at the start of the text.
    pub breaks: Vec<usize>,
    /// Each heading (`h1` to `h6`): its level and its text range.
    pub headings: Vec<(u8, std::ops::Range<usize>)>,
}

pub fn epub_structure(bytes: &[u8]) -> Result<Structure, ConvertError> {
    let inspection = package(bytes, false)?;
    let mut structure = Structure::default();
    let chars: Vec<char> = inspection.text.chars().collect();
    let (mut breaks, mut headings) = (std::collections::BTreeSet::new(), Vec::new());
    for (start, html) in chapter_offsets(bytes, &inspection)? {
        if start > 0 {
            breaks.insert(normalize(&chars, start));
        }
        let mut open: Vec<(u8, usize)> = Vec::new();
        ryn_formats::walk(&html, &mut |event| match event {
            ryn_formats::WalkEvent::Open {
                name,
                position,
                in_head: false,
                ..
            } => {
                let name = local_name(name);
                if crate::html::is_block(&name) {
                    breaks.insert(normalize(&chars, start + position));
                }
                if let Some(level) = heading_level(&name) {
                    open.push((level, start + position));
                }
            }
            ryn_formats::WalkEvent::Close { name, position } => {
                let name = local_name(name);
                if crate::html::is_block(&name) {
                    breaks.insert(normalize(&chars, start + position));
                }
                if let Some(level) = heading_level(&name)
                    && let Some(i) = open.iter().rposition(|(l, _)| *l == level)
                {
                    let (_, from) = open.remove(i);
                    headings.push((level, normalize(&chars, from)..start + position));
                }
            }
            _ => {}
        });
    }
    breaks.retain(|&b| b > 0 && b < chars.len());
    headings.sort_by_key(|(_, r)| (r.start, r.end));
    structure.breaks = breaks.into_iter().collect();
    structure.headings = headings;
    structure.inspection = inspection;
    Ok(structure)
}

fn heading_level(name: &str) -> Option<u8> {
    match name {
        "h1" => Some(1),
        "h2" => Some(2),
        "h3" => Some(3),
        "h4" => Some(4),
        "h5" => Some(5),
        "h6" => Some(6),
        _ => None,
    }
}

/// The documents with text of a package in reading order, each with the position of
/// its first character in the text of the inspection.
fn chapter_offsets(
    bytes: &[u8],
    inspection: &Inspection,
) -> Result<Vec<(usize, String)>, ConvertError> {
    let zip = ryn_formats::open_zip(std::io::Cursor::new(bytes.to_vec()))
        // Not UI text: a detail of the converter, for developers.
        .map_err(|e| ConvertError::corrupt(format!("ZIP: {e}")))?;
    let mut archive = Archive { zip };
    let mut out = Vec::new();
    let mut offset = 0;
    for (path, text) in &inspection.chapters {
        let html = archive
            .read(path)
            .map(|b| decode_text_file(&b))
            .unwrap_or_default();
        out.push((offset, html));
        offset += text.chars().count() + 1;
    }
    Ok(out)
}

/// Reads an EPUB or OEB package. For an original file (`original`), the characters that
/// XML cannot hold are not text, and an OEB package without an NCX takes its table of
/// contents from the page that its guide names.
pub(crate) fn package(bytes: &[u8], original: bool) -> Result<Inspection, ConvertError> {
    let zip = ryn_formats::open_zip(std::io::Cursor::new(bytes.to_vec()))
        // Not UI text: a detail of the converter, for developers.
        .map_err(|e| ConvertError::corrupt(format!("ZIP: {e}")))?;
    let mut archive = Archive { zip };
    let files = crate::opf::read_zip(bytes)?;
    let opf_path =
        // Not UI text: a detail of the converter, for developers.
        crate::opf::opf_path(&files).ok_or_else(|| ConvertError::corrupt("no package file"))?;
    let opf = decode_text_file(
        &archive
            .read(&opf_path)
            // Not UI text: a detail of the converter, for developers.
            .ok_or_else(|| ConvertError::corrupt("no package file"))?,
    );
    let base = directory(&opf_path).to_owned();
    let mut items = Vec::new();
    let mut spine = Vec::new();
    let mut cover_meta = None;
    let mut guide_toc = None;
    for token in Tokenizer::new(&opf) {
        if let Token::Start { name, attrs, .. } = token {
            match local_name(name).as_str() {
                "item" => items.push(ManifestItem {
                    id: attr(&attrs, "id").unwrap_or_default().to_owned(),
                    href: ryn_formats::resolve_href(
                        &base,
                        attr(&attrs, "href").unwrap_or_default(),
                    ),
                    media_type: attr(&attrs, "media-type")
                        .unwrap_or_default()
                        .to_ascii_lowercase(),
                    properties: attr(&attrs, "properties").unwrap_or_default().to_owned(),
                }),
                "itemref" => spine.push(attr(&attrs, "idref").unwrap_or_default().to_owned()),
                "meta" if attr(&attrs, "name") == Some("cover") => {
                    cover_meta = attr(&attrs, "content").map(str::to_owned);
                }
                "reference"
                    if attr(&attrs, "type").is_some_and(|t| t.eq_ignore_ascii_case("toc")) =>
                {
                    guide_toc = attr(&attrs, "href").map(|h| ryn_formats::resolve_href(&base, h));
                }
                _ => {}
            }
        }
    }
    let by_id: HashMap<&str, &ManifestItem> = items.iter().map(|i| (i.id.as_str(), i)).collect();
    let is_document = |i: &ManifestItem| {
        i.media_type.contains("html")
            || i.media_type.contains("oeb1-document")
            || [".xhtml", ".html", ".htm"]
                .iter()
                .any(|x| i.href.to_ascii_lowercase().ends_with(x))
    };
    let spine_paths: Vec<String> = spine
        .iter()
        .filter_map(|id| by_id.get(id.as_str()))
        .filter(|i| is_document(i))
        .map(|i| i.href.clone())
        .collect();

    let read_doc = |archive: &mut Archive, path: &str| -> String {
        let html = archive
            .read(path)
            .or_else(|| {
                let actual = files.keys().find(|k| k.eq_ignore_ascii_case(path))?;
                archive.read(actual)
            })
            .map(|b| decode_text_file(&b))
            .unwrap_or_default();
        if original { xml_text(&html) } else { html }
    };
    let mut chapters: Vec<(String, ChapterText)> = Vec::new();
    for path in &spine_paths {
        let html = read_doc(&mut archive, path);
        chapters.push((path.clone(), ChapterText::parse(&html)));
    }
    let mut offsets: HashMap<String, usize> = HashMap::new();
    let mut text = String::new();
    for (path, chapter) in &chapters {
        if offsets.contains_key(path) {
            continue;
        }
        if chapter.is_empty() {
            offsets.insert(
                path.clone(),
                text.chars().count() + usize::from(!text.is_empty()),
            );
            continue;
        }
        if !text.is_empty() {
            text.push(' ');
        }
        offsets.insert(path.clone(), text.chars().count());
        text.push_str(&chapter.text());
    }
    let chars: Vec<char> = text.chars().collect();
    let position_of = |path: &str, fragment: Option<&str>| -> Option<usize> {
        let (_, chapter) = chapters
            .iter()
            .find(|(p, _)| p == path || p.eq_ignore_ascii_case(path))?;
        let start = *offsets.get(path).or_else(|| {
            offsets
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(path))
                .map(|(_, v)| v)
        })?;
        // A fragment that the document does not have goes to the start of the
        // document, as in a reading system.
        let inner = fragment
            .and_then(|id| chapter.element(id))
            .map_or(0, |r| r.start);
        Some(normalize(&chars, start + inner))
    };
    let resolve = |from: &str, href: &str| -> Option<(String, Option<String>)> {
        let href = href.trim();
        let lower = href.to_ascii_lowercase();
        if href.contains("://") || lower.starts_with("mailto:") || lower.starts_with("data:") {
            return None;
        }
        let (file, fragment) = match href.split_once('#') {
            Some((f, frag)) => (f, Some(percent::decode(frag))),
            None => (href, None),
        };
        let path = if file.is_empty() {
            from.to_owned()
        } else {
            ryn_formats::resolve_href(directory(from), file)
        };
        Some((path, fragment.filter(|f| !f.is_empty())))
    };

    let mut links = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for (path, chapter) in &chapters {
        if !seen.insert(path.clone()) {
            continue;
        }
        let start = offsets[path];
        for link in chapter.links() {
            let Some((target, fragment)) = resolve(path, &link.href) else {
                continue;
            };
            let Some(to) = position_of(&target, fragment.as_deref()) else {
                continue;
            };
            links.push((normalize(&chars, start + link.range.start), to));
        }
    }

    // The table of contents: the navigation document, else the NCX, else (an OEB
    // original) the links of the table-of-contents page.
    let mut toc = Vec::new();
    let nav = items
        .iter()
        .find(|i| i.properties.split_whitespace().any(|p| p == "nav"));
    let ncx = items.iter().find(|i| {
        i.media_type == "application/x-dtbncx+xml" || i.href.to_ascii_lowercase().ends_with(".ncx")
    });
    if let Some(nav) = nav
        && let Some(bytes) = archive.read(&nav.href)
    {
        for (label, href) in nav_toc(&decode_text_file(&bytes)) {
            if let Some((target, fragment)) = resolve(&nav.href, &href)
                && let Some(position) = position_of(&target, fragment.as_deref())
            {
                toc.push((label, position));
            }
        }
    } else if let Some(ncx) = ncx
        && let Some(bytes) = archive.read(&ncx.href)
    {
        for (label, href) in ncx_toc(&decode_text_file(&bytes)) {
            if let Some((target, fragment)) = resolve(&ncx.href, &href)
                && let Some(position) = position_of(&target, fragment.as_deref())
            {
                toc.push((label, position));
            }
        }
    } else if original && let Some(page) = guide_toc {
        let (page_path, _) = page.split_once('#').unwrap_or((page.as_str(), ""));
        let page_path = page_path.to_owned();
        let html = read_doc(&mut archive, &page_path);
        let mut link: Option<(String, String)> = None;
        for token in Tokenizer::new(&html) {
            match token {
                Token::Start { name, attrs, .. } if local_name(name) == "a" => {
                    link = attr(&attrs, "href").map(|h| (String::new(), h.to_owned()));
                }
                Token::End { name } if local_name(name) == "a" => {
                    if let Some((label, href)) = link.take() {
                        let label = spaced(&label);
                        if label.is_empty() {
                            continue;
                        }
                        if let Some((target, fragment)) = resolve(&page_path, &href)
                            && let Some(position) = position_of(&target, fragment.as_deref())
                        {
                            toc.push((label, position));
                        }
                    }
                }
                Token::Text(t) => {
                    if let Some((label, _)) = &mut link {
                        label.push_str(&t);
                    }
                }
                _ => {}
            }
        }
    }

    let mut images = Vec::new();
    let mut fonts = Vec::new();
    let mut cover = None;
    for item in &items {
        let Some(bytes) = archive.read(&item.href) else {
            continue;
        };
        let is_image = (item.media_type.starts_with("image/")
            && item.media_type != "image/svg+xml")
            || ryn_formats::image_extension(&bytes).is_some();
        let is_font = !is_image
            && (item.media_type.contains("font")
                || item.media_type.contains("opentype")
                || item.media_type.contains("truetype")
                || item.media_type.contains("sfnt")
                || crate::epub_out::font_media_type(&bytes).is_some());
        if !is_image && !is_font {
            continue;
        }
        let is_cover = item
            .properties
            .split_whitespace()
            .any(|p| p == "cover-image")
            || cover_meta.as_deref() == Some(item.id.as_str());
        if is_cover && cover.is_none() {
            cover = Some(bytes.clone());
        }
        if is_image {
            images.push(bytes);
        } else {
            fonts.push(bytes);
        }
    }
    let mut seen = std::collections::HashSet::new();
    Ok(Inspection {
        text,
        chapters: chapters
            .iter()
            .filter(|(p, c)| !c.is_empty() && seen.insert(p.clone()))
            .map(|(p, c)| (p.clone(), c.text()))
            .collect(),
        links,
        toc,
        images,
        fonts,
        cover,
    })
}

fn spaced(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The `(label, href)` entries of the `toc` navigation of a navigation document, in
/// order.
pub(crate) fn nav_toc(src: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut toc_depth = None;
    let mut link: Option<(String, String)> = None;
    for token in Tokenizer::new(src) {
        match token {
            Token::Start {
                name,
                attrs,
                self_closing,
            } => {
                let name = local_name(name);
                if name == "nav" && !self_closing {
                    depth += 1;
                    let is_toc = attr(&attrs, "type")
                        .is_some_and(|t| t.split_whitespace().any(|t| t == "toc"));
                    if is_toc && toc_depth.is_none() {
                        toc_depth = Some(depth);
                    }
                } else if name == "a"
                    && toc_depth.is_some()
                    && let Some(href) = attr(&attrs, "href")
                {
                    link = Some((String::new(), href.to_owned()));
                }
            }
            Token::End { name } => {
                let name = local_name(name);
                if name == "nav" {
                    if toc_depth == Some(depth) {
                        toc_depth = None;
                    }
                    depth = depth.saturating_sub(1);
                } else if name == "a"
                    && let Some((label, href)) = link.take()
                {
                    out.push((spaced(&label), href));
                }
            }
            Token::Text(t) => {
                if let Some((label, _)) = &mut link {
                    label.push_str(&t);
                }
            }
            Token::Raw(_) => {}
        }
    }
    out
}

/// The `(label, src)` entries of the `navMap` of an NCX, in order.
pub(crate) fn ncx_toc(src: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_map = false;
    let mut in_label = false;
    let mut stack: Vec<usize> = Vec::new();
    for token in Tokenizer::new(src) {
        match token {
            Token::Start {
                name,
                attrs,
                self_closing,
            } => match local_name(name).as_str() {
                "navmap" => in_map = true,
                "navpoint" if in_map && !self_closing => {
                    out.push((String::new(), String::new()));
                    stack.push(out.len() - 1);
                }
                "text" if !stack.is_empty() => in_label = true,
                "content" => {
                    if let Some(&i) = stack.last()
                        && out[i].1.is_empty()
                    {
                        out[i].1 = attr(&attrs, "src").unwrap_or_default().to_owned();
                    }
                }
                _ => {}
            },
            Token::End { name } => match local_name(name).as_str() {
                "navmap" => in_map = false,
                "text" => in_label = false,
                "navpoint" => {
                    stack.pop();
                }
                _ => {}
            },
            Token::Text(t) if in_label => {
                if let Some(&i) = stack.last() {
                    out[i].0.push_str(&t);
                }
            }
            _ => {}
        }
    }
    out.into_iter().map(|(l, s)| (spaced(&l), s)).collect()
}

/// The canonical text of plain text: whitespace runs as one space, trimmed.
pub fn plain_text(text: &str) -> String {
    let mut html = String::from("<p>");
    escape::write_text(&xml_text(text), &mut html);
    html.push_str("</p>");
    ChapterText::parse(&html).text()
}

#[cfg(test)]
#[path = "inspect_tests.rs"]
mod tests;
