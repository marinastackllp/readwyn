use std::collections::HashSet;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{BookId, HighlightColor, LeftOutRow, SyncNotice, Timestamp};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SyncDirection {
    FromDevice,
    ToDevice,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SyncField {
    Status,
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

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct HighlightVersion {
    pub note: Option<String>,
    pub color: HighlightColor,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SyncItem {
    AddHighlight {
        text: String,
        version: HighlightVersion,
    },
    UpdateHighlight {
        text: String,
        from: HighlightVersion,
        to: HighlightVersion,
        #[serde(default)]
        new_words: bool,
    },
    UpdateHighlightDate {
        text: String,
        from: Option<Timestamp>,
        to: Timestamp,
    },
    TargetOnlyHighlight {
        text: String,
        version: HighlightVersion,
    },
    AddWord {
        word: String,
    },
    UpdateWord {
        word: String,
        from: Timestamp,
        to: Timestamp,
    },
    TargetOnlyWord {
        word: String,
    },
    AddShelf {
        shelf: String,
    },
    TargetOnlyShelf {
        shelf: String,
    },
    Field {
        field: SyncField,
        from: Option<String>,
        to: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SyncAction {
    Add,
    Update,
    Delete,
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncRow {
    pub id: u32,
    pub book: BookId,
    pub book_title: String,
    pub item: SyncItem,
    pub target_newer: bool,
    #[serde(default)]
    pub target_modified: Option<Timestamp>,
    #[serde(default)]
    pub moves_back: bool,
    #[serde(default)]
    pub device_ahead: bool,
}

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

pub fn keeps_note(target: &Option<String>, source: &Option<String>, merge: bool) -> bool {
    merge && has_note(target) && !has_note(source)
}

impl SyncRow {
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
            SyncItem::UpdateHighlight { .. } if self.action(merge) == SyncAction::Keep => {
                (ChangeKind::Keep, ryn_text::text!("sync-item-note"))
            }
            SyncItem::UpdateHighlight { from, to, .. }
                if from.note != to.note && !keeps_note(&from.note, &to.note, merge) =>
            {
                match (has_note(&from.note), has_note(&to.note)) {
                    (false, _) => (ChangeKind::Add, ryn_text::text!("sync-item-note")),
                    (true, false) => (ChangeKind::Delete, ryn_text::text!("sync-item-note")),
                    (true, true) => (ChangeKind::Update, ryn_text::text!("sync-item-note")),
                }
            }
            SyncItem::UpdateHighlight {
                new_words: true, ..
            } => (ChangeKind::Update, ryn_text::text!("sync-item-highlight")),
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

    pub fn ticked_by_default(&self) -> bool {
        !self.target_newer && !self.moves_back
    }

    pub fn action(&self, merge: bool) -> SyncAction {
        match &self.item {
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncPreview {
    pub id: u64,
    pub direction: SyncDirection,
    pub device_name: String,
    pub rows: Vec<SyncRow>,
    pub notes: Vec<String>,
    #[serde(default)]
    pub left_out: Vec<LeftOutWord>,
    #[serde(default)]
    pub left_out_rows: Vec<LeftOutRow>,
    /// The books with a highlight on the device that this sync cannot bring to the library. An
    /// action that replaces or removes the copy on the device stops for these books.
    #[serde(default)]
    pub unread_highlights: Vec<BookId>,
    #[serde(default)]
    pub placed_highlights: u32,
    /// A classic Kindle loads collections only at its next restart.
    #[serde(default)]
    pub notice: Option<SyncNotice>,
}

impl SyncPreview {
    pub fn notice_while(&self, merge: bool) -> Option<&SyncNotice> {
        let writes = self.rows.iter().any(|r| {
            matches!(
                r.item,
                SyncItem::AddShelf { .. } | SyncItem::TargetOnlyShelf { .. }
            ) && r.action(merge) != SyncAction::Keep
        });
        self.notice.as_ref().filter(|_| writes)
    }

    pub fn forward_books(&self, ticked: impl Fn(u32) -> bool) -> Vec<String> {
        if self.direction != SyncDirection::FromDevice {
            return Vec::new();
        }
        let ahead = || self.rows.iter().filter(|row| row.device_ahead);
        let left: HashSet<BookId> = ahead()
            .filter(|row| !ticked(row.id))
            .map(|row| row.book)
            .collect();
        let mut books: Vec<String> = Vec::new();
        for row in ahead() {
            if !left.contains(&row.book) && !books.contains(&row.book_title) {
                books.push(row.book_title.clone());
            }
        }
        books
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeftOutWord {
    pub word: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SyncChoices {
    pub merge: bool,
    pub unchecked: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SyncReport {
    pub highlights_added: u32,
    pub highlights_updated: u32,
    pub highlights_deleted: u32,
    #[serde(default)]
    pub words_added: u32,
    #[serde(default)]
    pub words_updated: u32,
    #[serde(default)]
    pub words_deleted: u32,
    #[serde(default)]
    pub shelves_added: u32,
    #[serde(default)]
    pub shelves_removed: u32,
    pub values_set: u32,
    pub contexts_captured: u32,
    pub backup: Option<PathBuf>,
    #[serde(default)]
    pub notice: Option<String>,
}
