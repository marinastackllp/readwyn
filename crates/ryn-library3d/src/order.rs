use std::cmp::Ordering;
use std::collections::HashMap;
use std::ops::Range;

use ryn_api::{Family, Genre, Library3dBook};

use crate::fold::{collate, collation_key};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shelved {
    /// The index in the list that [`shelf_order`] got.
    pub book: usize,
    /// The genre of the section. A book of a series stands in the genre of the first book of the
    /// series.
    pub genre: Genre,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section<K> {
    pub key: K,
    pub range: Range<usize>,
}

pub fn has_surname(book: &Library3dBook) -> bool {
    !book.surname.trim().is_empty()
}

pub fn sort_name(book: &Library3dBook) -> &str {
    if has_surname(book) {
        return &book.surname;
    }
    book.series.as_ref().map_or(&book.title, |s| &s.name)
}

fn series_key(book: &Library3dBook) -> Option<(String, String)> {
    let series = book.series.as_ref()?;
    let author = book
        .authors
        .first()
        .map(|a| collation_key(a))
        .unwrap_or_default();
    Some((author, collation_key(&series.name)))
}

struct Key {
    genre: usize,
    no_author: bool,
    surname: String,
    author: String,
    year: Option<i32>,
    block: String,
    index: f64,
    title: String,
    id: u64,
}

fn compare(a: &Key, b: &Key) -> Ordering {
    a.genre
        .cmp(&b.genre)
        .then(a.no_author.cmp(&b.no_author))
        .then_with(|| collate(&a.surname, &b.surname))
        .then_with(|| collate(&a.author, &b.author))
        .then_with(|| match (a.year, b.year) {
            (Some(x), Some(y)) => x.cmp(&y),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => Ordering::Equal,
        })
        .then_with(|| collate(&a.block, &b.block))
        .then_with(|| a.index.total_cmp(&b.index))
        .then_with(|| collate(&a.title, &b.title))
        .then(a.id.cmp(&b.id))
}

pub fn shelf_order(books: &[Library3dBook]) -> Vec<Shelved> {
    let mut first: HashMap<(String, String), usize> = HashMap::new();
    let mut earliest: HashMap<(String, String), i32> = HashMap::new();
    let keys: Vec<Option<(String, String)>> = books.iter().map(series_key).collect();
    for (i, (book, key)) in books.iter().zip(&keys).enumerate() {
        let Some(key) = key else { continue };
        if let Some(year) = book.year {
            earliest
                .entry(key.clone())
                .and_modify(|y| *y = (*y).min(year))
                .or_insert(year);
        }
        first
            .entry(key.clone())
            .and_modify(|f| {
                let cur = &books[*f];
                let index =
                    |b: &Library3dBook| b.series.as_ref().map_or(f64::INFINITY, |s| s.index);
                if index(book)
                    .total_cmp(&index(cur))
                    .then(book.id.0.cmp(&cur.id.0))
                    .is_lt()
                {
                    *f = i;
                }
            })
            .or_insert(i);
    }
    let mut order: Vec<(Key, Shelved)> = books
        .iter()
        .zip(&keys)
        .enumerate()
        .map(|(i, (book, key))| {
            let (genre, year, block, index) = match key {
                Some(key) => {
                    let head = &books[first[key]];
                    let year = head.year.or_else(|| earliest.get(key).copied());
                    let index = book.series.as_ref().map_or(0.0, |s| s.index);
                    (head.genre, year, key.1.clone(), index)
                }
                None => (book.genre, book.year, collation_key(&book.title), 0.0),
            };
            let no_author = !has_surname(book);
            let shelved = Shelved { book: i, genre };
            let key = Key {
                genre: Genre::ALL
                    .iter()
                    .position(|g| *g == genre)
                    .unwrap_or(Genre::ALL.len()),
                no_author,
                surname: collation_key(&book.surname),
                author: book
                    .authors
                    .first()
                    .map(|a| collation_key(a))
                    .unwrap_or_default(),
                year: year.filter(|_| !no_author),
                block,
                index,
                title: collation_key(&book.title),
                id: book.id.0,
            };
            (key, shelved)
        })
        .collect();
    order.sort_by(|a, b| compare(&a.0, &b.0));
    order.into_iter().map(|(_, s)| s).collect()
}

fn runs<K: PartialEq + Copy>(order: &[Shelved], key: impl Fn(&Shelved) -> K) -> Vec<Section<K>> {
    let mut sections: Vec<Section<K>> = Vec::new();
    for (i, s) in order.iter().enumerate() {
        let k = key(s);
        match sections.last_mut() {
            Some(last) if last.key == k => last.range.end = i + 1,
            _ => sections.push(Section {
                key: k,
                range: i..i + 1,
            }),
        }
    }
    sections
}

pub fn genre_sections(order: &[Shelved]) -> Vec<Section<Genre>> {
    runs(order, |s| s.genre)
}

pub fn family_sections(order: &[Shelved]) -> Vec<Section<Family>> {
    runs(order, |s| s.genre.family())
}

#[cfg(test)]
#[path = "order_tests.rs"]
pub(crate) mod tests;
