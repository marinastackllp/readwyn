//! The structure of a page for a screen reader: the headings with their level, the lists
//! and their items, the tables with their rows and cells, the images with their
//! description, and the passages in another language (`docs/ui/accessibility.md`, "Screen
//! readers").
//!
//! A front end asks for the parts of a page only while a screen reader reads the window,
//! so the reader builds nothing of this without one.

use std::ops::Range;

use ryn_api::{BlockRole, Inline, RenderBlock, RenderChapter, TextBlock};

use super::layout::{Line, Page};

/// What a node of the page is.
#[derive(Debug, Clone, PartialEq)]
pub enum PartRole {
    /// A heading of `level` 1 to 6. `label` is its text on this page.
    Heading {
        level: u8,
        label: String,
    },
    List {
        items: u32,
        ordered: bool,
    },
    /// Item `item` (from 1) of a list of `items` items.
    ListItem {
        item: u32,
        items: u32,
    },
    Table {
        rows: u32,
        columns: u32,
    },
    /// Row `row` of a table, from 0.
    Row {
        row: u32,
    },
    /// The cell of row `row` and column `column`, from 0.
    Cell {
        row: u32,
        column: u32,
        header: bool,
    },
    /// A passage in another language than the language of the book.
    Language(String),
}

/// A part of a page, in reading order. The parts nest: an `Open` starts a node, and the
/// next `Close` at its depth ends it.
#[derive(Debug, Clone, PartialEq)]
pub enum PagePart {
    Open(PartRole),
    Close,
    /// The line of `Page::lines` at this index.
    Line(usize),
    /// The image of `Page::images` at this index. `label` is the description of the
    /// book, `None` if the book gives none. A decoration (an empty description) is no
    /// part.
    Image {
        index: usize,
        label: Option<String>,
    },
}

/// What holds a line: the node of each depth, outermost first, each with the key that
/// tells whether two lines share it.
#[derive(Debug, Clone, PartialEq)]
struct Holder {
    key: (u8, u32, u32, u32),
    role: PartRole,
}

impl Holder {
    /// True if a line with `other` stays in the node of `self`.
    fn same_node(&self, other: &Holder) -> bool {
        self.key == other.key
            && (!matches!(self.role, PartRole::Language(_)) || self.role == other.role)
    }
}

/// Ends the open nodes deeper than `depth`.
fn close_to(parts: &mut Vec<PagePart>, open: &mut Vec<(Holder, usize)>, depth: usize) {
    while open.len() > depth {
        open.pop();
        parts.push(PagePart::Close);
    }
}

/// The language of the page for a screen reader: the language of the chapter (`body`, else
/// `html`), else of the book. A line in two languages takes the language of the page: a word
/// in another language inside an English line ("merci") is not a passage of its own
/// (`line_language`).
pub fn page_language(chapter: &RenderChapter, book: Option<&str>) -> Option<String> {
    chapter
        .lang
        .as_deref()
        .or(book)
        .map(str::to_owned)
        .filter(|l| !l.trim().is_empty())
}

/// True if `a` and `b` name the same language: the case does not matter, and a tag with
/// a region names the language of the tag without it ("en-GB" and "en").
fn same_language(a: &str, b: &str) -> bool {
    let primary = |tag: &str| {
        tag.split(['-', '_'])
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase()
    };
    a.eq_ignore_ascii_case(b) || primary(a) == primary(b)
}

/// The canonical-text range of a text block, if it has text.
fn block_range(block: &TextBlock) -> Option<Range<u32>> {
    let mut range: Option<Range<u32>> = None;
    for inline in &block.inlines {
        if let Inline::Text(run) = inline {
            let end = run.start + run.text.chars().count() as u32;
            range = Some(match range {
                Some(r) => r.start.min(run.start)..r.end.max(end),
                None => run.start..end,
            });
        }
    }
    range
}

/// The canonical-text range of the text block of `chapter` that holds `offset`, also in a
/// cell of a table: the printed note that "Go to the note" reaches
/// (`ReaderFootnoteEnd.dc.html`). `None` if no text block holds it.
pub fn text_block_at(chapter: &RenderChapter, offset: u32) -> Option<Range<u32>> {
    chapter
        .blocks
        .iter()
        .flat_map(text_blocks)
        .filter_map(block_range)
        .find(|range| range.contains(&offset))
}

/// The text blocks of `block`: itself, or the blocks of the cells of a table.
fn text_blocks(block: &RenderBlock) -> Vec<&TextBlock> {
    match block {
        RenderBlock::Text(text) => vec![text],
        RenderBlock::Table { rows, .. } => rows.iter().flatten().flatten().collect(),
        RenderBlock::Image(_) | RenderBlock::Rule { .. } => Vec::new(),
    }
}

/// The canonical-text range of a block of the chapter: its text, or the place of an image
/// or a rule.
pub(crate) fn render_range(block: &RenderBlock) -> Option<Range<u32>> {
    match block {
        RenderBlock::Text(text) => block_range(text),
        RenderBlock::Image(image) => Some(image.offset..image.offset),
        RenderBlock::Rule { offset, .. } => Some(*offset..*offset),
        RenderBlock::Table { rows, .. } => rows
            .iter()
            .flatten()
            .flatten()
            .filter_map(block_range)
            .reduce(|a, b| a.start.min(b.start)..a.end.max(b.end)),
    }
}

/// The canonical-text range of a line: from its first fragment to the end of its last.
fn line_range(line: &Line) -> Option<Range<u32>> {
    let first = line.fragments.first()?;
    let end = line.fragments.iter().map(|f| f.end()).max()?;
    Some(first.start..end)
}

/// A text block of a chapter: the index of its block, the row and the column if it is in a
/// table, and the block.
type Found<'a> = (usize, Option<(usize, usize)>, &'a TextBlock);

/// The text block of the chapter that holds `offset`, from block `from` on, with the
/// index of the block, and the row and the column if it is in a table.
fn find_block(chapter: &RenderChapter, from: usize, offset: u32) -> Option<Found<'_>> {
    for (index, block) in chapter.blocks.iter().enumerate().skip(from) {
        match block {
            RenderBlock::Text(text) => {
                if block_range(text).is_some_and(|r| r.contains(&offset)) {
                    return Some((index, None, text));
                }
            }
            RenderBlock::Table { rows, .. } => {
                for (r, row) in rows.iter().enumerate() {
                    for (c, cell) in row.iter().enumerate() {
                        for text in cell {
                            if block_range(text).is_some_and(|range| range.contains(&offset)) {
                                return Some((index, Some((r, c)), text));
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        if render_range(block).is_some_and(|r| r.start > offset) {
            return None;
        }
    }
    None
}

/// The cell of a table that holds a character of a chapter, for a screen reader.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CellPlace {
    /// The index of the table in the blocks of the chapter.
    pub table: usize,
    /// The row and the column of the cell, from 0.
    pub row: u32,
    pub column: u32,
    /// The text of the header cell of the column, in another row. `None` if the column
    /// has no header cell, or if its text is empty.
    pub header: Option<String>,
}

/// The text of a cell: the text of its blocks, with a space between two blocks.
fn cell_text(cell: &[TextBlock]) -> String {
    let mut text = String::new();
    for block in cell {
        let mut words = String::new();
        for inline in &block.inlines {
            match inline {
                Inline::Text(run) => words.push_str(&run.text),
                Inline::LineBreak => words.push(' '),
            }
        }
        let words = words.trim();
        if !words.is_empty() {
            if !text.is_empty() {
                text.push(' ');
            }
            text.push_str(words);
        }
    }
    text
}

/// The cell of a table of `chapter` that holds the character at `offset`. `None` if the
/// character is not in a table.
pub fn cell_at(chapter: &RenderChapter, offset: u32) -> Option<CellPlace> {
    let (table, Some((row, column)), _) = find_block(chapter, 0, offset)? else {
        return None;
    };
    let Some(RenderBlock::Table { rows, headers, .. }) = chapter.blocks.get(table) else {
        return None;
    };
    let header = headers
        .iter()
        .enumerate()
        .filter(|(r, _)| *r != row)
        .find(|(_, cells)| cells.get(column).copied().unwrap_or(false))
        .and_then(|(r, _)| rows.get(r)?.get(column))
        .map(|cell| cell_text(cell.as_slice()))
        .filter(|text| !text.is_empty());
    Some(CellPlace {
        table,
        row: row as u32,
        column: column as u32,
        header,
    })
}

/// The canonical-text range of the text block of `chapter` that holds `offset`: a
/// paragraph, a heading, a list item, or a block of a table cell. The highlight popover
/// goes under the block that ends its highlight (`Reader.dc.html`).
pub fn block_around(chapter: &RenderChapter, offset: u32) -> Option<Range<u32>> {
    let (_, _, block) = find_block(chapter, 0, offset)?;
    block_range(block)
}

/// The language of the line `range` of `block`: the language of its runs if they all
/// have one, else the language of the chapter. A line in two languages takes the
/// language of the chapter.
fn line_language<'a>(block: &'a TextBlock, range: &Range<u32>) -> Option<&'a str> {
    let mut found: Option<Option<&str>> = None;
    for inline in &block.inlines {
        let Inline::Text(run) = inline else {
            continue;
        };
        let end = run.start + run.text.chars().count() as u32;
        if end <= range.start || run.start >= range.end || run.text.trim().is_empty() {
            continue;
        }
        let lang = run.lang.as_deref();
        match found {
            None => found = Some(lang),
            Some(other) if other == lang => {}
            Some(_) => return None,
        }
    }
    found.flatten()
}

/// The holders of a line of `block`, outermost first.
fn holders(
    chapter: &RenderChapter,
    index: usize,
    cell: Option<(usize, usize)>,
    block: &TextBlock,
    range: &Range<u32>,
    page_lang: Option<&str>,
) -> Vec<Holder> {
    let mut out = Vec::new();
    let index32 = index as u32;
    if let (Some((row, column)), Some(RenderBlock::Table { rows, headers, .. })) =
        (cell, chapter.blocks.get(index))
    {
        out.push(Holder {
            key: (0, index32, 0, 0),
            role: PartRole::Table {
                rows: rows.len() as u32,
                columns: rows.iter().map(Vec::len).max().unwrap_or(0) as u32,
            },
        });
        out.push(Holder {
            key: (1, index32, row as u32, 0),
            role: PartRole::Row { row: row as u32 },
        });
        out.push(Holder {
            key: (2, index32, row as u32, column as u32),
            role: PartRole::Cell {
                row: row as u32,
                column: column as u32,
                header: headers
                    .get(row)
                    .and_then(|r| r.get(column))
                    .copied()
                    .unwrap_or(false),
            },
        });
    }
    for place in &block.lists {
        out.push(Holder {
            key: (3, place.list, 0, 0),
            role: PartRole::List {
                items: place.items,
                ordered: place.ordered,
            },
        });
        out.push(Holder {
            key: (4, place.list, place.item, 0),
            role: PartRole::ListItem {
                item: place.item,
                items: place.items,
            },
        });
    }
    if let BlockRole::Heading(level) = block.role {
        out.push(Holder {
            key: (5, index32, block.start().unwrap_or(0), 0),
            role: PartRole::Heading {
                level: level.clamp(1, 6),
                label: String::new(),
            },
        });
    }
    let lang = line_language(block, range).or(chapter.lang.as_deref());
    if let Some(lang) = lang
        && !page_lang.is_some_and(|page| same_language(lang, page))
    {
        out.push(Holder {
            key: (6, 0, 0, 0),
            role: PartRole::Language(lang.to_owned()),
        });
    }
    out
}

/// The text of a line for the label of its heading: its fragments, with a space where the
/// line has a gap between two of them.
fn line_text(line: &Line) -> String {
    let mut text = String::new();
    let mut end: Option<f32> = None;
    for fragment in &line.fragments {
        if end.is_some_and(|end| fragment.x > end + 0.5)
            && !text.ends_with(char::is_whitespace)
            && !fragment.text.starts_with(char::is_whitespace)
        {
            text.push(' ');
        }
        text.push_str(&fragment.text);
        end = Some(end.map_or(fragment.x + fragment.width, |e| {
            e.max(fragment.x + fragment.width)
        }));
    }
    text
}

/// The parts of `page` of `chapter` for a screen reader, in reading order. `visible`
/// tells which lines the page shows (the view Scroll paints only some of them): a node
/// without a visible line is no part. `book` is the language of the book.
pub fn page_parts(
    chapter: &RenderChapter,
    page: &Page,
    book: Option<&str>,
    visible: &dyn Fn(usize) -> bool,
) -> Vec<PagePart> {
    let page_lang = page_language(chapter, book);
    // The first block that can hold the page: the blocks before it end before the page.
    let mut from = chapter
        .blocks
        .partition_point(|b| render_range(b).is_some_and(|r| r.end <= page.start));
    let mut images = page
        .images
        .iter()
        .enumerate()
        .filter(|(_, image)| {
            let alt = image_alt(chapter, image.offset);
            alt.is_none_or(|a| !a.trim().is_empty())
        })
        .peekable();
    let mut parts = Vec::new();
    // The open nodes, and the index in `parts` of their `Open`.
    let mut open: Vec<(Holder, usize)> = Vec::new();
    for (index, line) in page.lines.iter().enumerate() {
        while let Some((i, image)) = images.peek()
            && image.rect.y <= line.top
        {
            close_to(&mut parts, &mut open, 0);
            parts.push(PagePart::Image {
                index: *i,
                label: image_alt(chapter, image.offset).map(str::to_owned),
            });
            images.next();
        }
        if !visible(index) {
            continue;
        }
        let holders = match line_range(line) {
            Some(range) => match find_block(chapter, from, range.start) {
                Some((at, cell, block)) => {
                    from = at;
                    holders(chapter, at, cell, block, &range, page_lang.as_deref())
                }
                None => Vec::new(),
            },
            None => Vec::new(),
        };
        let shared = open
            .iter()
            .zip(&holders)
            .take_while(|((held, _), holder)| held.same_node(holder))
            .count();
        close_to(&mut parts, &mut open, shared);
        for holder in &holders[shared..] {
            open.push((holder.clone(), parts.len()));
            parts.push(PagePart::Open(holder.role.clone()));
        }
        // The label of a heading is its text on the page.
        for (_, at) in &open {
            if let Some(PagePart::Open(PartRole::Heading { label, .. })) = parts.get_mut(*at) {
                let text = line_text(line);
                if !label.is_empty() && !label.ends_with('-') && !label.ends_with(' ') {
                    label.push(' ');
                }
                label.push_str(text.trim_start());
                if line.hyphen.is_some() {
                    label.push('-');
                }
            }
        }
        parts.push(PagePart::Line(index));
    }
    close_to(&mut parts, &mut open, 0);
    for (i, image) in images {
        parts.push(PagePart::Image {
            index: i,
            label: image_alt(chapter, image.offset).map(str::to_owned),
        });
    }
    for part in &mut parts {
        if let PagePart::Open(PartRole::Heading { label, .. }) = part {
            *label = label.trim().to_owned();
        }
    }
    parts
}

/// The description of the image of the chapter at `offset`.
fn image_alt(chapter: &RenderChapter, offset: u32) -> Option<&str> {
    chapter.blocks.iter().find_map(|b| match b {
        RenderBlock::Image(image) if image.offset == offset => image.alt.as_deref(),
        _ => None,
    })
}

/// A formula of a page for a screen reader (the speech style: the module doc of
/// `crates/ryn-math/src/speech.rs`).
#[derive(Debug, Clone, PartialEq)]
pub struct SpokenFormula {
    /// The canonical-text range of the formula.
    pub range: Range<u32>,
    /// The words that the screen reader speaks in place of the characters of the formula:
    /// the description of the publisher, else the words of its structure.
    pub words: String,
    /// The parts of a display formula for navigation, if the reader can read its MathML.
    /// A formula in a line has none.
    pub parts: Option<ryn_api::math::Part>,
}

/// The parts of a formula that a screen reader gets as nodes: the parts of its structure
/// that hold more than one item (`docs/engine/maths.md`, "The speech to a screen reader").
///
/// - A part of one token (an identifier, a number, an operator, a text) has no node: its
///   parent says its words.
/// - A part whose slots each hold one item ("x squared", "x over y") has no slots, and a
///   part without slots that is no slot itself has no node: its words say all of it.
/// - A root with one part that says the words of the whole formula gives the parts of
///   that part.
///
/// VoiceOver speaks each node in its read-all, after the words of the formula, so each
/// node that says nothing new would make the reading longer.
fn navigation_parts(root: ryn_api::math::Part) -> ryn_api::math::Part {
    use ryn_api::math::{Part, Role};
    fn is_slot(role: Role) -> bool {
        matches!(
            role,
            Role::Numerator
                | Role::Denominator
                | Role::Radicand
                | Role::Index
                | Role::Base
                | Role::Subscript
                | Role::Superscript
                | Role::Underscript
                | Role::Overscript
                | Role::PreSubscript
                | Role::PreSuperscript
                | Role::TableRow
                | Role::TableCell
        )
    }
    fn prune(part: Part) -> Option<Part> {
        if matches!(
            part.role,
            Role::Identifier | Role::Number | Role::Operator | Role::Text
        ) {
            return None;
        }
        let simple = !part.children.is_empty()
            && part
                .children
                .iter()
                .all(|c| is_slot(c.role) && c.children.is_empty());
        let children: Vec<Part> = if simple {
            Vec::new()
        } else {
            part.children.into_iter().filter_map(prune).collect()
        };
        if children.is_empty() && !is_slot(part.role) {
            return None;
        }
        Some(Part { children, ..part })
    }
    let mut children: Vec<Part> = root.children.into_iter().filter_map(prune).collect();
    if let [only] = children.as_slice()
        && only.words == root.words
    {
        children = children.remove(0).children;
    }
    Part { children, ..root }
}

/// The formulas of `chapter` on `page` that a screen reader speaks with words of their
/// own. A formula that does not parse gives the description of the publisher; without one
/// it is no spoken formula, and gives its text.
pub fn spoken_formulas(chapter: &RenderChapter, page: &Page) -> Vec<SpokenFormula> {
    chapter
        .formulas
        .iter()
        .filter(|f| f.start < page.end && f.end > page.start)
        .filter_map(|f| {
            let description = f
                .description
                .as_deref()
                .map(str::trim)
                .filter(|d| !d.is_empty());
            let parsed = ryn_api::math::parse(&f.mathml).ok();
            let words = match (description, &parsed) {
                (Some(description), _) => description.to_owned(),
                (None, Some(formula)) => formula.words(),
                (None, None) => return None,
            };
            // Only a display formula gives its parts: VoiceOver speaks each part in its
            // read-all, after the words of the formula (`docs/engine/maths.md`).
            let parts = parsed.filter(|_| f.block).map(|formula| {
                let mut parts = navigation_parts(formula.parts());
                parts.words = words.clone();
                parts
            });
            Some(SpokenFormula {
                range: f.start..f.end,
                words,
                parts,
            })
        })
        .collect()
}

#[cfg(test)]
#[path = "structure_tests.rs"]
mod tests;
