use super::*;

const OLDER: usize = 1 << 20;

/// `before` runs in each take of the lock, before the work of the add.
struct Watched<'a, F: FnMut(&mut Store)> {
    store: &'a mut Store,
    before: F,
    most_read: &'a mut u64,
}

impl<F: FnMut(&mut Store)> StoreAccess for Watched<'_, F> {
    fn with<T>(&mut self, f: impl FnOnce(&mut Store) -> ApiResult<T>) -> ApiResult<T> {
        (self.before)(self.store);
        let start = bytes_read();
        let result = f(self.store);
        *self.most_read = (*self.most_read).max(bytes_read() - start);
        result
    }
}

/// Of this thread.
#[cfg(target_os = "linux")]
fn bytes_read() -> u64 {
    let io = std::fs::read_to_string("/proc/thread-self/io").unwrap();
    let read = io.lines().find_map(|line| line.strip_prefix("rchar: "));
    read.unwrap().parse().unwrap()
}

#[cfg(not(target_os = "linux"))]
fn bytes_read() -> u64 {
    0
}

struct Outcome {
    report: AddReport,
    new_record: bool,
    most_read: u64,
}

/// Adds a book again whose large conversion of an older converter has a damaged byte.
fn add_again(mut before: impl FnMut(&Path, &[u8])) -> Outcome {
    let home = tempfile::tempdir().unwrap();
    let mut store = Store::open(
        &home.path().join("data"),
        &home.path().join("index.db"),
        std::sync::Arc::new(ryn_store::SystemClock),
        "me",
    )
    .unwrap();
    let file = home.path().join("piranesi.mobi");
    let spec = ryn_fixtures::books::BookSpec::new("Piranesi", "Susanna Clarke");
    let mobi = ryn_fixtures::books::mobi(&spec, ryn_fixtures::books::MobiCompression::None);
    std::fs::write(&file, mobi).unwrap();
    let files = [(file, AddMode::New)];
    let no_spine = crate::support::no_spine;
    let (first, _) = add_files_for(
        &mut store,
        &files,
        &[],
        no_spine,
        &mut |_, _| {},
        &mut |_| {},
        &mut |_| {},
    );
    let book = first.added[0];
    let stored = store.cache().conversions_of(book).unwrap().remove(0);
    let older = vec![b'a'; OLDER];
    let blob = store.put_blob_bytes(&older, "epub").unwrap();
    store
        .append(vec![Event::ConversionAdded {
            book,
            source: stored.source,
            blob: blob.clone(),
            size: OLDER as u64,
            converter: ryn_convert::CONVERTER_VERSION,
            notes: Vec::new(),
        }])
        .unwrap();
    let path = store.blobs().path(&blob);
    let mut damaged = older.clone();
    damaged[OLDER / 2] = b'b';
    std::fs::write(&path, damaged).unwrap();

    let mut most_read = 0;
    let access = Watched {
        store: &mut store,
        before: |_: &mut Store| before(&path, &older),
        most_read: &mut most_read,
    };
    let (report, _) = add_files_for(
        access,
        &files,
        &[],
        no_spine,
        &mut |_, _| {},
        &mut |_| {},
        &mut |_| {},
    );
    let now = store.cache().conversions_of(book).unwrap().remove(0);
    Outcome {
        report,
        new_record: now.converted.unwrap().0 != blob,
        most_read,
    }
}

#[test]
fn an_add_reads_no_stored_conversion_while_it_holds_the_library() {
    let outcome = add_again(|_, _| {});
    assert_eq!(outcome.report.duplicates.len(), 1);
    assert!(outcome.new_record);
    let most_read = outcome.most_read;
    assert!(most_read < OLDER as u64 / 4, "{most_read} bytes");
}

/// The lock takes of an add of a known book: the blobs, the book, its conversions, the record.
const RECORD: usize = 4;

#[test]
fn a_conversion_that_comes_back_after_its_hash_stays() {
    let mut takes = 0;
    let outcome = add_again(|path, older| {
        takes += 1;
        if takes == RECORD {
            std::fs::write(path, older).unwrap();
        }
    });
    assert_eq!(takes, RECORD);
    assert_eq!(outcome.report.duplicates.len(), 1);
    assert!(!outcome.new_record);
    assert!(outcome.most_read < OLDER as u64 / 4);
}

#[test]
fn a_conversion_that_changes_once_after_its_hash_is_hashed_again() {
    let mut takes = 0;
    let outcome = add_again(|path, _| {
        takes += 1;
        if takes == RECORD {
            std::fs::write(path, b"cut short").unwrap();
        }
    });
    assert_eq!(takes, RECORD + 1);
    assert_eq!(outcome.report.duplicates.len(), 1);
    assert!(outcome.new_record);
}

#[test]
fn an_add_ends_if_the_stored_conversion_changes_at_each_look() {
    let mut takes = 0;
    let outcome = add_again(|path, _| {
        takes += 1;
        std::fs::write(path, vec![b'c'; takes]).unwrap();
    });
    assert_eq!(takes, RECORD + 1);
    assert!(outcome.report.duplicates.is_empty());
    let reason = &outcome.report.failed[0].1.message;
    assert_eq!(reason, text!("core-file-changed-while-added"));
    assert!(!outcome.new_record);
}
