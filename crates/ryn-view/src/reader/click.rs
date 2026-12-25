use ryn_api::{LinkTarget, PlacedHighlight};

use super::layout::Rect;
use super::model::ReaderModel;
use super::picture::LargePicture;
use super::turn::Direction;

#[derive(Debug, Clone, PartialEq)]
pub struct ClickHits {
    pub note_mark: Option<PlacedHighlight>,
    /// `None` if the press is not on a word.
    pub character: Option<u32>,
    /// `None` if the press is beside the text of its line.
    pub offset: Option<u32>,
    pub link: Option<LinkHit>,
    pub picture: Option<LargePicture>,
    pub at: (f32, f32),
    pub area_width: f32,
    pub click_count: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LinkHit {
    pub link: LinkTarget,
    pub reference: Option<(String, Rect)>,
    /// In the text column of its page, as the box of `reference`.
    pub page_point: (f32, f32),
}

#[derive(Debug, Clone, PartialEq)]
pub enum ClickTarget {
    NoteMark(PlacedHighlight),
    Highlight(PlacedHighlight),
    Footnote {
        link: LinkTarget,
        label: String,
        at: Rect,
    },
    Link(LinkTarget),
    Picture(LargePicture),
    Turn(Direction),
    Nothing,
}

impl ClickTarget {
    /// `origin` is the place of the text column of its page in the window.
    pub fn of_link(link: &super::links::PageLink, origin: (f32, f32)) -> ClickTarget {
        if let Some(picture) = &link.large {
            return ClickTarget::Picture(picture.clone());
        }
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
        if self.place.turn.is_none()
            && let Some(picture) = hits.picture
        {
            return ClickTarget::Picture(picture);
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
