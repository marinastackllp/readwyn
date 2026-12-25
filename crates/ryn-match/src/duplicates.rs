use ryn_text::text;
use std::collections::HashMap;

use ryn_api::health::MatchStrength;
use ryn_api::{BookId, BookKind, Format};
use ryn_store::{HealthRow, NotDuplicateMarks};

use super::names::{authors_key, fold, isbn13, title_key};

/// A larger bucket is too generic ("Untitled" of 300 books) and forms no group.
const MAX_BUCKET: usize = 64;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Keys {
    pub edition: Vec<String>,
    pub print: Vec<String>,
    pub work: Option<String>,
    pub open_library_work: Option<String>,
    pub comic: bool,
}

pub struct Facts<'a> {
    pub title: &'a str,
    pub authors: &'a [String],
    pub language: Option<&'a str>,
    pub isbn: Option<&'a str>,
    pub edition: Option<&'a str>,
    pub work_id: Option<&'a str>,
    pub print: Option<&'a str>,
    pub series: Option<(&'a str, f64)>,
    pub volume: Option<&'a str>,
    pub comic: bool,
}

pub fn keys(facts: &Facts<'_>) -> Keys {
    keys_with(facts, &mut HashMap::new())
}

fn keys_with(facts: &Facts<'_>, authors_memo: &mut HashMap<String, String>) -> Keys {
    if facts.comic {
        return Keys {
            work: facts.series.map(|(name, index)| {
                format!(
                    "{}\u{1}{index}\u{1}{}",
                    fold(name),
                    facts.volume.unwrap_or_default()
                )
            }),
            comic: true,
            ..Keys::default()
        };
    }
    let mut edition = Vec::new();
    if let Some(isbn) = facts.isbn.and_then(isbn13) {
        // Not UI text: a key of a duplicate.
        edition.push(format!("isbn:{isbn}"));
    }
    if let Some(id) = facts.edition.map(str::trim).filter(|v| !v.is_empty()) {
        // Not UI text: a key of a duplicate.
        edition.push(format!("ol:{}", id.to_ascii_uppercase()));
    }
    let title = title_key(facts.title, facts.language);
    let mut authors: Vec<String> = facts
        .authors
        .iter()
        .map(|a| {
            authors_memo
                .entry(a.clone())
                .or_insert_with(|| {
                    authors_key(std::slice::from_ref(a))
                        .pop()
                        .unwrap_or_default()
                })
                .clone()
        })
        .filter(|k| !k.is_empty())
        .collect();
    authors.sort();
    authors.dedup();
    let work = (!title.is_empty() && !authors.is_empty() && title != "untitled")
        .then(|| format!("{title}\u{1}{}", authors.join("\u{2}")));
    Keys {
        edition,
        print: facts.print.map(super::print::keys).unwrap_or_default(),
        work,
        open_library_work: facts
            .work_id
            .map(str::trim)
            .filter(|v| !v.is_empty())
            // Not UI text: a key of a duplicate.
            .map(|id| format!("olw:{}", id.to_ascii_uppercase())),
        comic: false,
    }
}

fn row_keys_with(row: &HealthRow, memo: &mut HashMap<String, String>) -> Keys {
    keys_with(
        &Facts {
            title: &row.title,
            authors: &row.authors,
            language: row.languages.first().map(String::as_str),
            isbn: row.identifiers.get("isbn").map(String::as_str),
            edition: row.identifiers.get("openlibrary").map(String::as_str),
            work_id: row.identifiers.get("openlibrary_work").map(String::as_str),
            print: row.print.as_deref(),
            series: row.series.as_ref().map(|s| (s.name.as_str(), s.index)),
            volume: row.volume.as_deref(),
            comic: is_comic(&row.formats),
        },
        memo,
    )
}

pub(crate) fn is_comic(formats: &[Format]) -> bool {
    !formats.is_empty() && formats.iter().all(|f| f.is_comic())
}

fn reason(strength: MatchStrength, key: &str, comic: bool) -> String {
    match strength {
        MatchStrength::SameEdition => match key.split_once(':') {
            Some(("isbn", isbn)) => text!("core-health-same-isbn", isbn = isbn),
            Some((_, id)) => text!("core-health-same-edition", id = id),
            None => key.to_owned(),
        },
        MatchStrength::SameText => text!("core-health-same-text").to_owned(),
        MatchStrength::OtherEdition if comic => text!("core-health-same-volume").to_owned(),
        MatchStrength::OtherEdition => match key.strip_prefix("olw:") {
            Some(id) => text!("core-health-same-work", id = id),
            None => text!("core-health-same-title").to_owned(),
        },
        MatchStrength::SameFile => text!("core-health-same-file").to_owned(),
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    pub strength: MatchStrength,
    pub reason: String,
    pub books: Vec<BookId>,
}

struct Sets(Vec<usize>);

impl Sets {
    fn find(&mut self, mut i: usize) -> usize {
        while self.0[i] != i {
            self.0[i] = self.0[self.0[i]];
            i = self.0[i];
        }
        i
    }

    fn join(&mut self, a: usize, b: usize) {
        let (a, b) = (self.find(a), self.find(b));
        if a != b {
            self.0[a.max(b)] = a.min(b);
        }
    }
}

pub fn groups(rows: &[HealthRow], not_duplicates: &NotDuplicateMarks) -> Vec<Group> {
    let mut memo = HashMap::new();
    let keys: Vec<Keys> = rows.iter().map(|r| row_keys_with(r, &mut memo)).collect();
    let index: HashMap<u64, usize> = rows.iter().enumerate().map(|(i, r)| (r.id.0, i)).collect();
    let title = |book: BookId| {
        index
            .get(&book.0)
            .map(|&i| fold(&rows[i].title))
            .unwrap_or_default()
    };
    let mut out: Vec<Group> = Vec::new();
    let mut groups_of: HashMap<u64, Vec<usize>> = HashMap::new();
    for strength in [
        MatchStrength::SameEdition,
        MatchStrength::SameText,
        MatchStrength::OtherEdition,
    ] {
        let mut buckets: HashMap<&str, Vec<usize>> = HashMap::new();
        for (i, k) in keys.iter().enumerate() {
            match strength {
                MatchStrength::SameEdition => {
                    for key in &k.edition {
                        buckets.entry(key).or_default().push(i);
                    }
                }
                MatchStrength::SameText => {
                    for key in &k.print {
                        buckets.entry(key).or_default().push(i);
                    }
                }
                MatchStrength::OtherEdition => {
                    for work in k.open_library_work.iter().chain(&k.work) {
                        buckets.entry(work).or_default().push(i);
                    }
                }
                MatchStrength::SameFile => {}
            }
        }
        let mut sets = Sets((0..rows.len()).collect());
        let mut reasons: HashMap<usize, String> = HashMap::new();
        let mut names: Vec<(&str, &Vec<usize>)> = buckets
            .iter()
            .filter(|(_, books)| books.len() > 1 && books.len() <= MAX_BUCKET)
            .map(|(k, v)| (*k, v))
            .collect();
        names.sort();
        for (key, books) in names {
            for (n, &a) in books.iter().enumerate() {
                for &b in &books[n + 1..] {
                    let (x, y) = (
                        rows[a].id.0.min(rows[b].id.0),
                        rows[a].id.0.max(rows[b].id.0),
                    );
                    if x == y
                        || not_duplicates.contains(x, y)
                        || BookKind::mix(&rows[a].formats, &rows[b].formats)
                    {
                        continue;
                    }
                    sets.join(a, b);
                    reasons
                        .entry(a.min(b))
                        .or_insert_with(|| reason(strength, key, keys[a].comic));
                }
            }
        }
        let mut components: HashMap<usize, Vec<usize>> = HashMap::new();
        for i in 0..rows.len() {
            let root = sets.find(i);
            components.entry(root).or_default().push(i);
        }
        let mut level: Vec<Group> = Vec::new();
        for (root, mut members) in components {
            if members.len() < 2 {
                continue;
            }
            members.sort_by_key(|&i| rows[i].id.0);
            let books: Vec<BookId> = members.iter().map(|&i| rows[i].id).collect();
            let has_every_book = |group: &usize| {
                books
                    .iter()
                    .all(|b| groups_of.get(&b.0).is_some_and(|of| of.contains(group)))
            };
            if groups_of
                .get(&books[0].0)
                .is_some_and(|of| of.iter().any(has_every_book))
            {
                continue;
            }
            let reason = members
                .iter()
                .find_map(|i| reasons.get(i).cloned())
                .or_else(|| reasons.get(&root).cloned())
                .unwrap_or_else(|| reason(strength, "", false));
            level.push(Group {
                strength,
                reason,
                books,
            });
        }
        level.sort_by_cached_key(|g| (title(g.books[0]), g.books.clone()));
        for group in level {
            let index = out.len();
            for book in &group.books {
                groups_of.entry(book.0).or_default().push(index);
            }
            out.push(group);
        }
    }
    out
}

#[derive(Default)]
pub struct MatchIndex {
    edition: HashMap<String, Vec<BookId>>,
    print: HashMap<String, Vec<BookId>>,
    work: HashMap<String, Vec<BookId>>,
}

impl MatchIndex {
    pub fn new(rows: &[HealthRow]) -> MatchIndex {
        let mut index = MatchIndex::default();
        let mut memo = HashMap::new();
        for row in rows {
            index.insert(row.id, &row_keys_with(row, &mut memo));
        }
        index
    }

    pub fn insert(&mut self, book: BookId, keys: &Keys) {
        let add = |map: &mut HashMap<String, Vec<BookId>>, key: String| {
            let books = map.entry(key).or_default();
            if !books.contains(&book) {
                books.push(book);
            }
        };
        for key in &keys.edition {
            add(&mut self.edition, key.clone());
        }
        for key in &keys.print {
            add(&mut self.print, key.clone());
        }
        if let Some(work) = &keys.open_library_work {
            add(&mut self.work, work.clone());
        }
        if let Some(work) = work_key(keys) {
            add(&mut self.work, work);
        }
    }

    /// Gives no match by the work: a match by the text is stronger.
    pub fn find_by_details(&self, keys: &Keys) -> Option<(BookId, MatchStrength)> {
        if let Some(books) = keys.edition.iter().find_map(|k| self.edition.get(k)) {
            return Some((books[0], MatchStrength::SameEdition));
        }
        None
    }

    pub fn find(&self, keys: &Keys) -> Option<(BookId, MatchStrength)> {
        self.find_every(keys)
            .map(|(books, strength)| (books[0], strength))
    }

    pub fn find_every(&self, keys: &Keys) -> Option<(Vec<BookId>, MatchStrength)> {
        let every = |map: &HashMap<String, Vec<BookId>>,
                     keys: &mut dyn Iterator<Item = &String>| {
            let mut books: Vec<BookId> = Vec::new();
            for key in keys {
                for book in map.get(key).into_iter().flatten() {
                    if !books.contains(book) {
                        books.push(*book);
                    }
                }
            }
            (!books.is_empty()).then_some(books)
        };
        if let Some(books) = every(&self.edition, &mut keys.edition.iter()) {
            return Some((books, MatchStrength::SameEdition));
        }
        if let Some(books) = every(&self.print, &mut keys.print.iter()) {
            return Some((books, MatchStrength::SameText));
        }
        let work = work_key(keys);
        every(
            &self.work,
            &mut keys.open_library_work.iter().chain(work.as_ref()),
        )
        .map(|books| (books, MatchStrength::OtherEdition))
    }
}

fn work_key(keys: &Keys) -> Option<String> {
    keys.work.as_ref().map(|w| {
        if keys.comic {
            format!("comic\u{1}{w}")
        } else {
            w.clone()
        }
    })
}

#[cfg(test)]
#[path = "duplicates_tests.rs"]
mod tests;
