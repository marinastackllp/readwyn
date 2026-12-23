//! The books of the measure: `corpus/book-styles.json` of the private files
//! (`ryn_test_rules::private`), and their download into `.tools/books/styles/`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};

/// The wait after each download: Standard Ebooks refuses downloads that come too fast.
const PAUSE: std::time::Duration = std::time::Duration::from_secs(8);
/// The wait after a download that failed, before the next try.
const BACK_OFF: std::time::Duration = std::time::Duration::from_secs(120);
const TRIES: usize = 4;

/// One book of the measure.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Book {
    /// The name of the book in the tool: the folder of its images, the name of its file.
    pub id: String,
    /// Where the book comes from: `standard-ebooks`, `idpf`, or `corpus`.
    pub source: String,
    /// The address of the download. A book of `corpus/` has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The path of a book of `corpus/`, from the root of the private files.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// The SHA-256 of the file, in hex.
    pub sha256: String,
    pub licence: String,
    /// The styles that the book has (`describe`).
    pub styles: Vec<String>,
}

/// The root of the repository of the run (`ryn_test_rules::tree`), else the current
/// folder (a binary that runs on another machine than its build).
pub fn repo() -> PathBuf {
    ryn_test_rules::tree::root()
        .or_else(|_| std::env::current_dir())
        .unwrap_or_else(|_| PathBuf::from("."))
}

/// The path of the list in the private files, and in the clone of the private repository.
const LIST: &str = "corpus/book-styles.json";

/// The folder of the private files, or the cause of its absence with the remedy.
fn private_files() -> Result<PathBuf, String> {
    ryn_test_rules::private::folder()
}

/// The list in the clone of the private repository. A change of the list goes there: the
/// folder of the private files is a copy of one commit, and nothing writes to it.
fn list_of_the_clone() -> Result<PathBuf, String> {
    Ok(ryn_test_rules::private::clone_folder(&repo())?.join(LIST))
}

pub fn books_folder() -> PathBuf {
    repo().join(".tools/books/styles")
}

/// The list of the private files.
pub fn read_list() -> Result<Vec<Book>, String> {
    read_list_at(&private_files()?.join(LIST))
}

/// The list in the file `path`.
pub fn read_list_at(path: &Path) -> Result<Vec<Book>, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// Gives the SHA-256 of each book of `changed` to the book with its id in the list of the
/// clone of the private repository, and writes that list. Gives the path of the list. The
/// change reaches the other commands after a commit in the private repository, a new
/// commit hash in `tools/private-files.commit`, and `tools/private-files fetch`.
pub fn write_changed(changed: &[Book]) -> Result<PathBuf, String> {
    let path = list_of_the_clone()?;
    let mut list = read_list_at(&path)?;
    take_sha256(&mut list, changed);
    let mut text = serde_json::to_string_pretty(&list).map_err(|e| e.to_string())?;
    text.push('\n');
    fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(path)
}

fn take_sha256(list: &mut [Book], changed: &[Book]) {
    for book in changed {
        if let Some(slot) = list.iter_mut().find(|b| b.id == book.id) {
            slot.sha256.clone_from(&book.sha256);
        }
    }
}

impl Book {
    /// The EPUB file of the book on this machine: a book of `corpus/` is in the private
    /// files, a book that a command names by its path is at that path, and a downloaded
    /// book is in [`books_folder`].
    pub fn path(&self) -> Result<PathBuf, String> {
        match &self.file {
            Some(file) if Path::new(file).is_absolute() => Ok(PathBuf::from(file)),
            Some(file) => Ok(private_files()?.join(file)),
            None => Ok(books_folder().join(format!("{}.epub", self.id))),
        }
    }
}

pub fn sha256_of(path: &Path) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(ryn_hash::sha256_hex(&bytes))
}

/// The address that the page of an interstitial download goes on to: the `url=` of its
/// `<meta http-equiv="refresh">`, on the host of `from`. Standard Ebooks answers the
/// address of a book with such a page, which names the file with a download token.
pub fn refresh_target(page: &str, from: &str) -> Option<String> {
    let lower = page.to_ascii_lowercase();
    let at = lower.find("http-equiv=\"refresh\"")?;
    let tag_start = lower[..at].rfind('<')?;
    let tag_end = tag_start + lower[tag_start..].find('>')?;
    let tag = &page[tag_start..tag_end];
    let url_at = tag.to_ascii_lowercase().find("url=")? + 4;
    let rest = &tag[url_at..];
    let end = rest.find(['"', '\'']).unwrap_or(rest.len());
    let target = rest[..end].trim().replace("&amp;", "&");
    if target.starts_with("http://") || target.starts_with("https://") {
        return Some(target);
    }
    let scheme_end = from.find("://")? + 3;
    let host_end = from[scheme_end..]
        .find('/')
        .map_or(from.len(), |i| scheme_end + i);
    Some(format!("{}{}", &from[..host_end], target))
}

fn curl(url: &str, to: &Path) -> Result<(), String> {
    let status = Command::new("curl")
        .args(["-fsSL", "--retry", "3", "-o"])
        .arg(to)
        .arg(url)
        .status()
        .map_err(|e| format!("curl: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("curl {url}: {status}"))
    }
}

/// Downloads `url` to `to`: an EPUB starts with `PK`. A page of an interstitial download
/// goes on to its target once.
pub fn download(url: &str, to: &Path) -> Result<(), String> {
    let part = to.with_extension("part");
    curl(url, &part)?;
    let bytes = fs::read(&part).map_err(|e| e.to_string())?;
    if !bytes.starts_with(b"PK") {
        let page = String::from_utf8_lossy(&bytes);
        let target = refresh_target(&page, url)
            .ok_or_else(|| format!("{url}: no EPUB and no download page"))?;
        curl(&target, &part)?;
        let bytes = fs::read(&part).map_err(|e| e.to_string())?;
        if !bytes.starts_with(b"PK") {
            return Err(format!("{target}: no EPUB"));
        }
    }
    fs::rename(&part, to).map_err(|e| e.to_string())
}

/// Downloads the books of `books` that are missing, one at a time, and checks the SHA-256
/// of each. With `accept`, a book whose file has another SHA-256 (a new release of the
/// book) keeps the new file, and the book takes its new SHA-256. A book with no SHA-256
/// takes the SHA-256 of its file. The caller writes the changed books ([`write_changed`]).
/// The result is the failures, one line each, and whether a book changed.
pub fn fetch(books: &mut [Book], accept: bool) -> Result<(Vec<String>, bool), String> {
    fs::create_dir_all(books_folder()).map_err(|e| e.to_string())?;
    let mut failures = Vec::new();
    let mut changed = false;
    for book in books.iter_mut() {
        let path = book.path()?;
        if !path.exists() {
            let Some(url) = &book.url else {
                failures.push(format!("{}: {} is missing", book.id, path.display()));
                continue;
            };
            eprintln!("fetch {}", book.id);
            let mut result = download(url, &path);
            for _ in 1..TRIES {
                if result.is_ok() {
                    break;
                }
                // A server that answers too many downloads with an error (429) gives the
                // next ones again after a while.
                std::thread::sleep(BACK_OFF);
                result = download(url, &path);
            }
            std::thread::sleep(PAUSE);
            if let Err(e) = result {
                failures.push(format!("{}: {e}", book.id));
                continue;
            }
        }
        let sum = sha256_of(&path)?;
        if sum != book.sha256 {
            if accept || book.sha256.is_empty() {
                book.sha256 = sum;
                changed = true;
            } else {
                failures.push(format!(
                    "{}: the SHA-256 of {} is {sum}, the list says {} (a new release: \
                     `book-styles fetch --accept {}`)",
                    book.id,
                    path.display(),
                    book.sha256,
                    book.id
                ));
            }
        }
    }
    Ok((failures, changed))
}

#[cfg(test)]
#[path = "list_tests.rs"]
mod tests;
