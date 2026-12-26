//! The library can join a sent note to one that the user did not see. Before a page shows that, the
//! user can change the text again.

use std::collections::HashMap;

use parking_lot::Mutex;
use ryn_api::{BookId, LibraryId, Queued, join_notes};

struct SentNote {
    text: Option<String>,
    /// The note that the user did not see.
    above: String,
    now: Option<String>,
}

#[derive(Default)]
pub(crate) struct SentNotes(Mutex<HashMap<(LibraryId, BookId, String), SentNote>>);

impl SentNotes {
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
        let (sent, key) = (self.0.lock(), (library.clone(), *book, id.clone()));
        if let (Some(text), Some(sent)) = (&change.note, sent.get(&key))
            && let Some(now) = &sent.now
            && change.replaces.contains(&sent.text)
            && !change.replaces.contains(&sent.now)
        {
            let note = join_notes(Some(&sent.above), text.as_deref());
            change.joined.push((now.clone(), note));
        }
    }

    /// `before`: the note that the library had.
    pub(crate) fn keep(&self, change: &Queued, before: &Option<String>) {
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
        let mut notes = self.0.lock();
        let key = (library.clone(), *book, id.clone());
        let followed = notes
            .remove(&key)
            .filter(|sent| sent.now == *before && change.replaces.contains(&sent.text));
        let is_known = |left: &String| Some(left) == before.as_ref();
        let above = if change.replaces.contains(before) {
            None
        } else if let Some(sent) = followed {
            Some(sent.above)
        } else if change.joined.iter().any(|(left, _)| is_known(left)) {
            // The page knows both texts.
            None
        } else {
            before.clone()
        };
        if let Some(above) = above {
            let sent = SentNote {
                text: text.clone(),
                above,
                now: change.note_after(before.clone()),
            };
            notes.insert(key, sent);
        }
    }
}
