//! What a save changes in the details of a book. The offline copy gets it with the answer of the
//! library: no read of the book has to follow the save.

use ryn_api::{BookDetail, Queued, ReadingStatus, ReviewAnswer, ReviewChange, review_text};

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum SavedField {
    Review(Option<String>),
    ReviewSpoilers(bool),
    Rating(Option<u8>),
    Status(Option<ReadingStatus>),
    PercentRead(f32),
    Shelf(String, bool),
}

impl SavedField {
    pub(crate) fn is_same_field(&self, other: &SavedField) -> bool {
        match (self, other) {
            (Self::Shelf(one, _), Self::Shelf(other, _)) => one == other,
            _ => std::mem::discriminant(self) == std::mem::discriminant(other),
        }
    }

    pub(crate) fn put_in(&self, detail: &mut BookDetail) {
        let row = &mut detail.row;
        match self {
            Self::Review(review) => {
                detail.review.clone_from(review);
                row.reviewed = review.is_some();
            }
            Self::ReviewSpoilers(spoilers) => detail.review_spoilers = *spoilers,
            Self::Rating(rating) => row.rating = *rating,
            Self::Status(status) => row.status = *status,
            Self::PercentRead(percent) => row.percent_read = Some(*percent),
            Self::Shelf(name, on) => {
                let has_it = row.shelves.contains(name);
                if *on && !has_it {
                    row.shelves.push(name.clone());
                } else if !on {
                    row.shelves.retain(|shelf| shelf != name);
                }
            }
        }
    }
}

pub(crate) fn set_shelf(name: &str, on: bool) -> SavedField {
    SavedField::Shelf(name.to_owned(), on)
}

pub(crate) fn set_rating(rating: Option<u8>) -> SavedField {
    SavedField::Rating(rating)
}

pub(crate) fn set_review_spoilers(spoilers: bool) -> SavedField {
    SavedField::ReviewSpoilers(spoilers)
}

pub(crate) fn set_review(review: Option<&str>) -> SavedField {
    SavedField::Review(review_text(review).map(str::to_owned))
}

pub(crate) fn change_review(change: &ReviewChange, answer: &ReviewAnswer) -> SavedField {
    set_review(match answer {
        ReviewAnswer::Stored => change.review.as_deref(),
        ReviewAnswer::Other(stored) => stored.as_deref(),
    })
}

pub(crate) fn send_queued(change: &Queued) -> Option<SavedField> {
    match change {
        Queued::Status { status, .. } => Some(SavedField::Status(*status)),
        Queued::Progress { percent, .. } => Some(SavedField::PercentRead(*percent)),
        _ => None,
    }
}
