use std::collections::{BTreeMap, HashMap, HashSet};

use parking_lot::Mutex;
use ryn_api::{BookKind, BookRow, FacetValue, Facets, LibraryId, ReadingStatus};

#[derive(Default)]
pub struct KnownFacets(Mutex<HashMap<LibraryId, (u64, Facets)>>);

impl KnownFacets {
    pub fn get(&self, library: &LibraryId, version: u64) -> Option<Facets> {
        let known = self.0.lock();
        let (at, facets) = known.get(library)?;
        (*at == version).then(|| facets.clone())
    }

    pub fn put(&self, library: &LibraryId, version: u64, facets: Facets) {
        self.0.lock().insert(library.clone(), (version, facets));
    }

    pub fn set(&self, library: &LibraryId, version: u64, rows: &[BookRow]) {
        let facets = of_rows(rows);
        self.0.lock().insert(library.clone(), (version, facets));
    }
}

pub(crate) fn of_rows(rows: &[BookRow]) -> Facets {
    let mut statuses: BTreeMap<ReadingStatus, u32> = BTreeMap::new();
    let mut shelves: BTreeMap<&str, u32> = BTreeMap::new();
    let mut authors: BTreeMap<&str, u32> = BTreeMap::new();
    let mut series: BTreeMap<&str, u32> = BTreeMap::new();
    let mut languages: BTreeMap<&str, u32> = BTreeMap::new();
    let mut comics = 0u32;
    for row in rows {
        if BookKind::of(&row.formats) == BookKind::Comic {
            comics += 1;
        }
        if let Some(status) = row.status {
            *statuses.entry(status).or_default() += 1;
        }
        count(&mut shelves, row.shelves.iter().map(String::as_str));
        count(&mut authors, row.authors.iter().map(String::as_str));
        count(&mut series, row.series.iter().map(|s| s.name.as_str()));
        count(&mut languages, row.languages.iter().map(String::as_str));
    }
    let values = |map: BTreeMap<&str, u32>| {
        map.into_iter()
            .map(|(value, count)| FacetValue {
                value: value.to_owned(),
                count,
            })
            .collect()
    };
    Facets {
        total: rows.len() as u32,
        statuses: statuses.into_iter().collect(),
        shelves: values(shelves),
        authors: values(authors),
        series: values(series),
        languages: values(languages),
        // In the order of the store's counts.
        kinds: [
            (BookKind::Comic, comics),
            (BookKind::Ebook, rows.len() as u32 - comics),
        ]
        .into_iter()
        .filter(|(_, n)| *n > 0)
        .collect(),
        ..Facets::default()
    }
}

const FEW_VALUES: usize = 8;

/// The array saves a set for each book. Past it, a set and not a list: a book of a device can be on
/// 200,000 shelves.
fn count<'a>(map: &mut BTreeMap<&'a str, u32>, values: impl Iterator<Item = &'a str>) {
    let mut few = [""; FEW_VALUES];
    let mut known = 0;
    let mut seen: Option<HashSet<&str>> = None;
    for value in values {
        let new = match &mut seen {
            Some(set) => set.insert(value),
            None if few[..known].contains(&value) => false,
            None if known < FEW_VALUES => {
                few[known] = value;
                known += 1;
                true
            }
            None => seen.insert(few.iter().copied().collect()).insert(value),
        };
        if new {
            *map.entry(value).or_default() += 1;
        }
    }
}

#[cfg(test)]
#[path = "facets_many_values_tests.rs"]
mod many_values_tests;
