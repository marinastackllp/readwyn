use ryn_api::Timestamp;

use crate::{CARD_PREFIX, CONTENT_PREFIX, nfc};

/// A longer row is left out, so that a crafted database cannot put a huge word into the words log.
pub const MAX_WORD_BYTES: usize = 1024;

/// A path of macOS or Linux has at most 4,096 bytes. A longer value is read as NULL: the row stays,
/// so that its `Text` still counts as a word of the device in a sync plan.
pub const MAX_FIELD_BYTES: usize = 4096;

/// A table with more rows is an error: a sync plan removes and inserts words by the full list, so
/// it must not run on a part of it.
pub const MAX_WORDS: usize = 100_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceWord {
    pub text: String,
    pub volume_id: String,
    pub book_title: Option<String>,
    pub dict_suffix: Option<String>,
    pub created: Option<Timestamp>,
}

impl DeviceWord {
    pub fn book_key(&self) -> Option<String> {
        if let Some(path) = self.volume_id.strip_prefix(CONTENT_PREFIX) {
            Some(nfc(path))
        } else {
            self.volume_id
                .strip_prefix(CARD_PREFIX)
                // Not UI text: the key of a memory card.
                .map(|path| format!("card:{}", nfc(path)))
        }
    }
}
