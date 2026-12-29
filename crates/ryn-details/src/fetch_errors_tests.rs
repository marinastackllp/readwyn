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
fn a_failed_source_is_named_with_what_to_do() {
    use MetadataError::{Network, Parse, Status};
    let reset = || Network("network error: io: Connection reset by peer".into());
    let json = || Parse("expected value at line 1".into());
    let unreachable = "Readwyn could not reach Google Books. Check the internet connection.";
    let busy = "Google Books is busy. Try again in a few minutes.";
    let failed = "Google Books could not answer now. Try again later.";
    for (cover, error, line) in [
        (false, Status(429), busy),
        (true, Status(429), busy),
        (false, reset(), unreachable),
        (true, reset(), unreachable),
        (false, Status(503), failed),
        (true, Status(503), failed),
        (
            false,
            json(),
            "Google Books gave an answer that Readwyn could not read. Try again later.",
        ),
        (
            true,
            json(),
            "The cover of Google Books is not an image that Readwyn can use. Choose a cover of \
             another source.",
        ),
    ] {
        let case = format!("cover {cover}, {error:?}");
        assert_eq!(failure_line(&google(cover, error)), line, "{case}");
    }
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
