use std::sync::Arc;

use ryn_api::{BookEntry, FileHash, SourceFile};
use ryn_fixtures::books::cover_jpeg_sized;
use ryn_host::TestHost;
use ryn_http::FakeHttp;

use crate::{BookSourcesFields, BookSourcesHost};

pub(crate) const SOURCE: &str = "readwyn-classics";
pub(crate) const LIST: &str = "https://downloads.readwyn.com/book-lists/readwyn-classics.json";
pub(crate) const FILES: &str = "https://downloads.readwyn.com/books/";

pub(crate) struct TestSources {
    pub(crate) host: TestHost,
    pub(crate) fields: BookSourcesFields,
}

ryn_host::forward_host!(TestSources, host);

impl BookSourcesHost for TestSources {
    fn book_sources_fields(&self) -> &BookSourcesFields {
        &self.fields
    }
}

impl TestSources {
    pub(crate) fn new() -> TestSources {
        TestSources {
            host: TestHost::new(),
            fields: BookSourcesFields::default(),
        }
    }

    pub(crate) fn sources(&self) -> &dyn BookSourcesHost {
        self
    }

    pub(crate) fn http(&self) -> &Arc<FakeHttp> {
        &self.host.http
    }
}

pub(crate) fn file_of(bytes: &[u8]) -> SourceFile {
    SourceFile {
        sha256: FileHash::new(&ryn_hash::sha256_hex(bytes)).unwrap(),
        size: bytes.len() as u64,
    }
}

pub(crate) fn cover_bytes(n: u8) -> Vec<u8> {
    cover_jpeg_sized([n, 40, 80], [200, n, 10], 48, 72)
}

pub(crate) fn entry(n: u8) -> BookEntry {
    BookEntry {
        id: format!("sample-{n}"),
        title: format!("Sample Book {n}"),
        subtitle: None,
        authors: vec!["Ada Sample".to_owned()],
        translators: Vec::new(),
        year: Some(1880),
        language: "en-GB".to_owned(),
        description: "The first paragraph.\nThe second paragraph.".to_owned(),
        genres: vec!["Adventure".to_owned()],
        words: 80_000,
        added: "2027-01-15".to_owned(),
        epub: file_of(&[n]),
        cover: file_of(&cover_bytes(n)),
    }
}
