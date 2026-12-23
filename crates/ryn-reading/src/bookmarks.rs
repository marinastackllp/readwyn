//! Bookmarks of the reader: a place in a book, with what the list of bookmarks shows, or a
//! page of a comic.

use ryn_api::{ApiError, ApiResult, BookId, Bookmark, LibraryId, ReadingPosition};
use ryn_store::Event;
use ryn_text::text;

use ryn_host::store::{append, detail_without_notes, live_book};

use crate::ReadingHost;
use crate::comics::comic_file;
use crate::reader::check_position;

/// The most bytes of the title and of the text of a bookmark. A bookmark that this app
/// makes keeps a line of text; only a bookmark that another Mac sends can have a longer
/// text, and it is refused. A longer title is cut, not refused. Reason: the copy of a book
/// that reads offline makes the title with the same code as the server, and a refused title
/// would lose the bookmark.
const MAX_BOOKMARK_TEXT: usize = 4096;

fn bookmark_event(book: BookId, bookmark: Bookmark) -> Event {
    Event::BookmarkSet {
        book,
        id: bookmark.id,
        chapter: bookmark.position.chapter,
        offset: bookmark.position.offset,
        title: bookmark.title,
        text: bookmark.text,
        created: bookmark.created,
    }
}

impl dyn ReadingHost + '_ {
    pub fn make_bookmark(
        &self,
        library: &LibraryId,
        book: BookId,
        position: &ReadingPosition,
    ) -> ApiResult<Bookmark> {
        check_position(position)?;
        let id = uuid::Uuid::new_v4().hyphenated().to_string();
        let detail = self.with_store(library, |store| self.detail(store, book))?;
        if let Some(file) = comic_file(&detail) {
            let position = self.comic_place(library, file, position)?;
            return self.with_store(library, |store| {
                let bookmark = Bookmark {
                    id,
                    position,
                    title: None,
                    text: String::new(),
                    created: store.now(),
                };
                append(store, vec![bookmark_event(book, bookmark.clone())])?;
                Ok(bookmark)
            });
        }
        let (doc, _) = self.open_doc(library, book)?;
        self.with_store(library, |store| {
            self.detail(store, book)?;
            let bookmark = doc
                .lock()
                .bookmark(position, id.clone(), store.now())
                .ok_or_else(|| {
                    // Not UI text: an error for developers: the reader asks only for a chapter of the book.
                    ApiError::invalid(format!("the book has no chapter {}", position.chapter))
                })?;
            append(store, vec![bookmark_event(book, bookmark.clone())])?;
            Ok(bookmark)
        })
    }

    pub fn keep_bookmark(
        &self,
        library: &LibraryId,
        book: BookId,
        bookmark: &Bookmark,
    ) -> ApiResult<()> {
        check_position(&bookmark.position)?;
        if bookmark.text.len() > MAX_BOOKMARK_TEXT {
            return Err(ApiError::invalid(text!("core-bookmark-too-long")));
        }
        // The title is the whole title of an entry of the table of contents, which can be
        // longer: the copy of a book that reads offline makes such a bookmark. The title
        // is cut, so the bookmark is kept.
        let mut bookmark = bookmark.clone();
        if let Some(title) = bookmark.title.as_mut()
            && title.len() > MAX_BOOKMARK_TEXT
        {
            let mut end = MAX_BOOKMARK_TEXT;
            while !title.is_char_boundary(end) {
                end -= 1;
            }
            title.truncate(end);
        }
        // A bookmark of a book that a merge removed goes to the kept book, to the place of its
        // text there: the kept book can read another file. A bookmark without text keeps its
        // place, because nothing tells if the file is another one. If the kept book does not
        // open, the bookmark goes in as it is.
        let live = self.with_store(library, |store| live_book(store, book))?;
        if live != book && !bookmark.text.is_empty() {
            let detail = self.with_store(library, |store| detail_without_notes(store, live))?;
            if comic_file(&detail).is_none()
                && let Ok((doc, _)) = self.open_doc_recent(library, live)
            {
                doc.lock().carry_bookmark(&mut bookmark);
            }
        }
        self.with_store(library, |store| {
            let book = live_book(store, book)?;
            self.detail(store, book)?;
            append(store, vec![bookmark_event(book, bookmark)])
        })
    }

    pub fn drop_bookmark(&self, library: &LibraryId, book: BookId, id: &str) -> ApiResult<()> {
        self.with_store(library, |store| {
            let book = live_book(store, book)?;
            let detail = self.detail(store, book)?;
            if !detail.bookmarks.iter().any(|b| b.id == id) {
                return Ok(());
            }
            append(
                store,
                vec![Event::BookmarkRemoved {
                    book,
                    id: id.to_owned(),
                }],
            )
        })
    }
}
