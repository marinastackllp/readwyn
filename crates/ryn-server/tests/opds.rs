//! The OPDS catalogue over real HTTP on 127.0.0.1: authentication, each feed, the
//! search, the downloads, and the checks of the feeds against OPDS 1.2 and Atom
//! (RFC 4287).

use std::collections::HashSet;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
use std::sync::Arc;

use base64::Engine;
use ryn_api::calls::*;
use ryn_api::{LibraryId, ListenAddress, ReadingStatus, Timestamp};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_fixtures::books::{self, BookSpec};
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::StepClock;

const ATOM: &str = "http://www.w3.org/2005/Atom";
const NAVIGATION: &str = "application/atom+xml;profile=opds-catalog;kind=navigation";
const ACQUISITION: &str = "application/atom+xml;profile=opds-catalog;kind=acquisition";

struct Env {
    dir: tempfile::TempDir,
    server: Arc<Server>,
    library: LibraryId,
}

impl Env {
    fn core(&self) -> &Arc<Core> {
        self.server.core()
    }

    fn address(&self) -> SocketAddr {
        self.server.opds_address().expect("the catalogue listens")
    }

    fn add(&self, spec: &BookSpec) -> ryn_api::BookId {
        let path: PathBuf = self
            .dir
            .path()
            .join("incoming")
            .join(format!("{}.epub", spec.title.replace('/', "_")));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, books::epub(spec)).unwrap();
        let report = self.core().add_books(&self.library, &[path]).unwrap();
        assert!(report.failed.is_empty(), "{:?}", report.failed);
        report.added[0]
    }
}

fn env() -> Env {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    ServerConfig {
        enabled: true,
        listen: ListenAddress::ThisMac,
        port: 0,
        opds: true,
        opds_port: 0,
        ..ServerConfig::default()
    }
    .save(&paths.app_support)
    .unwrap();
    let clock = StepClock::at(1_800_000_000_000, 1000);
    let core = Arc::new(
        Core::new(
            paths.clone(),
            Services {
                clock: clock.clone(),
                secrets: Arc::new(MemorySecrets::default()),
                http: Arc::new(ryn_http::FakeHttp::new()),
                metadata_sources: Vec::new(),
                sync_services: Vec::new(),
                dictionaries: ryn_dict::Dictionaries::default(),
                speaker: Arc::new(ryn_speech::Silent),
            },
        )
        .unwrap(),
    );
    let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
    let server = Server::with_lock(core, clock, lock, "Sid’s iMac".into()).unwrap();
    server.restart_tcp();
    let library = server.core().libraries().unwrap()[0].id.clone();
    Env {
        dir,
        server,
        library,
    }
}

fn spec(title: &str, author: &str) -> BookSpec {
    let mut spec = BookSpec::new(title, author);
    spec.description = Some(format!("The story of {title} & more."));
    spec.cover = Some(books::cover_jpeg([200, 40, 40], [40, 10, 10]));
    spec
}

struct Answer {
    status: u16,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Answer {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    fn text(&self) -> String {
        String::from_utf8(self.body.clone()).unwrap()
    }
}

fn request(address: SocketAddr, method: &str, path: &str, auth: Option<(&str, &str)>) -> Answer {
    let mut stream = TcpStream::connect(address).unwrap();
    let mut head = format!("{method} {path} HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n");
    if let Some((user, password)) = auth {
        let token = base64::engine::general_purpose::STANDARD.encode(format!("{user}:{password}"));
        head.push_str(&format!("Authorization: Basic {token}\r\n"));
    }
    head.push_str("\r\n");
    stream.write_all(head.as_bytes()).unwrap();
    let mut bytes = Vec::new();
    stream.read_to_end(&mut bytes).unwrap();
    parse(&bytes)
}

fn parse(bytes: &[u8]) -> Answer {
    let end = bytes
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .expect("a head");
    let head = std::str::from_utf8(&bytes[..end]).unwrap();
    let mut lines = head.split("\r\n");
    let status = lines
        .next()
        .unwrap()
        .split(' ')
        .nth(1)
        .unwrap()
        .parse()
        .unwrap();
    let headers: Vec<(String, String)> = lines
        .map(|l| {
            let (n, v) = l.split_once(':').unwrap();
            (n.trim().to_owned(), v.trim().to_owned())
        })
        .collect();
    let body = bytes[end + 4..].to_vec();
    Answer {
        status,
        headers,
        body,
    }
}

fn get(address: SocketAddr, path: &str, auth: (&str, &str)) -> Answer {
    request(address, "GET", path, Some(auth))
}

#[derive(Debug, Clone)]
struct Link {
    rel: String,
    href: String,
    kind: String,
}

/// A feed after the checks of [`check_feed`].
#[derive(Debug)]
struct Feed {
    title: String,
    links: Vec<Link>,
    entries: Vec<Entry>,
}

#[derive(Debug)]
struct Entry {
    title: String,
    authors: Vec<String>,
    content: String,
    links: Vec<Link>,
    languages: Vec<String>,
}

impl Feed {
    fn link(&self, rel: &str) -> Option<&Link> {
        self.links.iter().find(|l| l.rel == rel)
    }

    fn entry(&self, title: &str) -> &Entry {
        self.entries
            .iter()
            .find(|e| e.title == title)
            .unwrap_or_else(|| panic!("no entry {title} in {self:?}"))
    }

    fn titles(&self) -> Vec<&str> {
        self.entries.iter().map(|e| e.title.as_str()).collect()
    }
}

impl Entry {
    fn link(&self, rel: &str) -> &Link {
        self.links
            .iter()
            .find(|l| l.rel == rel)
            .unwrap_or_else(|| panic!("no link {rel} in {self:?}"))
    }
}

fn is_rfc3339(text: &str) -> bool {
    time::OffsetDateTime::parse(text, &time::format_description::well_known::Rfc3339).is_ok()
}

fn links_of(node: roxmltree::Node) -> Vec<Link> {
    node.children()
        .filter(|c| c.has_tag_name((ATOM, "link")))
        .map(|l| {
            let link = Link {
                rel: l.attribute("rel").unwrap_or("alternate").to_owned(),
                href: l.attribute("href").expect("a link has href").to_owned(),
                kind: l.attribute("type").unwrap_or_default().to_owned(),
            };
            assert!(!link.href.is_empty());
            link
        })
        .collect()
}

fn one_text(node: roxmltree::Node, name: &str) -> String {
    let found: Vec<_> = node
        .children()
        .filter(|c| c.has_tag_name((ATOM, name)))
        .collect();
    assert_eq!(
        found.len(),
        1,
        "one atom:{name} in {}",
        node.tag_name().name()
    );
    found[0].text().unwrap_or_default().to_owned()
}

/// Checks a feed against RFC 4287 and OPDS 1.2, and reads it. `kind` is the type of
/// catalogue that the answer says it is.
fn check_feed(answer: &Answer, kind: &str) -> Feed {
    assert_eq!(answer.status, 200, "{}", answer.text());
    assert_eq!(answer.header("Content-Type"), Some(kind));
    let text = answer.text();
    let doc = roxmltree::Document::parse(&text).expect("the feed is XML");
    let root = doc.root_element();
    assert!(root.has_tag_name((ATOM, "feed")));
    // RFC 4287, 4.1.1: one id, title, and updated; an author on the feed or on each entry.
    let id = one_text(root, "id");
    assert!(id.starts_with("tag:readwyn.com,2026:"), "{id}");
    let title = one_text(root, "title");
    assert!(is_rfc3339(&one_text(root, "updated")));
    let feed_author = root.children().any(|c| c.has_tag_name((ATOM, "author")));
    let links = links_of(root);
    // OPDS 1.2, 2.1: a self link with the type of the feed, and a start link.
    let this = links.iter().find(|l| l.rel == "self").expect("a self link");
    assert_eq!(this.kind, kind);
    let start = links
        .iter()
        .find(|l| l.rel == "start")
        .expect("a start link");
    assert_eq!(start.kind, NAVIGATION);
    let mut ids = HashSet::new();
    let mut entries = Vec::new();
    for entry in root.children().filter(|c| c.has_tag_name((ATOM, "entry"))) {
        let entry_id = one_text(entry, "id");
        assert!(ids.insert(entry_id.clone()), "the ID {entry_id} is unique");
        let entry_title = one_text(entry, "title");
        assert!(is_rfc3339(&one_text(entry, "updated")));
        let authors: Vec<String> = entry
            .children()
            .filter(|c| c.has_tag_name((ATOM, "author")))
            .map(|a| one_text(a, "name"))
            .collect();
        assert!(feed_author || !authors.is_empty());
        let links = links_of(entry);
        // RFC 4287, 4.1.2: an entry without content has an alternate link.
        let content: Vec<_> = entry
            .children()
            .filter(|c| c.has_tag_name((ATOM, "content")))
            .collect();
        assert!(content.len() <= 1);
        if content.is_empty() {
            assert!(links.iter().any(|l| l.rel == "alternate"));
        }
        let content = content
            .first()
            .map(|c| {
                let kind = c.attribute("type").unwrap_or("text");
                assert!(["text", "html", "xhtml"].contains(&kind), "{kind}");
                c.text().unwrap_or_default().to_owned()
            })
            .unwrap_or_default();
        if kind == NAVIGATION {
            // OPDS 1.2, 4.2: a navigation entry links to another catalogue feed.
            assert!(
                links
                    .iter()
                    .any(|l| l.kind == NAVIGATION || l.kind == ACQUISITION),
                "{entry_title}"
            );
        } else {
            // OPDS 1.2, 5: a publication has an acquisition link.
            assert!(
                links
                    .iter()
                    .any(|l| l.rel.starts_with("http://opds-spec.org/acquisition")),
                "{entry_title}"
            );
        }
        let languages = entry
            .children()
            .filter(|c| c.has_tag_name(("http://purl.org/dc/terms/", "language")))
            .map(|c| c.text().unwrap_or_default().to_owned())
            .collect();
        entries.push(Entry {
            title: entry_title,
            authors,
            content,
            links,
            languages,
        });
    }
    Feed {
        title,
        links,
        entries,
    }
}

fn follow(env: &Env, auth: (&str, &str), link: &Link) -> Feed {
    let answer = get(env.address(), &link.href, auth);
    check_feed(&answer, &link.kind)
}

#[test]
fn a_request_without_the_password_of_a_reader_app_gets_401() {
    let env = env();
    let new = env
        .server
        .add_reader_app("Kindle Scribe KOReader", false)
        .unwrap();
    let address = env.address();
    let none = request(address, "GET", "/opds", None);
    assert_eq!(none.status, 401);
    let challenge = none.header("WWW-Authenticate").unwrap();
    assert!(
        challenge.starts_with("Basic realm=\"Readwyn\""),
        "{challenge}"
    );
    assert_eq!(get(address, "/opds", (&new.app.user, "wrong")).status, 401);
    assert_eq!(get(address, "/opds", ("nobody", &new.password)).status, 401);
    assert_eq!(
        request(address, "GET", "/opds/x/books/1/epub3/a.epub", None).status,
        401
    );
    assert_eq!(
        get(address, "/opds", (&new.app.user, &new.password)).status,
        200
    );
    let apps = env.server.reader_apps();
    assert!(apps.apps[0].last_connected.is_some());
}

#[test]
fn after_remove_the_same_reader_app_gets_401() {
    let env = env();
    let new = env.server.add_reader_app("Boox", false).unwrap();
    let auth = (new.app.user.as_str(), new.password.as_str());
    // One connection stays open over the removal, as a reader app keeps it.
    let mut stream = TcpStream::connect(env.address()).unwrap();
    let token = base64::engine::general_purpose::STANDARD.encode(format!("{}:{}", auth.0, auth.1));
    let ask = format!("GET /opds HTTP/1.1\r\nHost: x\r\nAuthorization: Basic {token}\r\n\r\n");
    let read_one = |stream: &mut TcpStream| {
        stream.write_all(ask.as_bytes()).unwrap();
        let mut bytes = Vec::new();
        let mut buf = [0u8; 65536];
        loop {
            let n = stream.read(&mut buf).unwrap();
            bytes.extend_from_slice(&buf[..n]);
            let answer = (bytes.windows(4).position(|w| w == b"\r\n\r\n")).map(|end| {
                let a = parse(&bytes);
                (end, a)
            });
            if let Some((end, a)) = answer {
                let length: usize = a.header("Content-Length").unwrap().parse().unwrap();
                if bytes.len() >= end + 4 + length {
                    return a.status;
                }
            }
        }
    };
    assert_eq!(read_one(&mut stream), 200);
    env.server.remove_reader_app(&new.app.id).unwrap();
    assert_eq!(read_one(&mut stream), 401);
    assert_eq!(get(env.address(), "/opds", auth).status, 401);
}

#[test]
fn a_reader_app_browses_each_feed_searches_and_downloads_an_epub_3() {
    let env = env();
    let mut middlemarch = spec("Middlemarch", "George Eliot");
    middlemarch.publisher = Some("Blackwood".into());
    middlemarch.date = Some("1871-12-01".into());
    middlemarch.isbn = Some("978-0-14-143954-9".into());
    let middlemarch = env.add(&middlemarch);
    let mut leviathan = spec("Leviathan Wakes", "James S. A. Corey");
    leviathan.series = Some(("The Expanse".into(), 1.0));
    env.add(&leviathan);
    let mut caliban = spec("Caliban's War", "James S. A. Corey");
    caliban.series = Some(("The Expanse".into(), 2.0));
    env.add(&caliban);
    let mut tamil = spec("பொன்னியின் செல்வன்", "கல்கி");
    tamil.language = "ta".into();
    env.add(&tamil);
    env.core()
        .set_shelf(&env.library, middlemarch, "Book club", true)
        .unwrap();
    env.core()
        .set_status(
            &env.library,
            middlemarch,
            Some(ReadingStatus::CurrentlyReading),
        )
        .unwrap();
    env.core()
        .record_progress(&env.library, middlemarch, 42.0)
        .unwrap();
    env.core()
        .set_rating(&env.library, middlemarch, Some(8))
        .unwrap();
    env.core()
        .set_review(&env.library, middlemarch, Some("A secret review".into()))
        .unwrap();

    let new = env
        .server
        .add_reader_app("Kindle Scribe KOReader", false)
        .unwrap();
    let auth = (new.app.user.as_str(), new.password.as_str());

    let root = check_feed(&get(env.address(), "/opds", auth), NAVIGATION);
    assert_eq!(root.title, "My library");
    assert_eq!(
        root.titles(),
        [
            "Recently added",
            "By author",
            "By series",
            "By shelf",
            "All books"
        ]
    );
    let description = root
        .links
        .iter()
        .find(|l| l.rel == "search" && l.kind == "application/opensearchdescription+xml")
        .unwrap();
    let search = get(env.address(), &description.href, auth);
    assert_eq!(search.status, 200);
    let doc_text = search.text();
    let doc = roxmltree::Document::parse(&doc_text).unwrap();
    let url = doc
        .descendants()
        .find(|n| n.has_tag_name(("http://a9.com/-/spec/opensearch/1.1/", "Url")))
        .unwrap();
    assert_eq!(url.attribute("type"), Some(ACQUISITION));
    let template = url.attribute("template").unwrap();
    assert!(template.starts_with("http://") && template.contains("{searchTerms}"));
    let path = template
        .split_once("/opds")
        .map(|(_, rest)| format!("/opds{rest}"))
        .unwrap()
        .replace("{searchTerms}", "expanse");
    let found = check_feed(&get(env.address(), &path, auth), ACQUISITION);
    assert_eq!(found.titles(), ["Caliban's War", "Leviathan Wakes"]);
    let found = check_feed(
        &get(env.address(), &path.replace("expanse", "eliot"), auth),
        ACQUISITION,
    );
    assert_eq!(found.titles(), ["Middlemarch"]);

    let recent = follow(
        &env,
        auth,
        root.entry("Recently added")
            .link("http://opds-spec.org/sort/new"),
    );
    assert_eq!(recent.titles()[0], "பொன்னியின் செல்வன்");
    assert_eq!(recent.entry("பொன்னியின் செல்வன்").languages, ["tam"]);
    assert!(recent.link("up").is_some());

    let all = follow(&env, auth, root.entry("All books").link("subsection"));
    assert_eq!(
        all.titles(),
        [
            "Caliban's War",
            "Leviathan Wakes",
            "Middlemarch",
            "பொன்னியின் செல்வன்"
        ]
    );
    let book = all.entry("Middlemarch");
    assert_eq!(book.authors, ["George Eliot"]);
    assert!(
        book.content
            .contains("The story of Middlemarch &amp; more."),
        "{}",
        book.content
    );
    // No reading data: no progress, rating, review, or status.
    let text = get(
        env.address(),
        &root.entry("All books").link("subsection").href,
        auth,
    )
    .text();
    for secret in [
        "A secret review",
        "progress",
        "percent",
        "currently-reading",
        "rating",
    ] {
        assert!(!text.contains(secret), "{secret} in the feed");
    }
    assert!(text.contains("<dc:publisher>Blackwood</dc:publisher>"));
    assert!(text.contains("<dc:issued>1871-12-01</dc:issued>"));
    assert!(text.contains("<dc:identifier>urn:isbn:9780141439549</dc:identifier>"));

    let leviathan = all.entry("Leviathan Wakes");
    assert!(
        leviathan.content.contains("The Expanse, book 1"),
        "{}",
        leviathan.content
    );
    let cover = get(
        env.address(),
        &leviathan.link("http://opds-spec.org/image").href,
        auth,
    );
    assert_eq!(cover.status, 200);
    assert_eq!(cover.header("Content-Type"), Some("image/jpeg"));
    assert_eq!(&cover.body[..2], [0xFF, 0xD8]);
    let thumb = get(
        env.address(),
        &leviathan.link("http://opds-spec.org/image/thumbnail").href,
        auth,
    );
    assert_eq!(thumb.status, 200);

    // The downloads: the converted EPUB 3 first, then the original.
    let acquisitions: Vec<&Link> = leviathan
        .links
        .iter()
        .filter(|l| l.rel == "http://opds-spec.org/acquisition")
        .collect();
    assert_eq!(acquisitions.len(), 2);
    assert!(acquisitions[0].href.contains("/epub3/"));
    assert!(acquisitions[1].href.contains("/original/"));
    let file = get(env.address(), &acquisitions[0].href, auth);
    assert_eq!(file.status, 200);
    assert_eq!(file.header("Content-Type"), Some("application/epub+zip"));
    assert!(
        file.header("Content-Disposition")
            .unwrap()
            .contains("Leviathan Wakes - James S. A. Corey.epub")
    );
    let id = env
        .core()
        .list_books(&env.library, &ryn_api::BookQuery::default())
        .unwrap()
        .into_iter()
        .find(|b| b.title == "Leviathan Wakes")
        .unwrap()
        .id;
    let detail = env.core().book(&env.library, id).unwrap();
    let epub = detail.reading_epub().unwrap();
    assert!(epub.converted_from.is_some());
    assert_eq!(file.body, std::fs::read(&epub.path).unwrap());
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(file.body.clone())).unwrap();
    let opf = (0..zip.len())
        .map(|i| zip.by_index(i).unwrap().name().to_owned())
        .find(|n| n.ends_with(".opf"))
        .unwrap();
    let mut package = String::new();
    zip.by_name(&opf)
        .unwrap()
        .read_to_string(&mut package)
        .unwrap();
    assert!(package.contains("version=\"3.0\""), "{package}");
    let head = request(env.address(), "HEAD", &acquisitions[0].href, Some(auth));
    assert_eq!(head.status, 200);
    assert!(head.body.is_empty());
    assert_eq!(
        head.header("Content-Length").unwrap(),
        file.body.len().to_string()
    );

    let authors = follow(&env, auth, root.entry("By author").link("subsection"));
    assert_eq!(
        authors.titles(),
        ["George Eliot", "James S. A. Corey", "கல்கி"]
    );
    let corey = follow(
        &env,
        auth,
        authors.entry("James S. A. Corey").link("subsection"),
    );
    assert_eq!(corey.titles(), ["Caliban's War", "Leviathan Wakes"]);
    let series = follow(&env, auth, root.entry("By series").link("subsection"));
    let expanse = follow(&env, auth, series.entry("The Expanse").link("subsection"));
    assert_eq!(expanse.titles(), ["Leviathan Wakes", "Caliban's War"]);
    let shelves = follow(&env, auth, root.entry("By shelf").link("subsection"));
    let club = follow(&env, auth, shelves.entry("Book club").link("subsection"));
    assert_eq!(club.titles(), ["Middlemarch"]);

    assert_eq!(
        request(env.address(), "POST", "/opds", Some(auth)).status,
        405
    );
    assert_eq!(get(env.address(), "/opds/nothing", auth).status, 404);
    assert_eq!(
        get(env.address(), "/opds/x/../../etc/passwd", auth).status,
        404
    );
}

#[test]
fn currently_reading_shows_only_for_a_reader_app_with_the_setting() {
    let env = env();
    let book = env.add(&spec("Middlemarch", "George Eliot"));
    env.add(&spec("Persuasion", "Jane Austen"));
    env.core()
        .set_status(&env.library, book, Some(ReadingStatus::CurrentlyReading))
        .unwrap();
    let off = env.server.add_reader_app("Boox", false).unwrap();
    let on = env.server.add_reader_app("Kindle", true).unwrap();
    let off = (off.app.user.as_str(), off.password.as_str());
    let auth = (on.app.user.as_str(), on.password.as_str());
    let root = check_feed(&get(env.address(), "/opds", off), NAVIGATION);
    assert!(!root.titles().contains(&"Currently reading"));
    let path = format!("/opds/{}/reading", env.library.0);
    assert_eq!(get(env.address(), &path, off).status, 404);
    let root = check_feed(&get(env.address(), "/opds", auth), NAVIGATION);
    let reading = root.entry("Currently reading");
    assert_eq!(reading.content, "1 book");
    let feed = follow(&env, auth, reading.link("subsection"));
    assert_eq!(feed.titles(), ["Middlemarch"]);
    let id = env.server.reader_apps().apps[0].id.clone();
    env.server
        .set_reader_app_currently_reading(&id, true)
        .unwrap();
    assert_eq!(get(env.address(), &path, off).status, 200);
}

#[test]
fn a_long_feed_comes_in_pages() {
    let env = env();
    for n in 0..53 {
        let mut spec = BookSpec::new(&format!("Book {n:02}"), "A. Writer");
        spec.chapters = vec![vec!["Text.".into()]];
        env.add(&spec);
    }
    let new = env.server.add_reader_app("Boox", false).unwrap();
    let auth = (new.app.user.as_str(), new.password.as_str());
    let path = format!("/opds/{}/all", env.library.0);
    let first = check_feed(&get(env.address(), &path, auth), ACQUISITION);
    assert_eq!(first.entries.len(), 50);
    assert!(first.link("previous").is_none());
    let next = first.link("next").unwrap();
    assert_eq!(first.link("last").unwrap().href, next.href);
    let second = follow(&env, auth, next);
    assert_eq!(second.titles(), ["Book 50", "Book 51", "Book 52"]);
    assert!(second.link("next").is_none());
    assert_eq!(second.link("previous").unwrap().href, path);
    let text = get(env.address(), &path, auth).text();
    assert!(text.contains("<opensearch:totalResults>53</opensearch:totalResults>"));
}

/// A stored `isbn` identifier can hold any value, for example from a calibre library. The
/// feed writes it as `urn:isbn:` only if it is an ISBN with its check digit.
#[test]
fn an_isbn_identifier_that_is_no_isbn_is_not_written_as_one() {
    let env = env();
    let book = env.add(&spec("Piranesi", "Susanna Clarke"));
    let edit = ryn_api::BookEdit {
        identifiers: std::collections::BTreeMap::from([(
            "isbn".to_owned(),
            Some("javascript:alert(1)".to_owned()),
        )]),
        ..ryn_api::BookEdit::default()
    };
    env.core().edit_details(&env.library, book, &edit).unwrap();
    let stored = env.core().book(&env.library, book).unwrap();
    assert!(stored.identifiers.contains_key("isbn"), "{stored:?}");
    let new = env.server.add_reader_app("Boox", false).unwrap();
    let auth = (new.app.user.as_str(), new.password.as_str());
    let path = format!("/opds/{}/all", env.library.0);
    let text = get(env.address(), &path, auth).text();
    assert!(text.contains("Piranesi"), "{text}");
    assert!(!text.contains("urn:isbn:"), "{text}");
}

/// A synced log can give a book identifiers that are web addresses, also an `isbn` value
/// that ends in a valid ISBN. The records come from the log of another Mac, as the
/// details sheet would store the digits of the ISBN only. No feed of the catalogue writes
/// such an address, and the feeds write no identifier of another scheme.
#[test]
fn identifiers_that_are_addresses_reach_no_feed() {
    let env = env();
    let book = env.add(&spec("Piranesi", "Susanna Clarke"));
    let folder = env
        .core()
        .libraries()
        .unwrap()
        .into_iter()
        .find(|l| l.id == env.library)
        .unwrap()
        .data_folder;
    env.core().close_all();
    let events: Vec<ryn_store::Event> = [
        ("isbn", "https://zoo.invalid/isbn/9780000000002"),
        ("goodreads", "https://zoo.invalid/book/show/1"),
        ("amazon", "B000?tag=zoo&u=http://zoo.invalid"),
        ("google", "//zoo.invalid/x"),
        ("http://zoo.invalid/", "x"),
    ]
    .into_iter()
    .map(|(scheme, value)| ryn_store::Event::IdentifierSet {
        book,
        scheme: scheme.to_owned(),
        value: Some(value.to_owned()),
    })
    .collect();
    let mut writer = ryn_store::SegmentWriter::open(&folder.join("log"), "other-mac").unwrap();
    writer
        .append(Timestamp(1_900_000_000_000), &events)
        .unwrap();
    drop(writer);
    let stored = env.core().book(&env.library, book).unwrap();
    assert_eq!(
        stored.identifiers.get("isbn").map(String::as_str),
        Some("https://zoo.invalid/isbn/9780000000002"),
        "{stored:?}"
    );
    let new = env.server.add_reader_app("Boox", false).unwrap();
    let auth = (new.app.user.as_str(), new.password.as_str());
    for feed in ["new", "all", "search?q=Piranesi"] {
        let path = format!("/opds/{}/{feed}", env.library.0);
        let text = get(env.address(), &path, auth).text();
        assert!(text.contains("Piranesi"), "{feed}: {text}");
        assert!(!text.contains("zoo.invalid"), "{feed}: {text}");
        assert!(!text.contains("urn:isbn:"), "{feed}: {text}");
    }
}

#[test]
fn a_server_with_more_libraries_lists_them_at_the_root() {
    let env = env();
    env.core().create_library("Comics").unwrap();
    let new = env.server.add_reader_app("Boox", false).unwrap();
    let auth = (new.app.user.as_str(), new.password.as_str());
    let root = check_feed(&get(env.address(), "/opds", auth), NAVIGATION);
    assert_eq!(root.title, "Sid’s iMac");
    assert_eq!(root.titles(), ["My library", "Comics"]);
    assert_eq!(root.entry("Comics").content, "0 books");
    let comics = follow(&env, auth, root.entry("Comics").link("subsection"));
    assert_eq!(comics.title, "Comics");
}

#[test]
fn the_catalogue_listens_only_while_both_settings_are_on() {
    let env = env();
    let address = env.address();
    assert_eq!(
        env.server.reader_apps().addresses,
        ["http://127.0.0.1:".to_owned() + &address.port().to_string() + "/opds"]
    );
    env.server.set_reader_app_sharing(false).unwrap();
    assert!(env.server.opds_address().is_none());
    assert!(TcpStream::connect(address).is_err());
    assert!(env.server.reader_apps().addresses.is_empty());
    env.server.set_reader_app_sharing(true).unwrap();
    assert!(env.server.opds_address().is_some());
    env.server.save_enabled(false).unwrap();
    env.server.restart_tcp();
    assert!(env.server.opds_address().is_none());
    // The setting stays on; the catalogue waits for Readwyn server.
    assert!(env.server.reader_apps().sharing);
}

#[test]
fn a_page_far_after_the_end_is_a_bad_request() {
    let env = env();
    env.add(&spec("Emma", "Jane Austen"));
    let new = env.server.add_reader_app("Boox", false).unwrap();
    let auth = (new.app.user.as_str(), new.password.as_str());
    let path = format!("/opds/{}/all?page=4294967295", env.library.0);
    assert_eq!(get(env.address(), &path, auth).status, 400);
    let path = format!("/opds/{}/authors?page=4294967295", env.library.0);
    assert_eq!(get(env.address(), &path, auth).status, 400);
    let path = format!("/opds/{}/all?page=3", env.library.0);
    let feed = check_feed(&get(env.address(), &path, auth), ACQUISITION);
    assert!(feed.entries.is_empty());
}

#[cfg(unix)]
#[test]
fn a_missing_cover_file_is_not_found_and_an_error_tells_no_detail() {
    let env = env();
    let book = env.add(&spec("Emma", "Jane Austen"));
    let new = env.server.add_reader_app("Boox", false).unwrap();
    let auth = (new.app.user.as_str(), new.password.as_str());
    let cover = env
        .core()
        .book(&env.library, book)
        .unwrap()
        .row
        .cover_path
        .unwrap();
    std::fs::write(&cover, b"").unwrap();
    let mut perms = std::fs::metadata(&cover).unwrap().permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut perms, 0o000);
    std::fs::set_permissions(&cover, perms).unwrap();
    let path = format!("/opds/{}/books/{}/cover", env.library.0, book.0);
    // Root reads a file of mode 000 (a test run in a container): the error case needs a
    // file that this user cannot open.
    if std::fs::File::open(&cover).is_err() {
        let answer = get(env.address(), &path, auth);
        assert_eq!(answer.status, 500);
        // The answer does not show the path or the system error.
        assert_eq!(
            answer.text(),
            "The catalogue could not answer this request. Try again."
        );
    }
    let mut perms = std::fs::metadata(&cover).unwrap().permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut perms, 0o644);
    std::fs::set_permissions(&cover, perms).unwrap();
    std::fs::rename(&cover, cover.with_extension("gone")).unwrap();
    assert_eq!(get(env.address(), &path, auth).status, 404);
}

fn hold(address: SocketAddr, auth: (&str, &str)) -> TcpStream {
    let mut stream = TcpStream::connect(address).unwrap();
    let token = base64::engine::general_purpose::STANDARD.encode(format!("{}:{}", auth.0, auth.1));
    let ask = format!("GET /opds HTTP/1.1\r\nHost: x\r\nAuthorization: Basic {token}\r\n\r\n");
    stream.write_all(ask.as_bytes()).unwrap();
    let mut bytes = Vec::new();
    let mut buf = [0u8; 65536];
    loop {
        let n = stream.read(&mut buf).unwrap();
        assert!(n > 0, "the connection stays open");
        bytes.extend_from_slice(&buf[..n]);
        if let Some(end) = bytes.windows(4).position(|w| w == b"\r\n\r\n") {
            let answer = parse(&bytes);
            let length: usize = answer.header("Content-Length").unwrap().parse().unwrap();
            if bytes.len() >= end + 4 + length {
                assert_eq!(answer.status, 200);
                return stream;
            }
        }
    }
}

/// Holds each of the `MAX_CONNECTIONS` places of the catalogue, with reader apps that
/// each hold their `MAX_CONNECTIONS_PER_APP`.
fn hold_every_place(env: &Env) -> Vec<TcpStream> {
    use ryn_server::opds::{MAX_CONNECTIONS, MAX_CONNECTIONS_PER_APP};
    let address = env.address();
    let mut held = Vec::new();
    for n in 0..MAX_CONNECTIONS.div_ceil(MAX_CONNECTIONS_PER_APP) {
        let new = env
            .server
            .add_reader_app(&format!("Holder {n}"), false)
            .unwrap();
        let auth = (new.app.user.as_str(), new.password.as_str());
        let places = MAX_CONNECTIONS_PER_APP.min(MAX_CONNECTIONS - held.len());
        held.extend((0..places).map(|_| hold(address, auth)));
    }
    held
}

#[test]
fn one_reader_app_holds_at_most_its_share_of_the_places() {
    let env = env();
    let a = env.server.add_reader_app("Boox", false).unwrap();
    let a = (a.app.user.as_str(), a.password.as_str());
    let b = env.server.add_reader_app("Kobo", false).unwrap();
    let b = (b.app.user.as_str(), b.password.as_str());
    let address = env.address();
    let held: Vec<TcpStream> = (0..ryn_server::opds::MAX_CONNECTIONS_PER_APP)
        .map(|_| hold(address, a))
        .collect();
    assert_eq!(
        get(address, "/opds", a).status,
        503,
        "one reader app took more than its share of the places"
    );
    assert_eq!(get(address, "/opds", b).status, 200);
    drop(held);
    let started = std::time::Instant::now();
    while get(address, "/opds", a).status != 200 {
        assert!(started.elapsed() < std::time::Duration::from_secs(5));
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

#[test]
fn connections_without_the_password_do_not_lock_reader_apps_out() {
    let env = env();
    let new = env.server.add_reader_app("Boox", false).unwrap();
    let auth = (new.app.user.as_str(), new.password.as_str());
    let address = env.address();
    // Connections that ask without the password get 401, and the server ends each, also
    // while the client keeps its side open.
    let mut asked = Vec::new();
    for _ in 0..ryn_server::opds::MAX_CONNECTIONS {
        let mut stream = TcpStream::connect(address).unwrap();
        stream
            .write_all(b"GET /opds HTTP/1.1\r\nHost: x\r\n\r\n")
            .unwrap();
        stream
            .set_read_timeout(Some(std::time::Duration::from_secs(3)))
            .unwrap();
        let mut bytes = Vec::new();
        stream
            .read_to_end(&mut bytes)
            .expect("the server ends the connection after the 401");
        assert_eq!(parse(&bytes).status, 401);
        asked.push(stream);
    }
    let idle: Vec<TcpStream> = (0..2 * ryn_server::opds::MAX_CONNECTIONS)
        .map(|_| TcpStream::connect(address).unwrap())
        .collect();
    std::thread::sleep(std::time::Duration::from_millis(300));
    assert_eq!(get(address, "/opds", auth).status, 200);
    drop((asked, idle));
}

#[test]
fn a_client_that_sends_slowly_does_not_hold_up_other_connections() {
    let env = env();
    let new = env.server.add_reader_app("Boox", false).unwrap();
    let auth = (new.app.user.as_str(), new.password.as_str());
    let address = env.address();
    let held: Vec<TcpStream> = hold_every_place(&env);
    // A client over the limit sends its request one byte every 100 ms.
    let mut slow = TcpStream::connect(address).unwrap();
    let trickle = std::thread::spawn(move || {
        for byte in b"GET /opds HTTP/1.1\r\nHost: x\r\n\r\n" {
            if slow.write_all(&[*byte]).is_err() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    });
    std::thread::sleep(std::time::Duration::from_millis(300));
    let started = std::time::Instant::now();
    assert_eq!(get(address, "/opds", auth).status, 503);
    assert!(
        started.elapsed() < std::time::Duration::from_secs(1),
        "the answer took {:?}",
        started.elapsed()
    );
    drop(held);
    trickle.join().unwrap();
}

#[test]
fn connections_over_the_limit_get_503() {
    let env = env();
    let new = env.server.add_reader_app("Boox", false).unwrap();
    let auth = (new.app.user.as_str(), new.password.as_str());
    let address = env.address();
    let held: Vec<TcpStream> = hold_every_place(&env);
    let over = get(address, "/opds", auth);
    assert_eq!(over.status, 503);
    drop(held);
    let started = std::time::Instant::now();
    loop {
        if get(address, "/opds", auth).status == 200 {
            break;
        }
        assert!(started.elapsed() < std::time::Duration::from_secs(5));
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

#[test]
fn a_new_address_or_port_ends_the_open_connections() {
    let env = env();
    let new = env.server.add_reader_app("Boox", false).unwrap();
    let token = base64::engine::general_purpose::STANDARD
        .encode(format!("{}:{}", new.app.user, new.password));
    let ask = format!("GET /opds HTTP/1.1\r\nHost: x\r\nAuthorization: Basic {token}\r\n\r\n");
    let mut stream = TcpStream::connect(env.address()).unwrap();
    let read_status = |stream: &mut TcpStream| -> Option<u16> {
        stream.write_all(ask.as_bytes()).ok()?;
        let mut bytes = Vec::new();
        let mut buf = [0u8; 65536];
        loop {
            let n = stream.read(&mut buf).ok()?;
            if n == 0 {
                return if bytes.is_empty() {
                    None
                } else {
                    Some(parse(&bytes).status)
                };
            }
            bytes.extend_from_slice(&buf[..n]);
            if let Some(end) = bytes.windows(4).position(|w| w == b"\r\n\r\n") {
                let answer = parse(&bytes);
                let length: usize = answer.header("Content-Length").unwrap().parse().unwrap();
                if bytes.len() >= end + 4 + length {
                    return Some(answer.status);
                }
            }
        }
    };
    assert_eq!(read_status(&mut stream), Some(200));
    env.server.set_reader_app_port(0).unwrap_err();
    // Port 0 is refused; a real change of the listener moves the catalogue.
    env.server.set_reader_app_sharing(false).unwrap();
    env.server.set_reader_app_sharing(true).unwrap();
    let status = read_status(&mut stream);
    assert!(matches!(status, None | Some(503)), "{status:?}");
    assert_eq!(read_status(&mut stream), None);
}

/// One request with the header `Host` `host`, and the password `auth`. Without a `host`,
/// the request is HTTP/1.0: HTTP/1.1 needs `Host` (RFC 9112, 3.2).
fn request_as(address: SocketAddr, host: Option<&str>, auth: Option<(&str, &str)>) -> Answer {
    let mut stream = TcpStream::connect(address).unwrap();
    let version = if host.is_some() {
        "HTTP/1.1"
    } else {
        "HTTP/1.0"
    };
    let mut head = format!("GET /opds {version}\r\nConnection: close\r\n");
    if let Some(host) = host {
        head.push_str(&format!("Host: {host}\r\n"));
    }
    if let Some((user, password)) = auth {
        let token = base64::engine::general_purpose::STANDARD.encode(format!("{user}:{password}"));
        head.push_str(&format!("Authorization: Basic {token}\r\n"));
    }
    head.push_str("\r\n");
    stream.write_all(head.as_bytes()).unwrap();
    let mut bytes = Vec::new();
    stream.read_to_end(&mut bytes).unwrap();
    parse(&bytes)
}

/// A web page that points a name of its own at this Mac (DNS rebinding) gets HTTP 421,
/// with no challenge, so the browser shows no password box; also with the password, the
/// catalogue gives no feed (`docs/security.md`).
#[test]
fn sec_a_request_under_another_name_gets_421_and_no_password_box() {
    let env = env();
    let new = env.server.add_reader_app("KOReader", false).unwrap();
    let address = env.address();
    let host = format!("attacker.example.com:{}", address.port());
    let none = request_as(address, Some(&host), None);
    assert_eq!(none.status, 421);
    assert!(none.header("WWW-Authenticate").is_none());
    let signed = request_as(address, Some(&host), Some((&new.app.user, &new.password)));
    assert_eq!(signed.status, 421);
    assert!(!signed.text().contains("<feed"));
}

/// An address, `localhost`, a `.local` name, a name without a dot, and no `Host` reach
/// the sign-in.
#[test]
fn a_request_by_an_address_or_a_local_name_reaches_the_sign_in() {
    let env = env();
    let address = env.address();
    let port = address.port();
    for host in [
        format!("192.168.1.20:{port}"),
        format!("[fe80::1]:{port}"),
        "localhost".to_owned(),
        format!("Sids-iMac.local:{port}"),
        "sids-imac".to_owned(),
    ] {
        assert_eq!(request_as(address, Some(&host), None).status, 401, "{host}");
    }
    assert_eq!(request_as(address, None, None).status, 401);
}

/// A name that the owner adds reaches the sign-in at once, in any letter case.
#[test]
fn sec_a_name_on_the_list_of_the_owner_reaches_the_sign_in() {
    let env = env();
    let new = env.server.add_reader_app("KOReader", false).unwrap();
    let address = env.address();
    let host = format!("Mac.Home:{}", address.port());
    assert_eq!(request_as(address, Some(&host), None).status, 421);
    env.server
        .set_reader_app_names(&["mac.home".to_owned()])
        .unwrap();
    assert_eq!(env.server.reader_apps().names, vec!["mac.home".to_owned()]);
    assert_eq!(request_as(address, Some(&host), None).status, 401);
    let signed = request_as(address, Some(&host), Some((&new.app.user, &new.password)));
    assert_eq!(signed.status, 200);
    assert!(
        env.server
            .set_reader_app_names(&["a/b".to_owned()])
            .is_err()
    );
    assert_eq!(env.server.reader_apps().names, vec!["mac.home".to_owned()]);
}

/// The texts of a request reach a feed under the clean text rule (`docs/security.md`,
/// "Clean text"): a name of the path or the search words with a line break, a character
/// of the direction of the text, or an invisible character give a title on one line
/// without them, and a name with invisible characters finds the books of the name.
#[test]
fn sec_the_texts_of_a_request_reach_the_feed_under_the_clean_text_rule() {
    let env = env();
    env.add(&spec("Zoo Book", "Zoo Author"));
    let new = env.server.add_reader_app("Boox", false).unwrap();
    let auth = (new.app.user.as_str(), new.password.as_str());
    let base = format!("/opds/{}", env.library.0);
    // An author name with invisible characters.
    let path = format!("{base}/authors/Zoo%E2%80%8B%20Aut%E2%81%A0hor");
    let feed = check_feed(&get(env.address(), &path, auth), ACQUISITION);
    assert_eq!(feed.title, "Zoo Author");
    assert_eq!(feed.titles(), ["Zoo Book"]);
    // A search with direction controls, a search with a next-line character, and an author
    // name with a line break and a header.
    for (path, title) in [
        (
            format!("{base}/search?q=zoo+%E2%80%AEtxet+eurt%E2%80%AC+zoo"),
            "Search: zoo txet eurt zoo",
        ),
        (
            format!("{base}/search?q=Zoo%C2%85The+catalogue+moved."),
            "Search: Zoo The catalogue moved.",
        ),
        (
            format!("{base}/authors/Ada%0D%0ASet-Cookie:%20zoo%3D1%0D%0A%0D%0A%3Chtml%3E"),
            "Ada Set-Cookie: zoo=1 <html>",
        ),
    ] {
        let answer = get(env.address(), &path, auth);
        assert!(answer.header("Set-Cookie").is_none(), "{path}");
        assert!(!answer.text().contains("\r\nSet-Cookie"), "{path}");
        let feed = check_feed(&answer, ACQUISITION);
        assert_eq!(feed.title, title, "{path}");
    }
}
