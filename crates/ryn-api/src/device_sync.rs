//! The review of a device sync: the direction, the rows of the preview, what each row
//! changes, and the report of the sync.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{BookId, HighlightColor, LeftOutRow, SyncNotice, Timestamp};

/// The direction of a device sync. One end of every sync is Readwyn. The record
/// `sync_applied` keeps it: `from-device` or `to-device`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SyncDirection {
    /// The device is the source and Readwyn the target.
    FromDevice,
    /// Readwyn is the source and the device the target.
    ToDevice,
}

/// A reading value that a device sync carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SyncField {
    Status,
    /// The percent read, with the time of the last read.
    Progress,
    Rating,
    TimeSpent,
}

impl SyncField {
    pub fn label(self) -> &'static str {
        match self {
            SyncField::Status => ryn_text::text!("sync-field-status"),
            SyncField::Progress => ryn_text::text!("sync-field-progress"),
            SyncField::Rating => ryn_text::text!("sync-field-rating"),
            SyncField::TimeSpent => ryn_text::text!("sync-field-time-read"),
        }
    }
}

/// The note and the colour of a highlight on one side.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct HighlightVersion {
    pub note: Option<String>,
    pub color: HighlightColor,
}

/// What one row of a sync preview changes on the target.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SyncItem {
    /// The source's highlight goes to the target.
    AddHighlight {
        text: String,
        version: HighlightVersion,
    },
    /// The target's highlight takes the source's note and colour. Merging keeps a note that
    /// only the target has ([`keeps_note`]).
    UpdateHighlight {
        text: String,
        from: HighlightVersion,
        to: HighlightVersion,
        /// True if the target also takes other words (`text`): the reader extended or
        /// shortened the highlight on a Kindle.
        #[serde(default)]
        new_words: bool,
    },
    /// A highlight with the same note and colour on both sides: the target takes the
    /// source's modification time (`to`). `from` is the target's time.
    UpdateHighlightDate {
        text: String,
        from: Option<Timestamp>,
        to: Timestamp,
    },
    /// A highlight that only the target has. Merging keeps it; replacing deletes it.
    TargetOnlyHighlight {
        text: String,
        version: HighlightVersion,
    },
    /// A term of My Words that the target does not have, in any case.
    AddWord { word: String },
    /// A term that both sides have, saved earlier on the source: the target takes the
    /// source's date (`to`) and book. `from` is the target's date.
    UpdateWord {
        word: String,
        from: Timestamp,
        to: Timestamp,
    },
    /// A term that only the target has. Merging keeps it; replacing deletes it.
    TargetOnlyWord { word: String },
    /// The book goes into the shelf of this name on the target: a library shelf, or a
    /// collection on the device. A collection that the device does not have is made.
    AddShelf { shelf: String },
    /// The book is in the shelf only on the target. Merging keeps it there; replacing
    /// takes it out.
    TargetOnlyShelf { shelf: String },
    /// A reading value: the target's value (if any) becomes the source's.
    Field {
        field: SyncField,
        from: Option<String>,
        to: String,
    },
}

/// What a row does with the merge option of the preview.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SyncAction {
    Add,
    Update,
    Delete,
    /// Nothing happens: a highlight or a note only on the target stays when merging.
    Keep,
    Set,
}

impl SyncAction {
    pub fn label(self) -> &'static str {
        match self {
            SyncAction::Add => ryn_text::text!("sync-action-add"),
            SyncAction::Update => ryn_text::text!("sync-action-update"),
            SyncAction::Delete => ryn_text::text!("sync-action-delete"),
            SyncAction::Keep => ryn_text::text!("sync-action-keep"),
            SyncAction::Set => ryn_text::text!("sync-action-set"),
        }
    }
}

/// One change in a sync preview. The sync applies the rows that stay checked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncRow {
    /// The row's number in its preview.
    pub id: u32,
    pub book: BookId,
    pub book_title: String,
    pub item: SyncItem,
    /// True if the target's version has the later modification time: a highlight, a
    /// rating, or progress that changed on the target after the source. It is a hint
    /// only: the direction decides.
    pub target_newer: bool,
    /// The time of the target's version, if it is newer ("changed here later, on
    /// 9 Oct").
    #[serde(default)]
    pub target_modified: Option<Timestamp>,
    /// True for progress or time read that Readwyn → Device moves back on the device:
    /// the device is ahead.
    #[serde(default)]
    pub moves_back: bool,
    /// True for progress or time read that the device has ahead of the library, in
    /// either direction. After Device → Readwyn applies it, Readwyn → Device no longer
    /// moves that book back.
    #[serde(default)]
    pub device_ahead: bool,
}

/// What a change does, as the review sheet names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeKind {
    Add,
    Update,
    Delete,
    Keep,
}

impl ChangeKind {
    pub fn word(self) -> &'static str {
        match self {
            ChangeKind::Add => ryn_text::text!("sync-change-add"),
            ChangeKind::Update => ryn_text::text!("sync-change-update"),
            ChangeKind::Delete => ryn_text::text!("sync-change-delete"),
            ChangeKind::Keep => ryn_text::text!("sync-change-keep"),
        }
    }
}

pub fn has_note(note: &Option<String>) -> bool {
    note.as_deref().is_some_and(|n| !n.trim().is_empty())
}

/// True if the target of a sync keeps its note: only the target has one, and the sync
/// merges.
pub fn keeps_note(target: &Option<String>, source: &Option<String>, merge: bool) -> bool {
    merge && has_note(target) && !has_note(source)
}

impl SyncRow {
    /// The kind and the field of the change: "Update · Progress", "Add · Note", "Keep ·
    /// Word". What only the target has goes unless the sync merges.
    pub fn change(&self, merge: bool) -> (ChangeKind, &'static str) {
        let target_only = if merge {
            ChangeKind::Keep
        } else {
            ChangeKind::Delete
        };
        match &self.item {
            SyncItem::AddHighlight { version, .. } if has_note(&version.note) => {
                (ChangeKind::Add, ryn_text::text!("sync-item-note"))
            }
            SyncItem::AddHighlight { .. } => {
                (ChangeKind::Add, ryn_text::text!("sync-item-highlight"))
            }
            SyncItem::UpdateHighlight { from, to, .. }
                if keeps_note(&from.note, &to.note, merge) =>
            {
                match self.action(merge) {
                    SyncAction::Keep => (ChangeKind::Keep, ryn_text::text!("sync-item-note")),
                    _ => (ChangeKind::Update, ryn_text::text!("sync-item-colour")),
                }
            }
            SyncItem::UpdateHighlight { from, to, .. } if from.note != to.note => {
                match (has_note(&from.note), has_note(&to.note)) {
                    (false, _) => (ChangeKind::Add, ryn_text::text!("sync-item-note")),
                    (true, false) => (ChangeKind::Delete, ryn_text::text!("sync-item-note")),
                    (true, true) => (ChangeKind::Update, ryn_text::text!("sync-item-note")),
                }
            }
            SyncItem::UpdateHighlight { .. } => {
                (ChangeKind::Update, ryn_text::text!("sync-item-colour"))
            }
            SyncItem::UpdateHighlightDate { .. } => {
                (ChangeKind::Update, ryn_text::text!("sync-item-date"))
            }
            SyncItem::TargetOnlyHighlight { .. } => {
                (target_only, ryn_text::text!("sync-item-highlight"))
            }
            SyncItem::AddWord { .. } => (ChangeKind::Add, ryn_text::text!("sync-item-word")),
            SyncItem::UpdateWord { .. } => (ChangeKind::Update, ryn_text::text!("sync-item-word")),
            SyncItem::TargetOnlyWord { .. } => (target_only, ryn_text::text!("sync-item-word")),
            SyncItem::AddShelf { .. } => (ChangeKind::Add, ryn_text::text!("sync-item-shelf")),
            SyncItem::TargetOnlyShelf { .. } => (target_only, ryn_text::text!("sync-item-shelf")),
            SyncItem::Field {
                field, from: None, ..
            } => (ChangeKind::Add, field.label()),
            SyncItem::Field { field, .. } => (ChangeKind::Update, field.label()),
        }
    }

    /// True if the review ticks the row when it opens. A row whose target is newer, and
    /// progress or time read that moves the device back, start unticked.
    pub fn ticked_by_default(&self) -> bool {
        !self.target_newer && !self.moves_back
    }

    /// What the row does when the preview merges (`merge`) or replaces highlights.
    pub fn action(&self, merge: bool) -> SyncAction {
        match &self.item {
            // Only the note differs.
            SyncItem::UpdateHighlight {
                from,
                to,
                new_words: false,
                ..
            } if from.color == to.color && keeps_note(&from.note, &to.note, merge) => {
                SyncAction::Keep
            }
            SyncItem::AddHighlight { .. }
            | SyncItem::AddWord { .. }
            | SyncItem::AddShelf { .. } => SyncAction::Add,
            SyncItem::UpdateHighlight { .. }
            | SyncItem::UpdateHighlightDate { .. }
            | SyncItem::UpdateWord { .. } => SyncAction::Update,
            SyncItem::TargetOnlyHighlight { .. }
            | SyncItem::TargetOnlyWord { .. }
            | SyncItem::TargetOnlyShelf { .. }
                if merge =>
            {
                SyncAction::Keep
            }
            SyncItem::TargetOnlyHighlight { .. }
            | SyncItem::TargetOnlyWord { .. }
            | SyncItem::TargetOnlyShelf { .. } => SyncAction::Delete,
            SyncItem::Field { .. } => SyncAction::Set,
        }
    }
}

/// Every change that a device sync makes, before it makes any. The backend keeps the
/// plan under `id` until the sync is applied or another preview replaces it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncPreview {
    pub id: u64,
    pub direction: SyncDirection,
    pub device_name: String,
    pub rows: Vec<SyncRow>,
    /// What the sync cannot do, for example a highlight that has no place in the book on
    /// the device.
    pub notes: Vec<String>,
    /// The terms of My Words that the sync leaves out, with the reason.
    #[serde(default)]
    pub left_out: Vec<LeftOutWord>,
    /// Everything that the sync leaves out, with the reason, for the "Left out" rows of
    /// the review: words, books, and highlights. `notes` and `left_out` hold the same
    /// facts as text.
    #[serde(default)]
    pub left_out_rows: Vec<LeftOutRow>,
    /// The books with a highlight or a note on the device that this sync cannot bring to the
    /// library: it does not read, can be of another book of the same title, or is too long.
    /// `notes` and `left_out_rows` tell the user. An action that replaces or removes the
    /// copy on the device after the sync stops for these books.
    #[serde(default)]
    pub unread_highlights: Vec<BookId>,
    /// What the user must do on the device for the changes to show, if anything: a
    /// classic Kindle loads collections only at its next restart.
    #[serde(default)]
    pub notice: Option<SyncNotice>,
}

impl SyncPreview {
    /// The notice of the review (the restart of a Kindle), while a collection row is a
    /// change: a collection that merging keeps writes nothing.
    pub fn notice_while(&self, merge: bool) -> Option<&SyncNotice> {
        let writes = self.rows.iter().any(|r| {
            matches!(
                r.item,
                SyncItem::AddShelf { .. } | SyncItem::TargetOnlyShelf { .. }
            ) && r.action(merge) != SyncAction::Keep
        });
        self.notice.as_ref().filter(|_| writes)
    }

    /// The books whose progress the rows that `ticked` names bring forward from the
    /// device, in the order of the review. Only Device → Readwyn brings progress forward.
    pub fn forward_books(&self, ticked: impl Fn(u32) -> bool) -> Vec<String> {
        if self.direction != SyncDirection::FromDevice {
            return Vec::new();
        }
        let mut books: Vec<String> = Vec::new();
        for row in &self.rows {
            if row.device_ahead && ticked(row.id) && !books.contains(&row.book_title) {
                books.push(row.book_title.clone());
            }
        }
        books
    }
}

/// A term of My Words that a sync leaves out: its book is not on both sides.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeftOutWord {
    pub word: String,
    /// For example "Its book, “Klara and the Sun”, is not in this library."
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SyncChoices {
    /// "Merge highlights, notes and words". On by default.
    pub merge: bool,
    pub unchecked: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SyncReport {
    pub highlights_added: u32,
    pub highlights_updated: u32,
    pub highlights_deleted: u32,
    /// Terms of My Words added to, changed on, and deleted from the target.
    #[serde(default)]
    pub words_added: u32,
    #[serde(default)]
    pub words_updated: u32,
    #[serde(default)]
    pub words_deleted: u32,
    /// Books put in and taken out of shelves (collections on a device) on the target.
    #[serde(default)]
    pub shelves_added: u32,
    #[serde(default)]
    pub shelves_removed: u32,
    pub values_set: u32,
    /// Highlights whose surrounding text the sync captured.
    pub contexts_captured: u32,
    /// The copy of the device database from before the write, if the sync wrote to the
    /// device.
    pub backup: Option<PathBuf>,
    /// One sentence for the toast after the sync, if the user must do something on the
    /// device: "Restart the Kindle to see the collections."
    #[serde(default)]
    pub notice: Option<String>,
}
