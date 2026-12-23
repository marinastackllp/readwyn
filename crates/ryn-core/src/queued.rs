//! The changes that a Mac queued while this server could not be reached.
//!
//! The client sends each change of its queue with the unique ID of its line, the mark. When the
//! answer of a change is lost (the connection drops after the server applied it), the change stays
//! in the queue of the client and goes again with the same mark. The server keeps the marks of the
//! queued changes that it applied last for each Mac, so the change that goes again changes nothing:
//! not a note, a colour, a place, a status, a bookmark, or a word that changed since on another
//! Mac. This holds also when the client queued another change in front of the change that goes
//! again, for example the close of a reading in front of a page turn whose online answer was lost:
//! the queue function of a page turn queues the close first (`Offline::queue_position`). A change
//! that the server refused leaves no mark. The marks are in `Queue marks/` of the app folder.

use std::io::Write;
use std::path::PathBuf;

use ryn_api::calls::*;
use ryn_api::{ApiResult, Queued};

use crate::Core;
use crate::reading::{set_app_status, set_progress};
use crate::reading_time::SessionOwner;

/// How many marks the server keeps for each Mac: the marks of the queued changes that it
/// applied last. A change goes again only after its answer was lost. The flush of the
/// client sends the queue in its order, stops at the first change that does not reach the
/// server, and removes the sent changes from its queue at most 64 changes after it sent
/// them. So the marks of the changes that can go again are among the kept marks.
const KEPT_MARKS: usize = 512;

/// Serializes the sends of queued changes: the check of the mark, the change, and the
/// write of the mark go together.
#[derive(Default)]
pub(crate) struct QueueMarks(parking_lot::Mutex<()>);

impl Core {
    /// Applies the queued change `change` of `owner` once: if `mark` is the mark of a
    /// queued change of `owner` that this server applied (one of its last
    /// [`KEPT_MARKS`]), nothing changes. An empty mark (a line of the queue without one)
    /// applies the change each time.
    pub fn send_queued_for(
        &self,
        owner: &SessionOwner,
        mark: &str,
        change: &Queued,
    ) -> ApiResult<()> {
        let _one = self.queue_marks.0.lock();
        let file = self.queue_mark_file(owner);
        let kept = match std::fs::read_to_string(&file) {
            Ok(text) => text,
            // A missing file holds no mark yet. A file that is not text is damaged, and
            // holds no mark either.
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::NotFound | std::io::ErrorKind::InvalidData
                ) =>
            {
                String::new()
            }
            // A fault of the computer stops the change before it applies: the marks are
            // not known, so the change could apply again.
            Err(error) => return Err(crate::config::io_error(&file, error)),
        };
        if !mark.is_empty() && kept.lines().any(|line| line == mark) {
            return Ok(());
        }
        if !mark.is_empty()
            && let Some(folder) = file.parent()
        {
            // The folder of the marks is made before the change applies: a fault of the
            // folder stops the change before it changes anything. The app folder is never
            // made again (`docs/information/storage.md`, "Handle a fault").
            crate::config::make_folder(folder)?;
        }
        self.apply_queued(owner, change)?;
        if !mark.is_empty() {
            // A write without a sync survives a stop of the app. If it fails, the change
            // stays applied, and only a change whose answer is lost too goes again: an
            // error here would send the change again and apply it again.
            let _ = keep_mark(&file, &kept, mark);
        }
        Ok(())
    }

    /// The file of the marks of the queued changes of `owner`: a name from the hash of
    /// the Mac ID, so the ID of another Mac names no path.
    fn queue_mark_file(&self, owner: &SessionOwner) -> PathBuf {
        let name = match owner {
            // Not UI text: the name of a file.
            SessionOwner::ThisMac => "this-mac".to_owned(),
            SessionOwner::Mac(id) => ryn_hash::sha256_hex(id.as_bytes())[..32].to_owned(),
        };
        self.paths.queue_marks_folder().join(name)
    }

    /// Applies `change` with the call of its kind, for the reading sessions of `owner`.
    fn apply_queued(&self, owner: &SessionOwner, change: &Queued) -> ApiResult<()> {
        match change {
            // A page turn, a progress, and a status keep their time: the server keeps a
            // newer place (`reading::has_newer_place`).
            Queued::Position {
                library,
                book,
                position,
                at,
            } => self.set_reading_position_at(owner, library, *book, position, *at),
            Queued::Progress {
                library,
                book,
                percent,
                at,
            } => self.with_store(library, |store| set_progress(store, *book, *percent, *at)),
            Queued::Status {
                library,
                book,
                status,
                at,
            } => self.with_store(library, |store| set_app_status(store, *book, *status, *at)),
            Queued::Highlight {
                library,
                book,
                annotation,
                ..
            } => self.restore_highlight(library, *book, annotation),
            Queued::Update {
                library,
                book,
                id,
                change,
            } => self.update_highlight(library, *book, id, change),
            Queued::Delete { library, book, id } => self.delete_highlight(library, *book, id),
            Queued::Bookmark {
                library,
                book,
                bookmark,
            } => self.put_bookmark(library, *book, bookmark),
            Queued::BookmarkRemoved { library, book, id } => {
                self.remove_bookmark(library, *book, id)
            }
            Queued::Word {
                term,
                library,
                book,
            } => self.save_word(term, library, *book),
            Queued::Close { library, book } => self.close_reader_for(owner, library, *book),
        }
    }
}

/// Adds `mark` to the marks of one Mac in `file`, whose text is `kept`: one mark on each
/// line. The file is appended to, and rewritten with the last [`KEPT_MARKS`] marks when it
/// holds twice as many, or when its last mark has no line end (an append that a stop cut).
fn keep_mark(file: &std::path::Path, kept: &str, mark: &str) -> std::io::Result<()> {
    let lines: Vec<&str> = kept.lines().filter(|line| !line.is_empty()).collect();
    if (kept.is_empty() || kept.ends_with('\n')) && lines.len() < 2 * KEPT_MARKS {
        let mut out = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(file)?;
        return out.write_all(format!("{mark}\n").as_bytes());
    }
    let from = (lines.len() + 1).saturating_sub(KEPT_MARKS);
    let mut text = String::new();
    for line in lines.iter().skip(from).copied().chain([mark]) {
        text.push_str(line);
        text.push('\n');
    }
    // The rewrite replaces the file in one step (`ryn_api::fs_temp::replace`): a stop in
    // the middle leaves the old marks, never a part of them.
    ryn_api::fs_temp::replace(file, text.as_bytes())
}
