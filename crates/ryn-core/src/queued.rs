//! If the answer of a queued change is lost, the client sends the change again with the same mark.
//! The kept marks stop a second apply, which could undo a later change of another Mac.

use std::io::Write;
use std::path::PathBuf;

use ryn_api::calls::*;
use ryn_api::{ApiResult, Queued};

use crate::Core;
use crate::reading::{set_app_status, set_progress};
use crate::reading_time::SessionOwner;

/// The client removes sent changes from its queue at most 64 changes after it sent them, so the
/// marks of all changes that can go again are kept.
const KEPT_MARKS: usize = 512;

#[derive(Default)]
pub(crate) struct QueueMarks(parking_lot::Mutex<()>);

impl Core {
    pub fn send_queued_for(
        &self,
        owner: &SessionOwner,
        mark: &str,
        change: &Queued,
    ) -> ApiResult<Option<String>> {
        let _one = self.queue_marks.0.lock();
        let file = self.queue_mark_file(owner);
        let kept = match std::fs::read_to_string(&file) {
            Ok(text) => text,
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::NotFound | std::io::ErrorKind::InvalidData
                ) =>
            {
                String::new()
            }
            // The marks are not known, so the change could apply again.
            Err(error) => return Err(crate::config::io_error(&file, error)),
        };
        if !mark.is_empty() && kept.lines().any(|line| line == mark) {
            return Ok(None);
        }
        if !mark.is_empty()
            && let Some(folder) = file.parent()
        {
            // Before the change applies: a fault of the folder must stop the change.
            crate::config::make_folder(folder)?;
        }
        let note_before = self.apply_queued(owner, change)?;
        if !mark.is_empty() {
            // An error here would send the change again and apply it again.
            let _ = keep_mark(&file, &kept, mark);
        }
        Ok(note_before)
    }

    /// A hash, so that the ID of another Mac names no path.
    fn queue_mark_file(&self, owner: &SessionOwner) -> PathBuf {
        let name = match owner {
            // Not UI text: the name of a file.
            SessionOwner::ThisMac => "this-mac".to_owned(),
            SessionOwner::Mac(id) => ryn_hash::sha256_hex(id.as_bytes())[..32].to_owned(),
        };
        self.paths.queue_marks_folder().join(name)
    }

    fn apply_queued(&self, owner: &SessionOwner, change: &Queued) -> ApiResult<Option<String>> {
        match change {
            Queued::Update {
                library,
                book,
                id,
                change,
            } => return self.update_highlight(library, *book, id, change),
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
            } => self.as_reading().put_highlight(library, *book, annotation),
            Queued::Delete { library, book, id } => self.delete_highlight(library, *book, id),
            Queued::Bookmark {
                library,
                book,
                bookmark,
            } => self.put_bookmark(library, *book, bookmark),
            Queued::BookmarkRemoved { library, book, id } => {
                self.remove_bookmark(library, *book, id)
            }
            Queued::Word { term, at, .. } => {
                let (library, book) = change.book();
                self.as_words().save_term(term, library, book, *at)
            }
            Queued::Close { library, book } => self.close_reader_for(owner, library, *book),
        }?;
        Ok(None)
    }
}

/// A last mark without a line end is an append that a stop cut.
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
    ryn_api::fs_temp::replace(file, text.as_bytes())
}
