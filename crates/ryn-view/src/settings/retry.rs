use ryn_api::{DictionaryInfo, DictionaryState, Timestamp};

/// Without a network a try fails before the next poll, and the press would seem to do nothing.
const SHOWN_MILLIS: i64 = 1_000;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Retry(Option<Try>);

#[derive(Debug, Clone, PartialEq, Eq)]
struct Try {
    name: String,
    since: Timestamp,
    kept: u64,
}

impl Retry {
    pub fn start(&mut self, name: &str, dictionaries: &[DictionaryInfo], now: Timestamp) {
        self.0 = Some(Try {
            name: name.to_owned(),
            since: now,
            kept: dictionaries
                .iter()
                .find(|d| d.name == name)
                .map_or(0, |d| d.kept),
        });
    }

    pub fn end(&mut self) {
        self.0 = None;
    }

    pub fn goes_on(&self) -> bool {
        self.0.is_some()
    }

    pub fn shows(&self, info: &DictionaryInfo) -> bool {
        self.0.as_ref().is_some_and(|t| t.name == info.name)
    }

    pub fn follow(&mut self, dictionaries: &[DictionaryInfo], now: Timestamp) {
        let Some(tried) = &self.0 else { return };
        let info = dictionaries.iter().find(|d| d.name == tried.name);
        let goes_on = match info.map(|d| &d.state) {
            Some(DictionaryState::Downloading {
                done, total: None, ..
            }) => *done <= tried.kept,
            Some(DictionaryState::Failed { .. }) => {
                (0..SHOWN_MILLIS).contains(&(now.0 - tried.since.0))
            }
            _ => false,
        };
        if !goes_on {
            self.0 = None;
        }
    }
}

#[cfg(test)]
#[path = "retry_tests.rs"]
mod tests;
