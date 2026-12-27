use std::collections::HashMap;
use std::time::{Duration, Instant};

use ryn_api::{BookEntry, BookSourceCover, FileHash, SourceFile};

/// The server takes 100 requests in 10 seconds from one computer.
const AT_ONCE: usize = 6;
/// Longer than the pause of the calls after an answer "too many requests".
pub const COVER_AGAIN: Duration = Duration::from_secs(15);
const TRIES: u32 = 3;

#[derive(Debug, Clone)]
enum Cover {
    Loading { tries: u32 },
    Shown(BookSourceCover),
    Failed { tries: u32, at: Instant },
}

/// The covers of the tiles that the window drew. The key is the file, because a corrected book has
/// another cover.
#[derive(Debug, Clone, Default)]
pub struct SourceCovers {
    covers: HashMap<FileHash, Cover>,
}

impl SourceCovers {
    pub fn shown(&self, entry: &BookEntry) -> Option<&BookSourceCover> {
        match self.covers.get(&entry.cover.sha256)? {
            Cover::Shown(cover) => Some(cover),
            _ => None,
        }
    }

    fn due(&self, file: &FileHash, now: Instant) -> Option<u32> {
        match self.covers.get(file) {
            None => Some(0),
            Some(Cover::Failed { tries, at })
                if *tries < TRIES && now.saturating_duration_since(*at) >= COVER_AGAIN =>
            {
                Some(*tries)
            }
            Some(_) => None,
        }
    }

    /// The covers to load now, of the books that the window draws, in their order.
    pub fn requests<'a>(
        &mut self,
        drawn: impl IntoIterator<Item = &'a BookEntry>,
        now: Instant,
    ) -> Vec<SourceFile> {
        let loads = |cover: &&Cover| matches!(cover, Cover::Loading { .. });
        let mut free = AT_ONCE.saturating_sub(self.covers.values().filter(loads).count());
        let mut files = Vec::new();
        for entry in drawn {
            if free == 0 {
                break;
            }
            let file = &entry.cover;
            if let Some(tries) = self.due(&file.sha256, now) {
                self.covers
                    .insert(file.sha256.clone(), Cover::Loading { tries: tries + 1 });
                files.push(file.clone());
                free -= 1;
            }
        }
        files
    }

    pub fn apply(&mut self, file: &FileHash, cover: Option<BookSourceCover>, now: Instant) {
        let tries = match self.covers.get(file) {
            Some(Cover::Loading { tries }) => *tries,
            _ => 1,
        };
        let cover = match cover {
            Some(cover) => Cover::Shown(cover),
            None => Cover::Failed { tries, at: now },
        };
        self.covers.insert(file.clone(), cover);
    }

    /// When a cover of these books is due again.
    pub fn next_try<'a>(
        &self,
        drawn: impl IntoIterator<Item = &'a BookEntry>,
        now: Instant,
    ) -> Option<Duration> {
        drawn
            .into_iter()
            .filter_map(|entry| match self.covers.get(&entry.cover.sha256)? {
                Cover::Failed { tries, at } if *tries < TRIES => {
                    Some(COVER_AGAIN.saturating_sub(now.saturating_duration_since(*at)))
                }
                _ => None,
            })
            .min()
    }

    pub(super) fn forget_failures(&mut self) {
        self.covers
            .retain(|_, cover| !matches!(cover, Cover::Failed { .. }));
    }
}

#[cfg(test)]
#[path = "covers_tests.rs"]
mod tests;
