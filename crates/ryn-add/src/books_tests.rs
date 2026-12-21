use super::*;

#[test]
fn a_blob_that_compaction_deleted_is_put_again() {
    let dir = tempfile::tempdir().unwrap();
    let blobs = BlobStore::new(dir.path().join("blobs"));
    let blob = blobs.put_bytes(b"a book", "epub").unwrap();
    // A blob that is still there is not put again.
    keep_blob(&blobs, &blob, || panic!("the blob is there")).unwrap();
    // Compaction deleted the blob while the file was read without the store.
    assert!(blobs.delete(&blob).unwrap());
    keep_blob(&blobs, &blob, || blobs.put_bytes(b"a book", "epub")).unwrap();
    assert!(blobs.contains(&blob));
    // A file that changed meanwhile gives another blob: the file fails.
    assert!(blobs.delete(&blob).unwrap());
    assert!(keep_blob(&blobs, &blob, || blobs.put_bytes(b"another book", "epub")).is_err());
}

#[test]
fn a_book_file_keeps_no_identifier_of_a_reading_service() {
    let mut metadata = EmbeddedMetadata::default();
    for (scheme, value) in [
        ("isbn", "9780441013593"),
        ("goodreads", "12345"),
        ("GoodReads", "678"),
        ("amazon", "B00B7NPRY8"),
    ] {
        metadata
            .identifiers
            .insert(scheme.to_owned(), value.to_owned());
    }
    let kept = without_service_identifiers(metadata, &["goodreads"]);
    let schemes: Vec<&str> = kept.identifiers.keys().map(String::as_str).collect();
    assert_eq!(schemes, ["amazon", "isbn"]);
    // Without a sync service, every identifier stays.
    let mut metadata = EmbeddedMetadata::default();
    metadata
        .identifiers
        .insert("goodreads".to_owned(), "12345".to_owned());
    assert_eq!(
        without_service_identifiers(metadata, &[]).identifiers.len(),
        1
    );
}

#[test]
fn the_voice_gets_the_id_of_the_book() {
    let pending = Event::VoiceDetected {
        book: PENDING_BOOK,
        voice: Some("en-AU".to_owned()),
        source: None,
        rules: 3,
    };
    match voice_for(BookId(7), pending) {
        Event::VoiceDetected {
            book, voice, rules, ..
        } => {
            assert_eq!(book, BookId(7));
            assert_eq!(voice.as_deref(), Some("en-AU"));
            assert_eq!(rules, 3);
        }
        other => panic!("not a voice record: {other:?}"),
    }
}

#[test]
fn a_title_from_a_file_name_is_readable() {
    assert_eq!(
        title_from_file_name("the-first-six-books-of-the-elements-of-euclid-pg21076"),
        "The first six books of the elements of euclid"
    );
    assert_eq!(title_from_file_name("harbour_sketches"), "Harbour sketches");
    assert_eq!(title_from_file_name("Night-Train"), "Night Train");
    assert_eq!(title_from_file_name("pg21076"), "Pg21076");
    // A name with a space stays as it is.
    assert_eq!(title_from_file_name("Mystery Notes"), "Mystery Notes");
    assert_eq!(
        title_from_file_name("Dune - Frank Herbert"),
        "Dune - Frank Herbert"
    );
    assert_eq!(title_from_file_name("அறம்"), "அறம்");
    assert_eq!(title_from_file_name("---"), "---");
}

/// A store whose third take lets another caller add the file first. A run of one file in the
/// mode New takes the store three times: for the blobs of the run, for the first duplicate
/// check, and for the records of the new book.
struct AnotherCallerFirst<'a> {
    store: &'a mut Store,
    takes: usize,
    file: PathBuf,
    /// The book of the other caller.
    other: &'a std::cell::Cell<Option<BookId>>,
}

impl StoreAccess for AnotherCallerFirst<'_> {
    fn with<T>(&mut self, f: impl FnOnce(&mut Store) -> ApiResult<T>) -> ApiResult<T> {
        self.takes += 1;
        if self.takes == 3 {
            let blob = self.store.blobs().put_file(&self.file, "epub").unwrap();
            let book = self.store.next_book_id().unwrap();
            let added_at = self.store.now();
            let size = std::fs::metadata(&self.file).unwrap().len();
            self.store
                .append(vec![
                    Event::BookAdded {
                        book,
                        title: "Piranesi".to_owned(),
                        authors: vec!["Susanna Clarke".to_owned()],
                        added_at,
                    },
                    Event::FormatAdded {
                        book,
                        format: Format::Epub,
                        blob,
                        size,
                        original_name: None,
                    },
                ])
                .unwrap();
            self.other.set(Some(book));
        }
        f(self.store)
    }
}

/// Another caller adds the same file while the run reads the file without the store. The
/// second duplicate check, under the store, finds the book of the other caller: the run
/// adds no second book.
#[test]
fn a_file_that_another_caller_added_meanwhile_is_a_duplicate() {
    let home = tempfile::tempdir().unwrap();
    let mut store = Store::open(
        &home.path().join("data"),
        &home.path().join("index.db"),
        std::sync::Arc::new(ryn_store::SystemClock),
        "me",
    )
    .unwrap();
    let file = home.path().join("piranesi.epub");
    let spec = ryn_fixtures::books::BookSpec::new("Piranesi", "Susanna Clarke");
    std::fs::write(&file, ryn_fixtures::books::epub(&spec)).unwrap();
    let other = std::cell::Cell::new(None);
    let access = AnotherCallerFirst {
        store: &mut store,
        takes: 0,
        file: file.clone(),
        other: &other,
    };
    let (report, reviews) = add_files_for(
        access,
        &[(file.clone(), AddMode::New)],
        &[],
        crate::support::no_spine,
        &mut |_, _| {},
        &mut |_| {},
    );
    let other = other.get().expect("the other caller added the file");
    assert!(reviews.is_empty());
    assert!(report.added.is_empty(), "{:?}", report.failed);
    assert_eq!(report.duplicates, [(file, other)]);
}
