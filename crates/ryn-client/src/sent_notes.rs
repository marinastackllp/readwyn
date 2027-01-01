//! The library can join a sent note to one that the user did not see. Before a page shows that, the
//! user can change the text again.

use std::collections::HashMap;

use parking_lot::Mutex;
use ryn_api::{ApiResult, BookId, ChangedNote, HighlightChange, LibraryId, Queued, join_notes};

use crate::offline::refuses;

#[derive(Clone)]
struct SentNote {
    text: Option<String>,
    /// The note that the user did not see.
    above: String,
    now: Option<String>,
}

type Of = (LibraryId, BookId, String);

#[derive(Default)]
pub(crate) struct SentNotes {
    sent: Mutex<HashMap<Of, SentNote>>,
    refused: Mutex<HashMap<Of, HighlightChange>>,
    /// For `settle_taken`.
    taken: Mutex<Vec<Queued>>,
}

impl SentNotes {
    pub(crate) fn copy(&self) -> Self {
        Self {
            sent: Mutex::new(self.sent.lock().clone()),
            refused: Mutex::new(self.refused.lock().clone()),
            taken: Mutex::default(),
        }
    }

    /// Each change of a note goes through here, in the library and in a copy of it: the two then
    /// join the same texts.
    pub(crate) fn make<T>(
        &self,
        change: &Queued,
        make: impl FnOnce(&Queued) -> ApiResult<(T, ChangedNote)>,
    ) -> ApiResult<(T, ChangedNote)> {
        let mut change = change.clone();
        self.follow(&mut change);
        let made = make(&change);
        match (&made, change) {
            (Ok((_, note)), change) => {
                self.keep(&change, note);
                if matches!(&change, Queued::Update { change, .. } if change.note.is_some()) {
                    self.taken.lock().push(change);
                }
            }
            (
                Err(error),
                Queued::Update {
                    library,
                    book,
                    id,
                    change,
                },
            ) if change.note.is_some() && refuses(error) => {
                self.refused.lock().insert((library, book, id), change);
            }
            _ => {}
        }
        made
    }

    /// Gives `settle` each note that the library took, until `settle` gives `Ok`.
    pub(crate) fn settle_taken(
        &self,
        settle: impl FnOnce(&[Queued]) -> ApiResult<()>,
    ) -> ApiResult<()> {
        let mut taken = self.taken.lock();
        if !taken.is_empty() {
            settle(&taken)?;
            taken.clear();
        }
        Ok(())
    }

    /// The later text takes the place of the sent one, and does not go below it.
    pub(crate) fn follow(&self, change: &mut Queued) {
        let Queued::Update {
            library,
            book,
            id,
            change,
        } = change
        else {
            return;
        };
        let key = (library.clone(), *book, id.clone());
        if let Some(refused) = self.refused.lock().get(&key)
            && let Some(text) = &refused.note
            && change.replaces.contains(text)
        {
            change.replaces.extend(refused.replaces.iter().cloned());
        }
        let sent = self.sent.lock();
        if let (Some(text), Some(sent)) = (&change.note, sent.get(&key))
            && let Some(now) = &sent.now
            && change.replaces.contains(&sent.text)
            && !change.replaces.contains(&sent.now)
        {
            let note = join_notes(Some(&sent.above), text.as_deref());
            change.joined.push((now.clone(), note));
        }
    }

    fn keep(&self, change: &Queued, note: &ChangedNote) {
        let Queued::Update {
            library,
            book,
            id,
            change,
        } = change
        else {
            return;
        };
        let Some(text) = &change.note else { return };
        let key = (library.clone(), *book, id.clone());
        self.refused.lock().remove(&key);
        let mut notes = self.sent.lock();
        notes.remove(&key);
        if let Some(above) = note.above(text.as_deref(), &change.replaces) {
            let sent = SentNote {
                text: text.clone(),
                above,
                now: note.now.clone(),
            };
            notes.insert(key, sent);
        }
    }
}
