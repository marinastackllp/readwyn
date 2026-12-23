//! The dictionary lookup of the reader.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use std::io::Read;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use ryn_api::{Attribution, Entry, Lookup};

pub mod lookup;
#[cfg(target_os = "macos")]
pub mod macos;
mod order;
pub mod parse;
pub mod record;
pub mod wordnet;

pub use order::Dictionaries;

pub trait Dictionary: Send + Sync {
    fn name(&self) -> &str;

    /// `position` counts characters. `None` if it is not on a word.
    fn look_up(&self, paragraph: &str, position: usize) -> Option<Lookup>;

    fn entry(&self, term: &str) -> Option<Entry>;

    fn available(&self) -> bool {
        true
    }

    fn offline(&self) -> Option<&dyn Offline> {
        None
    }

    fn attribution(&self) -> Option<Attribution> {
        None
    }

    fn language(&self) -> Option<String> {
        None
    }
}

pub trait Offline: Send + Sync {
    fn urls(&self) -> Vec<String>;

    fn download_size(&self) -> u64;

    fn disk_size(&self) -> u64;

    fn partial_path(&self) -> PathBuf;

    fn installed_at(&self) -> Option<SystemTime>;

    fn install(&self, data: &mut dyn Read) -> Result<(), String>;

    fn remove(&self) -> std::io::Result<()>;
}

/// Positions and ranges count characters.
pub trait Lexicon: Send + Sync {
    fn name(&self) -> &str;

    fn term_at(&self, text: &str, position: usize) -> Option<Range<usize>>;

    fn definition(&self, term: &str) -> Option<String>;
}

impl<T: Lexicon> Dictionary for T {
    fn name(&self) -> &str {
        Lexicon::name(self)
    }

    fn look_up(&self, paragraph: &str, position: usize) -> Option<Lookup> {
        lookup::look_up(self, paragraph, position)
    }

    fn entry(&self, term: &str) -> Option<Entry> {
        lookup::entry(self, term)
    }
}

pub fn system() -> Dictionaries {
    #[cfg(target_os = "macos")]
    {
        Dictionaries::new(vec![Arc::new(macos::MacDictionary)])
    }
    #[cfg(not(target_os = "macos"))]
    {
        Dictionaries::default()
    }
}

pub fn with_downloads(folder: &Path) -> Dictionaries {
    let mut list = system().all();
    list.push(Arc::new(wordnet::WordNet::new(folder)));
    Dictionaries::new(list)
}
