//! The Open Library metadata source.
//!
//! The source uses the public JSON API of openlibrary.org (https://openlibrary.org/developers/api).
//! The API needs no key. Open Library asks each app to name itself and a contact in the
//! `User-Agent` header, and allows 1 request per second without it and 3 with it.
//!
//! 1. It finds the edition: by `identifiers["openlibrary"]` (an edition ID such as
//!    `OL22597282M`), else by the ISBN, else by a search with the title and the first
//!    author. A search takes the first result with the same title, and its
//!    `cover_edition_key`. A query with a valid ISBN does not search: the ISBN decides.
//! 2. It reads the work of the edition (`works[0]`), or the work of the search result.
//!
//! The edition gives the identifiers, the page count, and the cover. The work gives the
//! description and the genres, and a cover if the edition has none. A search result
//! without an edition gives only the values of its work.
//!
//! The cover URL without a size suffix gives the original upload, often larger than the
//! size `-L`. The Covers API documents only the sizes S, M, and L, so the source gives
//! `-L` as the fallback of the original.

use std::sync::Arc;

use ryn_http::{HttpClient, Request};
use ryn_parse::percent;
use serde_json::Value;

use crate::{
    FetchedMetadata, LookupQuery, MAX_GENRES, MetadataError, MetadataSource, checked_isbn, network,
    non_empty_str, page_count, parse_json, service_id, status_error,
};

/// The edition, if the result has one, and the work key.
type Found = (Option<Value>, Option<String>);

const BASE: &str = "https://openlibrary.org";
const COVERS: &str = "https://covers.openlibrary.org/b/id";

const SEARCH_LIMIT: usize = 5;

pub struct OpenLibrarySource {
    http: Arc<dyn HttpClient>,
    user_agent: String,
}

impl OpenLibrarySource {
    pub fn new(http: Arc<dyn HttpClient>) -> Self {
        OpenLibrarySource {
            http,
            user_agent: crate::user_agent(),
        }
    }

    /// The JSON at `url`, or `None` for status 404. A redirect stays on openlibrary.org: an
    /// answer of the API comes from Open Library (`docs/security.md`).
    fn get(&self, url: &str) -> Result<Option<Value>, MetadataError> {
        let request = Request::get(url)
            .header("User-Agent", &self.user_agent)
            .redirects_within(&[]);
        let response = self.http.send(&request).map_err(network)?;
        match response.status {
            404 => Ok(None),
            _ if response.is_success() => parse_json(&response).map(Some),
            status => Err(status_error(status)),
        }
    }

    /// The edition and the work key for `query`. The edition is `None` for a search
    /// result without an edition. `Ok(None)` means that Open Library does not know the
    /// book.
    fn find(&self, query: &LookupQuery) -> Result<Option<Found>, MetadataError> {
        let edition_url =
            if let Some(id) = identifier(query, "openlibrary").filter(|id| is_key(id, 'M')) {
                Some(format!("{BASE}/books/{id}.json"))
            } else {
                identifier(query, "isbn")
                    .as_deref()
                    .and_then(checked_isbn)
                    .map(|isbn| format!("{BASE}/isbn/{isbn}.json"))
            };
        if let Some(url) = edition_url {
            return Ok(self.get(&url)?.map(|edition| {
                let work = work_key(&edition["works"][0]["key"]);
                (Some(edition), work)
            }));
        }
        let Some(result) = self.search(query)? else {
            return Ok(None);
        };
        let work = work_key(&result["key"]);
        let edition = match non_empty_str(&result["cover_edition_key"]).filter(|id| is_key(id, 'M'))
        {
            Some(id) => self.get(&format!("{BASE}/books/{id}.json"))?,
            None => None,
        };
        if edition.is_none() && work.is_none() {
            return Ok(None);
        }
        // The cover of the result stands in for the cover of a missing edition.
        let edition = edition.or_else(|| {
            result["cover_i"]
                .as_i64()
                .map(|id| serde_json::json!({ "covers": [id] }))
        });
        Ok(Some((edition, work)))
    }

    /// The first search result whose title is the title of `query`.
    fn search(&self, query: &LookupQuery) -> Result<Option<Value>, MetadataError> {
        let title = query.title.trim();
        if title.is_empty() {
            return Ok(None);
        }
        let mut url = format!(
            "{BASE}/search.json?title={}&limit={SEARCH_LIMIT}&fields=key,title,cover_edition_key,cover_i",
            percent::encode(title)
        );
        if let Some(author) = query
            .authors
            .iter()
            .map(|a| a.trim())
            .find(|a| !a.is_empty())
        {
            url.push_str(&format!("&author={}", percent::encode(author)));
        }
        let Some(json) = self.get(&url)? else {
            return Ok(None);
        };
        let wanted = normalize_title(title);
        // The search asks for SEARCH_LIMIT results: a longer list reads no further.
        Ok(json["docs"]
            .as_array()
            .into_iter()
            .flatten()
            .take(SEARCH_LIMIT)
            .find(|doc| {
                doc["title"]
                    .as_str()
                    .is_some_and(|t| normalize_title(t) == wanted)
            })
            .cloned())
    }
}

impl MetadataSource for OpenLibrarySource {
    fn id(&self) -> &'static str {
        "openlibrary"
    }

    fn name(&self) -> &'static str {
        // Not UI text: the name of a service.
        "Open Library"
    }

    fn with_http(&self, http: Arc<dyn HttpClient>) -> Arc<dyn MetadataSource> {
        Arc::new(OpenLibrarySource::new(http))
    }

    fn fetch(&self, query: &LookupQuery) -> Result<Option<FetchedMetadata>, MetadataError> {
        let Some((edition, work_key)) = self.find(query)? else {
            return Ok(None);
        };
        // The work only adds the description and the genres: an answer that fails, or a
        // record of another type, leaves them out, and the values of the edition stay. A
        // fault of the network fails the source, so that the book never takes the values of
        // only one source (docs/storage.md, "Faults of the computer").
        let work = match work_key.as_deref() {
            Some(key) => match self.get(&format!("{BASE}{key}.json")) {
                Ok(work) => work.filter(is_work),
                Err(error) if error.net_fault().is_some() => return Err(error),
                Err(_) => None,
            },
            None => None,
        };
        let null = Value::Null;
        let edition = edition.as_ref().unwrap_or(&null);
        let work = work.as_ref().unwrap_or(&null);

        let mut metadata = FetchedMetadata {
            source: "openlibrary".into(),
            page_count: page_count(&edition["number_of_pages"]),
            description: description(&work["description"])
                .or_else(|| description(&edition["description"])),
            genres: genres(&work["subjects"]),
            cover_urls: cover_id(&edition["covers"])
                .or_else(|| cover_id(&work["covers"]))
                .map(|id| {
                    vec![
                        format!("{COVERS}/{id}.jpg?default=false"),
                        format!("{COVERS}/{id}-L.jpg?default=false"),
                    ]
                })
                .unwrap_or_default(),
            ..FetchedMetadata::default()
        };
        if let Some(id) = non_empty_str(&edition["key"])
            .as_deref()
            .and_then(|key| key.strip_prefix("/books/"))
            .filter(|id| is_key(id, 'M'))
        {
            metadata
                .identifiers
                .insert("openlibrary".into(), id.to_owned());
        }
        // The work of the edition: Library health takes two editions of one work as one
        // book ("Same book, other edition").
        if let Some(id) = work_key
            .as_deref()
            .and_then(|key| key.strip_prefix("/works/"))
        {
            metadata
                .identifiers
                .insert("openlibrary_work".into(), id.to_owned());
        }
        // Each identifier is checked on the value as Open Library sends it.
        if let Some(isbn) = first(&edition["isbn_13"], checked_isbn)
            .or_else(|| first(&edition["isbn_10"], checked_isbn))
        {
            metadata.identifiers.insert("isbn".into(), isbn);
        }
        // The sync of a reading service trusts the Goodreads ID: only the first one counts, so
        // a list whose first ID is not digits gives none, not the ID of another book.
        if let Some(goodreads) = edition["identifiers"]["goodreads"][0]
            .as_str()
            .and_then(service_id)
        {
            metadata.identifiers.insert("goodreads".into(), goodreads);
        }
        Ok(Some(metadata))
    }
}

/// Whether `id` is an Open Library ID of the kind `kind`: "OL", digits, and `kind` (`M` for
/// an edition, `W` for a work). A key of an answer goes into the path of the next request,
/// so another form, for example one with `..` or `/`, is left out (`docs/security.md`).
fn is_key(id: &str, kind: char) -> bool {
    id.strip_prefix("OL")
        .and_then(|rest| rest.strip_suffix(kind))
        .is_some_and(|digits| {
            (1..=12).contains(&digits.len()) && digits.bytes().all(|b| b.is_ascii_digit())
        })
}

/// The key of a work, `/works/OL<digits>W`, from `value`, or `None` for another form.
fn work_key(value: &Value) -> Option<String> {
    non_empty_str(value).filter(|key| {
        key.strip_prefix("/works/")
            .is_some_and(|id| is_key(id, 'W'))
    })
}

/// Whether the answer of a work address is a work: a record of another type (an author, a
/// redirect) gives no values of the work. A record without a type counts as a work.
fn is_work(record: &Value) -> bool {
    match &record["type"]["key"] {
        Value::Null => true,
        kind => *kind == "/type/work",
    }
}

fn identifier(query: &LookupQuery, key: &str) -> Option<String> {
    query
        .identifiers
        .get(key)
        .map(|v| v.trim())
        .filter(|v| !v.is_empty())
        .map(str::to_owned)
}

/// The first value of a JSON array of strings that `check` takes, as `check` gives it.
fn first(values: &Value, check: fn(&str) -> Option<String>) -> Option<String> {
    values.as_array()?.iter().find_map(|v| check(v.as_str()?))
}

/// The first cover ID of a JSON array. Open Library writes -1 for a removed cover.
fn cover_id(covers: &Value) -> Option<i64> {
    covers
        .as_array()?
        .iter()
        .filter_map(Value::as_i64)
        .find(|&id| id > 0)
}

/// Lowercases `title`, collapses whitespace, and removes a series suffix in parentheses,
/// for example `" (Dune Chronicles, #1)"`.
fn normalize_title(title: &str) -> String {
    let mut title = title.trim();
    if title.ends_with(')')
        && let Some(open) = title.rfind('(')
        && open > 0
    {
        title = title[..open].trim_end();
    }
    title
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// The description as HTML. Open Library gives plain text, as a string or as an object
/// with a `value`. A blank line starts a paragraph and a line break stays one. A line of
/// dashes starts the notes of the catalogue (for example "Also contained in:"); the
/// description ends before it.
///
/// The text often has Markdown marks. A link (`[text](url)` or `[text][1]`) keeps only
/// its text, and a line that defines a link (`[1]: https://...`) goes. A pair of `**` or
/// `*` around words goes, and the words stay. A mark without a partner stays.
fn description(value: &Value) -> Option<String> {
    let text = non_empty_str(value).or_else(|| non_empty_str(&value["value"]))?;
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut lines = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.len() >= 3 && trimmed.chars().all(|c| c == '-') {
            break;
        }
        if is_link_definition(trimmed) {
            continue;
        }
        lines.push(plain(trimmed));
    }
    crate::text_html(&lines.join("\n"))
}

/// A line of Markdown as plain text: the text of each link, without the marks of
/// emphasis.
fn plain(line: &str) -> String {
    without_pairs(&without_pairs(&link_texts(line), "**"), "*")
}

/// True if `line` defines the target of a reference link: `[1]: https://example.org`.
fn is_link_definition(line: &str) -> bool {
    line.strip_prefix('[')
        .and_then(|rest| rest.split_once("]:"))
        .is_some_and(|(label, target)| {
            !label.is_empty() && !label.contains(['[', ']']) && !target.trim().is_empty()
        })
}

/// `line` with each link `[text](url)` or `[text][ref]` as its text.
fn link_texts(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(open) = rest.find('[') {
        let Some(close) = rest[open..].find(']').map(|i| open + i) else {
            break;
        };
        let label = &rest[open + 1..close];
        let after = &rest[close + 1..];
        let target = match after.as_bytes().first() {
            Some(b'(') => after.find(')'),
            Some(b'[') => after.find(']'),
            _ => None,
        };
        match target {
            Some(end) if !label.is_empty() => {
                out.push_str(&rest[..open]);
                out.push_str(label);
                rest = &after[end + 1..];
            }
            _ => {
                out.push_str(&rest[..=open]);
                rest = &rest[open + 1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// `text` without each pair of `mark` around words (`**bold**`, `*italic*`). A mark
/// with a space inside it ("5 * 3 * 2") or without a partner stays.
fn without_pairs(text: &str, mark: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find(mark) {
        let after = &rest[start + mark.len()..];
        let close = after.find(mark).filter(|&end| {
            let inner = &after[..end];
            !inner.is_empty() && !inner.starts_with(' ') && !inner.ends_with(' ')
        });
        match close {
            Some(end) => {
                out.push_str(&rest[..start]);
                out.push_str(&after[..end]);
                rest = &after[end + mark.len()..];
            }
            None => {
                out.push_str(&rest[..start + mark.len()]);
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// The genres from the subjects of a work, in their order, at most [`MAX_GENRES`].
///
/// The subjects mix genres with terms of the catalogue. The source drops a subject that
/// is a machine tag (it has `:` or `=`), that names a place or a person in parentheses,
/// that is a heading with subdivisions (it has a comma), that names a list, a review, or
/// an award, or that describes the copy rather than the book (a reading format or a
/// lending flag). It keeps only a subject that the genre table of Readwyn knows ([`knows`]).
/// It drops a subject that differs from an earlier one only in case or in a hyphen.
fn genres(subjects: &Value) -> Vec<String> {
    let mut genres: Vec<String> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for subject in subjects.as_array().into_iter().flatten() {
        let Some(subject) = non_empty_str(subject) else {
            continue;
        };
        if subject.contains([':', '=', '(', ',']) || !is_genre(&subject) {
            continue;
        }
        let key = subject.to_lowercase().replace('-', " ");
        if seen.contains(&key) {
            continue;
        }
        seen.push(key);
        genres.push(subject);
        if genres.len() == MAX_GENRES {
            break;
        }
    }
    genres
}

/// Whether a subject without punctuation is a genre, not a term of the catalogue.
fn is_genre(subject: &str) -> bool {
    let lower = subject.to_lowercase();
    // Not UI text: the words of a subject of Open Library, data that the app reads.
    let catalogue_words = [
        "new york times",
        "bestseller",
        "award",
        "reviewed",
        "large type",
        "large print",
        "accessible book",
        "daisy",
        "in library",
        "lending library",
        "overdrive",
    ];
    !catalogue_words.iter().any(|word| lower.contains(word)) && knows(subject)
}

/// True if the genre table of Readwyn (`ryn_library3d::genre::Table`) classifies `subject`:
/// a genre, an audience, or only fiction or nonfiction. A subject that the table does not
/// know ("Authors", "Boys", "Benefactors") is a term of the catalogue.
fn knows(subject: &str) -> bool {
    let class = ryn_library3d::genre::Table::standard().classify(subject);
    class.subject.is_some() || class.audience.is_some() || class.fiction || class.marker.is_some()
}
