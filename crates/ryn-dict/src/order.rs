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

    pub fn all(&self) -> Vec<Arc<dyn Dictionary>> {
        self.list.clone()
    }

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

    fn with_sources(&self, mut lookup: Lookup) -> Lookup {
        lookup.sources = self
            .starting_with(&lookup.source)
            .iter()
            .map(|d| d.name().to_owned())
            .collect();
        lookup
    }

    pub fn look_up(&self, paragraph: &str, position: usize) -> Option<Lookup> {
        if self.available().next().is_none() {
            return no_dictionary(paragraph, position);
        }
        let mut first: Option<Lookup> = None;
        for dictionary in self.available() {
            let found = dictionary.look_up(paragraph, position);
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

    pub fn entry(&self, term: &str) -> Option<Entry> {
        self.available().find_map(|d| d.entry(term))
    }
}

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
