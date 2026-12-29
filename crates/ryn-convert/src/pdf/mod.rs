mod bidi;
pub(crate) mod flow;
pub(crate) mod layout;
pub(crate) mod png;

use ryn_api::conversion::ConversionNote;
use ryn_text::text;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use ryn_formats::pdf::{
    Area, Destination, Frame, ImageSource, LinkTarget, OutlineItem, PageLink, PdfDocument,
    PdfImage, PdfPage,
};

use crate::ConvertError;
use crate::book::{Book, Chapter, Resource, uuid_for};
use crate::epub_out::{Dc, Landmark, Metadata, TocEntry};
use crate::html::{Document, Element, Node};
use crate::mobi6::{MAX_LANG_TAG, cut, head_cap};
use crate::parallel::{parallel_map, threads};
use flow::{Block, FlowImage, Kind, Run};
use layout::{Line, Piece, Script};

const COVER_SHARE: f64 = 0.8;
/// In bytes of UTF-8.
const CHAPTER_SIZE: usize = 150_000;
/// Without a limit, a PDF of 100,000 pages that each start with a heading makes 100,000 files, past
/// the limits of the reader.
const MAX_CHAPTERS: usize = 2_000;
// Not UI text: a text of the converted book file, not of the UI.
const STYLE: &str = "\
p { margin: 0; text-indent: 1.2em; }
h1, h2, h3, h4, h5, h6 { text-align: center; }
.ryn-figure { text-align: center; text-indent: 0; margin: 1em 0; }
.ryn-figure img { max-width: 100%; }
.ryn-note { font-size: smaller; text-indent: 0; margin: 0.5em 0; }
.ryn-table td { padding: 0 0.5em; vertical-align: top; }
";
const STYLE_PATH: &str = "styles/pdf.css";

// The budgets of the images: a small hostile PDF can declare thousands of large images with empty
// streams, or a chain of filters that inflates a few bytes into hundreds of megabytes.
// The PDFs of `corpus/pdf/` need at most 288 Mpx in one book, 72 px for each byte of the file, and
// 0.7 bytes for each pixel of a JPEG.

const IMAGE_RUN: usize = 16;
/// The pixels of the largest image that the PDF reader decodes. 16 such images at one time need
/// some GiB.
const MAX_RUN_PIXELS: u64 = 64 << 20;
/// The reader cannot open a book of 100,000 images within its limits. A book of 2,000 scanned pages
/// has 2,000.
const MAX_IMAGE_FILES: usize = 10_000;
// Not UI text: a detail of the converter, for developers.
const OVER_LIMIT: &str = "the images of the PDF are over the limit of one conversion";
const MIN_IMAGE_PIXELS: u64 = 1 << 30;
const IMAGE_PIXELS_PER_BYTE: u64 = 2048;
const MIN_IMAGE_BYTES: u64 = 1 << 30;
const IMAGE_BYTES_PER_BYTE: u64 = 8;
/// The bytes of a CMYK pixel. Data above that counts in the byte budget.
const DATA_BYTES_PER_PIXEL: u64 = 4;

/// The most rectangle tests of the link search of one page. A real index page needs some tens of
/// thousands; a hostile page can hold 500,000 links at one height.
const MAX_LINK_CHECKS: usize = 20_000_000;

pub(crate) struct Converted {
    pub book: Book,
    pub notes: Vec<ryn_api::conversion::ConversionNote>,
}

struct ImageFile {
    path: String,
    bytes: Vec<u8>,
}

pub fn dump_lines(bytes: &[u8], first: usize, last: usize) -> Result<String, ConvertError> {
    use std::fmt::Write;
    let document = PdfDocument::load(bytes).map_err(|e| ConvertError::corrupt(e.to_string()))?;
    let mut out = String::new();
    for (index, page) in document
        .pages(threads())
        .iter()
        .enumerate()
        .take(last.saturating_add(1))
        .skip(first)
    {
        for line in layout::page_lines(&page.content, index) {
            let _ = writeln!(
                out,
                "{index:4} c{} [{:6.1}-{:6.1}] {:7.1} {:5.1} | {}",
                line.column,
                line.x0,
                line.x1,
                line.baseline,
                line.size,
                line.text()
            );
        }
    }
    Ok(out)
}

pub fn is_pdf(bytes: &[u8]) -> bool {
    ryn_formats::pdf::has_header(bytes)
}

pub(crate) fn convert(bytes: &[u8]) -> Result<Converted, ConvertError> {
    std::thread::scope(|scope| {
        let uid = std::thread::Builder::new()
            .spawn_scoped(scope, || uuid_for(bytes))
            .ok();
        let uid = move || match uid {
            Some(uid) => uid
                .join()
                .expect("`uuid_for` only hashes bytes, so it does not panic"),
            None => uuid_for(bytes),
        };
        convert_with(bytes, uid, &ImageLimits::of_file(bytes.len()))
    })
}

fn convert_with(
    bytes: &[u8],
    uid: impl FnOnce() -> String,
    limits: &ImageLimits,
) -> Result<Converted, ConvertError> {
    let document = PdfDocument::load(bytes).map_err(|e| match e {
        ryn_formats::FormatError::Unsupported(m) => ConvertError::Unsupported(m),
        other => ConvertError::corrupt(other.to_string()),
    })?;
    let mut notes = Vec::new();
    let pages = document.pages(threads());
    if pages.is_empty() {
        // Not UI text: a detail of the converter, for developers.
        return Err(ConvertError::corrupt("the PDF has no pages"));
    }

    let links: Vec<LinkTarget> = pages
        .iter()
        .flat_map(|p| p.links.iter().map(|l| l.target.clone()))
        .collect();
    let mut first_links = Vec::with_capacity(pages.len());
    let mut count = 0;
    for page in &pages {
        first_links.push(count);
        count += page.links.len();
    }
    let frames: Vec<Frame> = parallel_map(&pages, |page| layout::frame(&page.content));
    let indices: Vec<usize> = (0..pages.len()).collect();
    let laid_out: Vec<(Vec<Line>, bool)> = parallel_map(&indices, |&index| {
        let page = &pages[index];
        let mut page_lines = layout::page_lines(&page.content, index);
        let linked = link_pieces(
            &mut page_lines,
            &page.links,
            &frames[index],
            first_links[index],
        );
        (page_lines, linked)
    });
    let mut lines: Vec<Vec<Line>> = Vec::with_capacity(laid_out.len());
    for (index, (page_lines, linked)) in laid_out.into_iter().enumerate() {
        if !linked {
            notes.push(ConversionNote::LinksLeftOut {
                page: page_number(index),
            });
        }
        lines.push(page_lines);
    }

    let mut keys: Vec<(usize, ImageSource)> = Vec::new();
    let mut key_index: HashMap<(usize, ImageSource), usize> = HashMap::new();
    let key_of = |page: usize, source: &ImageSource| match source {
        ImageSource::XObject(id) => (usize::MAX, ImageSource::XObject(*id)),
        ImageSource::Inline(i) => (page, ImageSource::Inline(*i)),
    };
    for (index, page) in pages.iter().enumerate() {
        for placed in &page.content.images {
            let key = key_of(index, &placed.source);
            if !key_index.contains_key(&key) {
                key_index.insert(key.clone(), keys.len());
                keys.push((index, placed.source.clone()));
            }
        }
    }
    let decoded = decode_images(&document, &pages, &keys, limits);
    let mut files: Vec<ImageFile> = Vec::new();
    let mut file_of_key: Vec<Option<usize>> = Vec::with_capacity(keys.len());
    let mut over_limit = 0usize;
    for ((page, _), result) in keys.iter().zip(decoded) {
        match result {
            Ok(Picture {
                bytes,
                extension,
                mask_lost,
            }) => {
                let n = files.len() + 1;
                files.push(ImageFile {
                    path: format!("images/image{n:04}.{extension}"),
                    bytes,
                });
                file_of_key.push(Some(n - 1));
                if mask_lost {
                    notes.push(ConversionNote::ImageMaskLeftOut {
                        page: page_number(*page),
                    });
                }
            }
            Err(e) if e == OVER_LIMIT => {
                over_limit += 1;
                file_of_key.push(None);
            }
            Err(e) => {
                // Not UI text: a note of the log for developers.
                log::warn!("an image of page {} did not convert: {e}", page + 1);
                notes.push(ConversionNote::ImageLeftOut {
                    page: page_number(*page),
                });
                file_of_key.push(None);
            }
        }
    }
    if over_limit > 0 {
        notes.push(ConversionNote::ImagesOverLimit {
            count: u32::try_from(over_limit).unwrap_or(u32::MAX),
        });
    }
    let mut flow_images = Vec::new();
    let mut cover: Option<usize> = None;
    for (index, page) in pages.iter().enumerate() {
        for placed in &page.content.images {
            let Some(file) = file_of_key[key_index[&key_of(index, &placed.source)]] else {
                continue;
            };
            let area = (placed.x1 - placed.x0) * (placed.y1 - placed.y0);
            let page_area = page.content.width * page.content.height;
            if index == 0 && cover.is_none() && area >= COVER_SHARE * page_area {
                cover = Some(file);
            }
            let Area { x0, y0, x1, y1 } = frames[index].upright_area(Area {
                x0: placed.x0,
                y0: placed.y0,
                x1: placed.x1,
                y1: placed.y1,
            });
            flow_images.push(FlowImage {
                index: file,
                page: index,
                x0,
                y0,
                x1,
                y1,
            });
        }
    }

    let _ = std::thread::Builder::new().spawn(move || drop(pages));
    let markers = flow::remove_furniture(&mut lines);
    let body = flow::body_size(&lines);
    let mut blocks = flow::blocks(lines, &flow_images, &markers, body);
    let mut shown: HashSet<(usize, usize)> = HashSet::new();
    blocks.retain(|b| match b.kind {
        Kind::Image(i) => shown.insert((b.page, i)),
        _ => true,
    });
    let has_text = blocks.iter().any(|b| {
        !matches!(b.kind, Kind::Image(_))
            && b.lines
                .iter()
                .any(|l| l.text().chars().any(|c| !c.is_whitespace()))
    });
    if !has_text {
        return Err(ConvertError::Unsupported(
            text!("convert-pdf-no-text").into(),
        ));
    }

    let outline = document.outline();
    let block_index = BlockIndex::new(&blocks, frames);
    let mut toc_targets: Vec<TocTarget> = Vec::new();
    collect_toc_targets(&outline, 0, &block_index, &mut toc_targets);
    for target in toc_targets.iter().filter(|t| !t.borrowed) {
        promote_heading(&mut blocks[target.block], &target.title, target.depth);
    }

    let dictionary = flow::dictionary(&blocks);
    let metadata = document.metadata().unwrap_or_default();
    let title = metadata
        .title
        .as_deref()
        .and_then(ryn_parse::clean::clean_value)
        .filter(|t| !t.trim().is_empty())
        .or_else(|| {
            blocks
                .iter()
                .filter(|b| matches!(b.kind, Kind::Heading(_)))
                .map(|b| flow::block_text(b, &dictionary))
                .find(|text| !flow::is_page_number(text))
        })
        // Not UI text: a text of the converted book file, not of the UI.
        .unwrap_or_else(|| "Untitled".to_owned());
    let lang = metadata.languages.first().cloned();

    let mut starts: HashSet<usize> = toc_targets
        .iter()
        .filter(|t| t.depth == 0)
        .map(|t| t.block)
        .collect();
    if starts.is_empty() {
        let top = blocks
            .iter()
            .filter_map(|b| match b.kind {
                Kind::Heading(l) => Some(l),
                _ => None,
            })
            .min();
        if let Some(top) = top {
            starts.extend(
                blocks
                    .iter()
                    .enumerate()
                    .filter(|(_, b)| b.kind == Kind::Heading(top))
                    .map(|(i, _)| i),
            );
        }
    }
    let starts = thin_starts(starts);
    let mut chapter_of = vec![0usize; blocks.len()];
    let mut chapter = 0;
    let mut size = 0;
    let block_sizes = parallel_map(&blocks, |b| -> usize {
        b.lines.iter().map(|l| l.text().len()).sum()
    });
    for (i, (block, block_size)) in blocks.iter().zip(block_sizes).enumerate() {
        if i > 0
            && (starts.contains(&i)
                || size + block_size > CHAPTER_SIZE && block.kind == Kind::Paragraph)
        {
            chapter += 1;
            size = 0;
        }
        size += block_size;
        chapter_of[i] = chapter;
    }
    let chapter_path = |c: usize| format!("text/part{:04}.xhtml", c + 1);
    // Each chapter repeats the title: a title of 1 MiB in 300 chapters makes 300 MiB.
    let cap = head_cap(chapter + 1);
    let head_title = cut(&title, cap).to_owned();
    let head_lang = lang.clone().filter(|l| l.len() <= cap.min(MAX_LANG_TAG));

    let link_blocks: Vec<Option<usize>> = links
        .iter()
        .map(|t| match t {
            LinkTarget::Internal(d) => block_index.block_at(d),
            LinkTarget::Uri(_) => None,
        })
        .collect();
    let mut anchored: HashSet<usize> = toc_targets.iter().map(|t| t.block).collect();
    anchored.extend(link_blocks.iter().flatten().copied());
    if toc_targets.is_empty() {
        anchored.extend(
            blocks
                .iter()
                .enumerate()
                .filter(|(_, b)| matches!(b.kind, Kind::Heading(l) if l <= 2))
                .map(|(i, _)| i),
        );
    }
    let anchor = |block: usize| format!("b{block}");
    let href = |from: usize, block: usize| -> String {
        if chapter_of[block] == from {
            format!("#{}", anchor(block))
        } else {
            // Not UI text: a name or a key inside the converted book file.
            format!("part{:04}.xhtml#{}", chapter_of[block] + 1, anchor(block))
        }
    };

    let mut chapters: Vec<Chapter> = Vec::new();
    let mut nodes: Vec<Node> = Vec::new();
    let mut current = 0;
    let finish = |nodes: Vec<Node>, c: usize, chapters: &mut Vec<Chapter>| {
        chapters.push(Chapter {
            path: chapter_path(c),
            doc: Document {
                title: head_title.clone(),
                lang: head_lang.clone(),
                stylesheets: vec![format!("../{STYLE_PATH}")],
                styles: Vec::new(),
                body_attrs: Vec::new(),
                nodes,
            },
            has_svg: false,
            has_mathml: false,
            linear: true,
        });
    };
    let mut table: Vec<Node> = Vec::new();
    let close_table = |table: &mut Vec<Node>, nodes: &mut Vec<Node>| {
        if !table.is_empty() {
            let mut body = Element::new("tbody");
            body.children = std::mem::take(table);
            let mut t = Element::new("table");
            t.set_attr("class", "ryn-table");
            t.children.push(Node::Element(body));
            nodes.push(Node::Element(t));
        }
    };
    let indices: Vec<usize> = (0..blocks.len()).collect();
    let built = parallel_map(&indices, |&i| {
        let block = &blocks[i];
        let current = chapter_of[i];
        let link = |link: usize| link_href(link, &links, &link_blocks, current, &href);
        if let Some(cells) = table_cells(block) {
            let mut tr = Element::new("tr");
            for cell in &cells {
                let mut td = Element::new("td");
                td.children = run_nodes(flow::runs(cell, &dictionary), &link);
                tr.children.push(Node::Element(td));
            }
            if anchored.contains(&i) {
                tr.set_attr("id", anchor(i));
            }
            return (true, Node::Element(tr));
        }
        let mut element = match block.kind {
            Kind::Image(file) => {
                let mut img = Element::new("img");
                img.set_attr("src", format!("../{}", files[file].path));
                img.set_attr("alt", "");
                let mut div = Element::new("div");
                div.set_attr("class", "ryn-figure");
                div.children.push(Node::Element(img));
                div
            }
            Kind::Heading(level) => {
                let mut h = Element::new(&format!("h{level}"));
                h.children = run_nodes(flow::runs(block, &dictionary), &link);
                h
            }
            Kind::Note => {
                let mut p = Element::new("p");
                p.set_attr("class", "ryn-note");
                p.children = run_nodes(flow::runs(block, &dictionary), &link);
                p
            }
            Kind::Paragraph => {
                let mut p = Element::new("p");
                p.children = run_nodes(flow::runs(block, &dictionary), &link);
                p
            }
        };
        if anchored.contains(&i) {
            element.set_attr("id", anchor(i));
        }
        (false, Node::Element(element))
    });
    for (i, (is_row, node)) in built.into_iter().enumerate() {
        if chapter_of[i] != current {
            close_table(&mut table, &mut nodes);
            finish(std::mem::take(&mut nodes), current, &mut chapters);
            current = chapter_of[i];
        }
        if is_row {
            table.push(node);
            continue;
        }
        close_table(&mut table, &mut nodes);
        nodes.push(node);
    }
    close_table(&mut table, &mut nodes);
    finish(nodes, current, &mut chapters);

    let mut toc: Vec<TocEntry> = Vec::new();
    if !toc_targets.is_empty() {
        let mut stack: Vec<(usize, TocEntry)> = Vec::new();
        for target in &toc_targets {
            let entry = TocEntry {
                label: ryn_parse::clean::clean_value(&target.title)
                    .unwrap_or_else(|| "—".to_owned()),
                href: format!(
                    "{}#{}",
                    chapter_path(chapter_of[target.block]),
                    anchor(target.block)
                ),
                children: Vec::new(),
            };
            while let Some((d, _)) = stack.last() {
                if *d >= target.depth {
                    let (_, done) = stack.pop().expect("`stack.last()` just gave an entry");
                    attach(&mut stack, &mut toc, done);
                } else {
                    break;
                }
            }
            stack.push((target.depth, entry));
        }
        while let Some((_, done)) = stack.pop() {
            attach(&mut stack, &mut toc, done);
        }
    } else {
        for (i, block) in blocks.iter().enumerate() {
            if let Kind::Heading(level) = block.kind
                && level <= 2
            {
                toc.push(TocEntry {
                    label: flow::block_text(block, &dictionary),
                    href: format!("{}#{}", chapter_path(chapter_of[i]), anchor(i)),
                    children: Vec::new(),
                });
            }
        }
    }
    if toc.is_empty() {
        toc.push(TocEntry {
            label: title.clone(),
            href: chapter_path(0),
            children: Vec::new(),
        });
    }

    let mut resources = vec![Resource {
        path: STYLE_PATH.to_owned(),
        bytes: STYLE.as_bytes().to_vec(),
        media_type: Some("text/css".into()),
    }];
    let cover_path = cover.map(|c| files[c].path.clone());
    for file in files {
        resources.push(Resource {
            path: file.path,
            bytes: file.bytes,
            media_type: None,
        });
    }

    let mut dc = vec![Dc::new("title", title.clone())];
    for author in &metadata.authors {
        dc.push(Dc::new("creator", author.clone()).refine("role", "aut", Some("marc:relators")));
    }
    for language in &metadata.languages {
        dc.push(Dc::new("language", language.clone()));
    }
    if let Some(description) = &metadata.description {
        dc.push(Dc::new("description", description.clone()));
    }
    for subject in &metadata.subjects {
        dc.push(Dc::new("subject", subject.clone()));
    }
    if let Some(date) = &metadata.pubdate {
        dc.push(Dc::new("date", date.clone()));
    }
    let book = Book {
        metadata: Metadata {
            uid: uid(),
            dc,
            lang,
            ..Metadata::default()
        },
        chapters,
        resources,
        toc,
        landmarks: vec![Landmark {
            kind: "bodymatter".into(),
            // Not UI text: a text of the converted book file, not of the UI.
            label: "Start".into(),
            href: chapter_path(0),
        }],
        guide: Vec::new(),
        cover: cover_path,
        page_list: Vec::new(),
        page_progression: None,
    };
    let _ = std::thread::Builder::new().spawn(move || drop(blocks));
    Ok(Converted { book, notes })
}

fn link_pieces(lines: &mut [Line], links: &[PageLink], frame: &Frame, first: usize) -> bool {
    link_pieces_within(lines, links, frame, first, MAX_LINK_CHECKS)
}

fn link_pieces_within(
    lines: &mut [Line],
    links: &[PageLink],
    frame: &Frame,
    first: usize,
    most_checks: usize,
) -> bool {
    let mut points: Vec<(f64, Vec<f32>, &mut Piece)> = Vec::new();
    for piece in lines.iter_mut().flat_map(|line| line.pieces.iter_mut()) {
        let starts = std::mem::take(&mut piece.starts);
        let cy = piece.baseline - piece.size * 0.3;
        if !links.is_empty() && !cy.is_nan() {
            points.push((cy, starts, piece));
        }
    }
    points.sort_by(|a, b| a.0.total_cmp(&b.0));
    let areas: Vec<(Area, usize)> = links
        .iter()
        .enumerate()
        .flat_map(|(k, link)| {
            link.areas
                .iter()
                .map(move |&area| (frame.upright_area(area), first + k))
        })
        .filter(|(a, _)| ![a.x0, a.y0, a.x1, a.y1].iter().any(|v| v.is_nan()))
        .collect();
    let mut starts: Vec<(f64, usize)> =
        (0..areas.len()).map(|k| (areas[k].0.y0 - 2.0, k)).collect();
    let mut ends: Vec<(f64, usize)> = (0..areas.len()).map(|k| (areas[k].0.y1 + 2.0, k)).collect();
    starts.sort_by(|a, b| a.0.total_cmp(&b.0));
    ends.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut active: BTreeSet<usize> = BTreeSet::new();
    let (mut next_start, mut next_end) = (0, 0);
    let mut checks = 0usize;
    for (cy, letters, piece) in points {
        while next_start < starts.len() && starts[next_start].0 <= cy {
            let k = starts[next_start].1;
            if cy <= areas[k].0.y1 + 2.0 {
                active.insert(k);
            }
            next_start += 1;
        }
        while next_end < ends.len() && ends[next_end].0 < cy {
            active.remove(&ends[next_end].1);
            next_end += 1;
        }
        if active.is_empty() {
            continue;
        }
        let mut chars = piece.text.char_indices().zip(&letters).peekable();
        let end_of_piece = letters
            .get(piece.text.chars().count())
            .map_or(piece.x1, |&x| f64::from(x));
        while let Some(((start, c), &x0)) = chars.next() {
            if c.is_whitespace() {
                continue;
            }
            let alone = stands_alone(c);
            let mut end = start + c.len_utf8();
            while !alone
                && let Some(((at, c), _)) =
                    chars.next_if(|((_, c), _)| !c.is_whitespace() && !stands_alone(*c))
            {
                end = at + c.len_utf8();
            }
            let x1 = chars.peek().map_or(end_of_piece, |(_, x)| f64::from(**x));
            let cx = (f64::from(x0) + x1) / 2.0;
            // A rectangle often has a border of 1 point: with the margin, it would reach the middle
            // of a comma beside it.
            let margin = if alone { 0.0 } else { 1.0 };
            let mut found = None;
            for &k in &active {
                checks += 1;
                if checks > most_checks {
                    return false;
                }
                let (l, link) = &areas[k];
                if cx >= l.x0 - margin
                    && cx <= l.x1 + margin
                    && cy >= l.y0 - 2.0
                    && cy <= l.y1 + 2.0
                {
                    found = Some(*link);
                    break;
                }
            }
            let Some(link) = found else {
                continue;
            };
            match piece.links.last_mut() {
                Some((part, last))
                    if *last == link && piece.text[part.end..start].trim().is_empty() =>
                {
                    part.end = end;
                }
                _ => piece.links.push((start..end, link)),
            }
        }
    }
    true
}

/// "[12,13]" can hold two links.
fn stands_alone(c: char) -> bool {
    c.is_ascii_punctuation()
        || ('\u{2010}'..='\u{2027}').contains(&c)
        || ryn_text::line_break::breaks_between_characters(c)
}

struct Picture {
    bytes: Vec<u8>,
    extension: &'static str,
    mask_lost: bool,
}

struct DecodedImage {
    file: Result<Picture, String>,
    pixels: u64,
    data_bytes: u64,
}

fn decode_image(document: &PdfDocument, page: &PdfPage, source: &ImageSource) -> DecodedImage {
    let mut spent = 0;
    let image = document.image_counted(page, source, &mut spent);
    let mask_lost = image
        .as_ref()
        .is_ok_and(|image| document.image_lost_its_mask(page, source, image));
    let (file, pixels) = match image {
        Err(e) => (Err(e.to_string()), 0),
        Ok(PdfImage::Jpeg { data, .. }) => (Ok((data, "jpg")), 0),
        Ok(PdfImage::Pixels {
            width,
            height,
            channels,
            data,
        }) => (
            Ok((png::encode(width, height, channels, &data), "png")),
            // An alpha channel came from a mask, which the decoder made too. The mask can be larger
            // than the image.
            if channels % 2 == 0 {
                (u64::from(width) * u64::from(height) * 2).max(document.image_pixels(page, source))
            } else {
                u64::from(width) * u64::from(height)
            },
        ),
        Ok(PdfImage::Indexed {
            width,
            height,
            bits,
            channels,
            palette,
            data,
        }) => (
            Ok((
                png::encode_indexed(width, height, bits, channels, &palette, &data),
                "png",
            )),
            u64::from(width) * u64::from(height),
        ),
    };
    DecodedImage {
        file: file.map(|(bytes, extension)| Picture {
            bytes,
            extension,
            mask_lost,
        }),
        pixels,
        data_bytes: spent.saturating_sub(DATA_BYTES_PER_PIXEL * pixels),
    }
}

struct ImageLimits {
    files: usize,
    pixels: u64,
    bytes: u64,
}

impl ImageLimits {
    fn of_file(size: usize) -> ImageLimits {
        let size = size as u64;
        ImageLimits {
            files: MAX_IMAGE_FILES,
            pixels: MIN_IMAGE_PIXELS.max(IMAGE_PIXELS_PER_BYTE.saturating_mul(size)),
            bytes: MIN_IMAGE_BYTES.max(IMAGE_BYTES_PER_BYTE.saturating_mul(size)),
        }
    }
}

/// The limits apply in the order of the images, so the result does not depend on the number of
/// threads.
fn decode_images(
    document: &PdfDocument,
    pages: &[PdfPage],
    keys: &[(usize, ImageSource)],
    limits: &ImageLimits,
) -> Vec<Result<Picture, String>> {
    let over = || OVER_LIMIT.to_owned();
    let mut pixels = 0u64;
    let mut data_bytes = 0u64;
    let mut kept = 0u64;
    let mut files = 0usize;
    let mut out = Vec::with_capacity(keys.len());
    for run in image_runs(keys, |(page, source)| {
        document.image_pixels(&pages[*page], source)
    }) {
        if pixels >= limits.pixels || data_bytes >= limits.bytes || files >= limits.files {
            out.extend(run.iter().map(|_| Err(over())));
            continue;
        }
        let decoded = parallel_map(run, |(page, source)| {
            decode_image(document, &pages[*page], source)
        });
        for image in decoded {
            pixels = pixels.saturating_add(image.pixels);
            data_bytes = data_bytes.saturating_add(image.data_bytes);
            out.push(match image.file {
                Ok(picture) => {
                    let size = picture.bytes.len() as u64;
                    if kept.saturating_add(size) > limits.bytes || files >= limits.files {
                        Err(over())
                    } else {
                        kept += size;
                        files += 1;
                        Ok(picture)
                    }
                }
                Err(e) => Err(e),
            });
        }
    }
    out
}

fn thin_starts(starts: HashSet<usize>) -> HashSet<usize> {
    if starts.len() <= MAX_CHAPTERS {
        return starts;
    }
    let mut sorted: Vec<usize> = starts.into_iter().collect();
    sorted.sort_unstable();
    let step = sorted.len().div_ceil(MAX_CHAPTERS);
    sorted.into_iter().step_by(step).collect()
}

fn image_runs<T>(keys: &[T], pixels: impl Fn(&T) -> u64) -> Vec<&[T]> {
    let mut runs = Vec::new();
    let mut start = 0;
    let mut declared = 0u64;
    for (index, key) in keys.iter().enumerate() {
        let cost = pixels(key);
        let full = index - start >= IMAGE_RUN || declared.saturating_add(cost) > MAX_RUN_PIXELS;
        if index > start && full {
            runs.push(&keys[start..index]);
            start = index;
            declared = 0;
        }
        declared = declared.saturating_add(cost);
    }
    if start < keys.len() {
        runs.push(&keys[start..]);
    }
    runs
}

fn attach(stack: &mut [(usize, TocEntry)], toc: &mut Vec<TocEntry>, entry: TocEntry) {
    match stack.last_mut() {
        Some((_, parent)) => parent.children.push(entry),
        None => toc.push(entry),
    }
}

fn link_href(
    link: usize,
    links: &[LinkTarget],
    blocks: &[Option<usize>],
    chapter: usize,
    href: &dyn Fn(usize, usize) -> String,
) -> Option<String> {
    match &links[link] {
        LinkTarget::Uri(uri)
            if uri.starts_with("http://")
                || uri.starts_with("https://")
                || uri.starts_with("mailto:") =>
        {
            Some(uri.clone())
        }
        LinkTarget::Uri(_) => None,
        LinkTarget::Internal(_) => blocks[link].map(|b| href(chapter, b)),
    }
}

fn table_cells(block: &Block) -> Option<Vec<Block>> {
    // Not UI text: a detail of the converter, for developers.
    const ONE_CELL: &str = "`cells` starts with one entry and only grows";

    if block.kind != Kind::Paragraph || block.lines.len() != 1 {
        return None;
    }
    let line = &block.lines[0];
    let mut cells: Vec<Vec<layout::Piece>> = vec![Vec::new()];
    let mut end = f64::MIN;
    for piece in &line.pieces {
        if !cells.last().expect(ONE_CELL).is_empty()
            && flow::is_cell_gap(piece.x0 - end, line.size)
            && piece.script == Script::Normal
        {
            cells.push(Vec::new());
        }
        end = end.max(piece.x1);
        cells.last_mut().expect(ONE_CELL).push(piece.clone());
    }
    if cells.len() < 2 {
        return None;
    }
    // An entry of an index or a table of contents: a text and its page number.
    if cells.len() == 2 {
        let last: String = cells[1]
            .iter()
            .map(|p| p.text.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        let last = last.trim();
        if !last.is_empty()
            && last.len() <= 8
            && last
                .chars()
                .all(|c| c.is_ascii_digit() || matches!(c, ',' | '-' | '–' | ' '))
        {
            return None;
        }
    }
    let contents = flow::is_leader_line(&line.text());
    for i in 1..cells.len() {
        let mut next = cells[i].iter().flat_map(|p| p.text.chars());
        let number = next
            .find(|c| c.is_alphanumeric())
            .is_some_and(char::is_numeric);
        if number || (contents && i + 1 == cells.len()) {
            flow::drop_end_leaders(&mut cells[i - 1]);
        }
    }
    Some(
        cells
            .into_iter()
            .map(|mut pieces| {
                pieces[0].space_before = false;
                let mut cell_line = line.clone();
                cell_line.x0 = pieces[0].x0;
                cell_line.x1 = pieces.iter().map(|p| p.x1).fold(f64::MIN, f64::max);
                cell_line.pieces = pieces;
                Block {
                    kind: Kind::Paragraph,
                    lines: vec![cell_line],
                    page: block.page,
                    top: block.top,
                }
            })
            .collect(),
    )
}

fn run_nodes(runs: Vec<Run>, link: &dyn Fn(usize) -> Option<String>) -> Vec<Node> {
    let mut out = Vec::with_capacity(runs.len());
    for run in runs {
        let mut node = Node::Text(run.text);
        let wrap = |name: &str, node: Node| -> Node {
            let mut e = Element::new(name);
            e.children.push(node);
            Node::Element(e)
        };
        if run.mono {
            node = wrap("code", node);
        }
        if run.italic {
            node = wrap("i", node);
        }
        if run.bold {
            node = wrap("b", node);
        }
        match run.script {
            Script::Super => node = wrap("sup", node),
            Script::Sub => node = wrap("sub", node),
            Script::Normal => {}
        }
        if let Some(href) = run.link.and_then(link) {
            let mut a = Element::new("a");
            a.set_attr("href", href);
            a.children.push(node);
            node = Node::Element(a);
        }
        out.push(node);
    }
    out
}

struct BlockIndex {
    frames: Vec<Frame>,
    pages: Vec<(usize, Vec<usize>, Vec<f64>)>,
    first_from: Vec<usize>,
}

impl BlockIndex {
    fn new(blocks: &[Block], frames: Vec<Frame>) -> BlockIndex {
        let mut by_page: BTreeMap<usize, (Vec<usize>, Vec<f64>)> = BTreeMap::new();
        for (i, b) in blocks.iter().enumerate() {
            // The later lines of a paragraph can be on the next page or in the next column.
            let bottom = b
                .lines
                .iter()
                .filter(|l| l.page == b.page)
                .map(|l| l.baseline)
                .reduce(f64::max)
                .unwrap_or(b.top);
            let (indices, reach) = by_page.entry(b.page).or_default();
            let lowest = reach
                .last()
                .copied()
                .unwrap_or(f64::NEG_INFINITY)
                .max(bottom);
            indices.push(i);
            reach.push(lowest);
        }
        let pages: Vec<(usize, Vec<usize>, Vec<f64>)> = by_page
            .into_iter()
            .map(|(page, (indices, reach))| (page, indices, reach))
            .collect();
        let mut first_from = vec![usize::MAX; pages.len()];
        let mut first = usize::MAX;
        for (k, (_, indices, _)) in pages.iter().enumerate().rev() {
            first = first.min(indices.first().copied().unwrap_or(usize::MAX));
            first_from[k] = first;
        }
        BlockIndex {
            frames,
            pages,
            first_from,
        }
    }

    fn block_at(&self, destination: &Destination) -> Option<usize> {
        let k = self
            .pages
            .partition_point(|(page, ..)| *page < destination.page);
        let on_page = self
            .pages
            .get(k)
            .filter(|(page, ..)| *page == destination.page);
        let after = if on_page.is_some() { k + 1 } else { k };
        let next_page = self
            .first_from
            .get(after)
            .copied()
            .filter(|&i| i != usize::MAX);
        let first = on_page.and_then(|(_, indices, _)| indices.first().copied());
        let frame = self
            .frames
            .get(destination.page)
            .copied()
            .unwrap_or_default();
        if let Some(top) = frame.upright_top(destination) {
            let threshold = top - 1.0;
            let below = on_page
                .filter(|_| !threshold.is_nan())
                .and_then(|(_, indices, reach)| {
                    indices
                        .get(reach.partition_point(|&r| r < threshold))
                        .copied()
                });
            // The upper left corner of a page, the place of the whole page, is below the text here.
            let turned = matches!(frame.rotation, 90 | 180);
            return below.or(first.filter(|_| turned)).or(next_page);
        }
        first.or(next_page)
    }
}

struct TocTarget {
    depth: usize,
    title: String,
    block: usize,
    /// The entry has no block of its own: `block` is that of its first descendant with one.
    borrowed: bool,
}

fn collect_toc_targets(
    items: &[OutlineItem],
    depth: usize,
    blocks: &BlockIndex,
    out: &mut Vec<TocTarget>,
) -> Option<usize> {
    let mut first = None;
    for item in items {
        let own = item.destination.as_ref().and_then(|d| blocks.block_at(d));
        let place = out.len();
        let below = collect_toc_targets(&item.children, depth + 1, blocks, out);
        let Some(block) = own.or(below) else {
            continue;
        };
        out.insert(
            place,
            TocTarget {
                depth,
                title: item.title.clone(),
                block,
                borrowed: own.is_none(),
            },
        );
        first = first.or(Some(block));
    }
    first
}

fn promote_heading(block: &mut Block, title: &str, depth: usize) {
    if block.kind != Kind::Paragraph || block.lines.len() > 3 {
        return;
    }
    let key = |t: &str| -> String {
        t.chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect()
    };
    let text = key(&block
        .lines
        .iter()
        .map(Line::text)
        .collect::<Vec<_>>()
        .join(" "));
    let title = key(title);
    if !text.is_empty()
        && !title.is_empty()
        && (text == title || text.starts_with(&title) || title.starts_with(&text))
    {
        block.kind = Kind::Heading((depth + 1).min(6) as u8);
    }
}

#[cfg(test)]
#[path = "mod_huge_coordinates_tests.rs"]
mod huge_coordinates_tests;

#[cfg(test)]
#[path = "mod_jpeg_filter_chain_bomb_tests.rs"]
mod jpeg_filter_chain_bomb_tests;

#[cfg(test)]
#[path = "mod_link_search_tests.rs"]
mod link_search_tests;

#[cfg(test)]
#[path = "mod_dump_lines_panic_tests.rs"]
mod dump_lines_panic_tests;

#[cfg(test)]
#[path = "mod_conversion_limits_tests.rs"]
mod conversion_limits_tests;

fn page_number(index: usize) -> u32 {
    u32::try_from(index + 1).unwrap_or(u32::MAX)
}
