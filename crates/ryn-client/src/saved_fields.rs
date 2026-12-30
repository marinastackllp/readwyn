//! What a save changes in the details of a book. The offline copy gets it with the answer of the
//! library: no read of the book has to follow the save.

use ryn_api::{BookDetail, Queued, ReviewAnswer, ReviewChange, review_text};

pub(crate) fn set_shelf(name: &str, on: bool) -> impl Fn(&mut BookDetail) {
    move |detail| {
        let shelves = &mut detail.row.shelves;
        shelves.retain(|shelf| shelf != name);
        if on {
            shelves.push(name.to_owned());
        }
    }
}

pub(crate) fn set_rating(rating: Option<u8>) -> impl Fn(&mut BookDetail) {
    move |detail| detail.row.rating = rating
}

pub(crate) fn set_review_spoilers(spoilers: bool) -> impl Fn(&mut BookDetail) {
    move |detail| detail.review_spoilers = spoilers
}

pub(crate) fn set_review(review: Option<&str>) -> impl Fn(&mut BookDetail) {
    let review = review_text(review);
    move |detail| {
        detail.review = review.map(str::to_owned);
        detail.row.reviewed = review.is_some();
    }
}

pub(crate) fn change_review<'a>(
    change: &'a ReviewChange,
    answer: &'a ReviewAnswer,
) -> impl Fn(&mut BookDetail) {
    set_review(match answer {
        ReviewAnswer::Stored => change.review.as_deref(),
        ReviewAnswer::Other(stored) => stored.as_deref(),
    })
}

pub(crate) fn send_queued(change: &Queued) -> impl Fn(&mut BookDetail) {
    move |detail| match change {
        Queued::Status { status, .. } => detail.row.status = *status,
        Queued::Progress { percent, .. } => detail.row.percent_read = Some(*percent),
        _ => {}
    }
}

/// `known` has a save that `read` can be older than.
pub(crate) fn keep_all(read: &mut BookDetail, known: &BookDetail) {
    read.review.clone_from(&known.review);
    read.review_spoilers = known.review_spoilers;
    read.row.reviewed = known.row.reviewed;
    read.row.rating = known.row.rating;
    read.row.status = known.row.status;
    read.row.percent_read = known.row.percent_read;
    read.row.shelves.clone_from(&known.row.shelves);
}
