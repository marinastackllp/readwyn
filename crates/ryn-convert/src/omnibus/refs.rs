use std::cell::Cell;

pub(crate) use ryn_formats::refs::{Target, references, rewrite_css, rewrite_markup, start_tag};

/// The most bytes that the new paths of a whole merge or split add: a book can have many files, and
/// each of them can name one file with a long path many times.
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

    #[cfg(test)]
    pub fn at_most(bytes: usize) -> NewPaths {
        NewPaths {
            left: Cell::new(bytes),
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
