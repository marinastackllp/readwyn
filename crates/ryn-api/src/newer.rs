use serde::{Deserialize, Deserializer};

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
