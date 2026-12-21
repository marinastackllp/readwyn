//! A paired Mac at the Read level can send `Call::SetReadingPosition` with a chapter that
//! the book does not have and that is megabytes long. A position whose chapter is not a
//! chapter of the book is not stored, and the append-only log does not grow by the size
//! of the string.

#[path = "../support/mod.rs"]
mod support;

use std::path::Path;

use ryn_api::calls::*;
use ryn_api::{BookId, ReadingPosition};
use support::Env;

const PIRANESI: BookId = BookId(7);

fn log_bytes(data_folder: &Path) -> u64 {
    let mut total = 0;
    let mut stack = vec![data_folder.join("log")];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else {
                total += std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
            }
        }
    }
    total
}

#[test]
fn sec_reading_position_with_an_unknown_huge_chapter_is_not_logged() {
    let env = Env::new();
    let lib = env.imported();
    let data = env.core.libraries().unwrap()[0].data_folder.clone();

    let huge = 4usize << 20;
    let chapter = format!("no-such-chapter-{}", "A".repeat(huge));
    let bogus = ReadingPosition {
        chapter: chapter.clone(),
        offset: 1,
    };

    let before = log_bytes(&data);
    // The call may reject the position (the safe answer) or accept it; both are read
    // from the state below.
    let _ = env.core.set_reading_position(&lib, PIRANESI, &bogus);
    let after = log_bytes(&data);

    let grew = after.saturating_sub(before);
    assert!(
        grew < (huge as u64) / 4,
        "the log grew by {grew} bytes for one reading position with an unknown chapter of \
         {huge} bytes: the position was written without a check or a size limit"
    );

    let stored = env.core.open_reader(&lib, PIRANESI).unwrap().position;
    assert!(
        stored.as_ref().map(|p| p.chapter.len()) != Some(chapter.len()),
        "the reader gives back the stored position with the unknown chapter of {} bytes",
        chapter.len()
    );
}
