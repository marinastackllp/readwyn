//! The dictionary lookup of the reader: the readings of the text at a position in a
//! paragraph, and the dictionary entry of each reading.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::Timestamp;

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Lookup {
    /// The name of the dictionary source, for example "macOS Dictionary". Empty if no
    /// dictionary is ready ([`Lookup::no_dictionary`]).
    pub source: String,
    /// The dictionaries that the picker lists: `source` first, then the other available
    /// dictionaries in the order of the code. Empty if the backend does not say.
    #[serde(default)]
    pub sources: Vec<String>,
    /// The readings of the text at the position. The first reading is the matched term:
    /// the longest term at the position. If the text holds a phrase and a single word
    /// that both have entries, the phrase comes first and the word second.
    pub readings: Vec<Reading>,
}

impl Lookup {
    /// True if no dictionary is ready (Linux before the download of Open English WordNet): the
    /// lookup has the word at the position only, without an entry, and no source. The
    /// popover offers the download.
    pub fn no_dictionary(&self) -> bool {
        self.source.is_empty()
    }
}

/// One reading of the text at a position: a term, its place in the paragraph, and its
/// entry.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Reading {
    /// The term as the paragraph has it, for example "gave up".
    pub text: String,
    /// The character range of the term in the paragraph.
    pub start: u32,
    pub end: u32,
    /// The entry. `None` if no dictionary has an entry for the term.
    pub entry: Option<Entry>,
    /// True if the term is in My Words, in any case and from any book.
    #[serde(default)]
    pub saved: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Entry {
    /// The dictionary form, for example "give up" for "gave up".
    pub headword: String,
    pub pronunciation: Option<String>,
    pub parts: Vec<PartOfSpeech>,
    /// The entry that holds this entry, if this entry is a phrase inside a larger entry:
    /// "give" for "give up".
    pub parent: Option<Box<Entry>>,
    pub phrases: Vec<Phrase>,
    pub derivatives: Vec<Derivative>,
    pub origin: Option<String>,
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PartOfSpeech {
    /// For example "noun", "verb", or "phrasal verb". Empty if the entry does not say.
    pub name: String,
    /// Grammar labels that apply to every sense, for example "[with object]".
    pub label: Option<String>,
    pub senses: Vec<Sense>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Sense {
    /// The number of a numbered sense. A sub-sense and the only sense of a part of
    /// speech have none.
    pub number: Option<u32>,
    /// Grammar and register labels, for example "[with object]", "informal", or
    /// "(of a hope or an attempt)".
    pub label: Option<String>,
    pub text: String,
    pub example: Option<String>,
    pub subsenses: Vec<Sense>,
}

/// A phrase of an entry: "forlorn hope" in "forlorn".
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Phrase {
    pub term: String,
    pub pronunciation: Option<String>,
    /// The senses. A phrasal verb has the part of speech "phrasal verb"; a phrase has an
    /// empty one.
    pub parts: Vec<PartOfSpeech>,
    pub origin: Option<String>,
}

/// A word derived from the headword: "forlornness" (noun) from "forlorn".
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Derivative {
    pub word: String,
    pub part_of_speech: String,
}

/// The credit that the app shows for a dictionary whose licence asks for it.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Attribution {
    /// The credit line: the source, its authors, the licence, and that Readwyn changed the
    /// form of the entries.
    pub text: String,
    /// The name of the licence, for example "CC BY 4.0".
    pub licence: String,
    pub licence_url: String,
    /// The home page of the source.
    pub source_url: String,
    /// The full text of a licence that asks to go with each copy of the data, as a file
    /// beside the data on this computer. `None` if the licence asks for no such text, or
    /// if the file is not there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notice: Option<Notice>,
}

/// A licence text of a dictionary, as a file on this computer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Notice {
    /// The name of the licence, for example "WordNet License".
    pub name: String,
    /// The file of the text.
    pub path: PathBuf,
}

/// A dictionary of this Mac, as Settings › Reading › Look up lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DictionaryInfo {
    /// The name of the dictionary, which is also its identity: "macOS Dictionary",
    /// "Open English WordNet". [`Lookup::source`], [`Lookup::sources`], and [`Entry::source`] use it.
    pub name: String,
    pub state: DictionaryState,
    /// True for a dictionary that the app downloads: it has Download and Remove.
    pub downloadable: bool,
    /// The size of the download in bytes: about, until a download gives the real size.
    /// `None` for a dictionary that the app does not download.
    pub download_size: Option<u64>,
    /// The size on this Mac in bytes: the real size when the dictionary is ready, else
    /// about. `None` for a dictionary that the app does not download.
    pub disk_size: Option<u64>,
    /// The bytes of an unfinished download that this Mac keeps (after a stop, an error,
    /// or a quit). A new download goes on from them. 0 if there are none.
    pub kept: u64,
    /// When the dictionary that the app downloaded was installed ("updated 12 Oct").
    /// `None` for a dictionary that is not ready or that the app does not download.
    pub installed_at: Option<Timestamp>,
    /// The language of the entries, for example "English". `None` if the dictionary does
    /// not say.
    pub language: Option<String>,
    /// The credit that the app shows with the dictionary and its entries, if its licence
    /// asks for one.
    pub attribution: Option<Attribution>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DictionaryState {
    /// On this Mac. The lookup uses it.
    Ready,
    /// The app can download it. The lookup does not use it. [`DictionaryInfo::kept`]
    /// says how much of an earlier download is on this Mac.
    NotDownloaded,
    /// The download goes on: `done` bytes of `total` (`None` if the server does not
    /// say), the kept bytes included. `seconds_left` is an estimate from the speed of
    /// this download; `None` until there is one.
    Downloading {
        done: u64,
        total: Option<u64>,
        seconds_left: Option<u64>,
    },
    /// The download is complete, and the app builds the index from it: `done` bytes of
    /// the `total` bytes of the download are read.
    Finishing { done: u64, total: u64 },
    /// The last download failed, with the reason. [`DictionaryInfo::kept`] says how much
    /// of it this Mac keeps; a new download goes on from there.
    Failed { message: String },
}
