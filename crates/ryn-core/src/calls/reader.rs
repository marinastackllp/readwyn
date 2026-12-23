//! The area trait `ReaderCalls` of [`ryn_api::Backend`] for [`Core`].

use crate::*;

impl ReaderCalls for Core {
    fn open_position(
        &self,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<Option<ryn_api::ReadingPosition>> {
        self.as_reading().open_place_of(library, book)
    }

    fn reader_book(&self, library: &LibraryId, book: BookId) -> ApiResult<ReaderBook> {
        self.as_reading().reader_book_of(library, book)
    }

    fn comic_book(&self, library: &LibraryId, book: BookId) -> ApiResult<ryn_api::ComicBook> {
        self.as_reading().comic_book_of(library, book)
    }

    fn add_bookmark(
        &self,
        library: &LibraryId,
        book: BookId,
        position: &ryn_api::ReadingPosition,
    ) -> ApiResult<ryn_api::Bookmark> {
        self.as_reading().make_bookmark(library, book, position)
    }

    fn put_bookmark(
        &self,
        library: &LibraryId,
        book: BookId,
        bookmark: &ryn_api::Bookmark,
    ) -> ApiResult<()> {
        self.as_reading().keep_bookmark(library, book, bookmark)
    }

    fn remove_bookmark(&self, library: &LibraryId, book: BookId, id: &str) -> ApiResult<()> {
        self.as_reading().drop_bookmark(library, book, id)
    }

    fn open_reader(&self, library: &LibraryId, book: BookId) -> ApiResult<ReaderBook> {
        self.open_reader_for(&reading_time::SessionOwner::ThisMac, library, book, false)
    }

    fn open_reader_privately(&self, library: &LibraryId, book: BookId) -> ApiResult<ReaderBook> {
        self.open_reader_for(&reading_time::SessionOwner::ThisMac, library, book, true)
    }

    fn reader_chapter(
        &self,
        library: &LibraryId,
        book: BookId,
        index: u32,
    ) -> ApiResult<RenderChapter> {
        self.as_reading().render_chapter(library, book, index)
    }

    fn open_comic(&self, library: &LibraryId, book: BookId) -> ApiResult<ryn_api::ComicBook> {
        self.open_comic_for(&reading_time::SessionOwner::ThisMac, library, book, false)
    }

    fn open_comic_privately(
        &self,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<ryn_api::ComicBook> {
        self.open_comic_for(&reading_time::SessionOwner::ThisMac, library, book, true)
    }

    fn comic_page(&self, library: &LibraryId, book: BookId, index: u32) -> ApiResult<PathBuf> {
        self.as_reading().comic_page_file(library, book, index)
    }

    fn open_file(
        &self,
        path: &Path,
        current: Option<&LibraryId>,
    ) -> ApiResult<ryn_api::FileOpening> {
        self.open_file_in(self, path, current)
    }

    fn file_chapter(&self, file: ryn_api::FileId, index: u32) -> ApiResult<RenderChapter> {
        self.as_reading().file_chapter_of(file, index)
    }

    fn file_page(&self, file: ryn_api::FileId, index: u32) -> ApiResult<PathBuf> {
        self.as_reading().file_page_of(file, index)
    }

    fn search_file(&self, file: ryn_api::FileId, query: &str) -> ApiResult<ryn_api::BookSearch> {
        self.as_reading().search_file_of(file, query)
    }

    fn file_contexts(
        &self,
        file: ryn_api::FileId,
        matches: &[ryn_api::BookMatch],
    ) -> ApiResult<Vec<ryn_api::MatchContext>> {
        self.as_reading().file_contexts_of(file, matches)
    }

    fn close_file(&self, file: ryn_api::FileId) -> ApiResult<()> {
        self.as_reading().close_file_of(file);
        Ok(())
    }

    fn reader_page_starts(
        &self,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<Option<ryn_api::PageStarts>> {
        self.library(library)?;
        let path = page_starts::file(&self.paths.cache_root, library, book);
        Ok(page_starts::read(&path))
    }

    fn set_reader_page_starts(
        &self,
        library: &LibraryId,
        book: BookId,
        starts: &ryn_api::PageStarts,
    ) -> ApiResult<()> {
        self.library(library)?;
        let path = page_starts::file(&self.paths.cache_root, library, book);
        page_starts::write(&path, starts)
    }

    fn book_with_file(&self, library: &LibraryId, file: &str) -> ApiResult<Option<BookId>> {
        let Ok(blob) = file.parse::<ryn_store::BlobRef>() else {
            return Ok(None);
        };
        self.with_store(library, |store| {
            store.cache().book_with_blob(&blob).map_err(store_error)
        })
    }

    fn close_reader(&self, library: &LibraryId, book: BookId) -> ApiResult<()> {
        self.close_reader_for(&reading_time::SessionOwner::ThisMac, library, book)
    }

    fn set_reading_position(
        &self,
        library: &LibraryId,
        book: BookId,
        position: &ReadingPosition,
    ) -> ApiResult<()> {
        self.set_reading_position_for(
            &reading_time::SessionOwner::ThisMac,
            library,
            book,
            position,
        )
    }

    fn reading_time_left(
        &self,
        library: &LibraryId,
        book: BookId,
        position: &ReadingPosition,
    ) -> ApiResult<ryn_api::TimeLeft> {
        self.as_reading().time_left(library, book, position)
    }

    fn search_book(
        &self,
        library: &LibraryId,
        book: BookId,
        query: &str,
    ) -> ApiResult<ryn_api::BookSearch> {
        self.as_reading().search_in_book(library, book, query)
    }

    fn match_contexts(
        &self,
        library: &LibraryId,
        book: BookId,
        matches: &[ryn_api::BookMatch],
    ) -> ApiResult<Vec<ryn_api::MatchContext>> {
        self.as_reading().contexts_in_book(library, book, matches)
    }
}
