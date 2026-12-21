//! The meaning of a click on the pages: a note mark, a highlight, a footnote reference, or
//! a link under the pointer, else the turn of a side click.

use ryn_api::{LinkTarget, PlacedHighlight};

use super::layout::Rect;
use super::model::ReaderModel;
use super::turn::Direction;

/// What the front end finds under a click on the pages. The positions are in the window.
#[derive(Debug, Clone, PartialEq)]
pub struct ClickHits {
    /// The highlight whose note mark is under the click.
    pub note_mark: Option<PlacedHighlight>,
    /// The character under the press, if the press is on a word.
    pub character: Option<u32>,
    /// The canonical-text offset of the press: between words, the nearest boundary.
    pub offset: Option<u32>,
    pub link: Option<LinkHit>,
    /// The position of the click.
    pub at: (f32, f32),
    /// The width of the pages.
    pub area_width: f32,
    /// The count of the click: 1 for a single click, 2 for the second click of a
    /// double-click.
    pub click_count: usize,
}

/// The link under a click.
#[derive(Debug, Clone, PartialEq)]
pub struct LinkHit {
    pub link: LinkTarget,
    /// The text of the link fragment and its box in the text column of its page
    /// (`layout::link_reference_at`).
    pub reference: Option<(String, Rect)>,
    /// The position of the click in the text column of its page.
    pub page_point: (f32, f32),
}

/// What a click on the pages does. A highlight under the click wins. Then a footnote
/// reference opens its note in the popover `ReaderLight` under the reference, a link that
/// leaves the book opens its address, and another link goes to its target
/// (`ReaderView::jump_from_link`).
#[derive(Debug, Clone, PartialEq)]
pub enum ClickTarget {
    /// Opens the highlight of the note mark. A note mark stands above the line and past
    /// the word, outside the text of its highlight.
    NoteMark(PlacedHighlight),
    /// Opens the highlight under the pointer.
    Highlight(PlacedHighlight),
    /// Opens the footnote of a footnote reference. `at` is the box of the reference in
    /// the window.
    Footnote {
        link: LinkTarget,
        label: String,
        at: Rect,
    },
    /// Follows the link.
    Link(LinkTarget),
    /// Turns the page.
    Turn(Direction),
    Nothing,
}

impl ClickTarget {
    /// What Return on `link` does. `origin` is the place of the text column of its page in
    /// the window.
    pub fn of_link(link: &super::links::PageLink, origin: (f32, f32)) -> ClickTarget {
        match (&link.target.footnote, link.rects.first()) {
            (Some(_), Some(rect)) => ClickTarget::Footnote {
                link: link.target.clone(),
                label: link.text.trim().to_owned(),
                at: Rect {
                    x: rect.x + origin.0,
                    y: rect.y + origin.1,
                    ..*rect
                },
            },
            _ => ClickTarget::Link(link.target.clone()),
        }
    }
}

impl ReaderModel {
    /// What a click with `hits` does. While the page turns, only a side click counts. The
    /// second click of a double-click does not turn the page: a double-click turns one page
    /// at most. The second click still opens a highlight or follows a link.
    pub fn click_target(&self, hits: ClickHits) -> ClickTarget {
        let (x, y) = hits.at;
        if self.place.turn.is_none() {
            if let Some(highlight) = hits.note_mark {
                return ClickTarget::NoteMark(highlight);
            }
            if let Some(offset) = hits.character.or(hits.offset)
                && let Some(highlight) = self.pages.highlight_at(self.place.text_chapter(), offset)
            {
                return ClickTarget::Highlight(highlight.clone());
            }
            if let Some(hit) = hits.link {
                let (page_x, page_y) = hit.page_point;
                return match hit.reference {
                    Some((label, rect)) if hit.link.footnote.is_some() => {
                        let (dx, dy) = (x - page_x, y - page_y);
                        ClickTarget::Footnote {
                            link: hit.link,
                            label,
                            at: Rect {
                                x: rect.x + dx,
                                y: rect.y + dy,
                                ..rect
                            },
                        }
                    }
                    _ => ClickTarget::Link(hit.link),
                };
            }
        }
        if hits.click_count > 1 {
            return ClickTarget::Nothing;
        }
        match self.side_click(x, hits.area_width) {
            Some(direction) => ClickTarget::Turn(direction),
            None => ClickTarget::Nothing,
        }
    }
}

#[cfg(test)]
#[path = "click_tests.rs"]
mod tests;
