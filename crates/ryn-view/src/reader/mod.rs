//! The parts of the reader that need no window: the layout of the pages, the turns, the
//! selection, the page numbers, the geometry, the column of the view Scroll, what the
//! reader reads, and the state of the reader.

pub mod bookmarks;
pub mod click;
pub mod contents;
pub mod continuous;
pub mod curl;
pub mod find;
pub mod flow;
pub mod folio;
pub mod footer;
pub mod full_screen;
pub mod geometry;
pub mod highlights;
pub mod keyselect;
pub mod layout;
pub mod links;
pub mod lookup;
pub mod model;
pub mod open;
pub mod pages;
pub mod place;
pub mod selection;
pub mod source;
pub mod structure;
pub mod text;
pub mod turn;
pub mod unsaved;

pub use geometry::TURN_BUTTONS_WIDTH;
