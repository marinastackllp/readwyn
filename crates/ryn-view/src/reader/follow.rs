use ryn_api::{Annotation, ApiResult, Backend, BookDetail, Bookmark};

use super::highlights::is_pending;
use super::model::ReaderModel;
use crate::book::BookTarget;
use crate::comic::state::ComicState;
use crate::server::SeenVersion;

#[derive(Debug, Clone, Default)]
pub struct Follow {
    version: Option<u64>,
    annotations: Option<Vec<Annotation>>,
    reading: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FollowRequest {
    pub target: BookTarget,
    version: u64,
    bookmarks: Vec<Bookmark>,
}

pub fn read_followed(backend: &dyn Backend, request: &FollowRequest) -> ApiResult<BookDetail> {
    backend.book(&request.target.library, request.target.book)
}

impl Follow {
    fn begin(
        &mut self,
        target: Option<BookTarget>,
        (library, version): &SeenVersion,
        bookmarks: &[Bookmark],
    ) -> Option<FollowRequest> {
        let target = target.filter(|target| library.as_ref() == Some(&target.library))?;
        if self.reading || self.version == Some(*version) {
            return None;
        }
        self.reading = true;
        Some(FollowRequest {
            target,
            version: *version,
            bookmarks: bookmarks.to_vec(),
        })
    }

    fn end(
        &mut self,
        request: &FollowRequest,
        reply: ApiResult<BookDetail>,
        bookmarks: &[Bookmark],
        storing: bool,
    ) -> Option<BookDetail> {
        self.reading = false;
        // The reply can be older than a change that the user made in the reader since the request.
        let detail = reply
            .ok()
            .filter(|_| !storing && bookmarks == request.bookmarks)?;
        self.version = Some(request.version);
        Some(detail)
    }

    pub fn ask_again(&mut self) {
        self.version = None;
        self.annotations = None;
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Followed {
    pub chapters_behind: Vec<u32>,
    /// `None`: the highlights are the same.
    pub detail: Option<BookDetail>,
}

impl ReaderModel {
    pub fn begin_follow(&mut self, seen: &SeenVersion) -> Option<FollowRequest> {
        let target = self.highlight_target();
        self.follow.begin(target, seen, &self.doc.book.bookmarks)
    }

    pub fn apply_follow(
        &mut self,
        request: &FollowRequest,
        reply: ApiResult<BookDetail>,
    ) -> Option<Followed> {
        let storing = self.marks.bookmark_busy
            || !self.marks.pending.is_empty()
            || self.highlight_target().as_ref() != Some(&request.target);
        let bookmarks = &self.doc.book.bookmarks;
        let mut detail = self.follow.end(request, reply, bookmarks, storing)?;
        self.doc
            .book
            .set_bookmarks(std::mem::take(&mut detail.bookmarks));
        if self.follow.annotations.as_ref() == Some(&detail.annotations) {
            return Some(Followed {
                chapters_behind: Vec::new(),
                detail: None,
            });
        }
        self.follow.annotations = Some(detail.annotations.clone());
        Some(Followed {
            chapters_behind: self.chapters_behind(&detail.annotations),
            detail: Some(detail),
        })
    }

    /// A chapter that loads now can have the highlights from before the change.
    fn chapters_behind(&self, annotations: &[Annotation]) -> Vec<u32> {
        let held = self.pages.chapters.iter();
        let mut behind: Vec<u32> = held
            .filter(|(_, chapter)| {
                let mut shown = chapter.highlights.iter().filter(|h| !is_pending(&h.id));
                shown.any(|h| {
                    !annotations
                        .iter()
                        .any(|a| a.id == h.id && a.color == h.color && a.note == h.note)
                })
            })
            .map(|(chapter, _)| *chapter)
            .chain(self.pages.loading.iter().copied())
            .collect();
        let missing = annotations
            .iter()
            .filter(|a| self.chapter_of_highlight(&a.id).is_none())
            .filter_map(|a| self.highlight_place(a))
            .map(|(chapter, _)| chapter);
        behind.extend(missing.filter(|c| self.pages.chapters.contains_key(c)));
        behind.sort_unstable();
        behind.dedup();
        behind
    }
}

impl ComicState {
    pub fn begin_follow(&mut self, seen: &SeenVersion) -> Option<FollowRequest> {
        let target = self.follow_target();
        self.follow.begin(target, seen, &self.comic.bookmarks)
    }

    fn follow_target(&self) -> Option<BookTarget> {
        Some(BookTarget {
            library: self.source.library()?.clone(),
            book: self.comic.book,
        })
    }

    pub fn apply_follow(&mut self, request: &FollowRequest, reply: ApiResult<BookDetail>) {
        let storing = self.marks.busy || self.follow_target().as_ref() != Some(&request.target);
        let bookmarks = &self.comic.bookmarks;
        let Some(detail) = self.follow.end(request, reply, bookmarks, storing) else {
            return;
        };
        self.comic.set_bookmarks(detail.bookmarks);
        if self.marks.open && self.comic.bookmarks != request.bookmarks {
            self.asked.clear();
        }
    }
}
