//! The Goodreads implementation of [`SyncService`].
//!
//! Goodreads has an XML API with OAuth 1.0a (HMAC-SHA1) signing. Goodreads stopped issuing
//! developer keys in 2020, so the user enters a key that they have in the app
//! ([`SyncService::use_saved_key`]), or puts one in `config.json`. Without a key (the
//! placeholder), every network method returns [`SyncError::NotConfigured`] and sends no
//! request.
//!
//! # Facts of the Goodreads API
//!
//! The archived documentation of the API (`https://www.goodreads.com/api/index`, 2020)
//! gives the methods and their fields. The live checks gave these facts of the API.
//!
//! - Goodreads checks the signature of a PUT without the fields of its form. A PUT signed
//!   with them gets 401 "Invalid OAuth Request". A POST is signed with the fields of its
//!   form, as RFC 5849 says. `GoodreadsService::signed` signs a PUT without them. Goodreads
//!   still applies the fields of the body of the PUT.
//! - A POST with `_method=put`, signed with its fields, also gets 401.
//! - A new review (`POST /review.xml`) takes `book_id`, `review[review]`, and
//!   `review[rating]`. It ignores `review[read_at]`. The push therefore sends the date read
//!   and the spoiler flag with a PUT to the id of the answer (`<review><id>`). A new review
//!   puts the book on the shelf "read".
//! - `review[review_text]` is no field of Goodreads. The text of a review is
//!   `review[review]`, also for a new review.
//! - `POST /shelf/add_to_shelf.xml` answers 201 with `<shelf><review-id>`: the push takes
//!   the id of the review from it.
//! - When a book goes onto "read", Goodreads sets the date read to today if it has none.
//!   When a book goes onto "currently-reading", Goodreads sets the date started to today.
//! - Removing a book from its exclusive shelf (`a=remove` on "read") answers 200 and leaves
//!   the book on the shelf. The delete of a review (`review/destroy`) answers 401 for this
//!   key. The sync never removes a book from Goodreads.
//! - An answer can quote the developer key (`<Request><key>`). `GoodreadsService::redact`
//!   removes the key in use and the key of `config.json` from each error text.
//! - A wrong key gets the text "Invalid API key." on `isbn_to_id`. A wrong key or secret
//!   gets 401 on `oauth/request_token`.
//!
//! The ratings in quarter stars (Goodreads added them to its website in 2026):
//!
//! - `review[rating]` takes a number with a fraction, with `POST /review.xml` and with a
//!   PUT to `/review/<id>.xml`. Goodreads keeps the quarter star.
//! - The answer of the request, `<rating>` of the review list (`review/list`), and
//!   `<rating>` of `review.show` give a whole number: 3.75 shows as 4, 4.25 and 3.5 show as
//!   4 and 3, 4.75 shows as 5.
//! - `<precise_rating>` of the review list and of `review.show` gives the rating with its
//!   fraction: "3.75" for 3.75 stars that the website set, "4.0" for 4 stars, "0.0" for no
//!   rating. The sync reads `precise_rating`, and `rating` only if `precise_rating` is
//!   missing (`parse_review`).
//!
//! The works and the editions (the methods that take only the key, and the public shelves
//! of a member):
//!
//! - The review list (`/review/list`, `v=2`) gives the work of each book: `<book>` ends
//!   with `<work><id>`. `GoodreadsService::fetch_library` keeps it as
//!   `RemoteBook::work_id`.
//! - `book.id_to_work_id` (`GET /book/id_to_work_id/<ids>?key=`, the book ids separated by
//!   commas) answers XML, not text without markup as the documentation says:
//!   `GoodreadsResponse/work-ids/item`, one `<item>` for each book id, in the order of the
//!   book ids. A book that Goodreads does not know gets an empty `<item>`, and the answer
//!   has the status 207. If Goodreads knows none of the books, or an id is not digits, the
//!   answer is 404 with an empty body.
//! - `work.editions` (`/work/editions/<work id>?format=xml`) answers 401 with a web page
//!   "Invalid API permissions.". The documentation says that the method needs an extra
//!   permission. So the sync cannot list the editions of a work and their formats, and a
//!   book whose work is on no shelf keeps the edition of the ISBN search
//!   (`docs/information/conversion.md`, "Decisions of the owner").
//! - `book.isbn_to_id` answers the book id as text, with the type `application/xml`. An
//!   ISBN that Goodreads does not know gets 404 with an empty body.
//! - `book.show` (`/book/show/<id>.xml`) gives the work of the book too (`<work><id>`, with
//!   `best_book_id` and `books_count`). The sync does not use it.
//!
//! The review list and the review text:
//!
//! - Every method that reads a review gives at most its first 300 characters: the review
//!   list (`review.list`, `v=2`), `review.show`, and `review.show_by_user_and_book`.
//!   `review.list` with `v=1` gives no review text. No method of the API gives the whole
//!   text of a longer review.
//! - A write keeps the whole text: a review of more than 300 characters that the sync sent
//!   shows whole on the web site.
//! - The text of a review that the list gives counts 300 characters without the line
//!   breaks.
//! - `date_updated` of the review list moves with each change of the rating, the review,
//!   the spoiler flag, the date read, the status (the exclusive shelf), and with each shelf
//!   that a book gets. It does not move when a book leaves a shelf that is not exclusive.
//! - The review list sorts by `date_updated` with `sort=date_updated&order=d`: the book
//!   changed last comes first.
//!
//! The white space of a review and `shelves.list`:
//!
//! - A write of a review makes each run of plain spaces (U+0020) one space. The runs at the
//!   start and at the end of the review also become one space each.
//! - A write keeps a no-break space (U+00A0), a run of two no-break spaces, an em space
//!   (U+2003), a thin space (U+2009), an ideographic space (U+3000), and a tab as they are.
//! - A write makes each line break `<br/>`. A blank line becomes `<br/><br/>`. Two spaces
//!   and a line break become one space and `<br/>`.
//! - `shelves.list` (`/shelf/list.xml?user_id=`) gives
//!   `GoodreadsResponse/shelves/user_shelf` with `name`, `book_count`, and
//!   `exclusive_flag`, as `read_shelf_counts` reads them. `book_count` moves at once:
//!   "read" counts one more book after a new review, and a shelf that is not exclusive
//!   counts one more book when a book goes onto it and one less when it leaves.

use std::collections::HashMap;
use std::str::FromStr;
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::{
    DeveloperKeyState, MAX_BOOK_SHELVES, MAX_SHELF_NAME, ReadingStatus, Timestamp, rating,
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
/// The id of the service ([`SyncService::id`]).
pub const GOODREADS_ID: &str = "goodreads";
/// The shortest time between two requests to Goodreads. The terms of the API say: "Not
/// request any method more than once a second." The app sends the requests of the service
/// through a `ryn_http::Paced` client with this interval (`ryn_core::Core::production`), so a
/// sync of a large library that pushes many changes takes about one second for each request.
/// The tests give the service a client without the pace.
pub const GOODREADS_PACE: std::time::Duration = std::time::Duration::from_secs(1);
const PAGE_SIZE: u32 = 200;
/// A body of so many characters can be cut: the API gives at most 300 of a review. The margin
/// is for white space. A cut review that does not count as cut replaces the whole review of the
/// library with its start. The other error only hides a deletion at the end of the review.
pub(crate) const CUT_REVIEW: usize = 290;
/// A guard against a server that never reports the last page.
const MAX_PAGES: u32 = 500;
/// The most book ids of one request of `book.id_to_work_id` ([`SyncService::work_ids`]). The
/// documentation gives no limit. A request of 50 ids worked on 2026-12-05, and 50 ids of up to
/// 20 digits keep the URL short.
const WORK_IDS_PER_REQUEST: usize = 50;
const ERROR_BODY_LIMIT: usize = 200;
/// The longest token or token secret of a token answer, in bytes. A token of Goodreads has
/// some dozens of characters; a longer one would grow each request and the secret store.
pub(crate) const MAX_TOKEN: usize = 1024;

pub struct GoodreadsService {
    http: Arc<dyn HttpClient>,
    /// The key of the configuration (`config.json`), or the placeholder.
    configured: DeveloperKey,
    /// The key that the user saved in the app. It wins over `configured`.
    saved: Mutex<Option<DeveloperKey>>,
    clock: Arc<dyn OAuthClock>,
    /// The user id for a token: `(token, user id)`.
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

    /// The key in use: the key that the user saved, else the key of the configuration.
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

    /// A signed request. `path` starts with `/` and can have a query. `form` becomes an
    /// `application/x-www-form-urlencoded` body if the method is POST or PUT.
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
        // Goodreads checks the signature of a PUT without the fields of its form, and refuses a
        // PUT signed with them (401 "Invalid OAuth Request"). A POST is signed with them (RFC
        // 5849, section 3.4.1.3).
        let signed_form = if method == Method::Put { &[][..] } else { form };
        let header = authorization_header(method, &url, signed_form, &keys, self.clock.as_ref());
        let request = match method {
            Method::Post | Method::Put => Request::form(method, url, form),
            Method::Get | Method::Delete => Request::new(method, url),
        };
        // A signed request follows no redirect: another address, also on the host, would
        // get the signature and give an answer of another call.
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

    /// Sends a request. Returns the response for any status. A fault of the network keeps
    /// its [`NetFault`]. The web page of a portal in place of the answer is the fault
    /// [`NetFault::Portal`], before any parse of the answer.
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

    /// Sends a request. A status that is not 2xx is an error.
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

    /// Removes the developer keys (the key in use and the key of the configuration) and the
    /// given secrets from a message. An answer of Goodreads can quote the key.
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
        // Replace longer secrets first, so a secret that contains another is removed whole.
        all.sort_by_key(|s| std::cmp::Reverse(s.len()));
        for secret in all {
            if !secret.is_empty() {
                out = out.replace(secret, "[redacted]");
            }
        }
        out
    }

    /// The answer as a tree. The text of the answer is read by its encoding (`xml::decode`).
    /// The tree keeps the text of only the elements for which `reads_text` holds
    /// (`xml::parse_reading`). An error quotes at most `ERROR_BODY_LIMIT` characters of the
    /// parser, so a long name of the answer does not grow the error, and the removal of the
    /// secrets stays short.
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

    /// Sends a signed form request with the user's token. A status that is not 2xx is an
    /// error.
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

    /// The Goodreads user id for the credentials. It is cached per token.
    fn user_id(&self, credentials: &Credentials) -> Result<String, SyncError> {
        if let Some((token, id)) = self.user.lock().as_ref()
            && *token == credentials.token
        {
            return Ok(id.clone());
        }
        let secrets = [credentials.token.as_str(), credentials.secret.as_str()];
        let request = self.user_signed(Method::Get, "/api/auth_user", &[], credentials);
        let response = self.send(&request, &secrets)?;
        // The user is read from its attributes only: no text of the answer is kept.
        let root = self.parse_xml(&response, &secrets, &|_| false)?;
        // The answer must name one user: of two, either could be another account. The id
        // goes into the path of the review list, so only digits count.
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

    /// Reads the review list with `query` (the shelf, and the order), page by page. With
    /// `since`, the list is newest first by the time of the last change: the read stops at
    /// the first book whose last change is before `since`, or that has no such time.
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
        // The bytes of text of `books`.
        let mut kept: usize = 0;
        // The `end` of the page before. The service sets `end` and `total`, so a page whose
        // `end` does not pass the `end` before it would let the loop run to `MAX_PAGES`.
        let mut last_end = 0;
        for page in 1..=MAX_PAGES {
            let path = format!(
                "/review/list/{}.xml?v=2&{query}&per_page={PAGE_SIZE}&page={page}",
                percent::encode(&user_id)
            );
            let request = self.user_signed(Method::Get, &path, &[], credentials);
            let response = self.send(&request, &secrets)?;
            let root = self.parse_xml(&response, &secrets, &reads_review_text)?;
            // The list is read only at its path, `GoodreadsResponse/reviews`: a decoy list in
            // another element, or a page that another document holds, is no list.
            let reviews = (root.name == "GoodreadsResponse")
                .then(|| root.children("reviews").next())
                .flatten()
                // Not UI text: an error of the protocol of Goodreads, for developers.
                .ok_or_else(|| SyncError::Parse("the review list has no reviews".to_owned()))?;
            // A page holds at most the `per_page` reviews that the request asks for. More
            // would let the service grow the library without a bound: at most
            // `PAGE_SIZE` x `MAX_PAGES` books come in.
            let mut count: u32 = 0;
            for review in reviews.children("review") {
                count += 1;
                if count > PAGE_SIZE {
                    return Err(SyncError::Parse(format!(
                        // Not UI text: an error of the protocol of Goodreads, for developers.
                        "a page of the review list has more than {PAGE_SIZE} reviews"
                    )));
                }
                // A review without a book id of digits names no book that the sync can match:
                // it is left out, and the other reviews stay.
                if !review.text_at("book/id").is_some_and(|id| is_id(&id)) {
                    continue;
                }
                let book = parse_review(review)?;
                if let Some(since) = since
                    && book.updated_at.is_none_or(|t| t < since)
                {
                    return Ok(books);
                }
                // The service controls the text: a review over `MAX_REVIEW` and a library
                // over `MAX_LIBRARY_BYTES` fail the fetch.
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
        // A list that does not end within `MAX_PAGES` pages is no whole list: a partial
        // list would stand as the whole library of the service.
        Err(SyncError::Parse(format!(
            // Not UI text: an error of the protocol of Goodreads, for developers.
            "the review list does not end within {MAX_PAGES} pages"
        )))
    }

    /// Each shelf of the user with the number of its books (`shelves.list`, page by page).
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

/// True if a portal of the network answered in place of Goodreads: the status 511 (Network
/// Authentication Required), or a web page with a status of success. No answer of the API
/// is a web page: it is XML, a form of tokens, or a book id. Goodreads can answer an error
/// with a web page: the status of that error tells it.
fn is_portal(response: &Response) -> bool {
    response.status == 511 || (response.is_success() && response.is_web_page())
}

fn parse_token_pair(response: &Response) -> Result<(String, String), SyncError> {
    // A byte order mark before the answer is no part of it.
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

/// Parses a Goodreads date, for example `Wed Jan 03 10:00:00 -0800 2024`.
pub fn parse_goodreads_date(text: &str) -> Option<Timestamp> {
    date_time(text).map(Timestamp::from_datetime)
}

/// The day of a Goodreads date as Goodreads writes it, at midnight UTC. The start and the end
/// of a read are days, and the time of midnight UTC marks a day (`ryn_host::zone::read_day`):
/// it stays the same day in each time zone of the reader.
fn parse_goodreads_day(text: &str) -> Option<Timestamp> {
    let day = date_time(text)?.date();
    Some(Timestamp::from_datetime(day.midnight().assume_utc()))
}

fn date_time(text: &str) -> Option<OffsetDateTime> {
    let text = text.trim();
    // Skip the weekday, so a wrong weekday does not reject the date.
    let (_, rest) = text.split_once(' ')?;
    let format = format_description!(
        // Not UI text: the format of a date of Goodreads.
        "[month repr:short] [day] [hour]:[minute]:[second] [offset_hour sign:mandatory][offset_minute] [year]"
    );
    OffsetDateTime::parse(rest.trim(), format).ok()
}

/// The elements of the review list whose text the sync reads ([`parse_review`]): the ids,
/// the rating and its quarter stars, the ISBN, the title, the names of the authors, the review, its spoiler flag,
/// and the dates. The tree of a page keeps the text of no other element, so a field that
/// the sync does not read (the description of a book, of up to `BODY_LIMIT`) costs no
/// memory.
const REVIEW_TEXTS: [&str; 11] = [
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
    "date_updated",
];

fn reads_review_text(name: &str) -> bool {
    REVIEW_TEXTS.contains(&name)
}

fn status_for_shelf(name: &str) -> Option<ReadingStatus> {
    ReadingStatus::from_str(name).ok()
}

/// The rating of `text`, a number of stars with a fraction ("3.75", "4.0", "0.0"), in quarter
/// stars: `precise_rating` of the review list and "My Rating" of the library export. 0 is no
/// rating.
pub(crate) fn precise_rating(text: &str) -> Option<u8> {
    text.trim()
        .parse::<f64>()
        .ok()
        .filter(|stars| stars.is_finite())
        .map(|stars| (stars.clamp(0.0, 5.0) * f64::from(rating::QUARTERS)).round() as u8)
        .filter(|quarters| *quarters > 0)
}

/// The status and the other shelves of a book from its Goodreads shelves: each shelf by its
/// name and its exclusive flag (`"true"`, `"false"`, or none). The review list and the
/// library export give the shelves of a book.
pub(crate) fn shelf_state<'a>(
    shelves_of_book: impl Iterator<Item = (&'a str, Option<&'a str>)>,
) -> (Option<ReadingStatus>, Vec<String>) {
    let mut status = None;
    let mut shelves = Vec::new();
    for (name, exclusive) in shelves_of_book {
        // A shelf name is a name that the app shows: the clean text rule, and a name
        // without a letter or a digit (a lone mark looks empty) is no shelf.
        // A name over `MAX_SHELF_NAME` is no shelf of the library either: it is left
        // out here, so a push never removes the book from it.
        let Some(name) = ryn_parse::clean::clean_value(name)
            .filter(|n| n.chars().any(char::is_alphanumeric) && n.len() <= MAX_SHELF_NAME)
        else {
            continue;
        };
        let name = name.as_str();
        if let Some(shelf_status) = status_for_shelf(name) {
            // Only an exclusive shelf sets the status; a shelf without the attribute is
            // taken by its name. A normal shelf named like a status, for example
            // "next-up", is not a valid local shelf: skip it, so a push never removes
            // the book from it.
            if exclusive != Some("false") {
                status = status.or(Some(shelf_status));
            }
        } else if exclusive == Some("true") {
            // A custom exclusive shelf has no ReadingStatus. Skip it, so a push never
            // removes the book from it.
        } else {
            shelves.push(name.to_owned());
        }
    }
    shelves.sort();
    shelves.dedup();
    // A book keeps at most `MAX_BOOK_SHELVES` shelves, the first in the order of their
    // names, as in the calibre import. The others are no shelves of the remote book, so a
    // push never removes the book from them.
    shelves.truncate(MAX_BOOK_SHELVES);
    (status, shelves)
}

fn parse_review(review: &Element) -> Result<RemoteBook, SyncError> {
    let remote_id = review
        .text_at("book/id")
        // Not UI text: an error of the protocol of Goodreads, for developers.
        .ok_or_else(|| SyncError::Parse("a review has no book id".to_owned()))?;
    // `precise_rating` gives the quarter stars ("3.75"); `rating` gives them rounded to
    // a whole star ("4"). 0 is no rating.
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

    let (status, shelves) = shelf_state(review.at("shelves").into_iter().flat_map(|list| {
        list.children("shelf").filter_map(|shelf| {
            shelf
                .attr("name")
                .map(|name| (name, shelf.attr("exclusive")))
        })
    }));

    let day = |path: &str| {
        review
            .text_at(path)
            .and_then(|text| parse_goodreads_day(&text))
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
        // The work id goes into the path of a request: only digits count.
        work_id: review.text_at("book/work/id").filter(|id| is_id(id)),
        // The review id goes into the path of a push: only digits count.
        review_id: review.text_at("id").filter(|id| is_id(id)),
        isbn13: review.text_at("book/isbn13"),
        title: review.text_at("book/title").unwrap_or_default(),
        authors,
        state: BookState {
            status,
            shelves,
            rating,
            review: review.text_at("body").map(|text| review_text(&text)),
            review_spoilers: review
                .text_at("spoiler_flag")
                .is_some_and(|flag| flag.trim() == "true"),
            percent_read: None,
            started_at: day("started_at"),
            read_at: day("read_at"),
        },
        // The body as it came: `review_text` drops white space. The API counts no line break.
        review_cut: review.at("body").is_some_and(|body| {
            let text = body.text.replace("<br />", "").replace("<br/>", "");
            text.chars().count() >= CUT_REVIEW
        }),
        updated_at: review
            .text_at("date_updated")
            .and_then(|text| parse_goodreads_date(&text)),
    })
}

/// The bytes of the text of `book`: its ids, title, authors, shelves, and review.
fn text_bytes(book: &RemoteBook) -> usize {
    let some = |s: &Option<String>| s.as_ref().map_or(0, String::len);
    book.remote_id.len()
        + some(&book.review_id)
        + some(&book.work_id)
        + some(&book.isbn13)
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
        // A blank key is no key.
        let next = key
            .filter(|k| !k.is_placeholder())
            .cloned()
            .unwrap_or_else(|| self.configured.clone());
        next != self.key()
    }

    fn use_saved_key(&self, key: Option<DeveloperKey>) -> bool {
        // A blank key is no key.
        let key = key.filter(|k| !k.is_placeholder());
        let before = self.key();
        *self.saved.lock() = key;
        let changed = self.key() != before;
        if changed {
            // The user of a token of the old key is no user of the new one.
            *self.user.lock() = None;
        }
        changed
    }

    fn check_key(&self, key: &DeveloperKey) -> Result<(), SyncError> {
        // The first step of a connection signs with the consumer key only: Goodreads
        // refuses a wrong key or secret with 401. The request token is not used.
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

    /// Asks `book.id_to_work_id` for the works of the book ids, at most `WORK_IDS_PER_REQUEST`
    /// in one request. The answer gives one `<item>` for each book id, in the order of the book
    /// ids, and an empty `<item>` for a book that Goodreads does not know (with the status 207
    /// if the request has a known book too). The order is the only key of the answer, so an
    /// answer with another count of items is a fault. A book id that is not an id of digits is
    /// left out.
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
            // The answer to books that Goodreads does not know, all of them.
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

    /// Sends the differences in this order:
    ///
    /// 1. The status. If the local status is `Some` and differs, add the book to that
    ///    exclusive shelf. Goodreads moves it off the old exclusive shelf. If the local
    ///    status is `None`, the remote status stays: removing an exclusive shelf removes
    ///    the book from Goodreads.
    /// 2. The non-exclusive shelves: add the missing ones, then remove the extra ones.
    /// 3. The rating, the review, the spoiler flag of the review (`review[spoiler_flag]`,
    ///    1 or 0), and the date read, if one of them differs, and an empty date read if the
    ///    push puts a book without one onto "read". If the review
    ///    id is known (from `remote` or from the add-to-shelf response), update only the
    ///    changed fields with PUT. Otherwise create a review with POST.
    ///
    /// It never sends the progress: [`SyncService::send_progress`] does.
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

        // Both lists are sorted (`BookState::normalized`): a binary search keeps the time
        // linear in the count of the shelves, times its logarithm.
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

        // Goodreads keeps quarter stars: the rating goes as it is.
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
                // A new review takes the rating and the text. Goodreads ignores the date
                // read of a new review, so the date read and the spoiler flag go with a PUT to
                // the id of the answer.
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

/// Whether `id` is an id of the service: 1 to 20 ASCII digits. An id of an answer goes into
/// the path or the form of a later request, so another form (`..`, `/`, `&`) is no id.
pub(crate) fn is_id(id: &str) -> bool {
    (1..=20).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_digit())
}

/// The elements named `name` in the tree of `element`, `element` too. The parse limits the
/// depth of the tree (`xml::MAX_DEPTH`), so the recursion is bounded.
fn count_named(element: &Element, name: &str) -> usize {
    usize::from(element.name == name)
        + element
            .children
            .iter()
            .map(|child| count_named(child, name))
            .sum::<usize>()
}

/// The text of a review: Goodreads sends HTML, and the app keeps it as text
/// (`ryn_api::details::description_text`), so no script, link, or address of the answer is
/// stored. The text has no character that no text needs: each control character
/// other than a tab and a line break (C0, DEL, and C1, for example U+009B that a terminal
/// reads as an escape), and the tag characters U+E0000 to U+E007F. The other characters
/// stay: a review is free text, and a script such as Thai needs its zero-width spaces.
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

/// The id of the review that `POST /review.xml` made: `review/id`, only of digits.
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
