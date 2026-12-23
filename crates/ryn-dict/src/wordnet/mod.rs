//! Open English WordNet for offline use. The app downloads the 2026 edition of Open
//! English WordNet (WN-LMF XML, gzip), builds an index once, and looks words up in it on
//! this computer.
//!
//! The lookup finds the words at a position as the other dictionaries do:
//!
//! - A phrase of two to four words around the position, longest first, is tried as the
//!   page has it, then with each word in its base form ("gave up" → "give up"), then each
//!   of these two forms with every possessive as "one's" and every reflexive pronoun as
//!   "oneself" ("find their feet" → "find one's feet"). Only white space may separate the
//!   words of a phrase.
//! - The word at the position is the next reading if its headword differs from the
//!   phrase. A word that the index has as written
//!   ("found") shows its own entry first, and the entry of its base form ("find") as the
//!   reading after it. A word that the index does not have ("gave") shows the entry of
//!   its base form ("give"). A word with more than one base form ("leaves") has a reading
//!   for each. My Words shows the first.
//! - The base forms of a word: the headwords whose irregular form it is (the `Form`
//!   elements of the file), then the forms of the rules of detachment of `morphy(7WN)`
//!   that the index has in their part of speech ([`morphy`]).
//! - A word in another case: a word with a capital first letter ("May" at the start of a
//!   sentence) shows the lower-case entries first, then its own; other words show the
//!   entries of their exact case if there are any, else the lower-case entries, else all
//!   the entries of their key (`chosen`).

mod entry;
mod index;
mod lmf;
mod morphy;
#[cfg(test)]
mod test_files;

use ryn_text::text;
use std::fs;
use std::io::Read;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use parking_lot::{Mutex, MutexGuard};
use ryn_api::{Attribution, Entry, Lookup, Notice, Reading, fs_retry, fs_temp, word_key};

use crate::lookup::{spans, words};
use crate::{Dictionary, Offline};

pub use index::FORMAT;
use index::{Index, Record};

/// The name of the dictionary, as the README of the project spells it. The data spells it
/// "Open English Wordnet" (the attribute `label` of `Lexicon`).
// Not UI text: the name of a dictionary or a licence, which the app stores and compares, or the name of a folder.
pub const NAME: &str = "Open English WordNet";

/// The file of the 2026 edition of Open English WordNet (WN-LMF XML, gzip) on the releases
/// of the project, then the same file on the site of the project. Readwyn does not host
/// the file. The download takes the first address that answers with the file: a server that
/// the app cannot reach, a 404, or a 410 goes to the next one.
///
/// 1. GitHub answers with a redirect to its storage of release files
///    (`storage_hosts` in `crates/ryn-host/src/downloads.rs`).
/// 2. `https://en-word.net/downloads/` answers a `Range` request with 200 and the whole
///    file, so a download from it starts again after a stop.
pub const URLS: [&str; 2] = [
    "https://github.com/globalwordnet/english-wordnet/releases/download/2026-edition/english-wordnet-2026.xml.gz",
    "https://en-word.net/downloads/english-wordnet-2026.xml.gz",
];

/// The size of the download, about (2026 edition: 11,306,835 bytes).
pub const DOWNLOAD_SIZE: u64 = 11_400_000;

/// The size of the index on this computer, about. The index of the 2026 edition measured
/// 22.9 MB in the example build and 25.8 MB in the app on Linux in December 2026: the
/// deflated records of the two builds differ in size.
pub const DISK_SIZE: u64 = 26_000_000;

// Not UI text: the name of a dictionary or a licence, which the app stores and compares, or the name of a folder.
const FOLDER: &str = "WordNet";
const FILE: &str = "wordnet.db";
// Not UI text: the name of a dictionary or a licence, which the app stores and compares, or the name of a folder.
const NOTICE_FILE: &str = "WNDB_License.txt";
// Not UI text: the name of a dictionary or a licence, which the app stores and compares, or the name of a folder.
const NOTICE_NAME: &str = "WordNet License";

/// The WordNet License of Princeton University, as `WNDB_License.txt` of the tag
/// `2026-edition` gives it, byte for byte. The licence asks that its notice goes with each
/// copy of the database, also a copy for internal use, so the install writes it beside the
/// index (`NOTICE_FILE`) before the build of the index, and the removal deletes it with the
/// folder. The owner chose the kept text over a link to the text on GitHub: it works
/// offline and keeps the notice with the copy.
pub const NOTICE: &str = include_str!("WNDB_License.txt");
const PARTIAL: &str = "download.part";

/// The most base forms of one word that a lookup shows, so that a hostile file cannot fill the
/// popover with readings. A word of the 2026 edition has at most 3 ("axes").
const BASES: usize = 8;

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

/// Open English WordNet on this computer. It is available once the app downloaded it.
pub struct WordNet {
    folder: PathBuf,
    index: Mutex<Slot>,
}

/// The index of Open English WordNet in this process.
struct Slot {
    index: Option<Index>,
    /// The time of the last change of an index file that did not open (another format).
    /// The file is not opened again until it changes.
    refused: Option<SystemTime>,
}

impl WordNet {
    /// Open English WordNet with its data in `<dictionaries>/WordNet`. A folder of WordNet
    /// that a stopped removal renamed goes now, and so does a temporary file of a build of
    /// the index that a stopped process left.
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

    /// The file of the WordNet License beside the index ([`NOTICE`]).
    fn notice_file(&self) -> PathBuf {
        self.folder.join(NOTICE_FILE)
    }

    /// The lock of the index. A slot without an index opens `wordnet.db` if the file is
    /// there now: another copy of the app installed Open English WordNet, or a folder that
    /// went away came back. An index of another format is not opened again until the file
    /// changes ([`Slot`]).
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

    /// The folder of the dictionaries, above the folder of Open English WordNet.
    fn dictionaries(&self) -> Option<&Path> {
        self.folder.parent().filter(|p| !p.as_os_str().is_empty())
    }
}

/// Whether `name` in the folder of the dictionaries is a folder of WordNet that a
/// removal renamed ([`fs_temp::temporary_name`]), and the process that renamed it no
/// longer runs or is this process. This process holds the lock of the index while it
/// removes, so its own renamed folder of an earlier removal is no longer in use.
fn removed_folder(name: &str) -> bool {
    let prefix = format!(".{FOLDER}.");
    name.starts_with(&prefix)
        && fs_temp::temporary_process(name)
            .is_some_and(|pid| pid == std::process::id() || !fs_temp::process_runs(pid))
}

/// Deletes the folders of WordNet in `dictionaries` that a removal renamed and did not
/// delete: a kill, a power loss, or an error of the disk before the delete ended.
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

/// The records of a word, in the order that the entry shows them.
fn chosen(index: &Index, word: &str) -> Vec<Record> {
    let records = index.records(&word_key(word));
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

/// The base forms of `word`, in order: the headwords whose irregular form it is, then the
/// candidates of the rules of detachment that the index has in their part of speech
/// ([`morphy`]). Without `word` itself, and without a word twice.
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

/// The entry of a word or a phrase as the index has it.
fn own_entry(index: &Index, term: &str) -> Option<Entry> {
    entry::entry(&chosen(index, term), NAME)
}

/// The entries of the base forms of `word`, in the order of [`bases`].
fn base_entries(index: &Index, word: &str) -> impl Iterator<Item = Entry> {
    bases(index, word)
        .into_iter()
        .filter_map(|base| own_entry(index, &base))
}

/// The entry of a word or a phrase: its own entry, else the entry of its base form.
fn entry_of(index: &Index, term: &str) -> Option<Entry> {
    own_entry(index, term).or_else(|| base_entries(index, term).next())
}

/// The base form of a word in a phrase: its first base form, else the word in lower case. A
/// word with a capital first letter keeps it ("Hearts" → "Heart").
fn base(index: &Index, word: &str) -> String {
    let base = bases(index, word)
        .into_iter()
        .next()
        .unwrap_or_else(|| word.to_lowercase());
    let mut chars = base.chars();
    match chars.next() {
        Some(first) if word.starts_with(char::is_uppercase) => {
            first.to_uppercase().chain(chars).collect()
        }
        _ => base,
    }
}

/// The forms of a phrase to look up, in order: as written, with the base form of each
/// word, and both with possessives as "one's" and reflexives as "oneself".
fn phrase_forms(index: &Index, words: &[String]) -> Vec<String> {
    let base: Vec<String> = words.iter().map(|w| base(index, w)).collect();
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
    let mut forms: Vec<String> = Vec::new();
    for form in [words.to_vec(), base.clone(), general(words), general(&base)] {
        let form = form.join(" ");
        if !forms.iter().any(|f| word_key(f) == word_key(&form)) {
            forms.push(form);
        }
    }
    forms
}

/// The entry of a phrase: the first of its forms that the index has.
fn phrase_entry(index: &Index, words: &[String]) -> Option<Entry> {
    phrase_forms(index, words)
        .into_iter()
        .find(|form| index.has(&word_key(form)))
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
        // Every dictionary gives no entry for a term over the cap of words.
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
        // Only the folder of WordNet: the folder of the dictionaries above it is never
        // made here. If it is gone, the install fails.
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
        // The build writes another file; the index stays open until the new one is in
        // place.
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

    /// Removes Open English WordNet in one durable step: the index, the kept bytes of a
    /// download, and the license text. The folder of WordNet gets a temporary name beside
    /// it ([`fs_temp::temporary_name`]), and the folder of the dictionaries is synced with a
    /// check. Then the renamed folder is deleted. A stop leaves the dictionary whole or
    /// gone, never a part of it. If the rename fails, the index stays open. If the sync
    /// fails, the call fails: after a power loss, the dictionary can be there or gone. If
    /// the folder above the folder of the dictionaries (the app folder) is gone, the call
    /// fails (`fault-folder-gone`): the folder of WordNet went away with it, and comes back
    /// with it (`above_gone`). A missing folder of WordNet under an app folder that is
    /// there is no error: the dictionary is not on this computer.
    fn remove(&self) -> std::io::Result<()> {
        let mut slot = self.index.lock();
        let Some(dictionaries) = self.dictionaries() else {
            slot.index = None;
            return fs_retry::remove_dir_all(&self.folder).or_else(missing_is_removed);
        };
        // The index closes before the rename: Windows does not rename a folder that holds
        // an open file.
        slot.index = None;
        let removed = dictionaries.join(fs_temp::temporary_name(FOLDER));
        match fs_retry::rename(&self.folder, &removed) {
            Ok(()) => {}
            // No folder: Open English WordNet is not on this computer. The sync below makes an
            // earlier removal durable.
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

/// Whether the folder above `dictionaries` (the app folder) is gone. Then a missing folder
/// of WordNet is a folder that went away, not a removed one.
fn above_gone(dictionaries: &Path) -> bool {
    dictionaries
        .parent()
        .filter(|above| !above.as_os_str().is_empty())
        .is_some_and(|above| !above.is_dir())
}

/// A folder that is missing has nothing to remove.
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
