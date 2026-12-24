use std::cell::Cell;

pub(crate) use ryn_formats::refs::{Target, references, rewrite_css, rewrite_markup, start_tag};

/// The most bytes that the new paths of a whole merge or split add: a book can have 100,000 files,
/// and each of them can name a file with a long path. A merge of 1,000 chapters that each show 100
/// shared pictures adds about 5 MB.
const MAX_NEW_PATHS_SIZE: usize = 64 * 1024 * 1024;

pub(crate) struct NewPaths {
    left: Cell<usize>,
}

impl NewPaths {
    pub fn new() -> NewPaths {
        NewPaths {
            left: Cell::new(MAX_NEW_PATHS_SIZE),
        }
    }

    pub fn left(&self) -> usize {
        self.left.get()
    }

    pub fn count(&self, old: &str, new: &str) {
        let grown = new.len().saturating_sub(old.len());
        self.left.set(self.left().saturating_sub(grown));
    }
}

#[cfg(test)]
#[path = "refs_tests.rs"]
mod tests;
