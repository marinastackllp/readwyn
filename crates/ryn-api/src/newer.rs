//! The reads of a value of a newer version on the wire: a field of a row, of a detail, or
//! of a job that this version does not know does not make the whole reply unreadable
//! (`docs/information/server.md`, "A change of the protocol"). A strict read stays strict:
//! only the fields that name these helpers fall back.

use serde::{Deserialize, Deserializer};

/// A value that does not read as a `T` (a value of a newer version) reads as `None`.
pub fn known_or_none<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Read<T> {
        Known(T),
        Other(serde::de::IgnoredAny),
    }
    Ok(match Option::<Read<T>>::deserialize(deserializer)? {
        Some(Read::Known(value)) => Some(value),
        Some(Read::Other(_)) | None => None,
    })
}

/// A list whose entries that do not read as a `T` (values of a newer version) are left
/// out.
pub fn known_entries<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Read<T> {
        Known(T),
        Other(serde::de::IgnoredAny),
    }
    Ok(Vec::<Read<T>>::deserialize(deserializer)?
        .into_iter()
        .filter_map(|entry| match entry {
            Read::Known(value) => Some(value),
            Read::Other(_) => None,
        })
        .collect())
}

#[cfg(test)]
#[path = "newer_tests.rs"]
mod tests;
