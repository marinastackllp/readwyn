//! The bounded read of a JSON answer of a source (`docs/security.md`, "Outbound
//! connections"). The read builds a [`Value`] of the fields that the sources use, and skips
//! the rest without a tree: a field of another name, an item of a list after
//! [`MAX_JSON_ITEMS`], a value deeper than [`MAX_JSON_DEPTH`], and each value after the
//! first [`MAX_JSON_VALUES`] of the answer. A string longer than [`MAX_JSON_STRING_BYTES`]
//! keeps only its head. So the memory of the tree stays near the size of the fields that the
//! app reads, a count out of the range of a number in a skipped field does not fail the
//! answer, and a deep nesting does not reach the recursion limit of `serde_json`.

use std::cell::Cell;
use std::fmt;

use serde::de::{DeserializeSeed, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Value};

use crate::MetadataError;

/// The most levels of an answer that the read keeps. A deeper value becomes `null`. An
/// answer of Open Library or Google Books nests at most 5 levels.
pub(crate) const MAX_JSON_DEPTH: usize = 16;

/// The most items of one list that the read keeps; it skips the others. A real answer has a
/// few hundred subjects of a work at most.
pub(crate) const MAX_JSON_ITEMS: usize = 1000;

/// The most values of one answer that the read keeps: each list, object, string, number,
/// and other value of a kept field counts once. The read skips each value after them. A
/// real answer keeps some hundred values: a page of Google Books has 10 volumes of about 30,
/// and a work of Open Library a few hundred subjects. Without this bound, lists of lists
/// within [`MAX_JSON_ITEMS`] and [`MAX_JSON_DEPTH`] keep any number of values: 30,000,000
/// zeros of an edition took more than 1 GB as a tree (`docs/security.md`).
pub(crate) const MAX_JSON_VALUES: usize = 20_000;

/// The longest string of an answer that the read keeps, in bytes: the bound of a
/// description (`ryn_parse::markup::MAX_DESCRIPTION_BYTES`), the longest value that a source
/// reads. A longer string keeps its head and ends in "…" (`ryn_parse::cut::cut_text`).
pub(crate) const MAX_JSON_STRING_BYTES: usize = ryn_parse::markup::MAX_DESCRIPTION_BYTES;

/// The names of the fields that the sources read. A field of another name is skipped.
const WANTED: [&str; 30] = [
    // Open Library.
    "docs",
    "key",
    "title",
    "cover_edition_key",
    "cover_i",
    "works",
    "number_of_pages",
    "covers",
    "description",
    "value",
    "subjects",
    "isbn_13",
    "isbn_10",
    "identifiers",
    "goodreads",
    "type",
    // Google Books.
    "items",
    "id",
    "volumeInfo",
    "pageCount",
    "industryIdentifiers",
    "identifier",
    "categories",
    "imageLinks",
    "thumbnail",
    "smallThumbnail",
    "extraLarge",
    "large",
    "medium",
    "small",
];

/// The answer `body` as a bounded tree. A byte order mark before the answer is skipped
/// (RFC 8259 lets a parser ignore it).
pub(crate) fn parse(body: &[u8]) -> Result<Value, MetadataError> {
    let body = ryn_parse::bytes::without_utf8_bom(body);
    let parse_error = |e: serde_json::Error| MetadataError::Parse(e.to_string());
    let mut reader = serde_json::Deserializer::from_slice(body);
    // The answer itself is the first value.
    let left = Cell::new(MAX_JSON_VALUES.saturating_sub(1));
    let value = Bounded {
        depth: 0,
        left: &left,
    }
    .deserialize(&mut reader)
    .map_err(parse_error)?;
    reader.end().map_err(parse_error)?;
    Ok(value)
}

/// The read of one value at `depth`. `left` counts the values that the answer can still
/// keep.
#[derive(Clone, Copy)]
struct Bounded<'a> {
    depth: usize,
    left: &'a Cell<usize>,
}

impl Bounded<'_> {
    /// Takes one value of the budget of the answer: `false` if none is left.
    fn take(&self) -> bool {
        let left = self.left.get();
        if left == 0 {
            return false;
        }
        self.left.set(left - 1);
        true
    }

    /// Gives back the value that [`Bounded::take`] took for an item that the list did not
    /// have.
    fn give_back(&self) {
        self.left.set(self.left.get().saturating_add(1));
    }
}

impl<'de> DeserializeSeed<'de> for Bounded<'_> {
    type Value = Value;

    fn deserialize<D: serde::Deserializer<'de>>(self, reader: D) -> Result<Value, D::Error> {
        reader.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for Bounded<'_> {
    type Value = Value;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Not UI text: an error of the parse, for developers.
        formatter.write_str("a JSON value")
    }

    fn visit_bool<E: serde::de::Error>(self, value: bool) -> Result<Value, E> {
        Ok(Value::Bool(value))
    }

    fn visit_i64<E: serde::de::Error>(self, value: i64) -> Result<Value, E> {
        Ok(Value::from(value))
    }

    fn visit_u64<E: serde::de::Error>(self, value: u64) -> Result<Value, E> {
        Ok(Value::from(value))
    }

    fn visit_f64<E: serde::de::Error>(self, value: f64) -> Result<Value, E> {
        Ok(Value::from(value))
    }

    fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<Value, E> {
        Ok(Value::String(ryn_parse::cut::cut_text(
            value,
            MAX_JSON_STRING_BYTES,
        )))
    }

    fn visit_string<E: serde::de::Error>(self, value: String) -> Result<Value, E> {
        if value.len() <= MAX_JSON_STRING_BYTES {
            return Ok(Value::String(value));
        }
        self.visit_str(&value)
    }

    fn visit_unit<E: serde::de::Error>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_none<E: serde::de::Error>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Value, A::Error> {
        let deep = self.depth >= MAX_JSON_DEPTH;
        let inner = Bounded {
            depth: self.depth + 1,
            left: self.left,
        };
        let mut items = Vec::new();
        loop {
            if deep || items.len() >= MAX_JSON_ITEMS || !inner.take() {
                if seq.next_element::<IgnoredAny>()?.is_none() {
                    break;
                }
            } else {
                match seq.next_element_seed(inner)? {
                    Some(item) => items.push(item),
                    None => {
                        // The end of the list is no value: its unit goes back.
                        inner.give_back();
                        break;
                    }
                }
            }
        }
        Ok(if deep {
            Value::Null
        } else {
            Value::Array(items)
        })
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Value, A::Error> {
        let deep = self.depth >= MAX_JSON_DEPTH;
        let inner = Bounded {
            depth: self.depth + 1,
            left: self.left,
        };
        let mut fields = Map::new();
        while let Some(key) = map.next_key::<String>()? {
            if deep || !WANTED.contains(&key.as_str()) || fields.contains_key(&key) || !inner.take()
            {
                map.next_value::<IgnoredAny>()?;
            } else {
                let value = map.next_value_seed(inner)?;
                fields.insert(key, value);
            }
        }
        Ok(if deep {
            Value::Null
        } else {
            Value::Object(fields)
        })
    }
}

#[cfg(test)]
#[path = "json_bounded_read_tests.rs"]
mod tests;
