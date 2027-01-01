//! The nodes that a screen reader gets for a page, in the order in which it gets them. Blank lines,
//! blank pages, and pictures share offsets: only the place in this order compares two nodes.

use std::sync::Arc;

use super::flow::{has_text, is_blank};
use super::held::{PointKind, ReadPoint};
use super::layout::{Line, Page};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageNode {
    Blank,
    Line(usize),
    Picture(usize),
}

impl PageNode {
    pub fn is_picture(self) -> bool {
        matches!(self, PageNode::Picture(_))
    }
}

/// The line of a page without text. `number`: of such pages that start at `start`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlankLine {
    pub start: u32,
    pub number: usize,
}

/// Of one layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct NodePlace {
    pub chapter: u32,
    pub page: usize,
    pub index: usize,
}

impl NodePlace {
    pub fn after(self) -> NodePlace {
        let index = self.index + 1;
        NodePlace { index, ..self }
    }
}

pub fn page_order(page: &Page, is_spoken: &dyn Fn(usize) -> bool) -> Vec<PageNode> {
    let images = page.images.iter().enumerate();
    let mut images = images.filter(|(_, i)| !i.is_decoration()).peekable();
    let mut nodes = Vec::new();
    for (index, line) in page.lines.iter().enumerate() {
        while let Some((i, _)) = images.next_if(|(_, image)| image.rect.y <= line.top) {
            nodes.push(PageNode::Picture(i));
        }
        if !is_spoken(index) {
            continue;
        }
        nodes.push(PageNode::Line(index));
        while let Some((i, _)) = images.next_if(|(_, image)| line.holds_picture(image)) {
            nodes.push(PageNode::Picture(i));
        }
    }
    nodes.extend(images.map(|(i, _)| PageNode::Picture(i)));
    nodes
}

pub fn page_nodes(pages: &[Arc<Page>], index: usize) -> Vec<PageNode> {
    let Some(page) = pages.get(index) else {
        return Vec::new();
    };
    let before = |line: usize| match line.checked_sub(1) {
        Some(before) => page.lines.get(before),
        None => pages.get(index.checked_sub(1)?)?.lines.last(),
    };
    let is_spoken = |at: usize| {
        let line = &page.lines[at];
        line.has_text() && !before(at).is_some_and(|before| takes_line(before, line))
    };
    let blank = is_blank(pages, index).then_some(PageNode::Blank);
    let order = page_order(page, &is_spoken);
    blank.into_iter().chain(order).collect()
}

/// The line before says all of a broken word, and the line has no other word.
fn takes_line(before: &Line, line: &Line) -> bool {
    let link = line.fragments.first().and_then(|f| f.link.as_ref());
    let mut fragments = line.fragments.iter();
    before.breaks_word_into(line)
        && fragments
            .all(|f| f.link.as_ref() == link && !f.text.trim_end().contains(char::is_whitespace))
}

/// Pages without text that start at one offset are all blank, or none is.
fn pages_without_text(pages: &[Arc<Page>], start: u32) -> impl Iterator<Item = usize> + '_ {
    let pages = pages.iter().enumerate();
    pages
        .filter(move |(_, page)| page.start == start && !has_text(page))
        .map(|(index, _)| index)
}

pub fn blank_line(pages: &[Arc<Page>], index: usize) -> Option<BlankLine> {
    let start = pages.get(index).filter(|_| is_blank(pages, index))?.start;
    let number = pages_without_text(pages, start).position(|at| at == index)?;
    Some(BlankLine { start, number })
}

pub fn blank_page(pages: &[Arc<Page>], line: BlankLine) -> Option<usize> {
    let index = pages_without_text(pages, line.start).nth(line.number)?;
    is_blank(pages, index).then_some(index)
}

/// The page, and the place on it. After the end, the page is the count of the pages.
pub fn node_place(pages: &[Arc<Page>], at: ReadPoint) -> Option<(usize, usize)> {
    let (page, node) = match at.kind() {
        PointKind::Text => return text_place(pages, at.offset()),
        // A new layout can have fewer blank pages.
        PointKind::Blank(number) => {
            let start = at.offset();
            let page = (0..=number)
                .rev()
                .find_map(|number| blank_page(pages, BlankLine { start, number }))?;
            (page, PageNode::Blank)
        }
        PointKind::Picture(number) => {
            let mut left = number;
            let page = pages.iter().position(|page| {
                let is_there = left < page.images.len();
                left -= if is_there { 0 } else { page.images.len() };
                is_there
            })?;
            (page, PageNode::Picture(left))
        }
    };
    let index = page_nodes(pages, page).iter().position(|n| *n == node)?;
    Some((page, index))
}

fn text_place(pages: &[Arc<Page>], offset: u32) -> Option<(usize, usize)> {
    let mut nearest: Option<(u32, usize, usize)> = None;
    for (index, page) in pages.iter().enumerate().rev() {
        let is_before = nearest.is_some_and(|(start, ..)| page.end < start);
        if page.start > offset || is_before {
            continue;
        }
        for (at, line) in page.lines.iter().enumerate().rev() {
            let start = line.fragments.first().map(|first| first.start);
            let Some(start) = start.filter(|start| *start <= offset) else {
                continue;
            };
            let found = Some((start, index, at));
            if nearest < found && line.has_text() {
                nearest = found;
            }
        }
    }
    let (_, page, line) = nearest?;
    let said = |page: usize, until: usize| {
        let nodes = page_nodes(pages, page);
        let is_line = |node: &PageNode| matches!(node, PageNode::Line(at) if *at <= until);
        nodes.iter().rposition(is_line).map(|index| (page, index))
    };
    let before = || (0..page).rev().find_map(|page| said(page, usize::MAX));
    said(page, line).or_else(before)
}

#[cfg(test)]
#[path = "spoken_tests.rs"]
mod tests;
