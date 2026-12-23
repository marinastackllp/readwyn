use std::collections::HashSet;

use ryn_api::{Derivative, Entry, PartOfSpeech, Sense};

use super::index::{DERIVED, Record};

pub(crate) fn part_name(pos: &str) -> String {
    // Not UI text: the names of the parts of speech in an English entry of WordNet, data of the dictionary.
    match pos {
        "n" => "noun",
        "v" => "verb",
        "a" | "s" => "adjective",
        "r" => "adverb",
        other => other,
    }
    .to_owned()
}

/// An entry leaves out the senses after these. The longest real entry ("break", verb) has 59.
pub(crate) const MAX_SENSES: usize = 1000;

fn shown(text: &str) -> String {
    ryn_parse::clean::clean_text(text)
}

pub(crate) fn entry(records: &[Record], source: &str) -> Option<Entry> {
    let first = records.first()?;
    let mut parts: Vec<PartOfSpeech> = Vec::new();
    for record in records {
        let name = shown(&part_name(&record.pos));
        let index = match parts.iter().position(|p| p.name == name) {
            Some(index) => index,
            None => {
                parts.push(PartOfSpeech {
                    name,
                    label: None,
                    senses: Vec::new(),
                });
                parts.len() - 1
            }
        };
        let part = &mut parts[index];
        for sense in &record.senses {
            if part.senses.len() >= MAX_SENSES {
                break;
            }
            let text = shown(&sense.text);
            if text.trim().is_empty() {
                continue;
            }
            part.senses.push(Sense {
                number: None,
                label: None,
                text,
                example: sense
                    .example
                    .as_deref()
                    .map(shown)
                    .filter(|e| !e.trim().is_empty()),
                subsenses: Vec::new(),
            });
        }
    }
    parts.retain(|part| !part.senses.is_empty());
    if parts.is_empty() {
        return None;
    }
    for part in &mut parts {
        if part.senses.len() > 1 {
            for (n, sense) in part.senses.iter_mut().enumerate() {
                sense.number = Some(n as u32 + 1);
            }
        }
    }
    let mut derivatives: Vec<Derivative> = Vec::new();
    let mut seen: HashSet<(String, String)> = HashSet::new();
    for derived in records.iter().flat_map(|r| &r.derived) {
        if derivatives.len() >= DERIVED {
            break;
        }
        let word = shown(&derived.word);
        let part_of_speech = shown(&part_name(&derived.pos));
        if !word.trim().is_empty() && seen.insert((word.clone(), part_of_speech.clone())) {
            derivatives.push(Derivative {
                word,
                part_of_speech,
            });
        }
    }
    let mut pronunciations = records
        .iter()
        .filter_map(|r| r.ipa.as_deref())
        .map(shown)
        .filter(|p| !p.trim().is_empty());
    let pronunciation = pronunciations
        .next()
        .filter(|first| pronunciations.all(|other| other == *first));
    Some(Entry {
        headword: shown(&first.word),
        pronunciation,
        parts,
        parent: None,
        phrases: Vec::new(),
        derivatives,
        origin: None,
        source: source.to_owned(),
    })
}

#[cfg(test)]
#[path = "entry_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "entry_hostile_records_tests.rs"]
mod hostile_records_tests;
