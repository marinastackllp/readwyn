use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::Timestamp;

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Lookup {
    pub source: String,
    #[serde(default)]
    pub sources: Vec<String>,
    /// The first reading is the longest term at the position.
    pub readings: Vec<Reading>,
}

impl Lookup {
    pub fn no_dictionary(&self) -> bool {
        self.source.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Reading {
    pub text: String,
    /// A range of characters in the paragraph.
    pub start: u32,
    pub end: u32,
    pub entry: Option<Entry>,
    #[serde(default)]
    pub saved: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Entry {
    pub headword: String,
    pub pronunciation: Option<String>,
    pub parts: Vec<PartOfSpeech>,
    pub parent: Option<Box<Entry>>,
    pub phrases: Vec<Phrase>,
    pub derivatives: Vec<Derivative>,
    pub origin: Option<String>,
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PartOfSpeech {
    pub name: String,
    pub label: Option<String>,
    pub senses: Vec<Sense>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Sense {
    pub number: Option<u32>,
    pub label: Option<String>,
    pub text: String,
    pub example: Option<String>,
    pub subsenses: Vec<Sense>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Phrase {
    pub term: String,
    pub pronunciation: Option<String>,
    pub parts: Vec<PartOfSpeech>,
    pub origin: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Derivative {
    pub word: String,
    pub part_of_speech: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Attribution {
    pub text: String,
    pub licence: String,
    pub licence_url: String,
    pub source_url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notice: Option<Notice>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Notice {
    pub name: String,
    pub path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DictionaryInfo {
    /// The name is also the identity: [`Lookup::source`], [`Lookup::sources`], and
    /// [`Entry::source`] use it.
    pub name: String,
    pub state: DictionaryState,
    pub downloadable: bool,
    pub download_size: Option<u64>,
    pub disk_size: Option<u64>,
    pub kept: u64,
    pub installed_at: Option<Timestamp>,
    pub language: Option<String>,
    pub attribution: Option<Attribution>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DictionaryState {
    Ready,
    NotDownloaded,
    Downloading {
        done: u64,
        total: Option<u64>,
        seconds_left: Option<u64>,
    },
    Finishing {
        done: u64,
        total: u64,
    },
    Failed {
        message: String,
    },
}
