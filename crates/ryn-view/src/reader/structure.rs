use std::cell::RefCell;
use std::ops::Range;
use std::sync::{Arc, Weak};

use ryn_api::{BlockRole, Inline, RenderBlock, RenderChapter, TextBlock};

use super::layout::{Line, Page, cell_columns};
use super::spoken::{PageNode, page_order};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellHeader {
    Column,
    Row,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PartRole {
    Heading {
        level: u8,
        label: String,
    },
    List {
        items: u32,
        ordered: bool,
    },
    /// `item` is from 1.
    ListItem {
        item: u32,
        items: u32,
    },
    Table {
        rows: u32,
        columns: u32,
    },
    Row {
        row: u32,
    },
    Cell {
        row: u32,
        column: u32,
        header: Option<CellHeader>,
    },
    Language(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum PagePart {
    Open(PartRole),
    Close,
    Line(usize),
    Image { index: usize, label: Option<String> },
}

#[derive(Debug, Clone, PartialEq)]
struct Holder {
    key: (u8, u32, u32, u32),
    role: PartRole,
}

impl Holder {
    fn same_node(&self, other: &Holder) -> bool {
        self.key == other.key
            && (!matches!(self.role, PartRole::Language(_)) || self.role == other.role)
    }
}

fn close_to(parts: &mut Vec<PagePart>, open: &mut Vec<(Holder, usize)>, depth: usize) {
    while open.len() > depth {
        open.pop();
        parts.push(PagePart::Close);
    }
}

pub fn page_language(chapter: &RenderChapter, book: Option<&str>) -> Option<String> {
    chapter
        .lang
        .as_deref()
        .or(book)
        .map(str::to_owned)
        .filter(|l| !l.trim().is_empty())
}

fn same_language(a: &str, b: &str) -> bool {
    let primary = |tag: &str| {
        tag.split(['-', '_'])
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase()
    };
    a.eq_ignore_ascii_case(b) || primary(a) == primary(b)
}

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

pub fn text_block_at(chapter: &RenderChapter, offset: u32) -> Option<Range<u32>> {
    chapter
        .blocks
        .iter()
        .flat_map(text_blocks)
        .filter_map(block_range)
        .find(|range| range.contains(&offset))
}

/// The white space around its `letters` can have the offset of an empty line, or of another text.
#[derive(Debug)]
struct Text {
    range: Range<u32>,
    letters: Range<u32>,
}

#[derive(Debug, Default)]
pub struct ChapterTexts {
    texts: Vec<Text>,
    /// The white space at the ends of the texts, and the empty lines.
    end_spaces: Vec<Range<u32>>,
    words: Vec<Range<u32>>,
    length: u32,
}

fn holds(sorted: &[Range<u32>], at: u32) -> bool {
    let next = sorted.partition_point(|range| range.end <= at);
    sorted.get(next).is_some_and(|range| range.start <= at)
}

/// Joins the ranges that touch.
fn add_range(ranges: &mut Vec<Range<u32>>, range: Range<u32>) {
    match ranges.last_mut() {
        Some(last) if (last.start..=last.end).contains(&range.start) => {
            last.end = last.end.max(range.end);
        }
        _ if range.is_empty() => {}
        _ => ranges.push(range),
    }
}

impl ChapterTexts {
    pub fn new(chapter: &RenderChapter) -> Self {
        let mut made = Self {
            length: chapter.length,
            ..Self::default()
        };
        for block in chapter.blocks.iter().flat_map(text_blocks) {
            for inlines in block.inlines.split(|i| matches!(i, Inline::LineBreak)) {
                made.add(inlines);
            }
        }
        made.texts.sort_by_key(|text| text.range.start);
        made.end_spaces.sort_by_key(|space| space.start);
        made.words.sort_by_key(|word| word.start);
        made
    }

    fn add(&mut self, inlines: &[Inline]) {
        let mut range: Option<Range<u32>> = None;
        let mut letters: Option<Range<u32>> = None;
        for inline in inlines {
            let Inline::Text(run) = inline else {
                continue;
            };
            for (at, c) in (run.start..u32::MAX).zip(run.text.chars()) {
                range.get_or_insert(at..at).end = at + 1;
                if !c.is_whitespace() {
                    letters.get_or_insert(at..at).end = at + 1;
                    add_range(&mut self.words, at..at + 1);
                }
            }
        }
        let Some(range) = range else {
            return;
        };
        let Some(letters) = letters else {
            add_range(&mut self.end_spaces, range);
            return;
        };
        add_range(&mut self.end_spaces, letters.end..range.end);
        match self.texts.last_mut() {
            // A first letter with a box of its own is a block, and the book has no space after it.
            Some(before) if before.letters.end == letters.start => {
                before.range.end = range.end;
                before.letters.end = letters.end;
            }
            _ => self.texts.push(Text { range, letters }),
        }
    }

    fn holding(&self, at: u32) -> impl Iterator<Item = &Text> {
        let first = self.texts.partition_point(|text| text.range.end <= at);
        let texts = self.texts[first..].iter();
        texts.take_while(move |text| text.range.start <= at)
    }

    /// A word goes over the start of a text only if the book has no space before it.
    pub fn starts_at(&self, offset: u32) -> bool {
        let text = self.texts.binary_search_by_key(&offset, |t| t.range.start);
        text.is_ok()
    }

    /// The space at the end of a text can have the offset of the indent of the next text.
    pub fn is_in_two_texts(&self, offset: u32) -> bool {
        self.holding(offset).count() > 1
    }

    /// `words`, the whole words of `range`, without the words of the text before and after it.
    pub fn words_in_text(&self, words: Range<u32>, range: &Range<u32>) -> Range<u32> {
        let last = range.end.saturating_sub(1).max(range.start);
        let last_text = self.holding(last).next();
        let first_text = if range.len() == 1 {
            last_text
        } else {
            self.holding(range.start).last()
        };
        let start = first_text.map_or(words.start, |text| words.start.max(text.range.start));
        let end = last_text.map_or(words.end, |text| {
            words.end.min(text.letters.end.max(last + 1))
        });
        start..end.max(start)
    }

    fn is_end_space(&self, at: u32) -> bool {
        (at >= self.length || holds(&self.end_spaces, at))
            && !self.holding(at).any(|text| text.letters.contains(&at))
    }

    /// An end of `range` on the white space at the end of a text, or on an empty line, moves to the
    /// text inside `range`. A space of the book inside a text stays. `None`: only such space.
    pub fn without_end_space(&self, range: Range<u32>) -> Option<Range<u32>> {
        let Range { mut start, mut end } = range;
        if self.is_end_space(start) {
            let next = self.texts.partition_point(|text| text.letters.end <= start);
            start = start.max(self.texts.get(next)?.range.start);
            if start >= end {
                return None;
            }
        }
        if start < end && self.is_end_space(end - 1) {
            let next = self.texts.partition_point(|text| text.letters.start < end);
            end = end.min(self.texts.get(next.checked_sub(1)?)?.letters.end);
            if start >= end {
                return None;
            }
        }
        Some(start..end)
    }

    /// `None`: `range` has no letter.
    pub fn text_within(&self, range: Range<u32>) -> Option<Range<u32>> {
        let range = self.without_end_space(range)?;
        let next = self.words.partition_point(|word| word.end <= range.start);
        let word = self.words.get(next)?;
        (word.start.max(range.start) < range.end).then_some(range)
    }
}

/// Each step of a drag asks for the texts, so they stay for the chapter that asked last.
#[derive(Default)]
pub struct KeptTexts(RefCell<Option<(Weak<RenderChapter>, Arc<ChapterTexts>)>>);

impl KeptTexts {
    pub fn of(&self, chapter: &Arc<RenderChapter>) -> Arc<ChapterTexts> {
        let mut kept = self.0.borrow_mut();
        if let Some((of, texts)) = &*kept
            && std::ptr::eq(of.as_ptr(), Arc::as_ptr(chapter))
        {
            return texts.clone();
        }
        let texts = Arc::new(ChapterTexts::new(chapter));
        *kept = Some((Arc::downgrade(chapter), texts.clone()));
        texts
    }
}

pub(super) fn text_blocks(block: &RenderBlock) -> Vec<&TextBlock> {
    match block {
        RenderBlock::Text(text) => vec![text],
        RenderBlock::Table { rows, .. } => rows.iter().flatten().flatten().collect(),
        RenderBlock::Image(_) | RenderBlock::Rule { .. } => Vec::new(),
    }
}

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

fn line_range(line: &Line) -> Option<Range<u32>> {
    let first = line.fragments.first()?;
    let end = line.fragments.iter().map(|f| f.end()).max()?;
    Some(first.start..end)
}

type Found<'a> = (usize, Option<(usize, usize)>, &'a TextBlock);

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

/// Only white space of the block is before `offset`.
pub fn starts_block(chapter: &RenderChapter, offset: u32) -> bool {
    let inlines = find_block(chapter, 0, offset).map(|(_, _, block)| &block.inlines);
    !inlines.into_iter().flatten().any(|inline| {
        let Inline::Text(run) = inline else {
            return false;
        };
        let before = offset.saturating_sub(run.start) as usize;
        run.text.chars().take(before).any(|c| !c.is_whitespace())
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CellPlace {
    pub table: usize,
    pub row: u32,
    pub column: u32,
    pub header: Option<String>,
}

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

/// Ignores the first column if there are others: a `th` there can be the header of its row.
fn header_row(rows: &[Vec<Vec<TextBlock>>], headers: &[Vec<bool>]) -> Option<usize> {
    let first = usize::from(rows.iter().any(|row| row.len() > 1));
    rows.iter().zip(headers).position(|(cells, flags)| {
        let mut heads = cells.iter().zip(flags).skip(first);
        heads.clone().any(|(_, header)| *header)
            && heads.all(|(cell, header)| *header || cell_text(cell).is_empty())
    })
}

fn cell_header(
    rows: &[Vec<Vec<TextBlock>>],
    headers: &[Vec<bool>],
    head: Option<usize>,
    (row, column): (usize, usize),
) -> Option<CellHeader> {
    let flags = headers.get(row)?;
    if !*flags.get(column)? {
        return None;
    }
    let beside_data = || {
        rows[row]
            .iter()
            .zip(flags)
            .any(|(cell, header)| !header && !cell_text(cell).is_empty())
    };
    let heads_columns = head == Some(row) || (row <= head.unwrap_or(0) && !beside_data());
    Some(if heads_columns {
        CellHeader::Column
    } else {
        CellHeader::Row
    })
}

pub fn cell_at(chapter: &RenderChapter, offset: u32) -> Option<CellPlace> {
    let (table, Some((row, column)), _) = find_block(chapter, 0, offset)? else {
        return None;
    };
    let Some(RenderBlock::Table {
        rows,
        headers,
        style,
    }) = chapter.blocks.get(table)
    else {
        return None;
    };
    let grid = cell_columns(rows, style);
    let column = grid[row][column].0;
    let header = header_row(rows, headers)
        .filter(|head| *head < row)
        .and_then(|head| {
            let above = grid[head]
                .iter()
                .position(|(first, count)| (*first..first + count).contains(&column))?;
            headers[head]
                .get(above)
                .copied()
                .unwrap_or(false)
                .then(|| cell_text(&rows[head][above]))
        })
        .filter(|text| !text.is_empty());
    Some(CellPlace {
        table,
        row: row as u32,
        column: column as u32,
        header,
    })
}

pub fn block_around(chapter: &RenderChapter, offset: u32) -> Option<Range<u32>> {
    let (_, _, block) = find_block(chapter, 0, offset)?;
    block_range(block)
}

/// A line in two languages takes the language of the chapter.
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

struct TableShape {
    block: usize,
    cells: Vec<Vec<(usize, usize)>>,
    /// Only columns in which a cell starts: a title with `colspan="100"` over 2 columns gives 2.
    columns: usize,
    head: Option<usize>,
}

fn holders(
    chapter: &RenderChapter,
    index: usize,
    cell: Option<(usize, usize)>,
    block: &TextBlock,
    range: &Range<u32>,
    page_lang: Option<&str>,
    shape: &mut Option<TableShape>,
) -> Vec<Holder> {
    let mut out = Vec::new();
    let index32 = index as u32;
    if let (
        Some((row, column)),
        Some(RenderBlock::Table {
            rows,
            headers,
            style,
        }),
    ) = (cell, chapter.blocks.get(index))
    {
        shape.take_if(|shape| shape.block != index);
        let shape = shape.get_or_insert_with(|| {
            let cells = cell_columns(rows, style);
            TableShape {
                block: index,
                columns: cells
                    .iter()
                    .flatten()
                    .map(|(first, _)| first + 1)
                    .max()
                    .unwrap_or(0),
                cells,
                head: header_row(rows, headers),
            }
        });
        out.push(Holder {
            key: (0, index32, 0, 0),
            role: PartRole::Table {
                rows: rows.len() as u32,
                columns: shape.columns as u32,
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
                column: shape.cells[row][column].0 as u32,
                header: cell_header(rows, headers, shape.head, (row, column)),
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

fn line_text(line: &Line) -> String {
    let mut text = String::new();
    let mut end: Option<f32> = None;
    let mut read = 0;
    for fragment in &line.fragments {
        if end.is_some_and(|end| line.space_between(end..fragment.x, read, fragment.start))
            && !text.ends_with(char::is_whitespace)
            && !fragment.text.starts_with(char::is_whitespace)
        {
            text.push(' ');
        }
        text.push_str(&fragment.text);
        end = Some(end.map_or(fragment.x + fragment.width, |e| {
            e.max(fragment.x + fragment.width)
        }));
        read = fragment.end();
    }
    text
}

pub fn page_parts(
    chapter: &RenderChapter,
    page: &Page,
    book: Option<&str>,
    visible: &dyn Fn(usize) -> bool,
) -> Vec<PagePart> {
    let page_lang = page_language(chapter, book);
    let mut from = chapter
        .blocks
        .partition_point(|b| render_range(b).is_some_and(|r| r.end <= page.start));
    let mut parts = Vec::new();
    let mut open: Vec<(Holder, usize)> = Vec::new();
    let mut shape = None;
    let mut line_before: Option<&Line> = None;
    for node in page_order(page, visible) {
        let index = match node {
            PageNode::Blank => continue,
            PageNode::Picture(index) => {
                let image = &page.images[index];
                if !line_before.is_some_and(|line| line.holds_picture(image)) {
                    close_to(&mut parts, &mut open, 0);
                }
                parts.push(PagePart::Image {
                    index,
                    label: image.alt.clone(),
                });
                continue;
            }
            PageNode::Line(index) => index,
        };
        let line = &page.lines[index];
        line_before = Some(line);
        let goes_on = index > 0 && page.lines[index - 1].goes_on;
        let holders = match line_range(line) {
            Some(range) => match find_block(chapter, from, range.start) {
                Some((at, cell, block)) => {
                    from = at;
                    holders(
                        chapter,
                        at,
                        cell,
                        block,
                        &range,
                        page_lang.as_deref(),
                        &mut shape,
                    )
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
        for (_, at) in &open {
            if let Some(PagePart::Open(PartRole::Heading { label, .. })) = parts.get_mut(*at) {
                let text = line_text(line);
                if goes_on {
                    label.push_str(&text);
                    continue;
                }
                if !label.is_empty() && !label.ends_with(' ') {
                    label.push(' ');
                }
                label.push_str(text.trim_start());
            }
        }
        parts.push(PagePart::Line(index));
    }
    close_to(&mut parts, &mut open, 0);
    for part in &mut parts {
        if let PagePart::Open(PartRole::Heading { label, .. }) = part {
            *label = label.trim().to_owned();
        }
    }
    parts
}

#[derive(Debug, Clone, PartialEq)]
pub struct SpokenFormula {
    pub range: Range<u32>,
    pub words: String,
    pub parts: Option<ryn_api::math::Part>,
}

/// VoiceOver speaks each node in its read-all, after the words of the formula, so a part that says
/// nothing new gets no node.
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
            // Only a display formula gives its parts: VoiceOver speaks each part in its read-all,
            // after the words of the formula.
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
