//! The view state, the reader layout that needs no window, and the actions of each
//! feature. Every front end of Readwyn shares this crate. It has no GPUI and no window.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

pub mod asks;
pub mod book;
pub mod comic;
pub mod covers;
pub mod crash;
pub mod download_line;
pub mod edit;
pub mod format;
pub mod health;
pub mod import;
pub mod intro;
pub mod languages;
pub mod library;
pub mod library3d;
pub mod listen;
pub mod many;
pub mod notebook;
pub mod omnibus;
pub mod opened;
pub mod reader;
pub mod series;
pub mod server;
pub mod settings;
pub mod smart;
pub mod state;
pub mod stats;
pub mod sync;
pub mod toasts;
pub mod update;
