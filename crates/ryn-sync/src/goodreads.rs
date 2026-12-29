//! Goodreads answers 200 to `a=remove` on the exclusive shelf "read" and leaves the book there.
//! `review/destroy` answers 401.
//! Goodreads keeps the reads and the progress updates of a user with the edition, not with the
//! review. A switch of the edition hides them, and a switch back shows them again.
//! Every method that reads a review gives at most its first 300 characters.

use std::collections::HashMap;
use std::str::FromStr;
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::{
    DeveloperKeyState, MAX_BOOK_SHELVES, MAX_SHELF_NAME, ReadingStatus, ServiceEdition, Timestamp,
    rating,
};
use ryn_http::{HttpClient, Method, NetFault, Request, Response, parse_form};
use ryn_parse::percent;
use time::OffsetDateTime;
use time::macros::format_description;

use crate::oauth::{OAuthClock, SigningKeys, SystemOAuthClock, authorization_header};
use crate::xml::{self, Element};
use crate::{
    BookState, Credentials, DeveloperKey, MAX_LIBRARY_BYTES, MAX_REVIEW, PendingAuth, RemoteBook,
    ShelfCount, SyncError, SyncService,
};

const BASE: &str = "https://www.goodreads.com";
pub const GOODREADS_ID: &str = "goodreads";
/// The terms of the API say: "Not request any method more than once a second."
pub const GOODREADS_PACE: std::time::Duration = std::time::Duration::from_secs(1);
const PAGE_SIZE: u32 = 200;
/// The API gives at most 300 characters of a review; the margin is for white space. A cut review
/// that does not count as cut would replace the whole review of the library.
pub(crate) const CUT_REVIEW: usize = 290;
/// A guard against a server that never reports the last page.
const MAX_PAGES: u32 = 500;
/// The documentation gives no limit. A request of 50 ids worked.
const WORK_IDS_PER_REQUEST: usize = 50;
const ERROR_BODY_LIMIT: usize = 200;
/// In bytes. A real token has some dozens of characters.
pub(crate) const MAX_TOKEN: usize = 1024;

pub struct GoodreadsService {
    http: Arc<dyn HttpClient>,
    configured: DeveloperKey,
    saved: Mutex<Option<DeveloperKey>>,
    clock: Arc<dyn OAuthClock>,
    user: Mutex<Option<(String, String)>>,
}

impl GoodreadsService {
    pub fn new(http: Arc<dyn HttpClient>, key: DeveloperKey) -> Self {
        Self::with_clock(http, key, Arc::new(SystemOAuthClock))
    }

    pub fn with_clock(
        http: Arc<dyn HttpClient>,
        key: DeveloperKey,
        clock: Arc<dyn OAuthClock>,
    ) -> Self {
        GoodreadsService {
            http,
            configured: key,
            saved: Mutex::new(None),
            clock,
            user: Mutex::new(None),
        }
    }

    fn key(&self) -> DeveloperKey {
        self.saved
            .lock()
            .clone()
            .unwrap_or_else(|| self.configured.clone())
    }

    fn ensure_configured(&self) -> Result<(), SyncError> {
        if self.key().is_placeholder() {
            return Err(SyncError::NotConfigured(
                // Not UI text: an error for developers: a build without a key of Goodreads.
                "no Goodreads developer key is configured".to_owned(),
            ));
        }
        Ok(())
    }

    fn ensure_ready(&self, credentials: &Credentials) -> Result<(), SyncError> {
        self.ensure_configured()?;
        if credentials.token.is_empty() || credentials.secret.is_empty() {
            return Err(SyncError::NotConnected);
        }
        Ok(())
    }

    fn signed(
        &self,
        method: Method,
        path: &str,
        form: &[(String, String)],
        token: Option<(&str, &str)>,
    ) -> Request {
        let url = format!("{BASE}{path}");
        let key = self.key();
        let keys = SigningKeys {
            consumer_key: &key.key,
            consumer_secret: &key.secret,
            token: token.map(|(t, _)| t),
            token_secret: token.map(|(_, s)| s).unwrap_or(""),
        };
        // Goodreads refuses a PUT that is signed with the fields of its form (401 "Invalid OAuth
        // Request").
        let signed_form = if method == Method::Put { &[][..] } else { form };
        let header = authorization_header(method, &url, signed_form, &keys, self.clock.as_ref());
        let request = match method {
            Method::Post | Method::Put => Request::form(method, url, form),
            Method::Get | Method::Delete => Request::new(method, url),
        };
        // No redirects: another address would get the signature.
        // Not UI text: a header of HTTP.
        request.header("Authorization", &header).no_redirects()
    }

    fn user_signed(
        &self,
        method: Method,
        path: &str,
        form: &[(String, String)],
        credentials: &Credentials,
    ) -> Request {
        self.signed(
            method,
            path,
            form,
            Some((&credentials.token, &credentials.secret)),
        )
    }

    fn send_raw(&self, request: &Request, secrets: &[&str]) -> Result<Response, SyncError> {
        let response = self.http.send(request).map_err(|e| {
            let detail = self.redact(&e.to_string(), secrets);
            match e.net_fault() {
                Some(fault) => SyncError::Net { fault, detail },
                None => SyncError::Network(detail),
            }
        })?;
        if is_portal(&response) {
            return Err(SyncError::Net {
                fault: NetFault::Portal,
                // Not UI text: an error for developers: the user reads the fault.
                detail: format!(
                    "a web page with status {} came in place of the answer",
                    response.status
                ),
            });
        }
        Ok(response)
    }

    fn send(&self, request: &Request, secrets: &[&str]) -> Result<Response, SyncError> {
        let response = self.send_raw(request, secrets)?;
        self.check_status(response, secrets)
    }

    fn check_status(&self, response: Response, secrets: &[&str]) -> Result<Response, SyncError> {
        if response.is_success() {
            return Ok(response);
        }
        let body: String = response.text().chars().take(ERROR_BODY_LIMIT).collect();
        Err(SyncError::Status(
            response.status,
            self.redact(body.trim(), secrets),
        ))
    }

    fn redact(&self, message: &str, secrets: &[&str]) -> String {
        let mut out = message.to_owned();
        let key = self.key();
        let mut all: Vec<&str> = vec![
            &key.key,
            &key.secret,
            &self.configured.key,
            &self.configured.secret,
        ];
        all.extend_from_slice(secrets);
        // Longer secrets first: one secret can contain another.
        all.sort_by_key(|s| std::cmp::Reverse(s.len()));
        for secret in all {
            if !secret.is_empty() {
                out = out.replace(secret, "[redacted]");
            }
        }
        out
    }

    fn parse_xml(
        &self,
        response: &Response,
        secrets: &[&str],
        reads_text: &dyn Fn(&str) -> bool,
    ) -> Result<Element, SyncError> {
        let error = |e: String| {
            let e: String = e.chars().take(ERROR_BODY_LIMIT).collect();
            SyncError::Parse(self.redact(&e, secrets))
        };
        let text = xml::decode(&response.body).map_err(error)?;
        xml::parse_reading(&text, reads_text).map_err(error)
    }

    fn send_form(
        &self,
        method: Method,
        path: &str,
        fields: &[(String, String)],
        credentials: &Credentials,
    ) -> Result<Response, SyncError> {
        let secrets = [credentials.token.as_str(), credentials.secret.as_str()];
        let request = self.user_signed(method, path, fields, credentials);
        self.send(&request, &secrets)
    }

    fn user_id(&self, credentials: &Credentials) -> Result<String, SyncError> {
        if let Some((token, id)) = self.user.lock().as_ref()
            && *token == credentials.token
        {
            return Ok(id.clone());
        }
        let secrets = [credentials.token.as_str(), credentials.secret.as_str()];
        let request = self.user_signed(Method::Get, "/api/auth_user", &[], credentials);
        let response = self.send(&request, &secrets)?;
        let root = self.parse_xml(&response, &secrets, &|_| false)?;
        if count_named(&root, "user") != 1 {
            return Err(SyncError::Parse(
                // Not UI text: an error of the protocol of Goodreads, for developers.
                "the auth_user response does not name one user".to_owned(),
            ));
        }
        let id = root
            .find("user")
            .and_then(|user| user.attr("id"))
            .map(str::trim)
            .filter(|id| is_id(id))
            // Not UI text: an error of the protocol of Goodreads, for developers.
            .ok_or_else(|| SyncError::Parse("the auth_user response has no user id".to_owned()))?
            .to_owned();
        *self.user.lock() = Some((credentials.token.clone(), id.clone()));
        Ok(id)
    }

    /// With `since`, `query` must sort by `date_updated`, newest first: the read stops at the first
    /// older book.
    fn read_list(
        &self,
        credentials: &Credentials,
        query: &str,
        since: Option<Timestamp>,
    ) -> Result<Vec<RemoteBook>, SyncError> {
        self.ensure_ready(credentials)?;
        let user_id = self.user_id(credentials)?;
        let secrets = [credentials.token.as_str(), credentials.secret.as_str()];
        let mut books = Vec::new();
        let mut kept: usize = 0;
        let mut last_end = 0;
        for page in 1..=MAX_PAGES {
            let path = format!(
                "/review/list/{}.xml?v=2&{query}&per_page={PAGE_SIZE}&page={page}",
                percent::encode(&user_id)
            );
            let request = self.user_signed(Method::Get, &path, &[], credentials);
            let response = self.send(&request, &secrets)?;
            let root = self.parse_xml(&response, &secrets, &reads_review_text)?;
            let reviews = (root.name == "GoodreadsResponse")
                .then(|| root.children("reviews").next())
                .flatten()
                // Not UI text: an error of the protocol of Goodreads, for developers.
                .ok_or_else(|| SyncError::Parse("the review list has no reviews".to_owned()))?;
            let mut count: u32 = 0;
            for review in reviews.children("review") {
                count += 1;
                if count > PAGE_SIZE {
                    return Err(SyncError::Parse(format!(
                        // Not UI text: an error of the protocol of Goodreads, for developers.
                        "a page of the review list has more than {PAGE_SIZE} reviews"
                    )));
                }
                if !review.text_at("book/id").is_some_and(|id| is_id(&id)) {
                    continue;
                }
                let book = parse_review(review)?;
                if let Some(since) = since
                    && book.updated_at.is_none_or(|t| t < since)
                {
                    return Ok(books);
                }
                if book
                    .state
                    .review
                    .as_ref()
                    .is_some_and(|r| r.len() > MAX_REVIEW)
                {
                    return Err(SyncError::Parse(format!(
                        // Not UI text: an error of the protocol of Goodreads, for developers.
                        "a review of the review list has more than {MAX_REVIEW} bytes"
                    )));
                }
                kept = kept.saturating_add(text_bytes(&book));
                if kept > MAX_LIBRARY_BYTES {
                    return Err(SyncError::Parse(format!(
                        // Not UI text: an error of the protocol of Goodreads, for developers.
                        "the review list has more than {MAX_LIBRARY_BYTES} bytes of text"
                    )));
                }
                books.push(book);
            }
            let number = |name: &str| {
                reviews
                    .attr(name)
                    .and_then(|v| v.trim().parse::<u64>().ok())
            };
            let (end, total) = (number("end").unwrap_or(0), number("total").unwrap_or(0));
            if count == 0 || end >= total {
                return Ok(books);
            }
            if end <= last_end {
                return Err(SyncError::Parse(
                    // Not UI text: an error of the protocol of Goodreads, for developers.
                    "the review list does not go on to its next page".to_owned(),
                ));
            }
            last_end = end;
        }
        Err(SyncError::Parse(format!(
            // Not UI text: an error of the protocol of Goodreads, for developers.
            "the review list does not end within {MAX_PAGES} pages"
        )))
    }

    fn read_shelf_counts(&self, credentials: &Credentials) -> Result<Vec<ShelfCount>, SyncError> {
        self.ensure_ready(credentials)?;
        let user_id = self.user_id(credentials)?;
        let secrets = [credentials.token.as_str(), credentials.secret.as_str()];
        let mut shelves = Vec::new();
        let mut last_end = 0;
        for page in 1..=MAX_PAGES {
            let path = format!(
                "/shelf/list.xml?user_id={}&page={page}",
                percent::encode(&user_id)
            );
            let request = self.user_signed(Method::Get, &path, &[], credentials);
            let response = self.send(&request, &secrets)?;
            let root = self.parse_xml(&response, &secrets, &|name| {
                matches!(name, "name" | "book_count" | "exclusive_flag")
            })?;
            // Not UI text: an error of the protocol of Goodreads, for developers.
            let parse = |what: &str| SyncError::Parse(format!("the shelf list {what}"));
            let list = (root.name == "GoodreadsResponse")
                .then(|| root.children("shelves").next())
                .flatten()
                // Not UI text: as `parse`.
                .ok_or_else(|| parse("has no shelves"))?;
            let mut count = 0;
            for shelf in list.children("user_shelf") {
                count += 1;
                let name = shelf
                    .text_at("name")
                    .and_then(|n| ryn_parse::clean::clean_value(&n))
                    // Not UI text: as `parse`.
                    .ok_or_else(|| parse("has a shelf without a name"))?;
                let books = shelf
                    .text_at("book_count")
                    .and_then(|c| c.trim().parse::<u64>().ok())
                    // Not UI text: as `parse`.
                    .ok_or_else(|| parse("has a shelf without its number of books"))?;
                let exclusive = shelf
                    .text_at("exclusive_flag")
                    .is_some_and(|f| f.trim() == "true");
                shelves.push(ShelfCount {
                    name,
                    books,
                    exclusive,
                });
            }
            let number = |name: &str| list.attr(name).and_then(|v| v.trim().parse::<u64>().ok());
            let (end, total) = (number("end").unwrap_or(0), number("total").unwrap_or(0));
            if count == 0 || end >= total {
                return Ok(shelves);
            }
            if end <= last_end {
                // Not UI text: as `parse`.
                return Err(parse("does not go on to its next page"));
            }
            last_end = end;
        }
        Err(SyncError::Parse(format!(
            // Not UI text: an error of the protocol of Goodreads, for developers.
            "the shelf list does not end within {MAX_PAGES} pages"
        )))
    }
}

/// Goodreads can answer an error with a web page, so a web page is a portal only with a status of
/// success.
fn is_portal(response: &Response) -> bool {
    response.status == 511 || (response.is_success() && response.is_web_page())
}

fn parse_token_pair(response: &Response) -> Result<(String, String), SyncError> {
    let text = response.text();
    let fields = parse_form(ryn_parse::bytes::text_without_boms(&text).trim());
    let value = |name: &str| {
        fields
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.clone())
            .filter(|v| !v.is_empty())
    };
    match (value("oauth_token"), value("oauth_token_secret")) {
        (Some(token), Some(secret)) if token.len() > MAX_TOKEN || secret.len() > MAX_TOKEN => {
            Err(SyncError::Parse(format!(
                // Not UI text: an error of the protocol of Goodreads, for developers.
                "a token of the token response has more than {MAX_TOKEN} bytes"
            )))
        }
        (Some(token), Some(secret)) => Ok((token, secret)),
        _ => Err(SyncError::Parse(
            // Not UI text: an error of the protocol of Goodreads, for developers.
            "the token response has no oauth_token or oauth_token_secret".to_owned(),
        )),
    }
}

pub fn parse_goodreads_date(text: &str) -> Option<Timestamp> {
    date_time(text).map(Timestamp::from_datetime)
}

/// Keeps the day as Goodreads writes it: midnight UTC marks a day (`ryn_host::zone::read_day`).
fn parse_goodreads_day(text: &str) -> Option<Timestamp> {
    let day = date_time(text)?.date();
    Some(Timestamp::from_datetime(day.midnight().assume_utc()))
}

fn date_time(text: &str) -> Option<OffsetDateTime> {
    let text = text.trim();
    let (_, rest) = text.split_once(' ')?;
    let format = format_description!(
        // Not UI text: the format of a date of Goodreads.
        "[month repr:short] [day] [hour]:[minute]:[second] [offset_hour sign:mandatory][offset_minute] [year]"
    );
    OffsetDateTime::parse(rest.trim(), format).ok()
}

/// The tree of a page keeps the text of no other element, so a long description costs no memory.
const REVIEW_TEXTS: [&str; 12] = [
    "id",
    "rating",
    "precise_rating",
    "isbn13",
    "title",
    "name",
    "body",
    "spoiler_flag",
    "started_at",
    "read_at",
    "read_count",
    "date_updated",
];

fn reads_review_text(name: &str) -> bool {
    REVIEW_TEXTS.contains(&name)
}

fn status_for_shelf(name: &str) -> Option<ReadingStatus> {
    ReadingStatus::from_str(name).ok()
}

pub(crate) fn precise_rating(text: &str) -> Option<u8> {
    text.trim()
        .parse::<f64>()
        .ok()
        .filter(|stars| stars.is_finite())
        .map(|stars| (stars.clamp(0.0, 5.0) * f64::from(rating::QUARTERS)).round() as u8)
        .filter(|quarters| *quarters > 0)
}

pub(crate) struct Shelves {
    pub status: Option<ReadingStatus>,
    pub custom_exclusive: Option<String>,
    pub normal: Vec<String>,
}

/// A push never removes the book from a shelf that this function leaves out of `normal`.
pub(crate) fn shelf_state<'a>(
    shelves_of_book: impl Iterator<Item = (&'a str, Option<&'a str>)>,
) -> Shelves {
    let mut status = None;
    let mut custom_exclusive = None;
    let mut shelves = Vec::new();
    for (name, exclusive) in shelves_of_book {
        let Some(name) = ryn_parse::clean::clean_value(name)
            .filter(|n| n.chars().any(char::is_alphanumeric) && n.len() <= MAX_SHELF_NAME)
        else {
            continue;
        };
        let name = name.as_str();
        if let Some(shelf_status) = status_for_shelf(name) {
            // A normal shelf can have the name of a status, for example "next-up".
            if exclusive != Some("false") {
                status = status.or(Some(shelf_status));
            }
        } else if exclusive == Some("true") {
            custom_exclusive = custom_exclusive.or(Some(name.to_owned()));
        } else {
            shelves.push(name.to_owned());
        }
    }
    shelves.sort();
    shelves.dedup();
    shelves.truncate(MAX_BOOK_SHELVES);
    Shelves {
        status,
        custom_exclusive: custom_exclusive.filter(|_| status.is_none()),
        normal: shelves,
    }
}

fn parse_review(review: &Element) -> Result<RemoteBook, SyncError> {
    let remote_id = review
        .text_at("book/id")
        // Not UI text: an error of the protocol of Goodreads, for developers.
        .ok_or_else(|| SyncError::Parse("a review has no book id".to_owned()))?;
    // `rating` gives the quarter stars rounded to a whole star.
    let rating = review
        .text_at("precise_rating")
        .and_then(|r| precise_rating(&r))
        .or_else(|| {
            review
                .text_at("rating")
                .and_then(|r| r.parse::<u8>().ok())
                .map(|stars| rating::from_whole_stars(stars.min(5)))
        })
        .filter(|quarters| *quarters > 0);

    let shelves = shelf_state(review.at("shelves").into_iter().flat_map(|list| {
        list.children("shelf").filter_map(|shelf| {
            shelf
                .attr("name")
                .map(|name| (name, shelf.attr("exclusive")))
        })
    }));

    // A date that does not read must not look like a date that the user cleared.
    let read_at = match review.text_at("read_at") {
        Some(text) => Some(parse_goodreads_day(&text).ok_or_else(|| {
            // Not UI text: an error of the protocol of Goodreads, for developers.
            SyncError::Parse("the date read of a review does not read".to_owned())
        })?),
        None => None,
    };
    let authors = review
        .at("book/authors")
        .map(|authors| {
            authors
                .children("author")
                .filter_map(|author| author.text_at("name"))
                .collect()
        })
        .unwrap_or_default();

    Ok(RemoteBook {
        remote_id,
        work_id: review.text_at("book/work/id").filter(|id| is_id(id)),
        review_id: review.text_at("id").filter(|id| is_id(id)),
        isbn13: review.text_at("book/isbn13"),
        title: review.text_at("book/title").unwrap_or_default(),
        authors,
        state: BookState {
            status: shelves.status,
            shelves: shelves.normal,
            rating,
            review: review.text_at("body").map(|text| review_text(&text)),
            review_spoilers: review
                .text_at("spoiler_flag")
                .is_some_and(|flag| flag.trim() == "true"),
            percent_read: None,
            started_at: review
                .text_at("started_at")
                .and_then(|text| parse_goodreads_day(&text)),
            read_at,
        },
        exclusive_shelf: shelves.custom_exclusive,
        // Not the text of `review_text`, which drops white space. The API does not count line
        // breaks.
        review_cut: review.at("body").is_some_and(|body| {
            let text = body.text.replace("<br />", "").replace("<br/>", "");
            text.chars().count() >= CUT_REVIEW
        }),
        read_count: review
            .text_at("read_count")
            .and_then(|count| count.trim().parse().ok())
            .unwrap_or(0),
        updated_at: review
            .text_at("date_updated")
            .and_then(|text| parse_goodreads_date(&text)),
    })
}

fn text_bytes(book: &RemoteBook) -> usize {
    let some = |s: &Option<String>| s.as_ref().map_or(0, String::len);
    book.remote_id.len()
        + some(&book.review_id)
        + some(&book.work_id)
        + some(&book.isbn13)
        + some(&book.exclusive_shelf)
        + book.title.len()
        + book.authors.iter().map(String::len).sum::<usize>()
        + book.state.shelves.iter().map(String::len).sum::<usize>()
        + some(&book.state.review)
}

impl SyncService for GoodreadsService {
    fn id(&self) -> &'static str {
        GOODREADS_ID
    }

    fn name(&self) -> &'static str {
        // Not UI text: the name of a service.
        "Goodreads"
    }

    fn identifier_scheme(&self) -> &'static str {
        "goodreads"
    }

    fn developer_key(&self) -> DeveloperKeyState {
        if self.saved.lock().is_some() {
            DeveloperKeyState::Saved
        } else if self.configured.is_placeholder() {
            DeveloperKeyState::Missing
        } else {
            DeveloperKeyState::Configured
        }
    }

    fn changes_key(&self, key: Option<&DeveloperKey>) -> bool {
        let next = key
            .filter(|k| !k.is_placeholder())
            .cloned()
            .unwrap_or_else(|| self.configured.clone());
        next != self.key()
    }

    fn use_saved_key(&self, key: Option<DeveloperKey>) -> bool {
        let key = key.filter(|k| !k.is_placeholder());
        let before = self.key();
        *self.saved.lock() = key;
        let changed = self.key() != before;
        if changed {
            *self.user.lock() = None;
        }
        changed
    }

    fn check_key(&self, key: &DeveloperKey) -> Result<(), SyncError> {
        // Goodreads refuses a wrong key or secret with 401 at this step.
        let check =
            GoodreadsService::with_clock(self.http.clone(), key.clone(), self.clock.clone());
        check.begin_auth().map(|_| ())
    }

    fn begin_auth(&self) -> Result<PendingAuth, SyncError> {
        self.ensure_configured()?;
        let request = self.signed(Method::Get, "/oauth/request_token", &[], None);
        let response = self.send(&request, &[])?;
        let (token, secret) = parse_token_pair(&response)?;
        Ok(PendingAuth {
            url: format!(
                "{BASE}/oauth/authorize?oauth_token={}",
                percent::encode(&token)
            ),
            token,
            secret,
        })
    }

    fn finish_auth(&self, pending: &PendingAuth) -> Result<Credentials, SyncError> {
        self.ensure_configured()?;
        let secrets = [pending.token.as_str(), pending.secret.as_str()];
        let request = self.signed(
            Method::Post,
            "/oauth/access_token",
            &[],
            Some((&pending.token, &pending.secret)),
        );
        let response = self.send(&request, &secrets)?;
        let (token, secret) = parse_token_pair(&response)?;
        Ok(Credentials { token, secret })
    }

    fn find_remote_id(
        &self,
        _credentials: &Credentials,
        isbn: &str,
    ) -> Result<Option<String>, SyncError> {
        self.ensure_configured()?;
        let isbn: String = isbn.chars().filter(char::is_ascii_alphanumeric).collect();
        if isbn.is_empty() {
            return Ok(None);
        }
        let url = format!(
            "{BASE}/book/isbn_to_id/{}?key={}",
            percent::encode(&isbn),
            percent::encode(&self.key().key)
        );
        let response = self.send_raw(&Request::get(url).no_redirects(), &[])?;
        if response.status == 404 {
            return Ok(None);
        }
        let response = self.check_status(response, &[])?;
        let id = response.text().trim().to_owned();
        if id.is_empty() {
            return Ok(None);
        }
        if !id.chars().all(|c| c.is_ascii_digit()) {
            return Err(SyncError::Parse(
                // Not UI text: an error of the protocol of Goodreads, for developers.
                "the isbn_to_id response is not a book id".to_owned(),
            ));
        }
        Ok(Some(id))
    }

    /// The order of the items is the only key of the answer. A book that Goodreads does not know
    /// gets an empty `<item>`.
    fn work_ids(
        &self,
        _credentials: &Credentials,
        book_ids: &[String],
    ) -> Result<HashMap<String, String>, SyncError> {
        self.ensure_configured()?;
        let ids: Vec<&str> = book_ids
            .iter()
            .map(String::as_str)
            .filter(|id| is_id(id))
            .collect();
        // Not UI text: an error of the protocol of Goodreads, for developers.
        let not_one_each = || {
            SyncError::Parse(
                "the id_to_work_id response does not give one work id for each book id".to_owned(),
            )
        };
        let mut works = HashMap::new();
        for chunk in ids.chunks(WORK_IDS_PER_REQUEST) {
            let url = format!(
                "{BASE}/book/id_to_work_id/{}?key={}",
                chunk.join(","),
                percent::encode(&self.key().key)
            );
            let response = self.send_raw(&Request::get(url).no_redirects(), &[])?;
            if response.status == 404 {
                continue;
            }
            let response = self.check_status(response, &[])?;
            let root = self.parse_xml(&response, &[], &|name| name == "item")?;
            let list = (root.name == "GoodreadsResponse")
                .then(|| root.children("work-ids").next())
                .flatten()
                .ok_or_else(not_one_each)?;
            let items: Vec<Option<String>> =
                list.children("item").map(Element::trimmed_text).collect();
            if items.len() != chunk.len() {
                return Err(not_one_each());
            }
            for (book, item) in chunk.iter().zip(items) {
                let Some(work) = item else {
                    continue;
                };
                if !is_id(&work) {
                    return Err(not_one_each());
                }
                works.insert((*book).to_owned(), work);
            }
        }
        Ok(works)
    }

    fn fetch_library(&self, credentials: &Credentials) -> Result<Vec<RemoteBook>, SyncError> {
        self.read_list(credentials, "shelf=all", None)
    }

    fn account(&self, credentials: &Credentials) -> Result<String, SyncError> {
        self.ensure_ready(credentials)?;
        self.user_id(credentials)
    }

    fn shelf_counts(
        &self,
        credentials: &Credentials,
    ) -> Result<Option<Vec<ShelfCount>>, SyncError> {
        self.read_shelf_counts(credentials).map(Some)
    }

    fn fetch_changed(
        &self,
        credentials: &Credentials,
        since: Timestamp,
    ) -> Result<Vec<RemoteBook>, SyncError> {
        self.read_list(
            credentials,
            "shelf=all&sort=date_updated&order=d",
            Some(since),
        )
    }

    fn fetch_shelf(
        &self,
        credentials: &Credentials,
        shelf: &str,
    ) -> Result<Vec<RemoteBook>, SyncError> {
        self.read_list(
            credentials,
            &format!("shelf={}", percent::encode(shelf)),
            None,
        )
    }

    fn push(
        &self,
        credentials: &Credentials,
        remote_id: &str,
        remote: Option<&RemoteBook>,
        local: &BookState,
    ) -> Result<(), SyncError> {
        self.ensure_ready(credentials)?;
        let local = local.normalized();
        let remote_state = remote.map(|r| r.state.normalized()).unwrap_or_default();
        let mut review_id = remote.and_then(|r| r.review_id.clone());
        let book_id = || field("book_id", remote_id);

        if let Some(status) = local.status
            && local.status != remote_state.status
        {
            let response = self.send_form(
                Method::Post,
                "/shelf/add_to_shelf.xml",
                &[field("name", status.as_str()), book_id()],
                credentials,
            )?;
            if review_id.is_none() {
                review_id = review_id_from_shelf_response(&response);
            }
        }

        for shelf in local
            .shelves
            .iter()
            .filter(|s| remote_state.shelves.binary_search(s).is_err())
        {
            self.send_form(
                Method::Post,
                "/shelf/add_to_shelf.xml",
                &[field("name", shelf), book_id()],
                credentials,
            )?;
        }
        for shelf in remote_state
            .shelves
            .iter()
            .filter(|s| local.shelves.binary_search(s).is_err())
        {
            self.send_form(
                Method::Post,
                "/shelf/add_to_shelf.xml",
                &[field("name", shelf), book_id(), field("a", "remove")],
                credentials,
            )?;
        }

        let rating_changed = local.rating != remote_state.rating;
        let review_changed =
            !ryn_api::same_review(local.review.as_deref(), remote_state.review.as_deref());
        let spoilers_changed = local.review_spoilers != remote_state.review_spoilers;
        let flag = |on: bool| if on { "1" } else { "0" };
        // Goodreads sets the date read to today when a book without one goes onto "read".
        let date_set_there = local.read_at.is_none()
            && local.status == Some(ReadingStatus::Read)
            && local.status != remote_state.status;
        let read_at_changed =
            date_set_there || crate::dates_differ(local.read_at, remote_state.read_at);
        let stars = rating::stars_number;
        let date = |t: Option<Timestamp>| t.map(Timestamp::date_string).unwrap_or_default();
        match review_id {
            Some(id) if rating_changed || review_changed || spoilers_changed || read_at_changed => {
                let mut fields = Vec::new();
                if rating_changed {
                    fields.push(field("review[rating]", &stars(local.rating.unwrap_or(0))));
                }
                if review_changed {
                    let text = local.review.as_deref().unwrap_or("");
                    fields.push(field("review[review]", text));
                }
                if spoilers_changed {
                    fields.push(field("review[spoiler_flag]", flag(local.review_spoilers)));
                }
                if read_at_changed {
                    fields.push(field("review[read_at]", &date(local.read_at)));
                }
                let path = format!("/review/{}.xml", percent::encode(&id));
                self.send_form(Method::Put, &path, &fields, credentials)?;
            }
            Some(_) => {}
            None => {
                // Goodreads ignores the date read of a new review, so it goes with a PUT
                // afterwards.
                let mut fields = vec![book_id()];
                if let Some(rating) = local.rating {
                    fields.push(field("review[rating]", &stars(rating)));
                }
                if let Some(text) = &local.review {
                    fields.push(field("review[review]", text));
                }
                let mut later = Vec::new();
                if local.review_spoilers {
                    later.push(field("review[spoiler_flag]", flag(true)));
                }
                if fields.len() > 1
                    || !later.is_empty()
                    || local.read_at.is_some()
                    || date_set_there
                {
                    // A new review puts the book on "read", so its date goes also if it is none.
                    later.push(field("review[read_at]", &date(local.read_at)));
                    let response =
                        self.send_form(Method::Post, "/review.xml", &fields, credentials)?;
                    let id = review_id_from_create_response(&response).ok_or_else(|| {
                        SyncError::Parse(
                            // Not UI text: an error of the protocol of Goodreads, for developers.
                            "the answer of a new review has no review id".to_owned(),
                        )
                    })?;
                    let path = format!("/review/{}.xml", percent::encode(&id));
                    self.send_form(Method::Put, &path, &later, credentials)?;
                }
            }
        }

        Ok(())
    }

    fn edition(
        &self,
        _credentials: &Credentials,
        remote_id: &str,
    ) -> Result<Option<ServiceEdition>, SyncError> {
        self.ensure_configured()?;
        if !is_id(remote_id) {
            return Ok(None);
        }
        let url = format!(
            "{BASE}/book/show/{remote_id}.xml?key={}",
            percent::encode(&self.key().key)
        );
        let response = self.send_raw(&Request::get(url).no_redirects(), &[])?;
        if response.status == 404 {
            return Ok(None);
        }
        let response = self.check_status(response, &[])?;
        let root = self.parse_xml(&response, &[], &|name| matches!(name, "title" | "isbn13"))?;
        Ok(root.at("book").and_then(|book| {
            Some(ServiceEdition {
                id: remote_id.to_owned(),
                title: book
                    .text_at("title")
                    .and_then(|title| ryn_parse::clean::clean_value(&title))?,
                isbn: book.text_at("isbn13"),
            })
        }))
    }

    fn switch_edition(
        &self,
        credentials: &Credentials,
        entry: &RemoteBook,
        to: &str,
    ) -> Result<(), SyncError> {
        self.ensure_ready(credentials)?;
        let review_id = entry.review_id.as_deref().ok_or_else(|| {
            // Not UI text: an error of the protocol of Goodreads, for developers.
            SyncError::Parse("the entry of the old edition has no review id".to_owned())
        })?;
        let path = format!("/review/{}.xml", percent::encode(review_id));
        let switch = |edition: &str| {
            let fields = [field("review[book_id]", edition)];
            self.send_form(Method::Put, &path, &fields, credentials)
        };
        let response = switch(to)?;
        if edition_of_review(&response).as_deref() != Some(to) {
            return Err(SyncError::Parse(
                // Not UI text: an error of the protocol of Goodreads, for developers.
                "the review did not go to the other edition".to_owned(),
            ));
        }
        let (read, started) = (entry.state.read_at, entry.state.started_at);
        if read.is_none() && started.is_none() {
            return Ok(());
        }
        // With the switch in one request, the dates go to the old edition.
        let date = |t: Option<Timestamp>| t.map(Timestamp::date_string).unwrap_or_default();
        let dates = [
            field("review[read_at]", &date(read)),
            field("review[started_at]", &date(started)),
        ];
        if let Err(error) = self.send_form(Method::Put, &path, &dates, credentials) {
            // The old edition still has the dates.
            let _ = switch(&entry.remote_id);
            return Err(error);
        }
        Ok(())
    }

    fn send_progress(
        &self,
        credentials: &Credentials,
        remote_id: &str,
        percent: u8,
    ) -> Result<(), SyncError> {
        self.ensure_ready(credentials)?;
        self.send_form(
            Method::Post,
            "/user_status.xml",
            &[
                field("user_status[book_id]", remote_id),
                field("user_status[percent]", &percent.min(100).to_string()),
            ],
            credentials,
        )?;
        Ok(())
    }
}

/// An id of an answer goes into the path of a later request, so `..`, `/`, and `&` are no id.
pub(crate) fn is_id(id: &str) -> bool {
    (1..=20).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_digit())
}

fn count_named(element: &Element, name: &str) -> usize {
    usize::from(element.name == name)
        + element
            .children
            .iter()
            .map(|child| count_named(child, name))
            .sum::<usize>()
}

/// The zero-width spaces stay: a script such as Thai needs them.
fn review_text(text: &str) -> String {
    ryn_api::details::description_text(text)
        .chars()
        .filter(|&c| {
            let control = c.is_control() && !matches!(c, '\t' | '\n' | '\r');
            let tag = ('\u{E0000}'..='\u{E007F}').contains(&c);
            !control && !tag
        })
        .collect()
}

fn field(name: &str, value: &str) -> (String, String) {
    (name.to_owned(), value.to_owned())
}

fn review_id_from_shelf_response(response: &Response) -> Option<String> {
    let root = xml::parse_reading(&response.text(), &|name| name == "review-id").ok()?;
    root.find("review-id")
        .and_then(Element::trimmed_text)
        .filter(|id| id.chars().all(|c| c.is_ascii_digit()))
}

fn edition_of_review(response: &Response) -> Option<String> {
    let root = xml::parse_reading(&response.text(), &|name| name == "book-id").ok()?;
    root.find("book-id").and_then(Element::trimmed_text)
}

fn review_id_from_create_response(response: &Response) -> Option<String> {
    let root = xml::parse_reading(&response.text(), &|name| name == "id").ok()?;
    (root.name == "review")
        .then(|| root.text_at("id"))
        .flatten()
        .filter(|id| is_id(id))
}

#[cfg(test)]
#[path = "goodreads_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "goodreads_net_faults_tests.rs"]
mod net_faults_tests;

#[cfg(test)]
#[path = "goodreads_hostile_answers_tests.rs"]
mod hostile_answers_tests;

#[cfg(test)]
#[path = "goodreads_review_bounds_tests.rs"]
mod review_bounds_tests;

#[cfg(test)]
#[path = "goodreads_review_bytes_limit_tests.rs"]
mod review_bytes_limit_tests;
