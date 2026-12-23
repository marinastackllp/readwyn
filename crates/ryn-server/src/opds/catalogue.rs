//! The feeds of the catalogue and the files that a reader app downloads.
//!
//! The paths, under `/opds`:
//!
//! | Path | Answer |
//! |---|---|
//! | `/opds` | The libraries (navigation). A server with one library gives that library. |
//! | `/opds/<library>` | The feeds of one library (navigation). |
//! | `…/new` | Recently added (acquisition). |
//! | `…/reading` | Currently reading, only for a reader app with that setting. |
//! | `…/all` | All books by title. |
//! | `…/authors`, `…/series`, `…/shelves` | The authors, series, shelves (navigation). |
//! | `…/authors/<name>` and so on | The books of one (acquisition). |
//! | `…/search?q=…` and `…/search.xml` | The search and its OpenSearch description. |
//! | `…/books/<id>/cover`, `…/thumbnail` | The cover and its small copy. |
//! | `…/books/<id>/epub3/<name>`, `…/original/<name>` | The files of a book. |
//!
//! The feeds show no reading data: no status, progress, rating, or review.
//!
//! The rules of the feeds (OPDS 1.2):
//! - The links of the feeds are absolute paths on the server. The URL of a download ends
//!   in the file name of the download.
//! - The root lists the libraries, each with its number of books.
//! - A library gives Recently added (the last added first), Currently reading (only with
//!   the setting of the reader app), By author, By series, and By shelf (the names in the
//!   order of their text, each with its number of books), and All books (by title). The
//!   books of a series are in the order of their number in the series. The feed of a
//!   library counts only books: it reads no list of names, so it stays fast also right
//!   after a change of the library.
//! - The search is the search of the library screen (`Filter::text`): the title, the
//!   authors, and the series. The template of the OpenSearch description is an absolute URL
//!   from the `Host` header. A feed of one library has the two search links: the
//!   OpenSearch description, and an Atom template `…/search?q={searchTerms}`. The list of
//!   the libraries at `/opds` has no search links.
//! - Each feed has `self` and `start` links. A feed under a library has an `up` link to the
//!   library.
//! - The feeds are paged (`?page=N`, from 1; [`BOOKS_PER_PAGE`], [`NAMES_PER_PAGE`]). A
//!   paged feed has `first`, `last`, `previous`, and `next` links, and
//!   `opensearch:totalResults`, `itemsPerPage`, and `startIndex`. A page of books reads
//!   only the books that it shows (`Core::catalogue_page`, `Cache::list_books_page`).
//! - The IDs of the feeds and entries are `tag:` URIs (RFC 4151) with the server ID:
//!   `tag:readwyn.com,2026:<server_id>/<library>/book/<id>`.
//! - A book entry has the title, each author, the date added as `updated`, each language
//!   (`dc:language`), the publisher (`dc:publisher`), the publication date (`dc:issued`),
//!   the ISBN (`dc:identifier`, `urn:isbn:…`), each genre as a `category`, and the content
//!   as HTML. The content starts with the series and its number ("The Expanse, book 2";
//!   OPDS 1.2 has no element for it), and the description follows.
//! - The `isbn` identifier of a book is written as `urn:isbn:` only if it is an ISBN with
//!   its check digit (`ryn_formats::checked_isbn`). A stored identifier can hold any
//!   text, for example `javascript:alert(1)` from a calibre library, so another value is
//!   left out of the feed.
//! - A book entry has the image and thumbnail links (`http://opds-spec.org/image`,
//!   `…/image/thumbnail`), and one acquisition link (`http://opds-spec.org/acquisition`)
//!   for each format, with its type, its length, and a title: first the EPUB that the
//!   reader of Readwyn opens first (the converted EPUB 3, title "EPUB 3", else the EPUB
//!   original), then the original file that it was made from ("MOBI (original)", "EPUB
//!   (original)"). A book without an EPUB has its original file only. A comic has its
//!   archive only, with the type `application/vnd.comicbook+zip` (CBZ),
//!   `application/x-cb7` (CB7), or `application/x-cbt` (CBT) (`docs/reading/comics.md`).
//! - A download has `Content-Disposition: attachment` with the name
//!   `<title> - <first author>.<extension>`, as ASCII and as UTF-8 (RFC 6266).

use ryn_text::text;
use std::fs::File;
use std::path::Path;

use ryn_api::calls::*;
use ryn_api::{
    BookDetail, BookId, BookQuery, FacetValue, FileInfo, Filter, Format, LibraryInfo, ReaderApp,
    ReadingStatus, SortKey, StatusFilter, Timestamp,
};
use ryn_core::Core;
use ryn_core::catalogue::CatalogueNames;
use ryn_parse::{escape, percent};

use super::feed::{
    ACQUISITION, Feed, Link, NAVIGATION, OPENSEARCH, Paging, REL_ACQUISITION, REL_IMAGE, REL_NEW,
    REL_THUMBNAIL, navigation_entry, opensearch,
};
use super::http::{Body, Request, Response};

pub const BOOKS_PER_PAGE: u32 = 50;
pub const NAMES_PER_PAGE: u32 = 100;
/// The highest page number that a request can ask for; a higher one gets HTTP 400.
/// 1,000,000 pages of 50 books are far more than a library has.
pub const MAX_PAGE: u32 = 1_000_000;

pub struct Catalogue<'a> {
    pub core: &'a Core,
    /// The server ID, for the IDs of the feeds and entries.
    pub server_id: &'a str,
    /// The name of the server's Mac.
    pub name: &'a str,
    pub app: &'a ReaderApp,
    pub now: Timestamp,
}

struct BookFeed {
    title: String,
    /// The last part of the ID and of the path.
    path: String,
    query: BookQuery,
}

fn not_found() -> Response {
    Response::text(404, text!("server-catalogue-not-found"))
}

fn atom(kind: &'static str, xml: String) -> Response {
    Response::new(200, kind, xml.into_bytes())
}

/// "1,206".
fn count(n: u32) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

fn books_line(n: u32) -> String {
    text!("server-catalogue-books", count = n, shown = count(n))
}

fn mime(format: Format) -> &'static str {
    match format {
        Format::Epub => "application/epub+zip",
        Format::Mobi => "application/x-mobipocket-ebook",
        Format::Pdf => "application/pdf",
        Format::Oeb => "application/zip",
        // A comic downloads as its archive (`docs/reading/comics.md`).
        Format::Cbz => "application/vnd.comicbook+zip",
        Format::Cb7 => "application/x-cb7",
        Format::Cbt => "application/x-cbt",
    }
}

fn image_mime(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("png") => "image/png",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        _ => "image/jpeg",
    }
}

/// The number of a book in its series: "2", or "2.5".
fn series_number(index: f64) -> String {
    if index.fract() == 0.0 {
        format!("{}", index as i64)
    } else {
        format!("{index}")
    }
}

/// The description as HTML. A description with tags keeps only the tags of plain
/// formatting (`p`, `br`, `i`, `b`, `em`, `strong`), without their attributes, and drops
/// every other tag; the content of `script` and `style` goes too. Plain text gets a
/// paragraph for each line, and its character references are decoded first, as the book
/// page shows them (`ryn_api::details::description_text`).
pub fn description_html(text: &str) -> String {
    let looks_like_html = text.contains('<') && text.contains('>');
    if looks_like_html {
        return clean_html(text);
    }
    ryn_parse::entities::decode_description(text)
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| format!("<p>{}</p>", escape::xml(l)))
        .collect()
}

/// The tags of plain formatting, in the one home of the rule (`ryn_parse::markup`).
fn clean_html(text: &str) -> String {
    ryn_parse::markup::plain_formatting(text)
}

/// The file at `path` (a cover, a thumbnail, or a book file of a library) and its length,
/// or `None` if no regular file is there. A library folder that another device wrote can
/// hold a symbolic link, a named pipe, or a device under the name of a blob: the open does
/// not follow a link at the end of the path and does not wait for the writer of a pipe,
/// and the type is checked on the open file, so the answer never streams `/dev/zero`,
/// waits for ever, or sends a file outside the library (`docs/security.md`, "Local
/// storage").
fn open_regular(path: &Path) -> ryn_api::ApiResult<Option<(File, u64)>> {
    if ryn_store::blob::is_not_regular(path) {
        return Ok(None);
    }
    let mut options = ryn_api::fs_open::no_follow();
    options.read(true);
    let file = match ryn_api::fs_open::open(&options, path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(ryn_api::fault::io_error(path, &e)),
    };
    let metadata = file
        .metadata()
        .map_err(|e| ryn_api::fault::io_error(path, &e))?;
    if !metadata.is_file() {
        return Ok(None);
    }
    Ok(Some((file, metadata.len())))
}

/// A name of the path or the search words of a request, as the feed shows them in its
/// title and the query compares them: under the clean text rule (`docs/security.md`,
/// "Clean text"), on one line, without the white space at the ends. A line break, a
/// character that sets the direction of the text, or an invisible character in a request
/// cannot make a false title, and a name with such a character finds the books of the
/// name that the reader app shows.
fn request_text(text: &str) -> String {
    ryn_parse::clean::clean_value(text).unwrap_or_default()
}

/// The file name of a download: "Middlemarch - George Eliot.epub", without the
/// characters that a file system refuses.
fn download_name(book: &BookDetail, extension: &str) -> String {
    let mut name = book.row.title.clone();
    if let Some(author) = book.row.authors.first() {
        name.push_str(" - ");
        name.push_str(author);
    }
    let clean: String = name
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect::<String>()
        .trim()
        .chars()
        .take(120)
        .collect();
    format!("{clean}.{extension}")
}

/// `Content-Disposition` with an ASCII name and the UTF-8 name of RFC 6266.
fn disposition(name: &str) -> String {
    let ascii: String = name
        .chars()
        .map(|c| {
            if c.is_ascii() && c != '"' && c != '\\' {
                c
            } else {
                '_'
            }
        })
        .collect();
    // Not UI text: a header of HTTP.
    format!(
        "attachment; filename=\"{ascii}\"; filename*=UTF-8''{}",
        percent::encode(name)
    )
}

/// The files that a reader app can download, in order: the EPUB that the reader of
/// Readwyn opens (the converted EPUB 3, else the EPUB original), then the original file
/// that it was made from. The path part names each: `epub3` or `original`.
fn downloads(book: &BookDetail) -> Vec<(&'static str, &FileInfo)> {
    let mut out = Vec::new();
    if let Some(epub) = book.reading_epub() {
        out.push(("epub3", epub));
        if let Some(original) = book.converted_original() {
            out.push(("original", original));
        }
    } else if let Some(original) = Format::ALL
        .iter()
        .find_map(|format| book.files.iter().find(|f| f.format == *format))
    {
        out.push(("original", original));
    }
    out
}

impl Catalogue<'_> {
    fn tag(&self, rest: &str) -> String {
        format!("tag:readwyn.com,2026:{}/{rest}", self.server_id)
    }

    fn feed(&self, kind: &'static str, id: &str, title: &str, path: String) -> Feed {
        Feed {
            id: self.tag(id),
            title: title.to_owned(),
            updated: self.now,
            kind,
            path,
            start: ryn_api::opds::OPDS_PATH.to_owned(),
            author: self.name.to_owned(),
            links: Vec::new(),
            paging: None,
            entries: Vec::new(),
        }
    }

    pub fn answer(&self, request: &Request) -> Response {
        match self.route(request) {
            Ok(response) => response,
            Err(error) if error.kind == ryn_api::ErrorKind::NotFound => not_found(),
            // The detail goes to the log of the server, not to the reader app.
            Err(error) => {
                eprintln!(
                    "{}",
                    log_line(&request.method, &request.path, &error.message)
                );
                Response::text(500, text!("server-catalogue-could-not-answer"))
            }
        }
    }

    fn route(&self, request: &Request) -> ryn_api::ApiResult<Response> {
        let parts: Vec<&str> = request.segments.iter().map(String::as_str).collect();
        let Some(("opds", parts)) = parts.split_first().map(|(f, r)| (*f, r)) else {
            return Ok(not_found());
        };
        let libraries = self.core.libraries()?;
        let page = match request.param("page") {
            None => 1,
            Some(text) => match text.parse::<u32>() {
                Ok(page) if (1..=MAX_PAGE).contains(&page) => page,
                _ => return Ok(Response::text(400, text!("server-catalogue-no-page"))),
            },
        };
        let Some((first, parts)) = parts.split_first() else {
            return match libraries.as_slice() {
                [only] => self.library_root(only, ryn_api::opds::OPDS_PATH),
                _ => self.libraries_root(&libraries),
            };
        };
        let Some(library) = libraries.iter().find(|l| l.id.0 == *first) else {
            return Ok(not_found());
        };
        let base = self.base(library);
        match parts {
            [] => self.library_root(library, &base),
            ["new"] => self.books(library, self.recent(), page),
            ["reading"] if self.app.currently_reading => self.books(library, self.reading(), page),
            ["all"] => self.books(library, self.all(), page),
            ["authors"] => self.names(library, Names::Authors, page),
            ["series"] => self.names(library, Names::Series, page),
            ["shelves"] => self.names(library, Names::Shelves, page),
            [kind @ ("authors" | "series" | "shelves"), name] => {
                let kind = match *kind {
                    "authors" => Names::Authors,
                    "series" => Names::Series,
                    _ => Names::Shelves,
                };
                self.books(library, kind.feed(&request_text(name)), page)
            }
            ["search.xml"] => Ok(self.search_description(library, request)),
            ["search"] => {
                let words = request_text(request.param("q").unwrap_or_default());
                self.books(library, self.search(&words), page)
            }
            ["books", id, file, ..] => {
                let Ok(id) = id.parse::<u64>() else {
                    return Ok(not_found());
                };
                self.file(library, BookId(id), file)
            }
            _ => Ok(not_found()),
        }
    }

    fn base(&self, library: &LibraryInfo) -> String {
        format!(
            "{}/{}",
            ryn_api::opds::OPDS_PATH,
            percent::encode(&library.id.0)
        )
    }

    fn recent(&self) -> BookFeed {
        BookFeed {
            title: text!("server-catalogue-recent").into(),
            path: "new".into(),
            // The default sort of `BookQuery` is by date added (`SortKey::DateAdded`).
            query: BookQuery {
                descending: true,
                ..BookQuery::default()
            },
        }
    }

    fn reading(&self) -> BookFeed {
        BookFeed {
            title: text!("server-catalogue-reading").into(),
            path: "reading".into(),
            query: BookQuery {
                filter: Filter {
                    status: Some(StatusFilter::Is(ReadingStatus::CurrentlyReading)),
                    ..Filter::default()
                },
                sort: SortKey::LastRead,
                descending: true,
                group_series: false,
            },
        }
    }

    fn all(&self) -> BookFeed {
        BookFeed {
            title: text!("server-catalogue-all").into(),
            path: "all".into(),
            query: BookQuery {
                sort: SortKey::Title,
                ..BookQuery::default()
            },
        }
    }

    fn search(&self, words: &str) -> BookFeed {
        BookFeed {
            title: text!("server-catalogue-search", words = words),
            path: format!("search?q={}", percent::encode(words)),
            query: BookQuery {
                filter: Filter {
                    text: (!words.is_empty()).then(|| words.to_owned()),
                    ..Filter::default()
                },
                sort: SortKey::Title,
                ..BookQuery::default()
            },
        }
    }

    fn search_links(&self, base: &str) -> Vec<Link> {
        vec![
            Link::new("search", &format!("{base}/search.xml"), OPENSEARCH),
            Link::new(
                "search",
                &format!("{base}/search?q={{searchTerms}}"),
                ACQUISITION,
            ),
        ]
    }

    fn libraries_root(&self, libraries: &[LibraryInfo]) -> ryn_api::ApiResult<Response> {
        let mut feed = self.feed(
            NAVIGATION,
            "root",
            self.name,
            ryn_api::opds::OPDS_PATH.to_owned(),
        );
        for library in libraries {
            let total = self.core.catalogue_count(&library.id, &Filter::default())?;
            let href = self.base(library);
            feed.entries.push(navigation_entry(
                &self.tag(&library.id.0),
                &library.name,
                self.now,
                Link::new("subsection", &href, NAVIGATION),
                &books_line(total),
            ));
        }
        Ok(atom(NAVIGATION, feed.xml()))
    }

    /// The feeds of one library, at `path`: its own path, or the root of a server with
    /// one library.
    fn library_root(&self, library: &LibraryInfo, path: &str) -> ryn_api::ApiResult<Response> {
        // Counts only: the lists of names wait for their own feeds, so the root stays fast
        // also right after a change of the library.
        let total = self.core.catalogue_count(&library.id, &Filter::default())?;
        let base = self.base(library);
        let mut feed = self.feed(NAVIGATION, &library.id.0, &library.name, path.to_owned());
        feed.links = self.search_links(&base);
        let id = |part: &str| self.tag(&format!("{}/{part}", library.id.0));
        let entry = |part: &str, title: &str, kind: &'static str, rel: &str, content: String| {
            navigation_entry(
                &id(part),
                title,
                self.now,
                Link::new(rel, &format!("{base}/{part}"), kind),
                &content,
            )
        };
        feed.entries.push(entry(
            "new",
            text!("server-catalogue-recent"),
            ACQUISITION,
            REL_NEW,
            text!("server-catalogue-recent-summary").into(),
        ));
        if self.app.currently_reading {
            let reading = self
                .core
                .catalogue_count(&library.id, &self.reading().query.filter)?;
            feed.entries.push(entry(
                "reading",
                text!("server-catalogue-reading"),
                ACQUISITION,
                "subsection",
                books_line(reading),
            ));
        }
        feed.entries.push(entry(
            "authors",
            text!("server-catalogue-by-author"),
            NAVIGATION,
            "subsection",
            text!("server-catalogue-by-author-summary").into(),
        ));
        feed.entries.push(entry(
            "series",
            text!("server-catalogue-by-series"),
            NAVIGATION,
            "subsection",
            text!("server-catalogue-by-series-summary").into(),
        ));
        feed.entries.push(entry(
            "shelves",
            text!("server-catalogue-by-shelf"),
            NAVIGATION,
            "subsection",
            text!("server-catalogue-by-shelf-summary").into(),
        ));
        feed.entries.push(entry(
            "all",
            text!("server-catalogue-all"),
            ACQUISITION,
            "subsection",
            text!("server-catalogue-all-summary", books = books_line(total)),
        ));
        Ok(atom(NAVIGATION, feed.xml()))
    }

    fn names(&self, library: &LibraryInfo, kind: Names, page: u32) -> ryn_api::ApiResult<Response> {
        let list = self.core.catalogue_names(
            &library.id,
            match kind {
                Names::Authors => CatalogueNames::Authors,
                Names::Series => CatalogueNames::Series,
                Names::Shelves => CatalogueNames::Shelves,
            },
        )?;
        let mut values: Vec<&FacetValue> = list.iter().collect();
        values.sort_by_cached_key(|v| (v.value.to_lowercase(), v.value.clone()));
        let paging = Paging {
            total: values.len() as u32,
            per_page: NAMES_PER_PAGE,
            page,
        };
        let base = self.base(library);
        let part = kind.path();
        let mut feed = self.feed(
            NAVIGATION,
            &format!("{}/{part}", library.id.0),
            kind.title(),
            format!("{base}/{part}"),
        );
        feed.links = self.search_links(&base);
        feed.links
            .push(Link::new("up", &base, NAVIGATION).titled(&library.name));
        feed.paging = Some(paging);
        for value in values
            .iter()
            .skip(paging.offset() as usize)
            .take(NAMES_PER_PAGE as usize)
        {
            let encoded = percent::encode(&value.value);
            feed.entries.push(navigation_entry(
                &self.tag(&format!("{}/{part}/{encoded}", library.id.0)),
                &value.value,
                self.now,
                Link::new(
                    "subsection",
                    &format!("{base}/{part}/{encoded}"),
                    ACQUISITION,
                ),
                &books_line(value.count),
            ));
        }
        Ok(atom(NAVIGATION, feed.xml()))
    }

    fn books(
        &self,
        library: &LibraryInfo,
        books: BookFeed,
        page: u32,
    ) -> ryn_api::ApiResult<Response> {
        let offset = (page - 1).saturating_mul(BOOKS_PER_PAGE);
        let found = self
            .core
            .catalogue_page(&library.id, &books.query, offset, BOOKS_PER_PAGE)?;
        let base = self.base(library);
        let mut feed = self.feed(
            ACQUISITION,
            &format!("{}/{}", library.id.0, books.path),
            &books.title,
            format!("{base}/{}", books.path),
        );
        feed.links = self.search_links(&base);
        feed.links
            .push(Link::new("up", &base, NAVIGATION).titled(&library.name));
        feed.paging = Some(Paging {
            total: found.total,
            per_page: BOOKS_PER_PAGE,
            page,
        });
        for book in &found.books {
            feed.entries.push(self.book_entry(library, &base, book));
        }
        Ok(atom(ACQUISITION, feed.xml()))
    }

    fn book_entry(&self, library: &LibraryInfo, base: &str, book: &BookDetail) -> String {
        let row = &book.row;
        let href = format!("{base}/books/{}", row.id.0);
        let mut out = String::from("<entry>");
        out.push_str(&format!("<title>{}</title>", escape::xml(&row.title)));
        out.push_str(&format!(
            "<id>{}</id>",
            escape::xml(&self.tag(&format!("{}/book/{}", library.id.0, row.id.0)))
        ));
        out.push_str(&format!(
            "<updated>{}</updated>",
            super::feed::date(row.date_added)
        ));
        for author in &row.authors {
            out.push_str(&format!(
                "<author><name>{}</name></author>",
                escape::xml(author)
            ));
        }
        for language in &row.languages {
            out.push_str(&format!(
                "<dc:language>{}</dc:language>",
                escape::xml(language)
            ));
        }
        if let Some(publisher) = &book.publisher {
            out.push_str(&format!(
                "<dc:publisher>{}</dc:publisher>",
                escape::xml(publisher)
            ));
        }
        if let Some(date) = &book.pubdate {
            out.push_str(&format!("<dc:issued>{}</dc:issued>", escape::xml(date)));
        }
        // Only an ISBN is written as `urn:isbn:`: a stored identifier can hold any text
        // (the module doc).
        if let Some(isbn) = book
            .identifiers
            .get("isbn")
            .map(String::as_str)
            .and_then(ryn_formats::checked_isbn)
        {
            out.push_str(&format!(
                "<dc:identifier>urn:isbn:{}</dc:identifier>",
                escape::xml(&isbn)
            ));
        }
        for genre in &book.genres {
            out.push_str(&format!(
                "<category term=\"{0}\" label=\"{0}\"/>",
                escape::xml(genre)
            ));
        }
        // The series and its number open the text, as OPDS 1.2 has no element for them.
        let mut html = String::new();
        if let Some(series) = &row.series {
            html.push_str(&format!(
                "<p>{}</p>",
                escape::xml(&text!(
                    "server-catalogue-series-book",
                    series = series.name.as_str(),
                    number = series_number(series.index)
                ))
            ));
        }
        if let Some(description) = &book.description {
            html.push_str(&description_html(description));
        }
        if !html.is_empty() {
            out.push_str(&format!(
                "<content type=\"html\">{}</content>",
                escape::xml(&html)
            ));
        } else {
            out.push_str("<content type=\"text\"></content>");
        }
        if let Some(cover) = &row.cover_path {
            out.push_str(&Link::new(REL_IMAGE, &format!("{href}/cover"), image_mime(cover)).xml());
        }
        // Only a cover that the core made a thumbnail of has one: the thumbnail route
        // never sends the cover in its place (a reader app would decode it in full).
        if let Some(thumb) = &row.thumb_path {
            out.push_str(
                &Link::new(
                    REL_THUMBNAIL,
                    &format!("{href}/thumbnail"),
                    image_mime(thumb),
                )
                .xml(),
            );
        }
        for (part, file) in downloads(book) {
            let name = download_name(book, file.format.extension());
            let mut link = Link::new(
                REL_ACQUISITION,
                &format!("{href}/{part}/{}", percent::encode(&name)),
                mime(file.format),
            );
            link.title = Some(match (part, file.format) {
                ("epub3", _) if file.converted_from.is_some() => {
                    text!("server-catalogue-epub3").to_owned()
                }
                (_, format) => text!("server-catalogue-original", format = format.to_string()),
            });
            link.length = Some(file.size);
            out.push_str(&link.xml());
        }
        out.push_str("</entry>");
        out
    }

    fn search_description(&self, library: &LibraryInfo, request: &Request) -> Response {
        let base = self.base(library);
        // An OpenSearch template is an absolute URL: it needs the host that the reader
        // app asked for.
        // Not UI text: the name of a header of HTTP.
        let template = match request.header("Host") {
            Some(host) => format!("http://{host}{base}/search?q={{searchTerms}}"),
            None => format!("{base}/search?q={{searchTerms}}"),
        };
        let xml = opensearch(
            &library.name,
            &text!(
                "server-catalogue-search-library",
                library = library.name.as_str(),
                name = self.name
            ),
            &template,
        );
        Response::new(200, OPENSEARCH, xml.into_bytes())
    }

    /// A cover, a thumbnail, or a book file. A path outside the book gives 404.
    ///
    /// No text of the URL reaches a file path: the path comes from the book that the core
    /// gives for the book ID of the URL, not from a name in the request. The file name of
    /// `Content-Disposition` has `_` in place of each control character, `"`, and `\`
    /// ([`download_name`], [`disposition`]). The answer sends only a regular file
    /// ([`open_regular`]), else HTTP 404. The thumbnail route sends only a thumbnail that
    /// the core made (`covers::checked_thumbnail`), never the cover in its place, and a
    /// feed links a thumbnail only for a book that has one.
    fn file(&self, library: &LibraryInfo, id: BookId, part: &str) -> ryn_api::ApiResult<Response> {
        let book = self.core.book(&library.id, id)?;
        let (path, kind, name) = match part {
            "cover" => match &book.row.cover_path {
                Some(cover) => (cover.clone(), image_mime(cover).to_owned(), None),
                None => return Ok(not_found()),
            },
            "thumbnail" => {
                let folder = self
                    .core
                    .paths()
                    .cover_thumbs(&library.id, ryn_core::covers::GRID);
                // A cover that the core cannot make a thumbnail of has no thumbnail: the
                // client decodes a thumbnail in full.
                let thumb = book.row.cover_path.as_deref().and_then(|cover| {
                    ryn_core::covers::checked_thumbnail(&folder, cover, ryn_core::covers::GRID)
                });
                match thumb {
                    Some(thumb) => {
                        let kind = image_mime(&thumb).to_owned();
                        (thumb, kind, None)
                    }
                    None => return Ok(not_found()),
                }
            }
            "epub3" | "original" => {
                let Some((_, file)) = downloads(&book).into_iter().find(|(p, _)| *p == part) else {
                    return Ok(not_found());
                };
                let name = download_name(&book, file.format.extension());
                (file.path.clone(), mime(file.format).to_owned(), Some(name))
            }
            _ => return Ok(not_found()),
        };
        let Some((file, length)) = open_regular(&path)? else {
            return Ok(not_found());
        };
        let mut response = Response {
            status: 200,
            headers: vec![("Content-Type".into(), kind)],
            body: Body::File(file, length),
        };
        if let Some(name) = name {
            response = response.header("Content-Disposition", &disposition(&name));
        }
        Ok(response)
    }
}

#[derive(Debug, Clone, Copy)]
enum Names {
    Authors,
    Series,
    Shelves,
}

impl Names {
    fn path(self) -> &'static str {
        match self {
            Names::Authors => "authors",
            Names::Series => "series",
            Names::Shelves => "shelves",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Names::Authors => text!("server-catalogue-by-author"),
            Names::Series => text!("server-catalogue-by-series"),
            Names::Shelves => text!("server-catalogue-by-shelf"),
        }
    }

    fn feed(self, name: &str) -> BookFeed {
        let mut filter = Filter::default();
        match self {
            Names::Authors => filter.author = Some(name.to_owned()),
            Names::Series => filter.series = Some(name.to_owned()),
            Names::Shelves => filter.shelf = Some(name.to_owned()),
        }
        BookFeed {
            title: name.to_owned(),
            path: format!("{}/{}", self.path(), percent::encode(name)),
            query: BookQuery {
                filter,
                sort: SortKey::Title,
                ..BookQuery::default()
            },
        }
    }
}

/// The line of the log of the server for a request that failed: its method, its decoded
/// path, and the error. Each control character (a line feed, an escape of a terminal) is
/// written escaped, as `\n` or `\u{1b}`: a request cannot write lines or terminal codes
/// into the log.
fn log_line(method: &str, path: &str, message: &str) -> String {
    format!(
        // Not UI text: a line of the log of the server, for developers.
        "opds: {} {}: {}",
        escape_controls(method),
        escape_controls(path),
        escape_controls(message)
    )
}

/// `text` with each control character escaped as Rust writes it in a string (`\n`,
/// `\u{1b}`). Every other character stays as it is.
fn escape_controls(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if c.is_control() {
            out.extend(c.escape_debug());
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
#[path = "catalogue_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "catalogue_description_cleaner_time_tests.rs"]
mod catalogue_description_cleaner_time_tests;

#[cfg(test)]
#[path = "catalogue_log_line_tests.rs"]
mod catalogue_log_line_tests;

#[cfg(test)]
#[path = "catalogue_regular_files_tests.rs"]
mod catalogue_regular_files_tests;

#[cfg(test)]
#[path = "catalogue_description_references_tests.rs"]
mod catalogue_description_references_tests;
