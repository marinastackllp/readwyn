use std::cell::Cell;
use std::fmt;

use serde::de::{DeserializeSeed, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Value};

use crate::MetadataError;

/// A deeper value becomes `null`. A real answer nests at most 5 levels.
pub(crate) const MAX_JSON_DEPTH: usize = 16;

/// The most items of one list; the read skips the others. A real answer has a few hundred.
pub(crate) const MAX_JSON_ITEMS: usize = 1000;

/// The most values of one answer. A real one has some hundred. The other bounds let lists of lists
/// through: 30,000,000 zeros took more than 1 GB.
pub(crate) const MAX_JSON_VALUES: usize = 20_000;

/// A description is the longest value that a source reads; a longer string is cut.
pub(crate) const MAX_JSON_STRING_BYTES: usize = ryn_parse::markup::MAX_DESCRIPTION_BYTES;

/// The read skips a field of another name, so each field that a source reads is here.
const WANTED: [&str; 31] = [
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
    "items",
    "id",
    "volumeInfo",
    "subtitle",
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

pub(crate) fn parse(body: &[u8]) -> Result<Value, MetadataError> {
    let body = ryn_parse::bytes::without_utf8_bom(body);
    let parse_error = |e: serde_json::Error| MetadataError::Parse(e.to_string());
    let mut reader = serde_json::Deserializer::from_slice(body);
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

#[derive(Clone, Copy)]
struct Bounded<'a> {
    depth: usize,
    left: &'a Cell<usize>,
}

impl Bounded<'_> {
    fn take(&self) -> bool {
        let left = self.left.get();
        if left == 0 {
            return false;
        }
        self.left.set(left - 1);
        true
    }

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
