//! The references of content documents and style sheets, for merge and split. The one
//! home of the rewrite is `ryn_formats::refs`; the KEPUB writer uses it too.

pub(crate) use ryn_formats::refs::{Target, references, rewrite_css, rewrite_markup, start_tag};

#[cfg(test)]
#[path = "refs_tests.rs"]
mod tests;
