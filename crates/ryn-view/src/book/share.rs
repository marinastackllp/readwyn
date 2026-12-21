//! The image of a review (`BookReviewShare.dc.html`, `BookReviewShareWide.dc.html`): what
//! the card shows of the book and of the review, its two shapes, and the name of the
//! saved file. The front end paints the card (`docs/features.md`, "Share a review").

use ryn_api::{BookDetail, ReadOutcome};
use ryn_text::text;

use crate::format::day_month_year;

/// The shape of the image of a review.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ReviewShape {
    /// 840 × 1280 pixels: the cover and the title above the review.
    #[default]
    Portrait,
    /// 1200 × 630 pixels, the shape of a link preview: the cover at the left.
    Wide,
}

impl ReviewShape {
    pub const ALL: [ReviewShape; 2] = [ReviewShape::Portrait, ReviewShape::Wide];

    /// The label of the shape in the switch of the sheet.
    pub fn label(self) -> &'static str {
        match self {
            ReviewShape::Portrait => text!("book-share-portrait"),
            ReviewShape::Wide => text!("book-share-wide"),
        }
    }
}

/// What the card of a review shows.
#[derive(Debug, Clone, PartialEq)]
pub struct ReviewCardText {
    /// "Review", above the title.
    pub kicker: String,
    pub title: String,
    /// The authors, or `None` for a book without an author.
    pub author: Option<String>,
    /// The rating in quarter stars, 1 to 20.
    pub rating: Option<u8>,
    /// The review, trimmed.
    pub review: String,
    /// "Finished 30 May 2026": the end of the last read, if the book is finished.
    pub finished: Option<String>,
    /// The review has the flag "Contains spoilers": the card says so at its top right.
    pub spoilers: bool,
}

/// The review of `detail`, trimmed, if it has text.
fn review_text(detail: &BookDetail) -> Option<&str> {
    detail
        .review
        .as_deref()
        .map(str::trim)
        .filter(|r| !r.is_empty())
}

/// True if the book has a review to share: "Share review…" of the Review tab and of the
/// "More actions" menu. A rating alone makes no card.
pub fn can_share_review(detail: &BookDetail) -> bool {
    review_text(detail).is_some()
}

/// What the card of the review of `detail` shows. `None` without a review.
pub fn review_card(detail: &BookDetail) -> Option<ReviewCardText> {
    let review = review_text(detail)?.to_owned();
    let authors: Vec<&str> = detail
        .row
        .authors
        .iter()
        .map(|a| a.trim())
        .filter(|a| !a.is_empty())
        .collect();
    let last = detail.reads.iter().max_by_key(|read| read.number);
    let finished = last
        .filter(|read| read.outcome == ReadOutcome::Finished)
        .and_then(|read| read.finished)
        .map(|at| text!("book-share-finished", date = day_month_year(at)));
    Some(ReviewCardText {
        kicker: text!("book-share-kicker").to_owned(),
        title: detail.row.title.trim().to_owned(),
        author: (!authors.is_empty()).then(|| ryn_text::join_list(&authors)),
        rating: detail.row.rating.filter(|r| *r > 0),
        review,
        finished,
        spoilers: detail.review_spoilers,
    })
}

/// The name that the save panel offers: "Middlemarch – review.png". The characters that a
/// file name cannot hold on macOS, Linux, or Windows become spaces.
pub fn review_image_name(title: &str) -> String {
    let clean: String = title
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
                ' '
            } else {
                c
            }
        })
        .collect();
    let clean = clean.split_whitespace().collect::<Vec<_>>().join(" ");
    let clean = clean.trim_matches('.');
    if clean.is_empty() {
        text!("book-share-image-name-untitled").to_owned()
    } else {
        text!("book-share-image-name", title = clean)
    }
}

#[cfg(test)]
#[path = "share_tests.rs"]
mod tests;
