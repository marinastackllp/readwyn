use std::path::PathBuf;

use ryn_api::health::{DetailField, FoundDetails};
use ryn_api::{BookId, FoundCovers};

pub(crate) use ryn_host::jobs::spawn;

pub type Slot = ryn_host::jobs::Slot<Work>;

pub enum Work {
    FindCovers {
        books: Vec<BookId>,
        found: FoundCovers,
        files: Vec<(BookId, PathBuf, Option<PathBuf>)>,
    },
    FetchDetails {
        books: Vec<(BookId, Vec<DetailField>)>,
        found: FoundDetails,
    },
}
