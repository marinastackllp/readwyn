use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::io::Read;
use std::path::Path;
use std::time::Duration;

use ryn_api::{BookEntry, SourceFile};
use ryn_book_sources::{check_cover, list};
use ryn_http::{HttpClient, PaceClock, Request};
use serde_json::Value;

use crate::bucket::{Bucket, PAUSE, TRIES, is_temporary};
use crate::layout::{Layout, source_file};

const LIST_TYPE: &str = "application/json";
const LIST_CACHE: &str = "public, max-age=300";
const FILE_CACHE: &str = "public, max-age=31536000, immutable";
const EPUB_TYPE: &str = "application/epub+zip";
const COVER_TYPE: &str = "image/jpeg";

/// A cache can hold the older book list for 5 minutes.
const LIST_WAIT: Duration = Duration::from_secs(6 * 60);

pub const ADD: &str = "--add-entries";
pub const CHANGE: &str = "--change-entries";
pub const REMOVE: &str = "--remove-entries";

fn read_file(layout: &Layout, out: &Path, file: &SourceFile) -> Result<Vec<u8>, String> {
    let path = layout.file_path(out, &file.sha256);
    let bytes = fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    if source_file(&bytes) != *file {
        return Err(format!(
            "{}: the content is not that of its name",
            path.display()
        ));
    }
    Ok(bytes)
}

/// The entries of OUT, if each file of each entry is there and right.
pub fn read_out(layout: &Layout, out: &Path) -> Result<Vec<BookEntry>, String> {
    let path = layout.list_path(out);
    let failed = |why: String| format!("{}: {why}", path.display());
    let bytes = fs::read(&path).map_err(|e| failed(format!("{e}: run `build` first")))?;
    let read = list::read_list(&bytes).map_err(|_| failed("it is no book list".to_owned()))?;
    if let Some(fault) = read.left_out.first() {
        return Err(failed(fault.to_string()));
    }
    for entry in &read.entries {
        read_file(layout, out, &entry.epub)?;
        let cover = read_file(layout, out, &entry.cover)?;
        check_cover(&entry.cover, &cover)
            .map_err(|e| format!("the cover of \"{}\": {e}", entry.title))?;
    }
    Ok(read.entries)
}

pub struct Upload<'a> {
    pub layout: &'a Layout,
    pub bucket: &'a Bucket<'a>,
    /// The way of the app to the files, without the token.
    pub web: &'a dyn HttpClient,
    pub clock: &'a dyn PaceClock,
    /// `YYYY-MM-DD`.
    pub today: String,
    /// Which of [`ADD`], [`CHANGE`], and [`REMOVE`] the caller gave. Nobody can take back a book
    /// that a reader downloaded, so a wrong OUT must not publish one.
    pub flags: Vec<&'static str>,
}

struct Live {
    bytes: Vec<u8>,
    entries: Vec<BookEntry>,
    /// The app cannot read all of it, so nobody can tell which entries a new list removes.
    damaged: bool,
}

impl Upload<'_> {
    pub fn run(
        &self,
        out: &Path,
        mut entries: Vec<BookEntry>,
        say: &mut dyn FnMut(String),
    ) -> Result<(), String> {
        let live = self.live()?;
        let before: HashMap<&str, &BookEntry> = live
            .iter()
            .flat_map(|live| &live.entries)
            .map(|entry| (entry.id.as_str(), entry))
            .collect();
        for entry in &mut entries {
            let known = before.get(entry.id.as_str());
            entry.added = known.map_or_else(|| self.today.clone(), |known| known.added.clone());
        }
        let bytes = list::write_list(&entries).map_err(|e| e.to_string())?;

        let changes = self.say_changes(live.as_ref(), &before, &entries, say);
        if live.as_ref().is_some_and(|live| live.damaged) && !self.flags.contains(&REMOVE) {
            return Err(format!(
                "the app cannot read all of the book list on the server. To replace it, run \
                 `upload` with {REMOVE}."
            ));
        }
        let missing: Vec<&str> = changes
            .into_iter()
            .filter(|(number, flag)| *number > 0 && !self.flags.contains(flag))
            .map(|(_, flag)| flag)
            .collect();
        if !missing.is_empty() {
            return Err(format!(
                "nothing is uploaded. If the changes above are right, add {} to the command.",
                missing.join(" ")
            ));
        }

        self.upload_files(out, &entries, say)?;

        if live.is_some_and(|live| live.bytes == bytes) {
            say("The book list on the server is already the same.".to_owned());
        } else {
            self.bucket.put(
                &self.layout.list_key(),
                bytes.clone(),
                LIST_TYPE,
                LIST_CACHE,
            )?;
        }
        self.wait_for_the_list(&bytes)?;
        say(format!(
            "{} has {} entries.",
            self.layout.list_url(),
            entries.len()
        ));
        Ok(())
    }

    /// Over the API: a cache of the download server can hold an older list.
    fn live(&self) -> Result<Option<Live>, String> {
        let key = self.layout.list_key();
        let Some(bytes) = self.bucket.get(&key, list::MAX_LIST_BYTES)? else {
            return Ok(None);
        };
        let (entries, damaged) = match list::read_list(&bytes) {
            Ok(read) => (read.entries, !read.left_out.is_empty()),
            Err(_) => (Vec::new(), true),
        };
        Ok(Some(Live {
            bytes,
            entries,
            damaged,
        }))
    }

    /// Gives the number of the entries that need each flag.
    fn say_changes(
        &self,
        live: Option<&Live>,
        before: &HashMap<&str, &BookEntry>,
        entries: &[BookEntry],
        say: &mut dyn FnMut(String),
    ) -> [(usize, &'static str); 3] {
        let (mut added, mut changed) = (0, 0);
        for entry in entries {
            match before.get(entry.id.as_str()) {
                None => {
                    added += 1;
                    say(format!("added: \"{}\" ({})", entry.title, entry.id));
                }
                Some(known) if *known != entry => {
                    changed += 1;
                    let fields = changed_fields(known, entry).join(", ");
                    say(format!(
                        "changed: \"{}\" ({}): {fields}",
                        entry.title, entry.id
                    ));
                }
                Some(_) => {}
            }
        }
        let after: HashSet<&str> = entries.iter().map(|entry| entry.id.as_str()).collect();
        let mut removed = 0;
        for entry in live.map_or(&[][..], |live| &live.entries) {
            if !after.contains(entry.id.as_str()) {
                removed += 1;
                say(format!("removed: \"{}\" ({})", entry.title, entry.id));
            }
        }
        say(format!(
            "{added} added, {changed} changed, {removed} removed, {} the same",
            entries.len() - added - changed
        ));
        [(added, ADD), (changed, CHANGE), (removed, REMOVE)]
    }

    fn upload_files(
        &self,
        out: &Path,
        entries: &[BookEntry],
        say: &mut dyn FnMut(String),
    ) -> Result<(), String> {
        let files: BTreeMap<String, (&SourceFile, &str)> = entries
            .iter()
            .flat_map(|entry| [(&entry.epub, EPUB_TYPE), (&entry.cover, COVER_TYPE)])
            .map(|(file, kind)| (self.layout.file_key(&file.sha256), (file, kind)))
            .collect();
        if files.is_empty() {
            return Ok(());
        }
        // Not from the download server: its cache could keep the answer "no".
        let known = self.bucket.list(&self.layout.files_prefix())?;
        let is_known = |key: &str, file: &SourceFile, kind: &str| {
            known
                .get(key)
                .is_some_and(|object| object.size == file.size && object.content_type == kind)
        };
        let mut uploaded = 0;
        for (n, (key, (file, kind))) in files.iter().enumerate() {
            let place = format!("{} of {}", n + 1, files.len());
            if is_known(key, file, kind) {
                say(format!("{place}: {key} is on the server"));
            } else {
                say(format!("{place}: {key} uploads ({} bytes)", file.size));
                let bytes = read_file(self.layout, out, file)?;
                self.bucket.put(key, bytes, kind, FILE_CACHE)?;
                uploaded += 1;
            }
            self.check_download(file)?;
        }
        say(format!(
            "{uploaded} files uploaded. The downloads of all {} files are right.",
            files.len()
        ));
        Ok(())
    }

    fn check_download(&self, file: &SourceFile) -> Result<(), String> {
        let url = self.layout.file_url(&file.sha256);
        let request = Request::get(&url).no_redirects();
        let mut tries = 1;
        loop {
            let fault = match self.web.download(&request) {
                Ok(download) if download.status == 200 => {
                    let body = download.body.take(file.size.saturating_add(1));
                    match ryn_hash::sha256_hex_of(body) {
                        Ok(hash) if hash == file.sha256.as_str() => return Ok(()),
                        Ok(_) => return Err(format!("{url}: the server gives another file")),
                        Err(e) => e.to_string(),
                    }
                }
                Ok(download) if is_temporary(download.status) => {
                    format!("HTTP {}", download.status)
                }
                Ok(download) => return Err(format!("{url}: HTTP {}", download.status)),
                Err(e) => e.to_string(),
            };
            if tries == TRIES {
                return Err(format!("{url}: {fault}"));
            }
            tries += 1;
            self.clock.sleep(PAUSE);
        }
    }

    fn wait_for_the_list(&self, bytes: &[u8]) -> Result<(), String> {
        let url = self.layout.list_url();
        let request = Request::get(url).no_redirects().limit(list::MAX_LIST_BYTES);
        let start = self.clock.now();
        loop {
            let fault = match self.web.send(&request) {
                Ok(answer) if answer.is_success() && answer.body == bytes => return Ok(()),
                Ok(answer) if answer.is_success() => "it gives another book list".to_owned(),
                Ok(answer) => format!("HTTP {}", answer.status),
                Err(e) => e.to_string(),
            };
            if self.clock.now().duration_since(start) >= LIST_WAIT {
                return Err(format!(
                    "{url}: {fault}. The new book list is in the bucket, but the server does not \
                     give it."
                ));
            }
            self.clock.sleep(PAUSE);
        }
    }
}

fn changed_fields(before: &BookEntry, after: &BookEntry) -> Vec<String> {
    let fields = |entry: &BookEntry| match serde_json::to_value(entry) {
        Ok(Value::Object(fields)) => fields,
        _ => serde_json::Map::new(),
    };
    let (before, after) = (fields(before), fields(after));
    let names: std::collections::BTreeSet<&String> = before.keys().chain(after.keys()).collect();
    names
        .into_iter()
        .filter(|name| before.get(*name) != after.get(*name))
        .cloned()
        .collect()
}

#[cfg(test)]
#[path = "upload_tests.rs"]
mod tests;
