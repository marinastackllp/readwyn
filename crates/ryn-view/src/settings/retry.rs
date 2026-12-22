//! "Trying again…" of a dictionary: a press on "Try again" says that the app tries, also
//! if the new try fails at once (`LinuxLookupDownload.dc.html`, `SettingsWordNet.dc.html`).

use ryn_api::{DictionaryInfo, DictionaryState, Timestamp};

/// A try shows at least this long: without a network it fails before the next poll, and
/// the press then seemed to do nothing.
const SHOWN_MILLIS: i64 = 1_000;

/// The new try of a download that failed, from the press on "Try again" until a server
/// answers or the try fails.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Retry(Option<Try>);

#[derive(Debug, Clone, PartialEq, Eq)]
struct Try {
    name: String,
    since: Timestamp,
    /// The bytes that the try goes on from: more bytes mean that a server answered.
    kept: u64,
}

impl Retry {
    /// The download `name` of `dictionaries` tries again at `now`.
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

    /// The user stopped the try.
    pub fn end(&mut self) {
        self.0 = None;
    }

    /// True while the try shows: the front end polls the dictionaries.
    pub fn goes_on(&self) -> bool {
        self.0.is_some()
    }

    /// True if `info` shows "Trying again…" and "Stop" in place of its state.
    pub fn shows(&self, info: &DictionaryInfo) -> bool {
        self.0.as_ref().is_some_and(|t| t.name == info.name)
    }

    /// Takes the state of the dictionaries at `now`. The try ends when a server answered, or
    /// when it failed and showed for a moment.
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
