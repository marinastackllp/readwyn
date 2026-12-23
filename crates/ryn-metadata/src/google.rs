//! A search gives only the small covers (`thumbnail`, `smallThumbnail`). The request for one volume
//! gives `extraLarge` and `large` for some volumes.

use std::sync::Arc;

use ryn_http::HttpClient;
use ryn_parse::percent;
use serde_json::Value;

use crate::title::normalize_title;
use crate::{
    FetchedMetadata, LookupQuery, MAX_GENRES, MetadataError, MetadataSource, checked_isbn,
    get_found, non_empty_str, page_count, parse_json,
};

const VOLUMES: &str = "https://www.googleapis.com/books/v1/volumes";

pub struct GoogleBooksSource {
    http: Arc<dyn HttpClient>,
    api_key: Option<String>,
}

impl GoogleBooksSource {
    pub fn new(http: Arc<dyn HttpClient>, api_key: Option<String>) -> Self {
        let api_key = api_key
            .map(|k| k.trim().to_owned())
            .filter(|k| !k.is_empty());
        GoogleBooksSource { http, api_key }
    }

    fn keyed(&self, mut url: String, first: bool) -> String {
        if let Some(key) = &self.api_key {
            let sep = if first { '?' } else { '&' };
            url.push_str(&format!("{sep}key={}", percent::encode(key)));
        }
        url
    }

    /// A search gives only the small covers.
    fn large_covers(&self, id: &str) -> Result<Vec<String>, MetadataError> {
        let url = self.keyed(format!("{VOLUMES}/{}", percent::encode(id)), true);
        let Some(response) = get_found(self.http.as_ref(), &url)? else {
            return Ok(Vec::new());
        };
        let json = parse_json(&response)?;
        if json["id"].as_str() != Some(id) {
            return Ok(Vec::new());
        }
        let links = &json["volumeInfo"]["imageLinks"];
        Ok(["extraLarge", "large"]
            .iter()
            .filter_map(|size| non_empty_str(&links[*size]))
            .filter_map(|url| clean_cover_url(&url))
            .collect())
    }

    fn url(&self, query: &LookupQuery) -> Option<String> {
        let q = if let Some(isbn) = isbn_of(query) {
            // Not UI text: a query of Google Books.
            format!("isbn:{isbn}")
        } else {
            let title = query.title.trim();
            if title.is_empty() {
                return None;
            }
            // Not UI text: a query of Google Books.
            let mut q = format!("intitle:{}", percent::encode(title));
            if let Some(author) = query
                .authors
                .iter()
                .map(|a| a.trim())
                .find(|a| !a.is_empty())
            {
                q.push_str(&format!("+inauthor:{}", percent::encode(author)));
            }
            q
        };
        Some(self.keyed(format!("{VOLUMES}?q={q}"), false))
    }
}

impl MetadataSource for GoogleBooksSource {
    fn id(&self) -> &'static str {
        "google"
    }

    fn name(&self) -> &'static str {
        // Not UI text: the name of a service.
        "Google Books"
    }

    fn with_http(&self, http: Arc<dyn HttpClient>) -> Arc<dyn MetadataSource> {
        Arc::new(GoogleBooksSource {
            http,
            api_key: self.api_key.clone(),
        })
    }

    fn fetch(&self, query: &LookupQuery) -> Result<Option<FetchedMetadata>, MetadataError> {
        let Some(url) = self.url(query) else {
            return Ok(None);
        };
        let Some(response) = get_found(self.http.as_ref(), &url)? else {
            return Ok(None);
        };
        let json = parse_json(&response)?;
        let mut items = json["items"].as_array().into_iter().flatten();
        let item = if isbn_of(query).is_some() {
            items.next()
        } else {
            let wanted = normalize_title(&query.title);
            items.find(|item| has_title(&item["volumeInfo"], &wanted))
        };
        let Some(item) = item else {
            return Ok(None);
        };
        let mut metadata = parse_volume(item);
        if let Some(id) = metadata.identifiers.get("google").cloned() {
            let mut urls = match self.large_covers(&id) {
                Ok(urls) => urls,
                Err(error) if error.net_fault().is_some() => return Err(error),
                Err(error) => {
                    metadata.cover_error = Some(error);
                    Vec::new()
                }
            };
            for url in metadata.cover_urls.drain(..) {
                if !urls.contains(&url) {
                    urls.push(url);
                }
            }
            metadata.cover_urls = urls;
        }
        Ok(Some(metadata))
    }
}

fn isbn_of(query: &LookupQuery) -> Option<String> {
    checked_isbn(query.identifiers.get("isbn")?)
}

fn has_title(info: &Value, wanted: &str) -> bool {
    let Some(title) = info["title"].as_str() else {
        return false;
    };
    normalize_title(title) == wanted
        || info["subtitle"]
            .as_str()
            .is_some_and(|subtitle| normalize_title(&format!("{title}: {subtitle}")) == wanted)
}

fn parse_volume(item: &Value) -> FetchedMetadata {
    let info = &item["volumeInfo"];
    let description = non_empty_str(&info["description"])
        .map(|html| {
            use ryn_parse::markup::{MAX_DESCRIPTION_BYTES, cut_markup, plain_formatting};
            cut_markup(&plain_formatting(&html), MAX_DESCRIPTION_BYTES)
        })
        .filter(|html| !html.trim().is_empty());
    let mut metadata = FetchedMetadata {
        source: "google".into(),
        description,
        page_count: page_count(&info["pageCount"]),
        ..FetchedMetadata::default()
    };
    if let Some(id) = non_empty_str(&item["id"]).filter(|id| is_volume_id(id)) {
        metadata.identifiers.insert("google".into(), id);
    }
    if let Some(isbn) = isbn(&info["industryIdentifiers"]) {
        metadata.identifiers.insert("isbn".into(), isbn);
    }
    let mut seen = std::collections::HashSet::new();
    'categories: for category in info["categories"].as_array().into_iter().flatten() {
        for genre in category.as_str().unwrap_or_default().split(" / ") {
            let genre = genre.trim();
            if !genre.is_empty()
                // Not UI text: a category of Google Books, data that the app reads.
                && genre != "General"
                && seen.insert(genre.to_owned())
            {
                metadata.genres.push(genre.to_owned());
                if metadata.genres.len() == MAX_GENRES {
                    break 'categories;
                }
            }
        }
    }
    let links = &info["imageLinks"];
    metadata.cover_urls = ["thumbnail", "smallThumbnail"]
        .into_iter()
        .find_map(|key| non_empty_str(&links[key]).and_then(|url| clean_cover_url(&url)))
        .into_iter()
        .collect();
    metadata
}

fn isbn(identifiers: &Value) -> Option<String> {
    let of_type = |wanted: &str| {
        identifiers
            .as_array()?
            .iter()
            .filter(|id| id["type"] == wanted)
            .find_map(|id| checked_isbn(id["identifier"].as_str()?))
    };
    of_type("ISBN_13").or_else(|| of_type("ISBN_10"))
}

fn is_volume_id(id: &str) -> bool {
    (1..=64).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

const COVER_HOST: &str = "books.google.com";
const COVER_PATHS: [&str; 2] = ["/books/content", "/books/publisher/content"];

/// The other hosts under `googleusercontent.com` hold the files of users (Google Drive, photos).
const CONTENT_HOST: &str = "books.googleusercontent.com";

/// The link comes from the answer: a hostile one could point the app at this computer, the local
/// network, or another path of the host.
fn is_cover_link(host: &str, path: &str) -> bool {
    let dotted = path.split('/').any(|segment| {
        let segment = segment.to_ascii_lowercase().replace("%2e", ".");
        segment == "." || segment == ".."
    }) || path.contains('\\')
        || path.to_ascii_lowercase().contains("%2f")
        || path.to_ascii_lowercase().contains("%5c");
    if dotted {
        return false;
    }
    match host {
        COVER_HOST => COVER_PATHS.contains(&path),
        CONTENT_HOST => true,
        _ => false,
    }
}

/// `edge=curl` draws a page curl on the cover.
fn clean_cover_url(url: &str) -> Option<String> {
    let (scheme, rest) = url.trim().split_once("://")?;
    if !scheme.eq_ignore_ascii_case("http") && !scheme.eq_ignore_ascii_case("https") {
        return None;
    }
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let host = rest[..end].to_ascii_lowercase();
    let path_end = rest[end..]
        .find(['?', '#'])
        .map_or(rest.len(), |offset| end + offset);
    if !host
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
        || !is_cover_link(&host, &rest[end..path_end])
    {
        return None;
    }
    let url = format!("https://{host}{}", &rest[end..]);
    let Some((base, query)) = url.split_once('?') else {
        return Some(url);
    };
    let query: Vec<&str> = query.split('&').filter(|p| *p != "edge=curl").collect();
    Some(if query.is_empty() {
        base.to_owned()
    } else {
        format!("{base}?{}", query.join("&"))
    })
}

#[cfg(test)]
#[path = "google_cover_url_tests.rs"]
mod cover_url_tests;
