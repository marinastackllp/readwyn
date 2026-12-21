use ryn_api::Timestamp;

use crate::{CARD_PREFIX, CONTENT_PREFIX, nfc};

/// The longest `Text` of a `WordList` row that the app reads, in bytes. A row holds a
/// word or a short phrase that the user selected; the 103 rows of the owner's Kobo have
/// at most a few words. A longer row is left out, so that a device database that another
/// party wrote cannot put a huge word into the words log (`docs/security.md`).
pub const MAX_WORD_BYTES: usize = 1024;

/// The longest `VolumeId`, `DictSuffix`, or `DateCreated` of a `WordList` row that the
/// app reads, in bytes. A `VolumeId` is a path on the device, and a path of macOS or
/// Linux has at most 4,096 bytes. A longer value is read as NULL: the row stays, so that
/// its `Text` still counts as a word of the device in a sync plan (`docs/security.md`).
pub const MAX_FIELD_BYTES: usize = 4096;

/// The most `WordList` rows that the app reads. The owner's Kobo has 103 rows
/// (`docs/devices/kobo.md`). A table with more rows is an error: a sync plan compares the full
/// list with the library and removes or inserts words by it, so it must not run on a part
/// of the list. The sync then leaves out My Words with a note, and syncs the rest. The
/// limit keeps a crafted table of millions of rows out of memory (`docs/security.md`).
pub const MAX_WORDS: usize = 100_000;

/// One row of the `WordList` table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceWord {
    /// The selected text, with its case.
    pub text: String,
    /// The book's `ContentID`, for example `file:///mnt/onboard/Books/A - B.kepub.epub`.
    pub volume_id: String,
    pub dict_suffix: Option<String>,
    pub created: Option<Timestamp>,
}

impl DeviceWord {
    /// The key of the book, as in [`crate::DeviceBook::key`]. `None` for a `VolumeId`
    /// that is not a book file on the device or its card.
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
