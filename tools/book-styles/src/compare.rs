//! The pairs for the reviewers: for each styled element of a book (a poem, a table, a
//! heading, a centred line, a letter), a crop of the column of Readwyn beside a crop of
//! the column of the browser, and what each side made of its styles.
//!
//! The browser finds the styled elements by their computed styles. The tool finds the same
//! place in the column of Readwyn by the text that follows the start of the element: the
//! letters and digits of the text, without case, so that a line break, a hyphen, and small
//! capitals do not count.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use image::{GenericImage, GenericImageView, Rgba, RgbaImage};
use serde::{Deserialize, Serialize};

use crate::browser::{Element, Page};
use crate::readwyn::{BlockRecord, BookRecord, ChapterRecord, WIDTH, chapter_name};

/// The letters and digits of a text, in lower case.
pub fn key(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// The letters of a search: the first letters of the text after an element.
const SEARCH: usize = 24;
/// The space above and below a styled element in a crop, in px.
const CONTEXT: f32 = 110.0;
/// The tallest crop, in px.
const MAX_CROP: f32 = 1_000.0;
/// The most examples of one kind of element in one book.
const EXAMPLES: usize = 2;
/// The most crops of one book.
const MAX_CROPS: usize = 24;
/// The most crops of one chapter.
const MAX_CHAPTER_CROPS: usize = 6;

const INLINE_TAGS: [&str; 16] = [
    "span", "a", "i", "b", "em", "strong", "cite", "abbr", "small", "big", "sup", "sub", "q", "u",
    "code", "dfn",
];
const STRUCTURE_TAGS: [&str; 18] = [
    "table",
    "hr",
    "img",
    "svg",
    "image",
    "blockquote",
    "figure",
    "aside",
    "header",
    "hgroup",
    "footer",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "pre",
];

/// Why an element of the browser is a styled element, if it is one.
pub fn reasons(element: &Element, parent: Option<&Element>) -> Vec<String> {
    let mut out = Vec::new();
    if !element.shown {
        if !element.raw.is_empty() && parent.is_none_or(|p| p.shown) {
            out.push("hidden by the browser".to_owned());
        }
        return out;
    }
    if STRUCTURE_TAGS.contains(&element.tag.as_str()) {
        out.push(format!("<{}>", element.tag));
    }
    let inline_tag = INLINE_TAGS.contains(&element.tag.as_str());
    if inline_tag && element.display != "inline" {
        out.push(format!("display: {}", element.display));
    }
    if element.display != "inline" && matches!(element.align.as_str(), "center" | "right" | "end") {
        let parent_align = parent.map_or("", |p| p.align.as_str());
        if parent_align != element.align {
            out.push(format!("text-align: {}", element.align));
        }
    }
    if element.indent < -0.5 {
        out.push("hanging indent".to_owned());
    }
    if element.display != "inline" && (element.ml + element.pl > 8.0 || element.mr > 8.0) {
        out.push("side margins".to_owned());
    }
    let parent_caps = parent.map_or("normal", |p| p.caps.as_str());
    if element.caps != "normal" && element.caps != parent_caps {
        out.push(format!("font-variant-caps: {}", element.caps));
    }
    let parent_transform = parent.map_or("none", |p| p.transform.as_str());
    if element.transform != "none" && element.transform != parent_transform {
        out.push(format!("text-transform: {}", element.transform));
    }
    if element.float != "none" && !element.float.is_empty() {
        out.push(format!("float: {}", element.float));
    }
    if (element.bt > 0.0 || element.bb > 0.0) && element.tag != "hr" {
        out.push("border".to_owned());
    }
    if element.space.starts_with("pre") && element.tag != "pre" {
        out.push(format!("white-space: {}", element.space));
    }
    out
}

/// The kind of an element in a book: its tag, its classes, and its `epub:type`.
pub fn signature(element: &Element) -> String {
    let mut classes: Vec<&str> = element.cls.split_whitespace().collect();
    classes.sort_unstable();
    let mut out = element.tag.clone();
    for class in classes {
        out.push('.');
        out.push_str(class);
    }
    if !element.ty.is_empty() {
        out.push_str(&format!("[{}]", element.ty));
    }
    out
}

/// The column of Readwyn as one key, with the line of each letter.
pub struct Column {
    letters: Vec<char>,
    line_of: Vec<usize>,
}

impl Column {
    pub fn new(chapter: &ChapterRecord) -> Column {
        let mut letters = Vec::new();
        let mut line_of = Vec::new();
        for (index, line) in chapter.lines.iter().enumerate() {
            for c in key(&line.text).chars() {
                letters.push(c);
                line_of.push(index);
            }
        }
        Column { letters, line_of }
    }

    /// The line where `text` starts, searched from letter `from` on, then from the start.
    /// It gives the line and the letter after the match.
    pub fn find(&self, text: &str, from: usize) -> Option<(usize, usize)> {
        let wanted: Vec<char> = key(text).chars().take(SEARCH).collect();
        if wanted.len() < 3 {
            return None;
        }
        let search = |start: usize| {
            (start..self.letters.len().saturating_sub(wanted.len() - 1))
                .find(|&at| self.letters[at..at + wanted.len()] == wanted[..])
        };
        let at = search(from.min(self.letters.len())).or_else(|| search(0))?;
        Some((self.line_of[at], at + wanted.len()))
    }
}

/// The block of Readwyn whose text starts with the text of an element, if any.
fn block_for<'a>(blocks: &'a [BlockRecord], text: &str) -> Option<&'a BlockRecord> {
    let wanted: String = key(text).chars().take(SEARCH).collect();
    if wanted.len() < 4 {
        return None;
    }
    blocks.iter().find(|b| {
        let block = key(&b.text);
        block.starts_with(&wanted) || (block.len() >= 8 && wanted.starts_with(&block))
    })
}

/// A band of the column of the browser: its top, its bottom, and its styled elements with
/// their reasons.
type Band<'a> = (f32, f32, Vec<(&'a Element, Vec<String>)>);

/// One crop for the reviewer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Crop {
    /// The PNG of the pair, in `review/`: Readwyn on the left, the browser on the right.
    pub file: String,
    pub chapter: usize,
    pub path: String,
    /// The styled elements of the crop.
    pub elements: Vec<Styled>,
    /// The top of the crop in each column, in px. `None` for Readwyn if the tool did not
    /// find the text in its column.
    pub browser_top: f32,
    pub readwyn_top: Option<f32>,
    /// False if the tool did not find the text of the crop in the column of Readwyn: the
    /// crop of Readwyn is then at the same share of its column.
    pub found: bool,
}

/// A styled element, what the browser computed for it, and the block of Readwyn that
/// starts with its text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Styled {
    pub signature: String,
    pub reasons: Vec<String>,
    pub text: String,
    pub browser: String,
    pub readwyn: Option<String>,
}

fn browser_summary(e: &Element) -> String {
    format!(
        "display {}, align {}, indent {:.0}px, margin-left {:.0}px, padding-left {:.0}px, \
         margin-right {:.0}px, size {:.0}px, caps {}, transform {}, width {:.0}px",
        e.display, e.align, e.indent, e.ml, e.pl, e.mr, e.size, e.caps, e.transform, e.w
    )
}

fn readwyn_summary(b: &BlockRecord) -> String {
    format!(
        "{} block: align {}, indent {:.2}em, margin-left {:.2}em, scale {:.2}, small caps {}",
        b.kind, b.align, b.indent, b.margin_left, b.scale, b.small_caps
    )
}

fn band(image: &RgbaImage, top: f32, height: f32) -> RgbaImage {
    let top = (top.max(0.0) as u32).min(image.height().saturating_sub(1));
    let height = (height as u32).min(image.height() - top).max(1);
    image.view(0, top, image.width(), height).to_image()
}

fn pair(left: Option<&RgbaImage>, right: &RgbaImage) -> RgbaImage {
    let gap = 24;
    let height = right.height().max(left.map_or(0, |l| l.height()));
    let mut out = RgbaImage::from_pixel(2 * WIDTH as u32 + gap, height, Rgba([255, 255, 255, 255]));
    for y in 0..height {
        for x in WIDTH as u32..WIDTH as u32 + gap {
            out.put_pixel(x, y, Rgba([200, 60, 60, 255]));
        }
    }
    if let Some(left) = left {
        let _ = out.copy_from(left, 0, 0);
    }
    let _ = out.copy_from(right, WIDTH as u32 + gap, 0);
    out
}

/// Makes the crops of the book in `out` and writes `review/index.json` and
/// `review/index.md`. It gives the number of crops.
pub fn compare_book(out: &Path) -> Result<usize, String> {
    let book: BookRecord = serde_json::from_str(
        &fs::read_to_string(out.join("chapters.json")).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let review = out.join("review");
    let _ = fs::remove_dir_all(&review);
    fs::create_dir_all(&review).map_err(|e| e.to_string())?;
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut crops = Vec::new();
    for chapter in &book.chapters {
        if crops.len() >= MAX_CROPS {
            break;
        }
        let name = chapter_name(chapter.index);
        let Ok(text) = fs::read_to_string(out.join(format!("{name}.browser.json"))) else {
            continue;
        };
        let page: Page = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        let column = Column::new(chapter);
        let by_index: HashMap<usize, &Element> = page.elements.iter().map(|e| (e.i, e)).collect();
        // The styled elements of the chapter, as bands of the browser column, merged.
        let mut bands: Vec<Band<'_>> = Vec::new();
        for element in &page.elements {
            let parent = by_index.get(&element.p).copied();
            let why = reasons(element, parent);
            if why.is_empty() {
                continue;
            }
            let count = seen.entry(signature(element)).or_insert(0);
            if *count >= EXAMPLES {
                continue;
            }
            *count += 1;
            let (top, bottom) = if element.shown {
                (element.y, element.y + element.h.min(MAX_CROP))
            } else {
                let y = parent.map_or(0.0, |p| p.y);
                (y, y + 40.0)
            };
            match bands.last_mut() {
                Some(last) if top <= last.1 + CONTEXT && bottom - last.0 <= MAX_CROP => {
                    last.1 = last.1.max(bottom);
                    last.2.push((element, why));
                }
                _ => bands.push((top, bottom, vec![(element, why)])),
            }
        }
        if bands.is_empty() {
            continue;
        }
        let browser = image::open(out.join(format!("{name}.browser.png")))
            .map_err(|e| e.to_string())?
            .to_rgba8();
        let readwyn = image::open(out.join(format!("{name}.readwyn.png")))
            .map_err(|e| e.to_string())?
            .to_rgba8();
        let mut cursor = 0;
        for (top, bottom, elements) in bands.into_iter().take(MAX_CHAPTER_CROPS) {
            if crops.len() >= MAX_CROPS {
                break;
            }
            let crop_top = (top - CONTEXT).max(0.0);
            let height = (bottom - top + 2.0 * CONTEXT).min(MAX_CROP + 2.0 * CONTEXT);
            // The place in Readwyn: the line of the first text, less the distance of that
            // text below the top of the crop in the browser.
            let readwyn_top = elements.iter().find_map(|(e, _)| {
                let text = if e.shown { &e.text } else { &e.raw };
                let (line, after) = column.find(text, cursor)?;
                cursor = after;
                let below = e.text_y.unwrap_or(e.y) - crop_top;
                Some((chapter.lines[line].y - below).max(0.0))
            });
            // An element without text (a picture alone) is at the same share of each
            // column.
            let found = readwyn_top.is_some();
            let readwyn_top = readwyn_top.or_else(|| {
                let share = crop_top / browser.height().max(1) as f32;
                Some(share * readwyn.height() as f32)
            });
            let file = format!("{name}-{}.png", crops.len());
            let left = readwyn_top.map(|t| band(&readwyn, t, height * 1.25));
            let right = band(&browser, crop_top, height);
            pair(left.as_ref(), &right)
                .save(review.join(&file))
                .map_err(|e| e.to_string())?;
            crops.push(Crop {
                file,
                chapter: chapter.index,
                path: chapter.path.clone(),
                elements: elements
                    .iter()
                    .map(|(e, why)| {
                        let text = if e.shown { &e.text } else { &e.raw };
                        Styled {
                            signature: signature(e),
                            reasons: why.clone(),
                            text: text.clone(),
                            browser: browser_summary(e),
                            readwyn: block_for(&chapter.blocks, text).map(readwyn_summary),
                        }
                    })
                    .collect(),
                browser_top: crop_top,
                readwyn_top,
                found,
            });
        }
    }
    fs::write(
        review.join("index.json"),
        serde_json::to_string_pretty(&crops).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    fs::write(review.join("index.md"), index_markdown(&crops)).map_err(|e| e.to_string())?;
    Ok(crops.len())
}

fn index_markdown(crops: &[Crop]) -> String {
    let mut text = String::from(
        "# The crops of the book\n\nEach PNG shows Readwyn on the left and the browser on the \
         right, with a red band between them.\n\n",
    );
    for crop in crops {
        text.push_str(&format!(
            "## {} (chapter {}, `{}`)\n\n",
            crop.file, crop.chapter, crop.path
        ));
        if !crop.found {
            text.push_str(
                "The tool did not find this text in the column of Readwyn: the left crop is \
                 at the same share of its column, so it can show another place.\n\n",
            );
        }
        for element in &crop.elements {
            text.push_str(&format!(
                "- `{}`: {}. Text: \"{}\".\n  - Browser: {}.\n  - Readwyn: {}.\n",
                element.signature,
                element.reasons.join(", "),
                element.text,
                element.browser,
                element
                    .readwyn
                    .as_deref()
                    .unwrap_or("no block starts with this text")
            ));
        }
        text.push('\n');
    }
    text
}

#[cfg(test)]
#[path = "compare_tests.rs"]
mod tests;
