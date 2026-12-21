//! The page of Readwyn: each chapter of a book in the view Scroll of the reader, as one
//! long column. `ryn_view::reader::layout` lays it out and `ryn_ui::reader::snapshot` paints
//! it, without a window.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use image::{Rgba, RgbaImage};
use ryn_api::{Inline, LineSpacing, RenderBlock, RenderChapter, TextAlignment, TextBlock};
use ryn_reader::ReaderDoc;
use ryn_ui::reader::snapshot::{self, PageArt, PageLook, PaintMeasure, Pictures, Side};
use ryn_view::reader::layout::{self, LayoutConfig, Need, Paginator, Spaced, Spacing};
use serde::{Deserialize, Serialize};

/// The width of the column of the default settings of the view Scroll, in px
/// (`scroll_geometry` in `crates/ryn-view/src/reader/geometry.rs`).
pub const WIDTH: f32 = 560.0;
/// The default text size of the reader, in px.
pub const FONT_SIZE: f32 = 19.0;
/// The face of the default style, Classic.
pub const FAMILY: &str = "Literata"; // Not UI text: a font family.
/// The height of a page of the layout. The pages of the view Scroll stand edge to edge, so
/// it changes only where the column has a page start.
const PAGE_HEIGHT: f32 = 720.0;
/// The tallest image of a chapter, in px. A longer chapter is cut: its image and the
/// image of the browser end here.
pub const MAX_HEIGHT: u32 = 60_000;

/// The line height of the default settings.
pub fn line_spacing() -> f32 {
    LineSpacing::Normal.factor()
}

/// One line of the column of Readwyn, for the search of a text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ColumnLine {
    pub y: f32,
    pub height: f32,
    pub x: f32,
    pub text: String,
}

/// One block of the render tree, as the tool records it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlockRecord {
    pub kind: String,
    pub offset: u32,
    pub text: String,
    pub align: String,
    pub indent: f32,
    pub margin_left: f32,
    pub before: f32,
    pub after: f32,
    pub scale: f32,
    pub small_caps: bool,
    pub italic: bool,
    pub bold: bool,
}

/// What the tool records of one chapter of Readwyn.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChapterRecord {
    pub index: usize,
    /// The path of the chapter in the book.
    pub path: String,
    pub height: u32,
    /// True if the chapter is longer than [`MAX_HEIGHT`].
    pub cut: bool,
    pub lines: Vec<ColumnLine>,
    /// The images and the rules, as rectangles of the column: `[x, y, width, height]`.
    pub images: Vec<[f32; 4]>,
    pub rules: Vec<[f32; 4]>,
    pub blocks: Vec<BlockRecord>,
}

fn align_name(align: TextAlignment) -> &'static str {
    match align {
        TextAlignment::Start => "start",
        TextAlignment::Center => "center",
        TextAlignment::End => "end",
        TextAlignment::Justify => "justify",
    }
}

fn text_record(kind: &str, block: &TextBlock) -> BlockRecord {
    let mut text = String::new();
    let (mut small_caps, mut italic, mut bold) = (false, false, false);
    for inline in &block.inlines {
        match inline {
            Inline::Text(run) => {
                if text.chars().count() < 80 {
                    text.push_str(&run.text);
                }
                small_caps |= run.style.small_caps;
                italic |= run.style.italic;
                bold |= run.style.bold;
            }
            Inline::LineBreak => text.push('\n'),
        }
    }
    BlockRecord {
        kind: kind.to_owned(),
        offset: block.start().unwrap_or(0),
        text: text.chars().take(80).collect(),
        align: align_name(block.align).to_owned(),
        indent: block.text_indent,
        margin_left: block.margin_left,
        before: block.space_before,
        after: block.space_after,
        scale: block.scale,
        small_caps,
        italic,
        bold,
    }
}

/// The records of the blocks of a chapter: its text blocks, and one record for each
/// image, rule, and table.
pub fn block_records(chapter: &RenderChapter) -> Vec<BlockRecord> {
    let plain = |kind: &str, offset: u32| BlockRecord {
        kind: kind.to_owned(),
        offset,
        text: String::new(),
        align: String::new(),
        indent: 0.0,
        margin_left: 0.0,
        before: 0.0,
        after: 0.0,
        scale: 1.0,
        small_caps: false,
        italic: false,
        bold: false,
    };
    let mut out = Vec::new();
    for block in &chapter.blocks {
        match block {
            RenderBlock::Text(text) => out.push(text_record("text", text)),
            RenderBlock::Image(image) => out.push(plain("image", image.offset)),
            RenderBlock::Rule { offset, .. } => out.push(plain("rule", *offset)),
            RenderBlock::Table { rows, .. } => {
                let offset = rows
                    .iter()
                    .flatten()
                    .flatten()
                    .find_map(TextBlock::start)
                    .unwrap_or(0);
                let mut record = plain("table", offset);
                record.text = format!(
                    "{} rows, {} columns",
                    rows.len(),
                    rows.iter().map(Vec::len).max().unwrap_or(0)
                );
                out.push(record);
                for cell in rows.iter().flatten().flatten() {
                    out.push(text_record("cell", cell));
                }
            }
        }
    }
    out
}

fn look(height: f32) -> PageLook {
    PageLook {
        family: FAMILY.to_owned(),
        spacing: Spacing::NONE,
        folio_family: FAMILY.to_owned(),
        paper: gpui::white(),
        text: gpui::black(),
        link: gpui::rgb(0x2f5fb3).into(),
        rule: gpui::rgb(0x8a857b).into(),
        muted: gpui::rgb(0x8a857b).into(),
        spine: gpui::transparent_black(),
        ribbon: gpui::transparent_black(),
        page_width: WIDTH,
        page_height: height,
        margin_x: 0.0,
        margin_top: 0.0,
        head_top: 0.0,
        head_height: 0.0,
        number_top: 0.0,
        number_height: 0.0,
        scale: 1.0,
    }
}

/// Lays out `chapter` in the column of the view Scroll and paints it. It gives the image
/// of the column and the record of the chapter.
pub fn render_chapter(
    chapter: &RenderChapter,
    measure: &dyn layout::Measure,
    pictures: &Pictures,
) -> (RgbaImage, ChapterRecord) {
    let language = chapter.lang.as_deref().unwrap_or("en");
    let config = LayoutConfig {
        width: WIDTH,
        height: PAGE_HEIGHT,
        font_size: FONT_SIZE,
        line_spacing: line_spacing(),
        hyphenate: layout::hyphenates(Some(language)),
    };
    let mut paginator = Paginator::new(Arc::new(chapter.clone()), config);
    paginator.advance(measure, Need::All, None);
    let pages = paginator.layout().pages;
    let full: f32 = pages.iter().map(|p| p.height).sum();
    let height = (full.ceil() as u32).clamp(1, MAX_HEIGHT);
    let mut column = RgbaImage::from_pixel(WIDTH as u32, height, Rgba([255, 255, 255, 255]));
    let mut record = ChapterRecord {
        index: chapter.index as usize,
        path: chapter.path.clone(),
        height,
        cut: full > MAX_HEIGHT as f32,
        lines: Vec::new(),
        images: Vec::new(),
        rules: Vec::new(),
        blocks: block_records(chapter),
    };
    let mut top = 0.0f32;
    for page in &pages {
        if top >= height as f32 {
            break;
        }
        for line in &page.lines {
            // A gap between two fragments is a space between two words.
            let mut text = String::new();
            let mut end: Option<f32> = None;
            for f in &line.fragments {
                if end.is_some_and(|end| f.x > end + 0.5) {
                    text.push(' ');
                }
                text.push_str(&f.text);
                end = Some(f.x + f.width);
            }
            record.lines.push(ColumnLine {
                y: top + line.top,
                height: line.height,
                x: line.fragments.first().map_or(0.0, |f| f.x),
                text,
            });
        }
        for image in &page.images {
            let r = image.rect;
            record.images.push([r.x, top + r.y, r.width, r.height]);
        }
        for r in &page.rules {
            record.rules.push([r.x, top + r.y, r.width, r.height]);
        }
        if page.height >= 1.0 {
            let art = PageArt {
                page: Some(page),
                marks: &[],
                notes: &[],
                head: None,
                number: None,
                spine: None,
                ribbon: false,
            };
            let bitmap = snapshot::paint(&art, &look(page.height), Side::Front, pictures);
            let y0 = top.round() as u32;
            for y in 0..bitmap.height as u32 {
                if y0 + y >= height {
                    break;
                }
                for x in 0..(bitmap.width as u32).min(WIDTH as u32) {
                    let i = (y as usize * bitmap.width + x as usize) * 4;
                    let b = &bitmap.bytes[i..i + 4];
                    // The pixels are premultiplied: a pixel that the paper covers only in
                    // part (the last row of a page) goes on the white of the column.
                    let white = 255 - b[3];
                    let over = |c: u8| c.saturating_add(white);
                    column.put_pixel(x, y0 + y, Rgba([over(b[2]), over(b[1]), over(b[0]), 255]));
                }
            }
        }
        top += page.height;
    }
    (column, record)
}

/// The record of the chapters of a book that the browser reads: the path of each in the
/// extracted book.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BookRecord {
    pub chapters: Vec<ChapterRecord>,
}

/// Extracts the entries of the EPUB at `epub` into `to`, for the browser. An entry whose
/// name leaves the folder is skipped.
pub fn extract(epub: &Path, to: &Path) -> Result<(), String> {
    let file = fs::File::open(epub).map_err(|e| format!("{}: {e}", epub.display()))?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let Some(name) = entry.enclosed_name() else {
            continue;
        };
        let path = to.join(name);
        if entry.is_dir() {
            fs::create_dir_all(&path).map_err(|e| e.to_string())?;
            continue;
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes).map_err(|e| e.to_string())?;
        fs::write(&path, bytes).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// The height of a crop of [`crop`], in pixels of the column.
const CROP_HEIGHT: u32 = 600;

/// Writes the part of the image of Readwyn of chapter `chapter` (its name, `NNN`) of the
/// book in `out` around the first line that holds `text`: `NNN.crop.png`, at most
/// [`CROP_HEIGHT`] pixels of the column high. A reviewer reads a long chapter in parts.
pub fn crop(out: &Path, chapter: &str, text: &str) -> Result<PathBuf, String> {
    let record: BookRecord = serde_json::from_str(
        &std::fs::read_to_string(out.join("chapters.json")).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let line = record
        .chapters
        .iter()
        .filter(|c| chapter_name(c.index) == chapter)
        .flat_map(|c| &c.lines)
        .find(|l| crate::compare::key(&l.text).contains(&crate::compare::key(text)))
        .ok_or_else(|| format!("no line with {text:?} in chapter {chapter}"))?;
    let image =
        image::open(out.join(format!("{chapter}.readwyn.png"))).map_err(|e| e.to_string())?;
    // The image can be at a scale of the column.
    let scale = image.width() as f32 / WIDTH;
    let top = ((line.y - CROP_HEIGHT as f32 / 3.0).max(0.0) * scale) as u32;
    let height = ((CROP_HEIGHT as f32 * scale) as u32).min(image.height().saturating_sub(top));
    let part = image.crop_imm(0, top, image.width(), height.max(1));
    let path = out.join(format!("{chapter}.crop.png"));
    part.save(&path).map_err(|e| e.to_string())?;
    Ok(path)
}

pub fn chapter_name(index: usize) -> String {
    format!("{index:03}")
}

/// Renders each chapter of the book at `epub` into `out`: `NNN.readwyn.png` and
/// `chapters.json`, and extracts the book into `out/epub/` for the browser.
pub fn render_book(epub: &Path, out: &Path) -> Result<(), String> {
    fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let source = out.join("epub");
    if !source.exists() {
        extract(epub, &source)?;
    }
    let images: PathBuf = out.join("images");
    let doc = ReaderDoc::open(epub, &images).map_err(|e| format!("{}: {e}", epub.display()))?;
    let measure = Spaced::new(PaintMeasure::new(FAMILY), Spacing::NONE);
    let pictures = Pictures::default();
    let mut book = BookRecord {
        chapters: Vec::new(),
    };
    for index in 0..doc.chapters().len() {
        let chapter = match doc.chapter(index) {
            Ok(chapter) => chapter,
            Err(e) => {
                eprintln!("{}: chapter {index}: {e}", epub.display());
                continue;
            }
        };
        let mut chapter = chapter;
        svg_pictures_as_png(&mut chapter);
        let (column, record) = render_chapter(&chapter, &measure, &pictures);
        let png = out.join(format!("{}.readwyn.png", chapter_name(index)));
        column
            .save(&png)
            .map_err(|e| format!("{}: {e}", png.display()))?;
        book.chapters.push(record);
    }
    let json = serde_json::to_string(&book).map_err(|e| e.to_string())?;
    fs::write(out.join("chapters.json"), json).map_err(|e| e.to_string())
}

/// Draws each SVG picture of `chapter` to a PNG beside it, and names the PNG in its
/// place. The window draws an SVG picture with GPUI; the painter of the snapshot decodes
/// only pictures (`ryn_ui::reader::snapshot::Pictures`).
fn svg_pictures_as_png(chapter: &mut RenderChapter) {
    for block in &mut chapter.blocks {
        let RenderBlock::Image(image) = block else {
            continue;
        };
        if image.path.extension().is_none_or(|e| e != "svg") {
            continue;
        }
        let png = image.path.with_extension("svg.png");
        if !png.is_file() {
            let Ok(bytes) = fs::read(&image.path) else {
                continue;
            };
            let Ok(picture) = ryn_formats::svg::svg_to_png(&bytes) else {
                continue;
            };
            if fs::write(&png, picture.png).is_err() {
                continue;
            }
        }
        image.path = png;
    }
}

#[cfg(test)]
#[path = "readwyn_tests.rs"]
mod tests;
