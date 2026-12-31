use super::*;
use ryn_view::covers::FindCovers;

pub fn found_covers() -> FindCovers {
    let size = |width, height| CoverSize { width, height };
    FindCovers {
        job: Some(JobId(7)),
        library: Some(LibraryId("home".into())),
        found: Some(FoundCovers {
            job: Some(JobId(7)),
            books: 6,
            changes: vec![CoverChange {
                book: BookId(1),
                title: "Middlemarch".into(),
                authors: vec!["George Eliot".into()],
                current: None,
                current_size: Some(size(326, 500)),
                found: "/cache/found-covers/a.jpg".into(),
                found_size: size(781, 1200),
                source: "openlibrary".into(),
                source_name: "Open Library".into(),
            }],
            kept: Vec::new(),
        }),
        ..FindCovers::default()
    }
}
