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
/// A higher page number gets HTTP 400. No library has so many pages.
pub const MAX_PAGE: u32 = 1_000_000;

pub struct Catalogue<'a> {
    pub core: &'a Core,
    pub server_id: &'a str,
    pub name: &'a str,
    pub app: &'a ReaderApp,
    pub now: Timestamp,
}

struct BookFeed {
    title: String,
    path: String,
    query: BookQuery,
}

fn not_found() -> Response {
    Response::text(404, text!("server-catalogue-not-found"))
}

fn atom(kind: &'static str, xml: String) -> Response {
    Response::new(200, kind, xml.into_bytes())
}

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

fn series_number(index: f64) -> String {
    if index.fract() == 0.0 {
        format!("{}", index as i64)
    } else {
        format!("{index}")
    }
}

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

fn clean_html(text: &str) -> String {
    ryn_parse::markup::plain_formatting(text)
}

/// A library folder that another device wrote can hold a symbolic link, a named pipe, or a device
/// under the name of a blob.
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

fn request_text(text: &str) -> String {
    ryn_parse::clean::clean_value(text).unwrap_or_default()
}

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
                _ => self.libraries_root(&libraries, request),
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

    fn libraries_root(
        &self,
        libraries: &[LibraryInfo],
        request: &Request,
    ) -> ryn_api::ApiResult<Response> {
        let mut feed = self.feed(
            NAVIGATION,
            "root",
            self.name,
            ryn_api::opds::OPDS_PATH.to_owned(),
        );
        let mut opened = false;
        let mut failed = None;
        for library in libraries {
            let books = match self.core.catalogue_count(&library.id, &Filter::default()) {
                Ok(total) => {
                    opened = true;
                    books_line(total)
                }
                Err(error) => {
                    let message = format!("{}: {}", library.name, error.message);
                    eprintln!("{}", log_line(&request.method, &request.path, &message));
                    failed = Some(error);
                    String::new()
                }
            };
            let href = self.base(library);
            feed.entries.push(navigation_entry(
                &self.tag(&library.id.0),
                &library.name,
                self.now,
                Link::new("subsection", &href, NAVIGATION),
                &books,
            ));
        }
        match failed {
            Some(error) if !opened => Err(error),
            _ => Ok(atom(NAVIGATION, feed.xml())),
        }
    }

    fn library_root(&self, library: &LibraryInfo, path: &str) -> ryn_api::ApiResult<Response> {
        // Counts only: the root stays fast also right after a change of the library.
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
        // OPDS 1.2 has no element for the series.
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
        // An OpenSearch template is an absolute URL.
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

    /// No text of the URL reaches a file path.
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
                // Never the cover in its place: the client decodes a thumbnail in full.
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

fn log_line(method: &str, path: &str, message: &str) -> String {
    format!(
        // Not UI text: a line of the log of the server, for developers.
        "opds: {} {}: {}",
        escape_controls(method),
        escape_controls(path),
        escape_controls(message)
    )
}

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
