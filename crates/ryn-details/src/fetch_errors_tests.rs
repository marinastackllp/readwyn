use std::sync::Arc;

use ryn_http::HttpClient;
use ryn_metadata::{
    FetchedMetadata, LookupQuery, Merged, MetadataError, MetadataSource, SourceError,
};

use super::{failure_line, failures, message};

struct Named(&'static str, &'static str);

impl MetadataSource for Named {
    fn id(&self) -> &'static str {
        self.0
    }
    fn name(&self) -> &'static str {
        self.1
    }
    fn fetch(&self, _: &LookupQuery) -> Result<Option<FetchedMetadata>, MetadataError> {
        Ok(None)
    }
    fn with_http(&self, _: Arc<dyn HttpClient>) -> Arc<dyn MetadataSource> {
        Arc::new(Named(self.0, self.1))
    }
}

fn sources() -> Vec<Arc<dyn MetadataSource>> {
    vec![
        Arc::new(Named("openlibrary", "Open Library")),
        Arc::new(Named("google", "Google Books")),
    ]
}

fn google(cover: bool, error: MetadataError) -> SourceError {
    SourceError {
        source: "google",
        name: "Google Books",
        cover,
        error,
    }
}

#[test]
fn a_busy_source_is_named_with_what_to_do() {
    let line = failure_line(&google(false, MetadataError::Status(429)));
    assert_eq!(line, "Google Books is busy. Try again in a few minutes.");
}

#[test]
fn a_line_never_repeats_the_error_of_the_code() {
    let errors = [
        MetadataError::Status(429),
        MetadataError::Status(503),
        MetadataError::Network("network error: io: Connection reset by peer".into()),
        MetadataError::Parse("expected value at line 1".into()),
    ];
    for error in errors {
        for cover in [false, true] {
            let line = failure_line(&google(cover, error.clone()));
            assert!(line.contains("Google Books"), "{line}");
            for raw in [
                "HTTP status",
                "network error",
                "parse error",
                "os error",
                "503",
            ] {
                assert!(!line.contains(raw), "{line}");
            }
        }
    }
}

#[test]
fn a_network_failure_asks_for_the_internet_connection() {
    let line = failure_line(&google(false, MetadataError::Network("io".into())));
    assert_eq!(
        line,
        "Readwyn could not reach Google Books. Check the internet connection."
    );
}

#[test]
fn a_fetch_without_a_find_names_the_sources_that_do_not_know_the_book() {
    let merged = Merged::default();
    let errors = [google(false, MetadataError::Status(429))];
    assert_eq!(
        message(&sources(), &merged, &errors),
        "Open Library does not know this book. Check the title and the author, or try \
         another source. Google Books is busy. Try again in a few minutes."
    );
}

#[test]
fn a_fetch_that_found_the_book_names_only_the_failures() {
    let merged = Merged {
        sources_used: vec!["openlibrary".into()],
        ..Merged::default()
    };
    let errors = [
        google(true, MetadataError::Status(429)),
        google(true, MetadataError::Status(429)),
    ];
    assert_eq!(
        message(&sources(), &merged, &errors),
        "Google Books is busy. Try again in a few minutes."
    );
}

#[test]
fn a_book_of_a_bulk_run_names_only_the_failures() {
    let errors = [
        SourceError {
            source: "openlibrary",
            name: "Open Library",
            cover: false,
            error: MetadataError::Network("io".into()),
        },
        google(false, MetadataError::Status(429)),
    ];
    assert_eq!(
        failures(&errors),
        "Readwyn could not reach Open Library. Check the internet connection. \
         Google Books is busy. Try again in a few minutes."
    );
}
