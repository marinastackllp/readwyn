//! The dictionary lookup of the reader.
//!
//! A [`Dictionary`] gets a paragraph and a position in it, and returns the readings of
//! the text at that position: the longest term there, its range in the paragraph, and
//! its entry (see [`ryn_api::Lookup`]). If the text holds a phrase and a single word
//! that both have entries, it returns both readings, the phrase first.
//!
//! A source implements [`Lexicon`]: it finds the term at a position and gives the
//! definition of a term as flat text. [`lookup`] does the rest for every source: it
//! tries phrases in their base forms ("gave up" → "give up") and [`parse`] turns the
//! flat text into an entry. The macOS Dictionary is such a source.
//!
//! [`wordnet::WordNet`] (Open English WordNet) implements [`Dictionary`] directly: its data
//! is structured, and the app downloads it ([`Offline`]). `docs/reading/dictionaries.md` gives its data source,
//! its licence, and its index.
//!
//! [`Dictionaries`] holds the dictionaries of the app, in the order that the user sets.
//! It chooses the dictionary that a lookup opens on. A new source needs no change to the
//! lookup: it implements [`Lexicon`] (or [`Dictionary`]) and joins the list.
//!
//! The crate has no UI dependency.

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

    /// The readings of the text at character `position` of `paragraph`. `None` if the
    /// position is not on a word, for example on white space or punctuation.
    fn look_up(&self, paragraph: &str, position: usize) -> Option<Lookup>;

    /// The entry of a whole term, for example a term of My Words: "forlornness" gives the
    /// entry of "forlorn", and "gave up" the entry of "give up".
    fn entry(&self, term: &str) -> Option<Entry>;

    /// False for a dictionary that is not on this Mac, for example one that the app has
    /// not downloaded yet. A dictionary that is not available is not in the picker and
    /// gives no entries.
    fn available(&self) -> bool {
        true
    }

    /// The data of a dictionary that the app downloads. `None` for a dictionary that is
    /// always on the Mac.
    fn offline(&self) -> Option<&dyn Offline> {
        None
    }

    /// The credit that the app shows with the dictionary, if its licence asks for one.
    fn attribution(&self) -> Option<Attribution> {
        None
    }

    fn language(&self) -> Option<String> {
        None
    }
}

pub trait Offline: Send + Sync {
    /// The addresses of the data, in the order to try. A download takes the first one
    /// that the server has.
    fn urls(&self) -> Vec<String>;

    /// The size of the download in bytes, about.
    fn download_size(&self) -> u64;

    /// The size on this Mac in bytes: the real size if the data is here, else about.
    fn disk_size(&self) -> u64;

    /// The file that keeps the bytes of a download until it is complete. A new download
    /// goes on from them. [`Offline::remove`] deletes it too.
    fn partial_path(&self) -> PathBuf;

    fn installed_at(&self) -> Option<SystemTime>;

    /// Builds the data of the dictionary from the downloaded file `data`. The data that is
    /// there stays until the new data is complete; if the build fails, nothing changes.
    /// A read error of `data` (for example a download that the user stops) fails it.
    fn install(&self, data: &mut dyn Read) -> Result<(), String>;

    fn remove(&self) -> std::io::Result<()>;
}

/// The two questions that the lookup asks of a dictionary source. Positions and ranges
/// count characters.
pub trait Lexicon: Send + Sync {
    fn name(&self) -> &str;

    /// The range of the longest term in `text` that holds character `position`.
    fn term_at(&self, text: &str, position: usize) -> Option<Range<usize>>;

    /// The definition of `term` as flat text.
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

/// The dictionaries of this computer, in the order of the code: the macOS Dictionary
/// first. Empty on other systems.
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

/// The dictionaries of the app, in the order of the code: the dictionaries of
/// [`system`], then Open English WordNet, whose data is in `folder` once the app
/// downloaded it.
pub fn with_downloads(folder: &Path) -> Dictionaries {
    let mut list = system().all();
    list.push(Arc::new(wordnet::WordNet::new(folder)));
    Dictionaries::new(list)
}
