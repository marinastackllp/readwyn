use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use parking_lot::Mutex;
use ryn_api::{BookEntry, BookList, BookListFault, BookListState, Timestamp};
use ryn_http::Request;

use crate::list::{MAX_LIST_BYTES, ReadList, read_list};
use crate::sources::Source;
use crate::{BookSourcesHost, covers};

fn list_file(host: &dyn BookSourcesHost, source: &Source) -> PathBuf {
    host.paths()
        .book_source_folder(source.id())
        .join("list.json")
}

#[derive(Default)]
pub(crate) struct KeptLists {
    asked: AtomicU64,
    /// The question whose answer each source keeps. The lock covers the write and the sweep, so that
    /// a late answer does not remove the covers of a newer list.
    kept: Mutex<HashMap<&'static str, u64>>,
}

impl KeptLists {
    fn ask(&self) -> u64 {
        self.asked.fetch_add(1, Ordering::Relaxed)
    }

    fn keep(
        &self,
        host: &dyn BookSourcesHost,
        source: &Source,
        question: u64,
        bytes: &[u8],
        entries: &[BookEntry],
    ) {
        let mut kept = self.kept.lock();
        if kept
            .get(source.id())
            .is_some_and(|newest| *newest > question)
        {
            return;
        }
        kept.insert(source.id(), question);
        ryn_api::fs_temp::sweep(&host.paths().book_source_folder(source.id()));
        match ryn_host::config::write_cache_if_changed(&list_file(host, source), bytes) {
            Ok(_) => covers::sweep(host, source, entries),
            // The older list stays in the file, and it still needs its covers.
            Err(e) => log::warn!("the book list of {} is not kept: {e}", source.id()),
        }
    }
}

pub(crate) fn book_list(
    host: &dyn BookSourcesHost,
    lists: &KeptLists,
    source: &Source,
) -> BookList {
    let file = list_file(host, source);
    let list = |entries, state, arrived| BookList {
        source: source.id().to_owned(),
        entries,
        state,
        arrived,
    };
    let question = lists.ask();
    match fetch(host, source) {
        Ok((bytes, entries)) => {
            lists.keep(host, source, question, &bytes, &entries);
            list(entries, BookListState::Fresh, Some(Timestamp::now()))
        }
        Err(fault) => match kept_entries(&file) {
            Some(entries) => list(entries, BookListState::Kept(fault), arrived(&file)),
            None => list(Vec::new(), BookListState::Missing(fault), None),
        },
    }
}

pub(crate) fn kept_book_list(
    host: &dyn BookSourcesHost,
    source: &Source,
) -> Option<Vec<BookEntry>> {
    kept_entries(&list_file(host, source))
}

/// A list without a change is not written again, so this is the day of its last change.
fn arrived(file: &Path) -> Option<Timestamp> {
    ryn_host::timestamp(std::fs::metadata(file).ok()?.modified().ok()?)
}

fn fetch(
    host: &dyn BookSourcesHost,
    source: &Source,
) -> Result<(Vec<u8>, Vec<BookEntry>), BookListFault> {
    let url = source.list_url();
    let request = Request::get(url)
        .redirects_within(&[])
        .limit(MAX_LIST_BYTES);
    let answer = ryn_host::network::client_for(host.http(), url).send(&request);
    let response = answer.map_err(|e| {
        log::warn!("no book list of {}: {e}", source.id());
        match e.net_fault() {
            Some(_) => BookListFault::NoConnection,
            None => BookListFault::BadAnswer,
        }
    })?;
    if response.is_web_page() {
        // The sign-in page of a public network.
        return Err(BookListFault::NoConnection);
    }
    if !response.is_success() {
        log::warn!("no book list of {}: {}", source.id(), response.status);
        return Err(BookListFault::BadAnswer);
    }
    let ReadList { entries, left_out } = read_list(&response.body)?;
    if let Some(first) = left_out.first() {
        log::warn!(
            "the book list of {}: {} entries are left out, first {first}",
            source.id(),
            left_out.len()
        );
        if entries.is_empty() {
            return Err(BookListFault::BadAnswer);
        }
    }
    Ok((response.body, entries))
}

fn kept_entries(file: &Path) -> Option<Vec<BookEntry>> {
    let bytes = read_limited(file, MAX_LIST_BYTES)?;
    read_list(&bytes).ok().map(|list| list.entries)
}

pub(crate) fn read_limited(file: &Path, max: u64) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    ryn_api::fs_open::read_no_wait(file)
        .ok()?
        .take(max + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    (bytes.len() as u64 <= max).then_some(bytes)
}

#[cfg(test)]
#[path = "kept_tests.rs"]
mod tests;
