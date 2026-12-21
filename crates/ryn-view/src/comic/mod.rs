//! The page reader of a comic that every front end shares: the layout of the pages, the
//! state of the reader, its bookmarks, and its actions.

pub mod actions;
pub mod bookmarks;
pub mod layout;
pub mod state;

pub use bookmarks::ComicMarks;
pub use state::ComicState;
