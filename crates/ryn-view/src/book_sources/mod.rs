//! The page of a source of books, for example "Readwyn Classics", and the queue of the downloads.
//! An entry has the ID of its book list ([`ryn_api::BookEntry::id`]).

pub mod actions;
mod book;
mod covers;
mod end;
#[cfg(test)]
#[path = "fixtures_tests.rs"]
mod fixtures;
mod queue;
mod selection;
pub mod state;

pub use book::{
    BookPage, EntryAction, EntryMenuItem, EntryState, PageButton, entry_authors, entry_facts,
    entry_translators,
};
pub use covers::{COVER_AGAIN, SourceCovers};
pub use end::{QueueApplied, QueueEnd};
pub use queue::{Notice, NoticeAction, NoticeButton, NoticeKind, QueueCard};
pub use selection::{DownloadQuestion, SelectionBar};
pub use state::{BookSourcesState, ListLoad, ListPlace, ShownList, about};
