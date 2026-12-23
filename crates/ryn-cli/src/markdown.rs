//! The text of a chapter for `book text`: Markdown or plain text, from the render tree that
//! the reader lays out (`reader_chapter`).
//!
//! - A heading is `#` to `######`. A list item keeps its marker; a bullet `•` becomes `-`.
//!   Bold and italic runs get `**` and `*`, inside the spaces of the run. A preformatted
//!   block is fenced. A caption is italic. A table is a Markdown table; its first row is
//!   the head if its cells are `th`, else the head is empty. A rule is `---`. An image with
//!   alternative text is `![TEXT]()`. An image without it gives nothing.
//! - `--format plain` gives the text without the marks: list markers stay, table cells are
//!   separated by a tab.
//! - An empty line separates the blocks and the chapters.

use std::collections::BTreeSet;

use ryn_api::{BlockRole, Inline, RenderBlock, RenderChapter, TableStyle, TextBlock};
use ryn_view::reader::layout::cell_columns;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Style {
    /// Headings with `#`, emphasis with `*`, lists with their markers, tables with `|`.
    Markdown,
    /// The text only: one paragraph to a block, the list markers kept.
    Plain,
}

/// The text of `chapter`, blocks separated by an empty line.
pub(crate) fn chapter(chapter: &RenderChapter, style: Style) -> String {
    let mut blocks: Vec<String> = Vec::new();
    for block in &chapter.blocks {
        let text = match block {
            RenderBlock::Text(text) => text_block(text, style),
            RenderBlock::Image(image) => match (&image.alt, style) {
                (Some(alt), _) if !alt.trim().is_empty() => match style {
                    Style::Markdown => format!("![{}]()", alt.trim()),
                    Style::Plain => format!("[{}]", alt.trim()),
                },
                _ => String::new(),
            },
            RenderBlock::Rule { .. } => match style {
                Style::Markdown => "---".to_owned(),
                Style::Plain => String::new(),
            },
            RenderBlock::Table {
                rows,
                headers,
                style: spans,
            } => table(rows, headers, spans, style),
        };
        if !text.trim().is_empty() {
            blocks.push(text);
        }
    }
    blocks.join("\n\n")
}

fn text_block(block: &TextBlock, style: Style) -> String {
    let marks = match block.role {
        BlockRole::Preformatted => Style::Plain,
        _ => style,
    };
    let text = inlines(&block.inlines, marks);
    if text.trim().is_empty() {
        return String::new();
    }
    let indent = "  ".repeat(block.lists.len().saturating_sub(1));
    match (block.role, style) {
        (BlockRole::Heading(level), Style::Markdown) => {
            let level = usize::from(level.clamp(1, 6));
            format!("{} {}", "#".repeat(level), one_line(&text))
        }
        (BlockRole::ListItem, _) => {
            let marker = block
                .marker
                .as_deref()
                .map(str::trim)
                .filter(|m| !m.is_empty())
                .map_or("-".to_owned(), |m| {
                    if style == Style::Markdown && m == "•" {
                        "-".to_owned()
                    } else {
                        m.to_owned()
                    }
                });
            format!("{indent}{marker} {}", text.trim())
        }
        (BlockRole::Preformatted, Style::Markdown) => format!("```\n{text}\n```"),
        (BlockRole::Preformatted, Style::Plain) => text.trim_end().to_owned(),
        (BlockRole::Caption, Style::Markdown) => format!("*{}*", text.trim()),
        _ => text.trim().to_owned(),
    }
}

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The runs of a block. Markdown marks bold and italic runs; a line break stays a line break.
fn inlines(inlines: &[Inline], style: Style) -> String {
    let mut out = String::new();
    for inline in inlines {
        match inline {
            Inline::LineBreak => out.push('\n'),
            Inline::Text(run) => {
                let text = run.text.as_str();
                if style == Style::Plain || text.trim().is_empty() {
                    out.push_str(text);
                    continue;
                }
                let mark = match (run.style.bold, run.style.italic) {
                    (true, true) => "***",
                    (true, false) => "**",
                    (false, true) => "*",
                    (false, false) => "",
                };
                if mark.is_empty() {
                    out.push_str(text);
                    continue;
                }
                // The marks go around the text without its outer spaces: `* word*` is no
                // emphasis in Markdown.
                let start = text.len() - text.trim_start().len();
                let end = text.trim_end().len();
                out.push_str(&text[..start]);
                out.push_str(mark);
                out.push_str(&text[start..end]);
                out.push_str(mark);
                out.push_str(&text[end..]);
            }
        }
    }
    out
}

fn table(
    rows: &[Vec<Vec<TextBlock>>],
    headers: &[Vec<bool>],
    spans: &TableStyle,
    style: Style,
) -> String {
    let cell = |blocks: &Vec<TextBlock>| -> String {
        let parts: Vec<String> = blocks
            .iter()
            .map(|b| one_line(&inlines(&b.inlines, style)))
            .filter(|t| !t.is_empty())
            .collect();
        parts.join(" ")
    };
    let places = cell_columns(rows, spans);
    // A column in which no cell starts is empty in each row (`colspan="100"` of a title).
    let starts: BTreeSet<usize> = places.iter().flatten().map(|(first, _)| *first).collect();
    let starts: Vec<usize> = starts.into_iter().collect();
    let lines: Vec<Vec<String>> = rows
        .iter()
        .zip(&places)
        .map(|(row, places)| {
            let mut line: Vec<String> = Vec::new();
            for (blocks, (first, _)) in row.iter().zip(places) {
                let column = starts.partition_point(|start| start < first);
                line.resize(line.len().max(column + 1), String::new());
                // The cells after the most columns of a table share its last column.
                if !line[column].is_empty() {
                    line[column].push(' ');
                }
                line[column].push_str(&cell(blocks));
            }
            line
        })
        .collect();
    if style == Style::Plain {
        return lines
            .iter()
            .map(|cells| cells.join("\t"))
            .collect::<Vec<_>>()
            .join("\n");
    }
    let columns = lines.iter().map(Vec::len).max().unwrap_or(0);
    if columns == 0 {
        return String::new();
    }
    let row_text = |cells: &[String]| -> String {
        let mut padded: Vec<String> = cells.iter().map(|c| c.replace('|', "\\|")).collect();
        padded.resize(columns, String::new());
        format!("| {} |", padded.join(" | "))
    };
    // Markdown needs a head row: the first row, which is the head if its cells are `th`.
    let has_head = headers
        .first()
        .is_some_and(|row| !row.is_empty() && row.iter().all(|h| *h));
    let mut out = Vec::new();
    let (head, body) = if has_head {
        (lines[0].clone(), &lines[1..])
    } else {
        (vec![String::new(); columns], &lines[..])
    };
    out.push(row_text(&head));
    out.push(format!("|{}|", vec![" --- "; columns].join("|")));
    for cells in body {
        out.push(row_text(cells));
    }
    out.join("\n")
}

#[cfg(test)]
#[path = "markdown_tests.rs"]
mod tests;
