//! The dictionaries of the app, in the order that the user sets, and the choice of the
//! one that a lookup opens on.
//!
//! - The order of the user comes first. The dictionaries that it does not name follow in
//!   the order of the code.
//! - A lookup opens on the first available dictionary in the order that has an entry. If
//!   none has one, it opens on the first available dictionary.
//! - The picker lists the dictionary of the lookup first, then the other available
//!   dictionaries in the order. A pick in the picker shows that dictionary for this
//!   lookup only; it does not change the order.

use std::sync::Arc;

use ryn_api::{Entry, Lookup, Reading};

use crate::Dictionary;

#[derive(Clone, Default)]
pub struct Dictionaries {
    list: Vec<Arc<dyn Dictionary>>,
}

impl Dictionaries {
    pub fn new(list: Vec<Arc<dyn Dictionary>>) -> Dictionaries {
        Dictionaries { list }
    }

    /// The same dictionaries in the order of the user: the dictionaries that `order`
    /// names first, in that order, then the others in the order of the code. A name that
    /// no dictionary has is left out.
    pub fn in_order(&self, order: &[String]) -> Dictionaries {
        let mut list: Vec<Arc<dyn Dictionary>> =
            order.iter().filter_map(|name| self.get(name)).collect();
        for dictionary in &self.list {
            if !list.iter().any(|d| d.name() == dictionary.name()) {
                list.push(dictionary.clone());
            }
        }
        Dictionaries { list }
    }

    /// Every dictionary, also one that is not on this Mac, in the order.
    pub fn all(&self) -> Vec<Arc<dyn Dictionary>> {
        self.list.clone()
    }

    /// The dictionary named `name`, also if it is not on this Mac.
    pub fn get(&self, name: &str) -> Option<Arc<dyn Dictionary>> {
        self.list.iter().find(|d| d.name() == name).cloned()
    }

    fn available(&self) -> impl Iterator<Item = &Arc<dyn Dictionary>> {
        self.list.iter().filter(|d| d.available())
    }

    pub fn names(&self) -> Vec<String> {
        self.available().map(|d| d.name().to_owned()).collect()
    }

    pub fn default_name(&self) -> Option<String> {
        self.available().next().map(|d| d.name().to_owned())
    }

    fn starting_with(&self, first: &str) -> Vec<&Arc<dyn Dictionary>> {
        let mut list: Vec<&Arc<dyn Dictionary>> =
            self.available().filter(|d| d.name() == first).collect();
        list.extend(self.available().filter(|d| d.name() != first));
        list
    }

    /// Fills the list of the picker: the dictionary of the lookup first.
    fn with_sources(&self, mut lookup: Lookup) -> Lookup {
        lookup.sources = self
            .starting_with(&lookup.source)
            .iter()
            .map(|d| d.name().to_owned())
            .collect();
        lookup
    }

    /// Looks up the text at character `position` of `paragraph` in the first available
    /// dictionary in the order that has an entry, or else in the first available one.
    /// `None` if the position is not on a word. Without an available dictionary (Linux
    /// before the download of Open English WordNet), the lookup has the word at the position, no
    /// entry, and no source: the popover says that no dictionary is ready.
    pub fn look_up(&self, paragraph: &str, position: usize) -> Option<Lookup> {
        if self.available().next().is_none() {
            return no_dictionary(paragraph, position);
        }
        let mut first: Option<Lookup> = None;
        for dictionary in self.available() {
            let found = dictionary.look_up(paragraph, position);
            // The first dictionary finds no word at the position: nothing to look up.
            let lookup = match (found, &first) {
                (Some(lookup), _) => lookup,
                (None, None) => return None,
                (None, Some(_)) => continue,
            };
            if lookup.readings.iter().any(|r| r.entry.is_some()) {
                return Some(self.with_sources(lookup));
            }
            first.get_or_insert(lookup);
        }
        first.map(|lookup| self.with_sources(lookup))
    }

    pub fn look_up_in(&self, paragraph: &str, position: usize, source: &str) -> Option<Lookup> {
        let dictionary = self.available().find(|d| d.name() == source)?;
        let lookup = dictionary.look_up(paragraph, position)?;
        Some(self.with_sources(lookup))
    }

    /// The entry of a saved term, from the first available dictionary in the order that
    /// has one.
    pub fn entry(&self, term: &str) -> Option<Entry> {
        self.available().find_map(|d| d.entry(term))
    }
}

/// The lookup without a ready dictionary: the word at `position`, without an entry, and
/// no source. `None` if the position is not on a word.
fn no_dictionary(paragraph: &str, position: usize) -> Option<Lookup> {
    crate::lookup::on_shown_text(paragraph, position, no_dictionary_shown)
}

fn no_dictionary_shown(paragraph: &str, position: usize) -> Option<Lookup> {
    let chars: Vec<char> = paragraph.chars().collect();
    let word = crate::lookup::words(&chars)
        .into_iter()
        .find(|w| w.contains(&position))?;
    Some(Lookup {
        source: String::new(),
        sources: Vec::new(),
        readings: vec![Reading {
            text: chars[word.clone()].iter().collect(),
            start: word.start as u32,
            end: word.end as u32,
            entry: None,
            saved: false,
        }],
    })
}

#[cfg(test)]
#[path = "order_tests.rs"]
mod tests;
