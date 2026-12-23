//! The helpers that the parsers and writers of Readwyn share.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

pub mod bytes;
pub mod chars;
pub mod clean;
pub mod csv;
pub mod cut;
pub mod entities;
pub mod escape;
pub mod markup;
pub mod mountinfo;
pub mod names;
pub mod path;
pub mod percent;
pub mod roman;
pub mod wav;
pub mod xml_nesting;
