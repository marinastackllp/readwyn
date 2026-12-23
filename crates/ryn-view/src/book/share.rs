use ryn_api::{BookDetail, ReadOutcome};
use ryn_text::text;

use crate::format::day_month_year;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ReviewShape {
    #[default]
    Portrait,
    Wide,
}

impl ReviewShape {
    pub const ALL: [ReviewShape; 2] = [ReviewShape::Portrait, ReviewShape::Wide];

    pub fn label(self) -> &'static str {
        match self {
            ReviewShape::Portrait => text!("book-share-portrait"),
            ReviewShape::Wide => text!("book-share-wide"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ReviewCardText {
    pub kicker: String,
    pub title: String,
    pub author: Option<String>,
    pub rating: Option<u8>,
    pub review: String,
    pub finished: Option<String>,
    pub spoilers: bool,
}

fn review_text(detail: &BookDetail) -> Option<&str> {
    detail
        .review
        .as_deref()
        .map(str::trim)
        .filter(|r| !r.is_empty())
}

pub fn can_share_review(detail: &BookDetail) -> bool {
    review_text(detail).is_some()
}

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
