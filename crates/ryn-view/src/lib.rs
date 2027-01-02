//! The view state, the reader layout that needs no window, and the actions of each feature.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

pub mod asks;
pub mod book;
pub mod book_sources;
pub mod comic;
pub mod covers;
pub mod crash;
pub mod download_line;
pub mod edit;
pub mod failure;
pub mod format;
pub mod health;
pub mod import;
pub mod intro;
pub mod languages;
pub mod library;
pub mod library3d;
pub mod listen;
pub mod long_tasks;
pub mod many;
pub mod notebook;
pub mod omnibus;
pub mod open_stores;
pub mod opened;
pub mod reader;
pub mod series;
pub mod server;
pub mod settings;
pub mod smart;
pub mod state;
pub mod stats;
pub mod store_order;
pub mod sync;
pub mod toasts;
pub mod undos;
pub mod update;
