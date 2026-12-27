use std::io::Read;
use std::path::{Path, PathBuf};

use ryn_api::{BookEntry, BookList, BookListFault, BookListState};
use ryn_http::Request;

use crate::list::{MAX_LIST_BYTES, ReadList, read_list};
use crate::sources::Source;
use crate::{BookSourcesHost, covers};

fn list_file(host: &dyn BookSourcesHost, source: &Source) -> PathBuf {
    host.paths()
        .book_source_folder(source.id())
        .join("list.json")
}

pub(crate) fn book_list(host: &dyn BookSourcesHost, source: &Source) -> BookList {
    let file = list_file(host, source);
    let list = |entries, state| BookList {
        source: source.id().to_owned(),
        entries,
        state,
    };
    match fetch(host, source) {
        Ok((bytes, entries)) => {
            match ryn_host::config::write_cache_if_changed(&file, &bytes) {
                Ok(_) => covers::sweep(host, source, &entries),
                // The older list stays in the file, and it still needs its covers.
                Err(e) => log::warn!("the book list of {} is not kept: {e}", source.id()),
            }
            list(entries, BookListState::Fresh)
        }
        Err(fault) => match kept_entries(&file) {
            Some(entries) => list(entries, BookListState::Kept(fault)),
            None => list(Vec::new(), BookListState::Missing(fault)),
        },
    }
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
