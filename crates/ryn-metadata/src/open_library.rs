//! Open Library allows 1 request per second, and 3 if the `User-Agent` names the app and a contact.
//! A cover URL without a size suffix gives the original upload, often larger than `-L`. The Covers
//! API does not document it, so `-L` is the fallback.

use std::ops::Range;
use std::sync::Arc;

use ryn_http::{HttpClient, Request};
use ryn_parse::percent;
use serde_json::Value;

use crate::title::normalize_title;
use crate::{
    FetchedMetadata, LookupQuery, MAX_GENRES, MetadataError, MetadataSource, checked_isbn, network,
    non_empty_str, page_count, parse_json, service_id, status_error,
};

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

    fn edition(&self, path: &str) -> Result<Option<Value>, MetadataError> {
        let record = self.get(&format!("{BASE}{path}.json"))?;
        Ok(record.filter(|record| is_kind(record, "/type/edition")))
    }

    fn find(&self, query: &LookupQuery) -> Result<Option<Found>, MetadataError> {
        let edition_id = identifier(query, "openlibrary").filter(|id| is_key(id, 'M'));
        if let Some(id) = edition_id
            && let Some(edition) = self.edition(&format!("/books/{id}"))?
        {
            return Ok(Some(with_its_work(edition)));
        }
        if let Some(isbn) = identifier(query, "isbn").as_deref().and_then(checked_isbn) {
            return Ok(self.edition(&format!("/isbn/{isbn}"))?.map(with_its_work));
        }
        let Some(result) = self.search(query)? else {
            return Ok(None);
        };
        let work = work_key(&result["key"]);
        let edition = match non_empty_str(&result["cover_edition_key"]).filter(|id| is_key(id, 'M'))
        {
            Some(id) => self.edition(&format!("/books/{id}"))?,
            None => None,
        };
        if edition.is_none() && work.is_none() {
            return Ok(None);
        }
        let edition = edition.or_else(|| {
            result["cover_i"]
                .as_i64()
                .map(|id| serde_json::json!({ "covers": [id] }))
        });
        Ok(Some((edition, work)))
    }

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
        let mut work_error = None;
        let work = match work_key.as_deref() {
            Some(key) => match self.get(&format!("{BASE}{key}.json")) {
                Ok(work) => work.filter(|record| is_kind(record, "/type/work")),
                Err(error) if error.net_fault().is_some() => return Err(error),
                Err(error) => {
                    work_error = Some(error);
                    None
                }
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
        if metadata.cover_urls.is_empty() {
            metadata.cover_error = work_error;
        }
        if let Some(id) = non_empty_str(&edition["key"])
            .as_deref()
            .and_then(|key| key.strip_prefix("/books/"))
            .filter(|id| is_key(id, 'M'))
        {
            metadata
                .identifiers
                .insert("openlibrary".into(), id.to_owned());
        }
        if let Some(id) = work_key
            .as_deref()
            .and_then(|key| key.strip_prefix("/works/"))
        {
            metadata
                .identifiers
                .insert("openlibrary_work".into(), id.to_owned());
        }
        if let Some(isbn) = first(&edition["isbn_13"], checked_isbn)
            .or_else(|| first(&edition["isbn_10"], checked_isbn))
        {
            metadata.identifiers.insert("isbn".into(), isbn);
        }
        // Only the first ID counts, because the sync trusts it: a later one can be the ID of
        // another book.
        if let Some(goodreads) = edition["identifiers"]["goodreads"][0]
            .as_str()
            .and_then(service_id)
        {
            metadata.identifiers.insert("goodreads".into(), goodreads);
        }
        Ok(Some(metadata))
    }
}

fn is_key(id: &str, kind: char) -> bool {
    id.strip_prefix("OL")
        .and_then(|rest| rest.strip_suffix(kind))
        .is_some_and(|digits| {
            (1..=12).contains(&digits.len()) && digits.bytes().all(|b| b.is_ascii_digit())
        })
}

fn work_key(value: &Value) -> Option<String> {
    non_empty_str(value).filter(|key| {
        key.strip_prefix("/works/")
            .is_some_and(|id| is_key(id, 'W'))
    })
}

fn with_its_work(edition: Value) -> Found {
    let work = work_key(&edition["works"][0]["key"]);
    (Some(edition), work)
}

fn is_kind(record: &Value, kind: &str) -> bool {
    match &record["type"]["key"] {
        Value::Null => true,
        key => *key == kind,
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

fn first(values: &Value, check: fn(&str) -> Option<String>) -> Option<String> {
    values.as_array()?.iter().find_map(|v| check(v.as_str()?))
}

/// Open Library writes -1 for a removed cover.
fn cover_id(covers: &Value) -> Option<i64> {
    covers
        .as_array()?
        .iter()
        .filter_map(Value::as_i64)
        .find(|&id| id > 0)
}

/// Open Library gives plain text, often with Markdown marks. A line of dashes starts the notes of
/// the catalogue, for example "Also contained in:".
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

fn plain(line: &str) -> String {
    without_pairs(&without_pairs(&link_texts(line), 2), 1)
}

fn is_link_definition(line: &str) -> bool {
    line.strip_prefix('[')
        .and_then(|rest| rest.split_once("]:"))
        .is_some_and(|(label, target)| {
            !label.is_empty() && !label.contains(['[', ']']) && !target.trim().is_empty()
        })
}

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

fn without_pairs(text: &str, mark: usize) -> String {
    let marks: Vec<Asterisks> = asterisks(text)
        .filter(|run| (run.at.len() > 1) == (mark > 1) && !run.in_word)
        .collect();
    let mut out = String::new();
    let mut copied = 0;
    let mut next = 0;
    while let Some([open, close]) = marks.get(next..next + 2) {
        if open.opens && close.closes {
            out.push_str(&text[copied..open.at.end - mark]);
            out.push_str(&text[open.at.end..close.at.start]);
            copied = close.at.start + mark;
            next += 2;
        } else {
            next += 1;
        }
    }
    out.push_str(&text[copied..]);
    out
}

struct Asterisks {
    at: Range<usize>,
    in_word: bool,
    opens: bool,
    closes: bool,
}

fn asterisks(text: &str) -> impl Iterator<Item = Asterisks> {
    let mut from = 0;
    std::iter::from_fn(move || {
        let start = from + text[from..].find('*')?;
        let rest = text[start..].trim_start_matches('*');
        from = text.len() - rest.len();
        let before = text[..start].chars().next_back();
        let after = rest.chars().next();
        let after_word = before.is_some_and(char::is_alphanumeric);
        let before_word = after.is_some_and(char::is_alphanumeric);
        Some(Asterisks {
            at: start..from,
            in_word: after_word && before_word,
            opens: !after_word && after.is_some_and(|c| !c.is_whitespace()),
            closes: !before_word && before.is_some_and(|c| !c.is_whitespace()),
        })
    })
}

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

fn knows(subject: &str) -> bool {
    let class = ryn_library3d::genre::Table::standard().classify(subject);
    class.subject.is_some() || class.audience.is_some() || class.fiction || class.marker.is_some()
}
