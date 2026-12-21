use super::*;

#[test]
fn a_fix_takes_a_book_where_it_needs_one() {
    assert_eq!(
        FixRequest::of(Check::Case, None),
        Some(FixRequest::Case { book: None })
    );
    assert_eq!(FixRequest::of(Check::AuthorSpellings, None), None);
    assert_eq!(
        FixRequest::of(Check::AuthorSpellings, Some(BookId(3))),
        Some(FixRequest::OneName {
            book: BookId(3),
            keep: None
        })
    );
    assert_eq!(FixRequest::of(Check::SmallCover, Some(BookId(3))), None);
}

/// "Missing details" counts by default only the fields that "Fetch missing details" can
/// fill: after a run with the defaults, no book stays only for a field that no source
/// gives (`docs/library/health.md`, "Checks").
#[test]
fn the_default_fields_are_the_fields_that_a_fetch_can_fill() {
    let fetched: Vec<DetailField> = DetailField::ALL
        .into_iter()
        .filter(|f| f.fetched())
        .collect();
    assert_eq!(DetailField::DEFAULT.to_vec(), fetched);
    for field in [
        DetailField::Publisher,
        DetailField::Published,
        DetailField::Language,
    ] {
        assert!(!field.fetched(), "{field:?}");
    }
}

/// Only the checks whose findings come from the files that the file checks read wait for
/// those files: Small cover (the size of a cover), Broken EPUB, and DRM. "Did not convert"
/// comes from the record of the conversion (`docs/library/health.md`, "File checks").
#[test]
fn only_small_cover_broken_epub_and_drm_read_the_files() {
    let reading: Vec<Check> = Check::ALL.into_iter().filter(|c| c.reads_files()).collect();
    assert_eq!(reading, [Check::SmallCover, Check::BrokenEpub, Check::Drm]);
    assert!(!Check::DidNotConvert.reads_files());
    assert!(!Check::MissingDetails.reads_files());
}
