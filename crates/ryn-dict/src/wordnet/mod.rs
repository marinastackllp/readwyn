mod entry;
mod index;
mod lmf;
mod morphy;
#[cfg(test)]
mod test_files;

use ryn_text::text;
use std::collections::HashSet;
use std::fs;
use std::io::Read;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use parking_lot::{Mutex, MutexGuard};
use ryn_api::{Attribution, Entry, Lookup, Notice, Reading, fs_retry, fs_temp, word_key};
use unicode_normalization::UnicodeNormalization;

use crate::lookup::{spans, words};
use crate::{Dictionary, Offline};

pub use index::FORMAT;
use index::{Index, Record};

/// The README of the project spells the name so. The data spells it "Open English Wordnet".
// Not UI text: the name of a dictionary or a licence, which the app stores and compares, or the name of a folder.
pub const NAME: &str = "Open English WordNet";

/// GitHub redirects to its storage of release files (`storage_hosts` in
/// `crates/ryn-host/src/downloads.rs`).
/// `en-word.net` answers a `Range` request with 200 and the whole file, so a download from it
/// starts again after a stop.
pub const URLS: [&str; 2] = [
    "https://github.com/globalwordnet/english-wordnet/releases/download/2026-edition/english-wordnet-2026.xml.gz",
    "https://en-word.net/downloads/english-wordnet-2026.xml.gz",
];

pub const DOWNLOAD_SIZE: u64 = 11_400_000;

pub const DISK_SIZE: u64 = 26_000_000;

// Not UI text: the name of a dictionary or a licence, which the app stores and compares, or the name of a folder.
const FOLDER: &str = "WordNet";
const FILE: &str = "wordnet.db";
// Not UI text: the name of a dictionary or a licence, which the app stores and compares, or the name of a folder.
const NOTICE_FILE: &str = "WNDB_License.txt";
// Not UI text: the name of a dictionary or a licence, which the app stores and compares, or the name of a folder.
const NOTICE_NAME: &str = "WordNet License";

/// The licence asks that its notice goes with each copy of the database, also a copy for internal
/// use.
pub const NOTICE: &str = include_str!("WNDB_License.txt");
const PARTIAL: &str = "download.part";

/// A hostile file cannot fill the popover with readings. A word of the 2026 edition has at most 3
/// ("axes").
const BASES: usize = 8;

/// A term has up to 32 words, and each word can have several base forms: without this bound, the
/// combinations fill the memory.
const BASED_PHRASES: usize = 64;

const POSSESSIVES: &[&str] = &["my", "your", "his", "her", "its", "our", "their"];
const REFLEXIVES: &[&str] = &[
    "myself",
    "yourself",
    "himself",
    "herself",
    "itself",
    "ourselves",
    "yourselves",
    "themselves",
];

/// The "'s" of these words is "is" or "has". The dictionary has nouns of the same letters: "He" is
/// helium, and "IT" is information technology.
const NO_POSSESSIVE: &[&str] = &["he", "she", "it", "that", "what", "who"];

pub struct WordNet {
    folder: PathBuf,
    index: Mutex<Slot>,
}

struct Slot {
    index: Option<Index>,
    refused: Option<SystemTime>,
}

impl WordNet {
    pub fn new(dictionaries: &Path) -> WordNet {
        sweep_removed(dictionaries);
        let folder = dictionaries.join(FOLDER);
        fs_temp::sweep(&folder);
        let index = Index::open(&folder.join(FILE));
        WordNet {
            folder,
            index: Mutex::new(Slot {
                index,
                refused: None,
            }),
        }
    }

    fn file(&self) -> PathBuf {
        self.folder.join(FILE)
    }

    fn notice_file(&self) -> PathBuf {
        self.folder.join(NOTICE_FILE)
    }

    fn slot(&self) -> MutexGuard<'_, Slot> {
        let mut slot = self.index.lock();
        if slot.index.is_none() {
            let file = self.file();
            if let Ok(changed) = fs::metadata(&file).and_then(|m| m.modified())
                && slot.refused != Some(changed)
            {
                slot.index = Index::open(&file);
                if slot.index.is_none() {
                    slot.refused = Some(changed);
                }
            }
        }
        slot
    }

    fn with_index<T>(&self, f: impl FnOnce(&Index) -> T) -> Option<T> {
        self.slot().index.as_ref().map(f)
    }

    fn dictionaries(&self) -> Option<&Path> {
        self.folder.parent().filter(|p| !p.as_os_str().is_empty())
    }
}

/// This process holds the lock of the index while it removes, so its own renamed folder of an
/// earlier removal is no longer in use.
fn removed_folder(name: &str) -> bool {
    let prefix = format!(".{FOLDER}.");
    name.starts_with(&prefix)
        && fs_temp::temporary_process(name)
            .is_some_and(|pid| pid == std::process::id() || !fs_temp::process_runs(pid))
}

fn sweep_removed(dictionaries: &Path) {
    let Ok(entries) = fs::read_dir(dictionaries) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if removed_folder(&name) && entry.file_type().is_ok_and(|t| t.is_dir()) {
            let _ = fs_retry::remove_dir_all(&entry.path());
        }
    }
}

fn chosen(index: &Index, word: &str) -> Vec<Record> {
    let word = word.nfc().collect::<String>();
    let records = index.records(&word_key(&word));
    let exact: Vec<Record> = records.iter().filter(|r| r.word == word).cloned().collect();
    let lower = word.to_lowercase();
    let lowercase: Vec<Record> = records
        .iter()
        .filter(|r| r.word == lower && r.word != word)
        .cloned()
        .collect();
    let mut chars = word.chars();
    let capitalized = chars.next().is_some_and(char::is_uppercase)
        && chars.as_str() == chars.as_str().to_lowercase();
    match (exact.is_empty(), lowercase.is_empty()) {
        (_, false) if capitalized => lowercase.into_iter().chain(exact).collect(),
        (false, _) => exact,
        (true, false) => lowercase,
        (true, true) => records,
    }
}

fn bases(index: &Index, word: &str) -> Vec<String> {
    let key = word_key(word);
    let mut found: Vec<String> = Vec::new();
    let mut push = |base: String| {
        if word_key(&base) != key && !found.iter().any(|f| word_key(f) == word_key(&base)) {
            found.push(base);
        }
    };
    for lemma in index.lemmas_of_form(&key) {
        push(lemma);
    }
    for (class, candidate) in morphy::candidates(&key) {
        if index.has_in(&candidate, class) {
            push(candidate);
        }
    }
    found
}

fn possessor(word: &str) -> Option<&str> {
    word.strip_suffix(['s', 'S'])?
        .strip_suffix(['\'', '’', '‘'])
        .filter(|before| !before.is_empty() && !NO_POSSESSIVE.contains(&word_key(before).as_str()))
}

fn own_entry(index: &Index, term: &str) -> Option<Entry> {
    entry::entry(&chosen(index, term), NAME)
}

fn base_entries(index: &Index, word: &str) -> impl Iterator<Item = Entry> {
    let of_possessor = possessor(word)
        .into_iter()
        .flat_map(|word| std::iter::once(word.to_owned()).chain(bases(index, word)));
    bases(index, word)
        .into_iter()
        .chain(of_possessor)
        .filter_map(|base| own_entry(index, &base))
}

fn entry_of(index: &Index, term: &str) -> Option<Entry> {
    own_entry(index, term).or_else(|| base_entries(index, term).next())
}

fn phrase_bases(index: &Index, word: &str) -> Vec<String> {
    let lower = word.to_lowercase();
    if POSSESSIVES.contains(&lower.as_str()) {
        return vec![word.to_owned()];
    }
    let as_written = |base: String| {
        let mut chars = base.chars();
        match chars.next() {
            Some(first) if word.starts_with(char::is_uppercase) => {
                first.to_uppercase().chain(chars).collect()
            }
            _ => base,
        }
    };
    bases(index, word)
        .into_iter()
        .take(BASES)
        .chain([lower])
        .map(as_written)
        .collect()
}

fn phrase_forms(index: &Index, words: &[String]) -> Vec<String> {
    let mut based: Vec<Vec<String>> = vec![Vec::new()];
    for word in words {
        let bases = phrase_bases(index, word);
        based = based
            .iter()
            .flat_map(|before| {
                bases
                    .iter()
                    .map(|base| before.iter().chain([base]).cloned().collect())
            })
            .take(BASED_PHRASES)
            .collect();
    }
    let general = |words: &[String]| -> Vec<String> {
        words
            .iter()
            .map(|w| {
                let lower = w.to_lowercase();
                if POSSESSIVES.contains(&lower.as_str()) {
                    "one's".to_owned()
                } else if REFLEXIVES.contains(&lower.as_str()) {
                    "oneself".to_owned()
                } else {
                    w.clone()
                }
            })
            .collect()
    };
    let (first, others) = based.split_at(1);
    let nearest = [words, &first[0]];
    let mut seen = HashSet::new();
    nearest
        .iter()
        .map(|form| form.to_vec())
        .chain(nearest.iter().map(|form| general(form)))
        .chain(others.iter().flat_map(|form| [form.clone(), general(form)]))
        .map(|form| form.join(" "))
        .filter(|form| seen.insert(word_key(form)))
        .collect()
}

fn phrase_entry(index: &Index, words: &[String]) -> Option<Entry> {
    let of_possessor = || {
        let (last, before) = words.split_last()?;
        let mut words = before.to_vec();
        words.push(possessor(last)?.to_owned());
        phrase_forms(index, &words)
            .into_iter()
            .find(|form| index.has_in(&word_key(form), "n"))
    };
    phrase_forms(index, words)
        .into_iter()
        .find(|form| index.has(&word_key(form)))
        .or_else(of_possessor)
        .and_then(|form| entry_of(index, &form))
}

fn look_up(index: &Index, paragraph: &str, position: usize) -> Option<Lookup> {
    let chars: Vec<char> = paragraph.chars().collect();
    let words = words(&chars);
    let at = words.iter().position(|w| w.contains(&position))?;
    let text = |range: &Range<usize>| chars[range.clone()].iter().collect::<String>();

    let phrase = spans(&chars, &words, at).into_iter().find_map(|span| {
        let parts: Vec<String> = words[span.clone()].iter().map(&text).collect();
        let entry = phrase_entry(index, &parts)?;
        Some((words[span.start].start..words[span.end - 1].end, entry))
    });
    let word = words[at].clone();
    let written = text(&word);
    let own = own_entry(index, &written);
    let based = base_entries(index, &written).take(BASES);

    let reading = |range: Range<usize>, entry: Option<Entry>| Reading {
        text: text(&range),
        start: range.start as u32,
        end: range.end as u32,
        entry,
        saved: false,
    };
    let mut readings = Vec::new();
    let phrase_headword = phrase.as_ref().map(|(_, e)| word_key(&e.headword));
    if let Some((range, entry)) = phrase {
        readings.push(reading(range, Some(entry)));
    }
    let distinct = |entry: &Entry| phrase_headword.as_ref() != Some(&word_key(&entry.headword));
    let word_entries: Vec<Entry> = own.into_iter().chain(based).filter(distinct).collect();
    if word_entries.is_empty() {
        if phrase_headword.is_none() {
            readings.push(reading(word, None));
        }
    } else {
        for entry in word_entries {
            readings.push(reading(word.clone(), Some(entry)));
        }
    }
    Some(Lookup {
        source: NAME.to_owned(),
        sources: Vec::new(),
        readings,
    })
}

impl Dictionary for WordNet {
    fn name(&self) -> &str {
        NAME
    }

    fn look_up(&self, paragraph: &str, position: usize) -> Option<Lookup> {
        crate::lookup::on_shown_text(paragraph, position, |shown, at| {
            self.with_index(|index| look_up(index, shown, at)).flatten()
        })
    }

    fn entry(&self, term: &str) -> Option<Entry> {
        if crate::lookup::too_long(term) {
            return None;
        }
        let term = crate::lookup::shown(term);
        let words: Vec<String> = term.split_whitespace().map(str::to_owned).collect();
        self.with_index(|index| match words.len() {
            0 => None,
            1 => entry_of(index, &words[0]),
            _ => phrase_entry(index, &words),
        })
        .flatten()
    }

    fn available(&self) -> bool {
        self.slot().index.is_some()
    }

    fn offline(&self) -> Option<&dyn Offline> {
        Some(self)
    }

    fn attribution(&self) -> Option<Attribution> {
        Some(Attribution {
            text: text!("dict-wordnet-credit").to_owned(),
            // Not UI text: the name of a dictionary or a licence, which the app stores and compares, or the name of a folder.
            licence: "CC BY 4.0".to_owned(),
            licence_url: "https://creativecommons.org/licenses/by/4.0/".to_owned(),
            source_url: "https://en-word.net/".to_owned(),
            notice: Some(self.notice_file())
                .filter(|path| path.is_file())
                .map(|path| Notice {
                    name: NOTICE_NAME.to_owned(),
                    path,
                }),
        })
    }

    fn language(&self) -> Option<String> {
        Some(text!("dict-wordnet-language").to_owned())
    }
}

impl Offline for WordNet {
    fn urls(&self) -> Vec<String> {
        URLS.iter().map(|u| u.to_string()).collect()
    }

    fn download_size(&self) -> u64 {
        DOWNLOAD_SIZE
    }

    fn disk_size(&self) -> u64 {
        match fs::metadata(self.file()) {
            Ok(meta) if self.available() => meta.len(),
            _ => DISK_SIZE,
        }
    }

    fn partial_path(&self) -> PathBuf {
        self.folder.join(PARTIAL)
    }

    fn installed_at(&self) -> Option<SystemTime> {
        if !self.available() {
            return None;
        }
        fs::metadata(self.file()).and_then(|m| m.modified()).ok()
    }

    fn install(&self, data: &mut dyn Read) -> Result<(), String> {
        // The folder of the dictionaries above is never made here. If it is gone, the install
        // fails.
        if !self.folder.is_dir() {
            fs::create_dir(&self.folder).map_err(|e| {
                ryn_api::fault::Fault::of_io(&self.folder, &e).map_or_else(
                    || {
                        log::warn!("the folder of Open English WordNet: {e}");
                        text!("dict-wordnet-not-saved").to_owned()
                    },
                    ryn_api::fault::Fault::message,
                )
            })?;
        }
        // The licence text first: an index is never on this computer without it.
        let notice = self.notice_file();
        fs_temp::replace(&notice, NOTICE.as_bytes()).map_err(|e| {
            ryn_api::fault::Fault::of_io(&notice, &e).map_or_else(
                || {
                    log::warn!("the licence of Open English WordNet: {e}");
                    text!("dict-wordnet-not-saved").to_owned()
                },
                ryn_api::fault::Fault::message,
            )
        })?;
        let file = self.file();
        let built = index::build(data, &file);
        let mut slot = self.index.lock();
        match built {
            Ok(_) => {
                slot.index = Index::open_built(&file)?;
                if slot.index.is_some() {
                    Ok(())
                } else {
                    Err(text!("dict-wordnet-not-opened").to_owned())
                }
            }
            Err(error) => Err(error),
        }
    }

    /// The rename comes before the delete, so a stop leaves the dictionary whole or gone, never a
    /// part of it.
    fn remove(&self) -> std::io::Result<()> {
        let mut slot = self.index.lock();
        let Some(dictionaries) = self.dictionaries() else {
            slot.index = None;
            return fs_retry::remove_dir_all(&self.folder).or_else(missing_is_removed);
        };
        // Windows does not rename a folder that holds an open file.
        slot.index = None;
        let removed = dictionaries.join(fs_temp::temporary_name(FOLDER));
        match fs_retry::rename(&self.folder, &removed) {
            Ok(()) => {}
            // The sync below makes an earlier removal durable.
            Err(error)
                if error.kind() == std::io::ErrorKind::NotFound && !above_gone(dictionaries) => {}
            Err(error) => {
                slot.index = Index::open(&self.file());
                return Err(error);
            }
        }
        fs_temp::sync_folder_checked(dictionaries).or_else(missing_is_removed)?;
        sweep_removed(dictionaries);
        Ok(())
    }
}

/// If the app folder is gone, a missing folder of WordNet went away with it and is not a removed
/// one.
fn above_gone(dictionaries: &Path) -> bool {
    dictionaries
        .parent()
        .filter(|above| !above.as_os_str().is_empty())
        .is_some_and(|above| !above.is_dir())
}

fn missing_is_removed(error: std::io::Error) -> std::io::Result<()> {
    if error.kind() == std::io::ErrorKind::NotFound {
        Ok(())
    } else {
        Err(error)
    }
}

#[cfg(test)]
#[path = "wordnet_removal_tests.rs"]
mod wordnet_removal_tests;

#[cfg(test)]
#[path = "wordnet_folder_gone_tests.rs"]
mod wordnet_folder_gone_tests;

#[cfg(test)]
#[path = "wordnet_two_copies_tests.rs"]
mod wordnet_two_copies_tests;

#[cfg(test)]
#[path = "wordnet_phrase_case_tests.rs"]
mod wordnet_phrase_case_tests;

#[cfg(test)]
#[path = "wordnet_two_bases_tests.rs"]
mod wordnet_two_bases_tests;

#[cfg(test)]
#[path = "wordnet_possessive_tests.rs"]
mod wordnet_possessive_tests;

#[cfg(test)]
#[path = "wordnet_phrase_bases_tests.rs"]
mod wordnet_phrase_bases_tests;
