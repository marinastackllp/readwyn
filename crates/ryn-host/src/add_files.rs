use ryn_api::{BookId, Format};

pub struct Review {
    pub book: BookId,
    pub strength: ryn_api::health::MatchStrength,
    pub title: String,
    pub authors: Vec<String>,
    pub format: Format,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddMode {
    Check,
    New,
    Into(BookId),
}
