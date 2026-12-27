//! The server of a source of books, with sample books that `ryn-publish-books` publishes on it.
//! The server is a part of the guest: no process stays after a run.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use ryn_fixtures::book_server::BookServer;
use ryn_fixtures::books::{BookSpec, cover_jpeg_sized, epub, prose};
use serde::Deserialize;

use crate::files::{added_files, library_folders};
use crate::journey::Result;

pub const PUBLISH: &str = "ryn-publish-books";

const PUBLISH_LIMIT: Duration = Duration::from_secs(120);

const LIST: &str = "book-lists/readwyn-classics.json";

/// The rate limiting rule of `infrastructure/landing-page/index.ts`.
const REQUESTS: usize = 100;
const PERIOD: Duration = Duration::from_secs(10);

const CHAPTERS: usize = 10;
const PARAGRAPHS: usize = 40;

/// In the order of the alphabet, so that the page has the books in the order of their numbers.
const FIRST_WORDS: [&str; 10] = [
    "Amber", "Copper", "Harbour", "Lantern", "Marble", "Paper", "Salt", "Silver", "Willow",
    "Winter",
];
const SECOND_WORDS: [&str; 11] = [
    "Almanac",
    "Clockmaker",
    "Compass",
    "Ferry",
    "Gardener",
    "Kettle",
    "Lighthouse",
    "Observatory",
    "Orchard",
    "Staircase",
    "Umbrella",
];

pub const MOST_BOOKS: usize = FIRST_WORDS.len() * SECOND_WORDS.len();

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Section {
    /// The sample books that exist. An order publishes the first of them.
    pub books: usize,
}

/// The number of a book counts from 1.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Order {
    /// The book list has the first so many sample books.
    Publish(usize),
    /// Each file comes with so many bytes in a second.
    Pace(usize),
    FullSpeed {},
    /// The file of this book is another one, with the right size.
    Damage(usize),
    /// Each file is right again.
    Mend {},
    GoAway {},
    ComeBack {},
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Holds {
    /// The library has the first so many sample books, each one once, and no other book.
    pub books: usize,
}

pub fn validate(section: &Section) -> Result<()> {
    if (1..=MOST_BOOKS).contains(&section.books) {
        Ok(())
    } else {
        Err(format!(
            "a book source has 1 to {MOST_BOOKS} sample books, not {}",
            section.books
        ))
    }
}

pub fn validate_order(section: &Section, order: &Order) -> Result<()> {
    let books = section.books;
    match order {
        Order::Publish(count) if *count > books => {
            Err(format!("the book source has {books} books, not {count}"))
        }
        Order::Damage(number) if !(1..=books).contains(number) => {
            Err(format!("the book source has no book {number}"))
        }
        Order::Pace(0) => Err("a pace is above 0".to_owned()),
        _ => Ok(()),
    }
}

pub fn title(number: usize) -> String {
    let at = number.saturating_sub(1);
    let first = FIRST_WORDS[at / SECOND_WORDS.len() % FIRST_WORDS.len()];
    format!("The {first} {}", SECOND_WORDS[at % SECOND_WORDS.len()])
}

/// The first words of the text of a book. No other book has them.
pub fn first_words(number: usize) -> String {
    format!("Here begins {}.", title(number))
}

fn spec_of(number: usize) -> BookSpec {
    let title = title(number);
    let shade = |by: usize| (number * by % 200) as u8 + 30;
    let mut spec = BookSpec::new(&title, "Ada Sample");
    spec.identifier = Some(format!("urn:uuid:{number:08}-0000-4000-8000-000000000000"));
    spec.description = Some(format!("A sample book with the name {title}."));
    spec.date = Some("1880-01-01".to_owned());
    spec.subjects = vec![["Adventure", "Humour", "Travel"][number % 3].to_owned()];
    spec.cover = Some(cover_jpeg_sized(
        [shade(37), shade(71), shade(113)],
        [shade(59), shade(17), shade(91)],
        600,
        900,
    ));
    spec.chapters = (0..CHAPTERS)
        .map(|chapter| {
            let seed = number * CHAPTERS + chapter;
            let texts = prose(seed * PARAGRAPHS, PARAGRAPHS, 5).into_iter();
            // The prose has few sentences: without the title, two books would be the same text.
            texts
                .enumerate()
                .map(|(n, text)| format!("{title}, {}. {text}", chapter * PARAGRAPHS + n + 1))
                .collect()
        })
        .collect();
    spec.chapters[0].insert(0, first_words(number));
    spec.toc = (0..CHAPTERS)
        .map(|chapter| (chapter, format!("Chapter {}", chapter + 1)))
        .collect();
    spec
}

/// Changes the time in the first header of the ZIP, which no reader uses. A library refuses a file
/// that is no whole book, so another change would not show that the app compares the SHA-256.
fn wrong_file(mut epub: Vec<u8>) -> Vec<u8> {
    const TIME: usize = 10;
    if let Some(byte) = epub.get_mut(TIME) {
        *byte ^= 1;
    }
    epub
}

#[derive(Debug, Clone, Deserialize)]
struct BookList {
    entries: Vec<Entry>,
}

#[derive(Debug, Clone, Deserialize)]
struct Entry {
    title: String,
    epub: File,
}

#[derive(Debug, Clone, Deserialize)]
struct File {
    sha256: String,
}

pub struct Source {
    server: BookServer,
    folder: tempfile::TempDir,
    samples: Vec<PathBuf>,
    published: Vec<Entry>,
}

impl Source {
    pub fn start(section: &Section) -> Result<Source> {
        let folder = tempfile::tempdir().map_err(|e| format!("the sample books: {e}"))?;
        let mut samples = Vec::new();
        for number in 1..=section.books {
            let path = folder.path().join(format!("{number}.epub"));
            std::fs::write(&path, epub(&spec_of(number)))
                .map_err(|e| format!("{}: {e}", path.display()))?;
            samples.push(path);
        }
        let server = BookServer::new();
        server.limit_requests(REQUESTS, PERIOD);
        Ok(Source {
            server,
            folder,
            samples,
            published: Vec::new(),
        })
    }

    pub fn list_address(&self) -> String {
        format!("{}/{LIST}", self.server.address())
    }

    pub fn order(&mut self, order: &Order) -> Result<String> {
        match order {
            Order::Publish(count) => return self.publish(*count),
            Order::Pace(bytes) => self.server.pace(Some(*bytes)),
            Order::FullSpeed {} => self.server.pace(None),
            Order::Damage(number) => {
                let title = title(*number);
                let entry = self.published.iter().find(|entry| entry.title == title);
                let entry = entry.ok_or_else(|| format!("{title:?} is not published"))?;
                let path = format!("books/{}", entry.epub.sha256);
                let bytes = wrong_file(self.built(&path)?);
                self.server.put(&format!("/{path}"), bytes);
                return Ok(format!("the file of {title:?} is wrong"));
            }
            Order::Mend {} => {
                for entry in &self.published {
                    let path = format!("books/{}", entry.epub.sha256);
                    self.server.put(&format!("/{path}"), self.built(&path)?);
                }
            }
            Order::GoAway {} => self.server.go_away(),
            Order::ComeBack {} => self.server.come_back(),
        }
        Ok(String::new())
    }

    fn out(&self) -> PathBuf {
        self.folder.path().join("out")
    }

    fn built(&self, path: &str) -> Result<Vec<u8>> {
        let path = self.out().join(path);
        std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))
    }

    fn publish(&mut self, count: usize) -> Result<String> {
        let list = self.folder.path().join("list.txt");
        let lines: String = self.samples[..count]
            .iter()
            .map(|path| format!("{}\n", path.display()))
            .collect();
        std::fs::write(&list, lines).map_err(|e| format!("{}: {e}", list.display()))?;
        let guest = std::env::current_exe().map_err(|e| format!("the guest program: {e}"))?;
        let mut build = Command::new(guest.with_file_name(PUBLISH));
        build.arg("build").arg(&list).arg(self.out());
        let done = ryn_api::child::run(&mut build, None, PUBLISH_LIMIT)
            .map_err(|e| format!("{PUBLISH}: {e}"))?;
        if !done.status.success() {
            return Err(format!(
                "{PUBLISH} build: {}: {}",
                done.status,
                String::from_utf8_lossy(&done.stderr).trim()
            ));
        }
        let bytes = self.built(LIST)?;
        let built: BookList =
            serde_json::from_slice(&bytes).map_err(|e| format!("the book list: {e}"))?;
        if built.entries.len() != count {
            return Err(format!("the list has {} books", built.entries.len()));
        }
        // An empty list has no folder of files.
        if let Ok(files) = std::fs::read_dir(self.out().join("books")) {
            for file in files.flatten() {
                let path = format!("books/{}", file.file_name().to_string_lossy());
                self.server.put(&format!("/{path}"), self.built(&path)?);
            }
        }
        // The list comes last, as `ryn-publish-books upload` does it.
        self.server.put(&format!("/{LIST}"), bytes);
        self.published = built.entries;
        Ok(format!("{count} books"))
    }

    /// `titles`: of each book that `readwyn-cli books` lists.
    pub fn check(&self, holds: &Holds, titles: &[String], app: &Path) -> Result<String> {
        let entries = self
            .published
            .get(..holds.books)
            .ok_or("the list has fewer books")?;
        let mut wanted: Vec<&str> = entries.iter().map(|e| e.title.as_str()).collect();
        let mut found: Vec<&str> = titles.iter().map(String::as_str).collect();
        same("the books", &mut wanted, &mut found)?;
        let files = library_files(app)?;
        let mut wanted: Vec<&str> = entries.iter().map(|e| e.epub.sha256.as_str()).collect();
        let mut found: Vec<&str> = files.iter().map(String::as_str).collect();
        same("the files by SHA-256", &mut wanted, &mut found)?;
        Ok(format!(
            "{} books of the list, each once, with its file",
            entries.len()
        ))
    }
}

fn same(what: &str, wanted: &mut [&str], found: &mut [&str]) -> Result<()> {
    wanted.sort_unstable();
    found.sort_unstable();
    if wanted == found {
        return Ok(());
    }
    let mut counts: BTreeMap<&str, i32> = BTreeMap::new();
    for one in &*wanted {
        *counts.entry(one).or_default() -= 1;
    }
    for one in &*found {
        *counts.entry(one).or_default() += 1;
    }
    let list = |more: bool| {
        let of = counts.iter().filter(|(_, n)| (**n > 0) == more && **n != 0);
        let names: Vec<&str> = of.map(|(name, _)| *name).take(5).collect();
        names.join(", ")
    };
    Err(format!(
        "{what}: {} of the list and {} in the library; missing: [{}]; too many: [{}]",
        wanted.len(),
        found.len(),
        list(false),
        list(true)
    ))
}

/// The SHA-256 of the content of each file that a book of the libraries got.
fn library_files(app: &Path) -> Result<Vec<String>> {
    let mut hashes = Vec::new();
    for library in library_folders(app)? {
        for path in added_files(&library)? {
            let hash = std::fs::File::open(&path)
                .and_then(ryn_hash::sha256_hex_of)
                .map_err(|e| format!("{}: {e}", path.display()))?;
            hashes.push(hash);
        }
    }
    Ok(hashes)
}

/// Writes each `for_each_book` of a list of steps out: `{title}` and `{first-words}` stand for the
/// title of the book and the first words of its text. The name of a step gets the title.
pub fn expand(journey: &mut serde_json::Value) -> Result<()> {
    let Some(steps) = journey.get_mut("steps").and_then(|s| s.as_array_mut()) else {
        return Ok(());
    };
    let mut written = Vec::new();
    for step in std::mem::take(steps) {
        let Some(each) = step.get("for_each_book") else {
            written.push(step);
            continue;
        };
        let each: EachBook =
            serde_json::from_value(each.clone()).map_err(|e| format!("for_each_book: {e}"))?;
        for number in each.from..=each.to {
            for step in &each.steps {
                let mut step = step.clone();
                fill(&mut step, number);
                if let Some(serde_json::Value::String(name)) = step.get_mut("name") {
                    name.push_str(&format!(" ({})", title(number)));
                }
                written.push(step);
            }
        }
    }
    *steps = written;
    Ok(())
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EachBook {
    from: usize,
    to: usize,
    steps: Vec<serde_json::Value>,
}

fn fill(value: &mut serde_json::Value, number: usize) {
    match value {
        serde_json::Value::String(text) => {
            *text = text
                .replace("{title}", &title(number))
                .replace("{first-words}", &first_words(number));
        }
        serde_json::Value::Array(list) => list.iter_mut().for_each(|v| fill(v, number)),
        serde_json::Value::Object(map) => map.values_mut().for_each(|v| fill(v, number)),
        _ => {}
    }
}

#[cfg(test)]
#[path = "book_source_tests.rs"]
mod tests;
