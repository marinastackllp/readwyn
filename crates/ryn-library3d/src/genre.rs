use std::collections::HashMap;
use std::ops::Range;
use std::sync::OnceLock;

use ryn_api::{Family, Genre};
use unicode_normalization::UnicodeNormalization;

const TERMS: &str = include_str!("genre-terms.txt");

/// Goodreads gives its genres in the order of reader votes: a genre further down has few votes.
pub const TOP_GENRES: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    Genre(Genre),
    Fiction,
    Nonfiction,
}

#[derive(Debug, Clone, Copy)]
struct Entry {
    class: Class,
    exact: bool,
}

pub struct Table {
    terms: HashMap<String, Entry>,
    cjk: Vec<(String, Class)>,
    max_words: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableProblem(pub String);

impl Table {
    pub fn standard() -> &'static Table {
        static TABLE: OnceLock<Table> = OnceLock::new();
        TABLE.get_or_init(|| Table::parse(TERMS).0)
    }

    pub fn parse(text: &str) -> (Table, Vec<TableProblem>) {
        let mut terms: HashMap<String, Entry> = HashMap::new();
        let mut problems = Vec::new();
        let mut class: Option<Class> = None;
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(id) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                class = match id {
                    "fiction" => Some(Class::Fiction),
                    "nonfiction" => Some(Class::Nonfiction),
                    id => Genre::from_id(id).map(Class::Genre),
                };
                if class.is_none() || class == Some(Class::Genre(Genre::Other)) {
                    // Not UI text: a problem of the genre table for developers.
                    problems.push(TableProblem(format!("unknown section [{id}]")));
                    class = None;
                }
                continue;
            }
            let Some(class) = class else {
                // Not UI text: a problem of the genre table for developers.
                problems.push(TableProblem(format!("a term outside a section: {line}")));
                continue;
            };
            for term in line.split(" | ") {
                let term = term.trim();
                let (exact, term) = match term.strip_prefix('=') {
                    Some(rest) => (true, rest),
                    None => (false, term),
                };
                let key = normalize(term);
                if key.is_empty() {
                    // Not UI text: a problem of the genre table for developers.
                    problems.push(TableProblem(format!("an empty term: `{term}`")));
                    continue;
                }
                match terms.get_mut(&key) {
                    Some(entry) if entry.class != class => problems.push(TableProblem(format!(
                        // Not UI text: a problem of the genre table for developers.
                        "`{term}` ({key}) is in two sections: {:?} and {class:?}",
                        entry.class
                    ))),
                    Some(entry) if entry.exact != exact => problems.push(TableProblem(format!(
                        // Not UI text: a problem of the genre table for developers.
                        "`{term}` ({key}) is exact once and not exact once"
                    ))),
                    Some(_) => {}
                    None => {
                        terms.insert(key, Entry { class, exact });
                    }
                }
            }
        }
        let cjk = terms
            .iter()
            .filter(|(key, entry)| !entry.exact && key.chars().any(is_cjk))
            .map(|(key, entry)| (key.clone(), entry.class))
            .collect();
        let max_words = terms
            .keys()
            .map(|k| k.split(' ').count())
            .max()
            .unwrap_or(1);
        (
            Table {
                terms,
                cjk,
                max_words,
            },
            problems,
        )
    }

    pub fn len(&self) -> usize {
        self.terms.len()
    }

    pub fn is_empty(&self) -> bool {
        self.terms.is_empty()
    }

    fn whole(&self, key: &str) -> Option<Class> {
        self.terms.get(key).map(|e| e.class)
    }

    fn inside(&self, key: &str) -> Vec<(Class, Range<usize>)> {
        let mut found = Vec::new();
        let mut words: Vec<Range<usize>> = Vec::new();
        for word in key.split(' ') {
            let start = words.last().map_or(0, |w| w.end + 1);
            words.push(start..start + word.len());
        }
        for (i, first) in words.iter().enumerate() {
            for last in words[i..].iter().take(self.max_words) {
                let span = first.start..last.end;
                if let Some(entry) = self.terms.get(&key[span.clone()])
                    && !entry.exact
                {
                    found.push((entry.class, span));
                }
            }
        }
        if key.chars().any(is_cjk) {
            for (term, class) in &self.cjk {
                for (at, _) in key.match_indices(term.as_str()) {
                    found.push((*class, at..at + term.len()));
                }
            }
        }
        found
    }

    pub fn classify(&self, tag: &str) -> TagClass {
        let mut out = TagClass::default();
        let whole = normalize(tag);
        if let Some(class) = self.whole(&whole) {
            out.add_whole(class);
            return out;
        }
        for segment in split_path(tag) {
            let key = normalize(&segment);
            if key.is_empty() {
                continue;
            }
            if let Some(class) = self.whole(&key) {
                out.add_whole(class);
                continue;
            }
            for part in split_and(&segment) {
                let key = normalize(&part);
                if key.is_empty() {
                    continue;
                }
                match self.whole(&key) {
                    Some(class) => out.add_whole(class),
                    None => out.add_inside(&self.inside(&key)),
                }
            }
        }
        // A subject heading of a library for a novel: "Clergy in fiction".
        // Not UI text: a phrase of the subject headings that the match reads, never shown.
        if whole.ends_with(" in fiction") {
            out.add_whole(Class::Fiction);
            out.subject = Kind::Fiction.subject(out.subject);
        }
        out
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TagClass {
    pub audience: Option<Genre>,
    pub subject: Option<Genre>,
    pub fiction: bool,
    /// The tag, or a whole part of it, says only "fiction" (true) or only "nonfiction" (false).
    pub marker: Option<bool>,
}

impl TagClass {
    fn add_genre(&mut self, genre: Genre) {
        if genre.family() == Family::YoungReaders {
            self.audience.get_or_insert(genre);
        } else if self.subject == Some(Genre::Comics) && genre == Genre::Manga {
            self.subject = Some(Genre::Manga);
        } else {
            self.subject.get_or_insert(genre);
        }
    }

    fn add_whole(&mut self, class: Class) {
        match class {
            Class::Genre(genre) => self.add_genre(genre),
            Class::Fiction => {
                self.fiction = true;
                self.marker.get_or_insert(true);
            }
            Class::Nonfiction => {
                self.marker.get_or_insert(false);
            }
        }
    }

    fn add_inside(&mut self, found: &[(Class, Range<usize>)]) {
        if let Some(Class::Genre(genre)) = found
            .iter()
            .filter(|(c, ..)| matches!(c, Class::Genre(g) if g.family() == Family::YoungReaders))
            .min_by_key(|(_, span)| span.start)
            .map(|(c, ..)| *c)
        {
            self.add_genre(genre);
        }
        if let Some(Class::Genre(genre)) = found
            .iter()
            .filter(|(c, ..)| matches!(c, Class::Genre(g) if g.family() != Family::YoungReaders))
            .max_by_key(|(_, span)| (span.end, span.len()))
            .map(|(c, ..)| *c)
        {
            self.add_genre(genre);
        }
        let in_nonfiction = |span: &Range<usize>| {
            found.iter().any(|(c, outer)| {
                *c == Class::Nonfiction && outer.start <= span.start && span.end <= outer.end
            })
        };
        if found
            .iter()
            .any(|(c, span)| *c == Class::Fiction && !in_nonfiction(span))
        {
            self.fiction = true;
        }
    }
}

pub fn normalize(text: &str) -> String {
    let mut flat = String::with_capacity(text.len());
    for c in text.nfkd() {
        match c {
            '\u{0300}'..='\u{036f}' => {}
            '\'' | '’' | '‘' | 'ʼ' | '`' => {}
            'ß' => flat.push_str("ss"),
            'æ' | 'Æ' => flat.push_str("ae"),
            'ø' | 'Ø' => flat.push('o'),
            'œ' | 'Œ' => flat.push_str("oe"),
            'ł' | 'Ł' => flat.push('l'),
            'đ' | 'Đ' => flat.push('d'),
            'þ' | 'Þ' => flat.push_str("th"),
            c if c.is_alphanumeric() || is_cjk(c) || is_kana_mark(c) => {
                flat.extend(c.to_lowercase())
            }
            _ => flat.push(' '),
        }
    }
    let words: Vec<String> = flat.split_whitespace().map(singular).collect();
    words.join(" ")
}

fn singular(word: &str) -> String {
    if word.chars().count() < 4 {
        return word.to_owned();
    }
    if let Some(stem) = word.strip_suffix("ies") {
        return format!("{stem}y");
    }
    if word.ends_with('s') && !word.ends_with("ss") {
        return word[..word.len() - 1].to_owned();
    }
    word.to_owned()
}

fn is_cjk(c: char) -> bool {
    matches!(c,
        '\u{3040}'..='\u{30ff}' | '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}'
        | '\u{f900}'..='\u{faff}' | '\u{ff66}'..='\u{ff9f}')
}

fn is_kana_mark(c: char) -> bool {
    matches!(c, '\u{3099}' | '\u{309a}')
}

fn split_path(tag: &str) -> Vec<String> {
    let mut text = tag.replace("--", "/");
    for dash in [" - ", " – ", " — "] {
        text = text.replace(dash, "/");
    }
    text.split(['/', '>', '›', '»', '|', ';', ':', ','])
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .collect()
}

fn split_and(segment: &str) -> Vec<String> {
    let mut text = format!(" {} ", segment.to_lowercase());
    for word in [
        " and ", " y ", " e ", " et ", " und ", " en ", " och ", " og ",
    ] {
        text = text.replace(word, "&");
    }
    text.split(['&', '+'])
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .collect()
}

pub fn primary_genre(chosen: Option<Genre>, genres: &[String], tags: &[String]) -> Genre {
    chosen.unwrap_or_else(|| automatic_genre(genres, tags))
}

pub fn automatic_genre(genres: &[String], tags: &[String]) -> Genre {
    Classifier::new().automatic(genres, tags)
}

pub struct Classifier {
    table: &'static Table,
    known: HashMap<String, TagClass>,
}

impl Default for Classifier {
    fn default() -> Self {
        Classifier::new()
    }
}

impl Classifier {
    pub fn new() -> Classifier {
        Classifier {
            table: Table::standard(),
            known: HashMap::new(),
        }
    }

    fn classify(&mut self, tag: &str) -> TagClass {
        if let Some(class) = self.known.get(tag) {
            return *class;
        }
        let class = self.table.classify(tag);
        self.known.insert(tag.to_owned(), class);
        class
    }

    pub fn primary(&mut self, chosen: Option<Genre>, genres: &[String], tags: &[String]) -> Genre {
        match chosen {
            Some(genre) => genre,
            None => self.automatic(genres, tags),
        }
    }

    /// The genres of the metadata source are in the order of reader votes, so the first one that
    /// maps wins. calibre tags have no order of importance, so the genre with the most tags wins.
    pub fn automatic(&mut self, genres: &[String], tags: &[String]) -> Genre {
        let genres: Vec<TagClass> = genres.iter().map(|g| self.classify(g)).collect();
        let tags: Vec<TagClass> = tags.iter().map(|t| self.classify(t)).collect();
        let top = &genres[..genres.len().min(TOP_GENRES)];
        if let Some(audience) = top.iter().chain(&tags).find_map(|c| c.audience) {
            return audience;
        }
        // Readers of a retelling often vote "Fantasy" or "Historical fiction" first.
        if top.iter().any(|c| c.subject == Some(Genre::MythLegend)) {
            return Genre::MythLegend;
        }
        // In a novel, a nonfiction subject is the topic of the story: Goodreads gives "Resistance
        // to Government" first for a dystopia.
        let kind = Kind::of(genres.iter().chain(&tags));
        let subject = genres
            .iter()
            .find_map(|c| kind.subject(c.subject))
            .or_else(|| most_tags(&tags, kind));
        if let Some(subject) = subject {
            if subject == Genre::Comics
                && genres
                    .iter()
                    .chain(&tags)
                    .any(|c| c.subject == Some(Genre::Manga))
            {
                return Genre::Manga;
            }
            return subject;
        }
        if genres.iter().chain(&tags).any(|c| c.fiction) {
            return Genre::LiteraryFiction;
        }
        Genre::Other
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Fiction,
    Nonfiction,
    Unknown,
}

impl Kind {
    fn of<'a>(classes: impl Iterator<Item = &'a TagClass>) -> Kind {
        let (mut fiction, mut nonfiction) = (false, false);
        for class in classes {
            match class.marker {
                // "Literature -- History and criticism" is about literature.
                Some(true)
                    if class
                        .subject
                        .is_some_and(|g| g.family() == Family::Nonfiction) => {}
                Some(true) => fiction = true,
                Some(false) => nonfiction = true,
                None => {}
            }
        }
        match (fiction, nonfiction) {
            (true, false) => Kind::Fiction,
            (false, true) => Kind::Nonfiction,
            _ => Kind::Unknown,
        }
    }

    fn subject(self, subject: Option<Genre>) -> Option<Genre> {
        let subject = subject?;
        if self != Kind::Fiction || subject.family() != Family::Nonfiction {
            return Some(subject);
        }
        (subject == Genre::History).then_some(Genre::HistoricalFiction)
    }
}

fn most_tags(tags: &[TagClass], kind: Kind) -> Option<Genre> {
    let count = |keep: &dyn Fn(Genre) -> bool| -> Option<Genre> {
        let mut votes: Vec<(Genre, usize, usize)> = Vec::new();
        for (i, genre) in tags.iter().filter_map(|t| t.subject).enumerate() {
            let Some(genre) = kind.subject(Some(genre)).filter(|g| keep(*g)) else {
                continue;
            };
            match votes.iter_mut().find(|(g, ..)| *g == genre) {
                Some((_, n, _)) => *n += 1,
                None => votes.push((genre, 1, i)),
            }
        }
        votes
            .into_iter()
            .max_by(|a, b| a.1.cmp(&b.1).then(b.2.cmp(&a.2)))
            .map(|(g, ..)| g)
    };
    match kind {
        Kind::Nonfiction => {
            count(&|g| g.family() == Family::Nonfiction).or_else(|| count(&|_| true))
        }
        Kind::Fiction | Kind::Unknown => count(&|_| true),
    }
}

#[cfg(test)]
#[path = "genre_tests.rs"]
mod tests;
