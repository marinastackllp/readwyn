//! The area trait `HealthCalls` of [`ryn_api::Backend`] for [`Core`].

use crate::*;

impl HealthCalls for Core {
    fn library_health(&self, library: &LibraryId) -> ApiResult<ryn_api::health::LibraryHealth> {
        self.as_health().library_health_of(library)
    }

    fn health_findings(
        &self,
        library: &LibraryId,
        check: ryn_api::health::Check,
    ) -> ApiResult<ryn_api::health::Findings> {
        self.as_health().health_findings_of(library, check)
    }

    fn start_health_fetch(
        &self,
        library: &LibraryId,
        check: ryn_api::health::Check,
    ) -> ApiResult<ryn_api::Job> {
        self.as_health().start_health_fetch_of(library, check)
    }

    fn start_fetch_details(
        &self,
        library: &LibraryId,
        books: &[BookId],
    ) -> ApiResult<ryn_api::Job> {
        self.as_health().start_fetch_details_of(library, books)
    }

    fn found_details(&self, job: ryn_api::JobId) -> ApiResult<ryn_api::health::FoundDetails> {
        self.as_details().found_details_of(job)
    }

    fn apply_found_details(
        &self,
        job: ryn_api::JobId,
        picks: &[ryn_api::health::FieldPick],
    ) -> ApiResult<u32> {
        self.as_details().apply_found_details_of(job, picks)
    }

    fn check_library_files(&self, library: &LibraryId) -> ApiResult<u32> {
        self.as_health().check_files_of(library)
    }

    fn set_not_duplicates(&self, library: &LibraryId, books: &[BookId]) -> ApiResult<()> {
        self.as_health().set_not_duplicates_of(library, books)
    }

    fn undo_not_duplicates(&self, library: &LibraryId, books: &[BookId]) -> ApiResult<()> {
        self.as_health().undo_not_duplicates_of(library, books)
    }

    fn duplicate_groups(&self, library: &LibraryId, book: BookId) -> ApiResult<Vec<Vec<BookId>>> {
        self.as_health().duplicate_groups_of(library, book)
    }

    fn merge_plan(
        &self,
        library: &LibraryId,
        keep: BookId,
        others: &[BookId],
    ) -> ApiResult<ryn_api::health::MergePlan> {
        self.as_health().merge_plan_of(library, keep, others)
    }

    fn merge_duplicates(
        &self,
        library: &LibraryId,
        merge: &ryn_api::health::BookMerge,
    ) -> ApiResult<()> {
        self.as_health().merge_books_of(library, merge)
    }

    fn ignore_finding(
        &self,
        library: &LibraryId,
        book: BookId,
        check: ryn_api::health::Check,
        ignored: bool,
    ) -> ApiResult<()> {
        self.as_health()
            .ignore_finding_of(library, book, check, ignored)
    }

    fn preview_fix(
        &self,
        library: &LibraryId,
        request: &ryn_api::health::FixRequest,
    ) -> ApiResult<ryn_api::health::FixPreview> {
        self.as_health().preview_fix_of(library, request)
    }

    fn apply_fix(
        &self,
        library: &LibraryId,
        changes: &[ryn_api::health::FixChange],
    ) -> ApiResult<()> {
        self.as_health().apply_fix_of(library, changes)
    }

    fn set_health_fields(&self, fields: &[ryn_api::health::DetailField]) -> ApiResult<()> {
        self.as_health().set_health_fields_to(fields)
    }

    fn merge_books(
        &self,
        library: &LibraryId,
        request: &ryn_api::MergeRequest,
    ) -> ApiResult<ryn_api::MergeReport> {
        self.as_omnibus().merge_books_now(library, request)
    }

    fn split_outline(&self, library: &LibraryId, book: BookId) -> ApiResult<ryn_api::SplitOutline> {
        self.as_omnibus().split_outline_now(library, book)
    }

    fn split_book(
        &self,
        library: &LibraryId,
        request: &ryn_api::SplitRequest,
    ) -> ApiResult<ryn_api::SplitReport> {
        self.as_omnibus().split_book_now(library, request)
    }
}
