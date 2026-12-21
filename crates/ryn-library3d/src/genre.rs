//! The primary genre of a book: Readwyn's table from metadata genres and calibre tags to
//! the genres of the 3D library, and the rules of `docs/library/3d.md`, "Genres".
//!
//! The table is data: `genre-terms.txt` next to this file. Its header tells how to add a
//! term.

use std::collections::HashMap;
use std::sync::OnceLock;

use ryn_api::{Family, Genre};
use unicode_normalization::UnicodeNormalization;

const TERMS: &str = include_str!("genre-terms.txt");

/// The number of genres of the metadata source that can give the audience or Myth &
/// legend. Goodreads gives its genres in the order of reader votes; a genre further down
/// has few votes.
pub const TOP_GENRES: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    /// A genre of the list. Young adult and Children's are the audience.
    Genre(Genre),
    /// The book is fiction, and the term says nothing more ("Fiction", "Novels").
    Fiction,
    /// The book is nonfiction, and the term says nothing more.
    Nonfiction,
}

#[derive(Debug, Clone, Copy)]
struct Entry {
    class: Class,
    /// The term matches only a whole tag, or a whole part of a tag.
    exact: bool,
}

/// The table: each normalized term with its class.
pub struct Table {
    terms: HashMap<String, Entry>,
    /// The terms in Chinese or Japanese script: they match inside a longer tag without
    /// spaces between the words.
    cjk: Vec<(String, Class)>,
    max_words: usize,
}

/// A problem of the table text: a term in two sections, or a section that is not a
/// genre.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableProblem(pub String);

impl Table {
    /// The table of `genre-terms.txt`.
    pub fn standard() -> &'static Table {
        static TABLE: OnceLock<Table> = OnceLock::new();
        TABLE.get_or_init(|| Table::parse(TERMS).0)
    }

    /// Reads a table text. The first section of a term wins; each problem is reported.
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

    /// Every term of the table that occurs inside the normalized text `key`, as whole
    /// words, with the word positions where it ends and its length in words. A term in
    /// Chinese or Japanese script occurs as a substring; its position counts characters.
    fn inside(&self, key: &str) -> Vec<(Class, usize, usize)> {
        let mut found = Vec::new();
        let words: Vec<&str> = key.split(' ').collect();
        for start in 0..words.len() {
            for end in start + 1..=(start + self.max_words).min(words.len()) {
                let candidate = words[start..end].join(" ");
                if let Some(entry) = self.terms.get(&candidate)
                    && !entry.exact
                {
                    found.push((entry.class, end, end - start));
                }
            }
        }
        if key.chars().any(is_cjk) {
            for (term, class) in &self.cjk {
                if let Some(at) = key.find(term.as_str()) {
                    let end = key[..at + term.len()].chars().count();
                    found.push((*class, end, term.chars().count()));
                }
            }
        }
        found
    }

    /// What one metadata genre or calibre tag says. A tag matches a term without regard
    /// to case, accents, apostrophes, punctuation, and a plural "s" ([`normalize`]). The
    /// matcher reads a tag in this order:
    ///
    /// 1. The whole tag.
    /// 2. Each part of a path (`split_path`: "Fiction / Science Fiction / General",
    ///    "Mythology, Greek", "Biography: General"). The first part that maps to a genre
    ///    gives the genre; a part that says only "Fiction" gives nothing more.
    /// 3. Each side of "&", "+", and "and" in the languages of the table ("Science Fiction
    ///    & Fantasy" maps to Science fiction).
    /// 4. A term inside a longer tag, as whole words ("Cozy Animal Mystery"). If more than
    ///    one genre is inside, the term that ends last wins, and of two that end at the
    ///    same word, the longer: "Historical Romance" is Romance, "Military History" is
    ///    History, and "True Crime" is Society & politics. A term in Japanese script
    ///    matches inside a tag without spaces.
    ///
    /// A short term with another meaning (a term with "=" in `genre-terms.txt`) matches
    /// only a whole tag or a whole part. Examples are "Children" ("Children with Special
    /// Needs" is a parenting subject) and "Barn" (Swedish: children).
    pub fn classify(&self, tag: &str) -> TagClass {
        let mut out = TagClass::default();
        let whole = normalize(tag);
        if let Some(class) = self.whole(&whole) {
            out.add_whole(class);
            return out;
        }
        // A path: "Fiction / Science Fiction / General", "Mythology, Greek",
        // "Biography: General". The first part that says something specific wins.
        for segment in split_path(tag) {
            let key = normalize(&segment);
            if key.is_empty() {
                continue;
            }
            if let Some(class) = self.whole(&key) {
                out.add_whole(class);
                continue;
            }
            // Two genres in one part: "Science Fiction & Fantasy", "Sci-fi and fantasy".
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
        // A subject heading of a library for a novel: "Clergy in fiction", "Catholic
        // Church in fiction". The book is fiction about the subject.
        // Not UI text: a phrase of the subject headings that the match reads, never shown.
        if whole.ends_with(" in fiction") {
            out.add_whole(Class::Fiction);
            out.subject = Kind::Fiction.subject(out.subject);
        }
        out
    }
}

/// What one metadata genre or calibre tag says about a book.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TagClass {
    /// Young adult or Children's.
    pub audience: Option<Genre>,
    /// A genre of the list, other than the audience.
    pub subject: Option<Genre>,
    /// The tag says that the book is fiction, and maybe nothing more ("Fiction",
    /// "Japanese literature").
    pub fiction: bool,
    /// The tag, or a whole part of it, says only "fiction" (true) or only
    /// "nonfiction" (false). A subject heading "X in fiction" also says "fiction".
    pub marker: Option<bool>,
}

impl TagClass {
    fn add_genre(&mut self, genre: Genre) {
        if genre.family() == Family::YoungReaders {
            self.audience.get_or_insert(genre);
        } else if self.subject == Some(Genre::Comics) && genre == Genre::Manga {
            // Manga is a kind of comics: "Comics & Graphic Novels / Manga".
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

    /// Adds the terms found inside a part. The first audience term counts. Of the genres,
    /// the term that ends last counts, and of two that end at the same word, the longer:
    /// in "Historical Romance" and "Military History" the last word names the genre.
    fn add_inside(&mut self, found: &[(Class, usize, usize)]) {
        if let Some(Class::Genre(genre)) = found
            .iter()
            .filter(|(c, ..)| matches!(c, Class::Genre(g) if g.family() == Family::YoungReaders))
            .min_by_key(|(_, end, len)| end - len)
            .map(|(c, ..)| *c)
        {
            self.add_genre(genre);
        }
        if let Some(Class::Genre(genre)) = found
            .iter()
            .filter(|(c, ..)| matches!(c, Class::Genre(g) if g.family() != Family::YoungReaders))
            .max_by_key(|(_, end, len)| (*end, *len))
            .map(|(c, ..)| *c)
        {
            self.add_genre(genre);
        }
        if found.iter().any(|(c, ..)| *c == Class::Fiction) {
            self.fiction = true;
        }
    }
}

/// The text of a term as the table compares it: in compatibility decomposition, without
/// accents and apostrophes, in lower case, with each run of other characters that are not
/// letters or digits as one space, and with a plural "s" off each word of four letters or
/// more ("ies" becomes "y"; "ss" stays).
pub fn normalize(text: &str) -> String {
    let mut flat = String::with_capacity(text.len());
    for c in text.nfkd() {
        match c {
            // The combining accents of Latin, Greek, and Cyrillic letters.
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

/// Han, hiragana, and katakana.
fn is_cjk(c: char) -> bool {
    matches!(c,
        '\u{3040}'..='\u{30ff}' | '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}'
        | '\u{f900}'..='\u{faff}' | '\u{ff66}'..='\u{ff9f}')
}

/// The voiced-sound marks of kana, which NFKD splits off.
fn is_kana_mark(c: char) -> bool {
    matches!(c, '\u{3099}' | '\u{309a}')
}

/// The parts of a path: "/", ">", "›", "»", "|", ";", ":", ",", and a dash between
/// spaces or a double hyphen separate them.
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

/// The parts of "A & B" and "A and B", in the languages of the table.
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

/// The primary genre of a book (`docs/library/3d.md`, "Genres"): the owner's choice,
/// else the genre of the rules.
pub fn primary_genre(chosen: Option<Genre>, genres: &[String], tags: &[String]) -> Genre {
    chosen.unwrap_or_else(|| automatic_genre(genres, tags))
}

/// The genre of the rules, without the owner's choice. `genres` are the genres of the
/// metadata source in their order; `tags` are the calibre tags.
pub fn automatic_genre(genres: &[String], tags: &[String]) -> Genre {
    Classifier::new().automatic(genres, tags)
}

/// The rules over many books. It keeps what each tag says, so a library of 60,000 books
/// classifies each distinct tag once.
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

    /// The primary genre: the owner's choice, else the genre of the rules.
    pub fn primary(&mut self, chosen: Option<Genre>, genres: &[String], tags: &[String]) -> Genre {
        match chosen {
            Some(genre) => genre,
            None => self.automatic(genres, tags),
        }
    }

    /// The genre of the rules (`docs/library/3d.md`, "Genres"). The first rule that gives a
    /// genre wins:
    ///
    /// 1. If the book is for young adults or for children, Young adult or Children's. The
    ///    audience comes before the subject. The audience comes from the first three
    ///    genres of the metadata source ([`TOP_GENRES`]), or from any calibre tag. The
    ///    first audience term in that order wins.
    /// 2. If one of the first three genres of the metadata source maps to Myth & legend,
    ///    Myth & legend. Readers of a retelling often vote "Fantasy" or "Historical
    ///    fiction" first.
    /// 3. The genres of the metadata source in their order (Goodreads gives them in the
    ///    order of reader votes): the first one that maps to a genre of the list. If the
    ///    book is a novel, each genre of the Nonfiction family is skipped, but History
    ///    counts as Historical fiction.
    /// 4. The genre that the most calibre tags map to (`most_tags`). calibre tags have no
    ///    order of importance: a memoir can have one tag "Historical fiction" and five
    ///    biography tags.
    /// 5. If a genre or a tag says only that the book is fiction ("Fiction", "Novels",
    ///    "Classics", "Literature"), Literary fiction.
    /// 6. Else Other.
    ///
    /// Only the metadata genres give the order of rule 3. Only the first three of them
    /// count for rules 1 and 2: a genre further down has few votes. For example, Goodreads
    /// lists "Young Adult" sixth for some adult fantasy novels.
    ///
    /// A book is a novel if a genre or a tag says only that the book is fiction ("Fiction",
    /// "Novela"), and no genre or tag says only "Nonfiction". A subject heading of a
    /// library of the form "X in fiction" ("Clergy in fiction") also says that the book is
    /// fiction. A genre or a tag that says "Fiction" beside a nonfiction subject
    /// ("Literature -- History and criticism") does not count. A book is nonfiction in the
    /// same way the other way round. In a novel, a nonfiction subject is the topic of the
    /// story: Goodreads gives "Resistance to Government" first for a dystopia, and a
    /// library gives "Catholic Church" for a family saga of priests.
    ///
    /// Manga is a kind of comics: a book that maps to Comics & graphic novels and has a
    /// genre or a tag that maps to Manga is Manga.
    pub fn automatic(&mut self, genres: &[String], tags: &[String]) -> Genre {
        let genres: Vec<TagClass> = genres.iter().map(|g| self.classify(g)).collect();
        let tags: Vec<TagClass> = tags.iter().map(|t| self.classify(t)).collect();
        let top = &genres[..genres.len().min(TOP_GENRES)];
        // The audience comes before the subject.
        if let Some(audience) = top.iter().chain(&tags).find_map(|c| c.audience) {
            return audience;
        }
        // Myth & legend holds the retellings, also where a reader voted "Fantasy" first.
        if top.iter().any(|c| c.subject == Some(Genre::MythLegend)) {
            return Genre::MythLegend;
        }
        // A genre or a tag says that the book is fiction, and none says that it is
        // nonfiction: a nonfiction subject is the topic of the novel ("Resistance to
        // Government" of a dystopia, "Catholic Church" of a family saga).
        let kind = Kind::of(genres.iter().chain(&tags));
        let subject = genres
            .iter()
            .find_map(|c| kind.subject(c.subject))
            .or_else(|| most_tags(&tags, kind));
        if let Some(subject) = subject {
            // Manga is a kind of comics: a book with both is manga.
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

/// What the genres and the tags that say only "fiction" or only "nonfiction" say about
/// the book as a whole.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Fiction,
    Nonfiction,
    /// No such genre or tag, or both kinds.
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

    /// The genre that a subject gives a book of this kind. In a novel, History is
    /// Historical fiction, and the other nonfiction genres give nothing: they are the
    /// topic of the novel.
    fn subject(self, subject: Option<Genre>) -> Option<Genre> {
        let subject = subject?;
        if self != Kind::Fiction || subject.family() != Family::Nonfiction {
            return Some(subject);
        }
        (subject == Genre::History).then_some(Genre::HistoricalFiction)
    }
}

/// The genre that the most calibre tags map to. Of two genres with as many tags, the
/// genre of the earlier tag wins. If the book is nonfiction ([`Kind::of`] over the
/// genres and the tags), the fiction tags do not count, unless no other tag maps. If the
/// book is fiction, only the fiction tags count: History counts as Historical fiction.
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
        // A novel takes no nonfiction genre: `Kind::subject` left them out.
        Kind::Fiction | Kind::Unknown => count(&|_| true),
    }
}

#[cfg(test)]
#[path = "genre_tests.rs"]
mod tests;
