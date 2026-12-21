use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use super::*;

/// An endless stream of chunks of 1 KiB, which counts the bytes that the reader took.
fn endless(taken: Arc<AtomicU64>) -> impl Stream<Item = Result<Bytes, ()>> + Unpin {
    futures::stream::repeat_with(move || {
        taken.fetch_add(1024, Ordering::SeqCst);
        Ok(Bytes::from(vec![7u8; 1024]))
    })
}

/// A device that sends without end: a whole read of a file of 10,000 bytes stops at the
/// first chunk past the size, and holds no more than the size.
#[test]
fn a_whole_read_stops_one_chunk_after_the_size_that_the_device_gave() {
    let taken = Arc::new(AtomicU64::new(0));
    let read = block_on(collect(endless(taken.clone()), 0, 10_000, true)).unwrap();
    assert!(read.past_end);
    assert_eq!(read.bytes.len(), 10_000);
    assert_eq!(taken.load(Ordering::SeqCst), 10_240);
}

/// A range of a device without a partial read keeps only the bytes of the range, and stops
/// at the first chunk that reaches its end.
#[test]
fn a_range_keeps_its_bytes_and_stops_at_its_end() {
    let taken = Arc::new(AtomicU64::new(0));
    let read = block_on(collect(endless(taken.clone()), 1500, 3000, false)).unwrap();
    assert_eq!(read.bytes, vec![7u8; 3000]);
    assert_eq!(taken.load(Ordering::SeqCst), 5 * 1024);
}

/// A file of the size that the device gave reads whole, also a file whose chunks end at
/// the size.
#[test]
fn a_file_of_its_size_reads_whole() {
    let chunks = futures::stream::iter(vec![
        Ok::<_, ()>(Bytes::from_static(b"abc")),
        Ok(Bytes::from_static(b"def")),
    ]);
    assert_eq!(
        block_on(collect(chunks, 0, 6, true)).unwrap(),
        Collected {
            bytes: b"abcdef".to_vec(),
            past_end: false,
        }
    );
}

/// The bound of a job that writes, with the default call limit.
const UNTIMED_WRITE: Bound = Bound {
    deadline: None,
    call: Duration::from_secs(20),
};

/// The storage of a virtual device whose folder holds `book.bin` with `bytes`, and the
/// handle of the file.
fn virtual_file(
    folder: &std::path::Path,
    bytes: &[u8],
    partial_reads: bool,
) -> (MtpDevice, Storage, ObjectHandle) {
    std::fs::write(folder.join("book.bin"), bytes).unwrap();
    let mut device = crate::testing::VirtualDevice::new(crate::KINDLE, 1, "Kindle", folder.into());
    device.partial_reads = partial_reads;
    let device = block_on(mtp_rs::MtpDeviceBuilder::new().open_virtual(device.config())).unwrap();
    let storage = block_on(device.storages()).unwrap().remove(0);
    let handle = block_on(storage.list_objects(None))
        .unwrap()
        .into_iter()
        .find(|o| o.filename == "book.bin")
        .unwrap()
        .handle;
    (device, storage, handle)
}

/// A read of a range of a virtual device, with and without a partial read: the read keeps
/// the bytes of its range. A download that sends more bytes than the read keeps (here a
/// range of 3 MiB for a read of 64 KiB) stops at the end of the read: the read never holds
/// a buffer of the length that the device names.
#[test]
fn a_range_read_keeps_its_range_and_stops_at_its_end() {
    let bytes: Vec<u8> = (0..3u32 << 20).map(|i| (i % 251) as u8).collect();
    for partial_reads in [true, false] {
        let folder = tempfile::tempdir().unwrap();
        let (_device, storage, handle) = virtual_file(folder.path(), &bytes, partial_reads);
        let (range, from) = if partial_reads {
            (
                ByteRange::Range {
                    offset: 1000,
                    len: 5000,
                },
                0,
            )
        } else {
            (ByteRange::Full, 1000)
        };
        let read = download_bounded(&storage, handle, range, from, 5000, false, UNTIMED_WRITE)
            .unwrap()
            .unwrap();
        assert_eq!(read.bytes, &bytes[1000..6000], "{partial_reads}");
        let more = if partial_reads {
            ByteRange::Range {
                offset: 0,
                len: 3 << 20,
            }
        } else {
            ByteRange::Full
        };
        let read = download_bounded(&storage, handle, more, 0, 64 << 10, false, UNTIMED_WRITE)
            .unwrap()
            .unwrap();
        assert_eq!(read.bytes, &bytes[..64 << 10], "{partial_reads}");
    }
}

/// The bytes of the old file of the tests, and of the new file.
const OLD: [u8; 1000] = [5u8; 1000];
const NEW: [u8; 300] = [6u8; 300];

/// A responder on a virtual device whose folder holds `documents/a.bin` ([`OLD`]), with the
/// changes `adjust` to the device.
fn open(
    folder: &std::path::Path,
    adjust: impl FnOnce(&mut mtp_rs::virtual_device::VirtualDeviceConfig),
) -> MtpResponder {
    std::fs::create_dir(folder.join("documents")).unwrap();
    std::fs::write(folder.join("documents/a.bin"), OLD).unwrap();
    let device = crate::testing::VirtualDevice::new(crate::KINDLE, 1, "Kindle", folder.into());
    let mut config = device.config();
    adjust(&mut config);
    let opener: Opener = Box::new(move || {
        use futures::FutureExt;
        mtp_rs::MtpDeviceBuilder::new()
            .open_virtual(config.clone())
            .boxed_local()
    });
    MtpResponder::open(opener, Limits::default()).unwrap()
}

/// Runs `f` on the thread of the device of `responder`, where the seams of the tests are.
fn on_thread<T: Send + 'static>(
    responder: &MtpResponder,
    f: impl FnOnce() -> T + Send + 'static,
) -> T {
    responder
        .worker
        .run(Duration::from_secs(5), move |_, _| Ok(f()))
        .unwrap()
}

/// Sets the limit of one request that reads no file in the session of `responder`.
fn set_call(responder: &MtpResponder, call: Duration) {
    responder
        .worker
        .run(Duration::from_secs(5), move |session, _| {
            session.call = call;
            Ok(())
        })
        .unwrap();
}

/// The files of the folder `name` of the device, by name.
fn files(folder: &std::path::Path, name: &str) -> std::collections::BTreeMap<String, Vec<u8>> {
    match std::fs::read_dir(folder.join(name)) {
        Ok(entries) => entries
            .map(|e| e.unwrap())
            .filter(|e| e.file_type().unwrap().is_file())
            .map(|e| {
                (
                    e.file_name().to_string_lossy().into_owned(),
                    std::fs::read(e.path()).unwrap(),
                )
            })
            .collect(),
        Err(_) => std::collections::BTreeMap::new(),
    }
}

/// `name` with `bytes`, as [`files`] gives it.
fn only(name: &str, bytes: &[u8]) -> std::collections::BTreeMap<String, Vec<u8>> {
    std::collections::BTreeMap::from([(name.to_owned(), bytes.to_vec())])
}

/// With a limit of zero, each request that reads no file drops before it starts: the list
/// of a folder, the space, and the start of a download (`GetObjectInfo`), which has the call
/// limit and not the limit of the transfer. The transfer of a file in a job that writes
/// has no limit.
#[test]
fn each_request_that_reads_no_file_has_the_call_limit() {
    let folder = tempfile::tempdir().unwrap();
    let mut responder = open(folder.path(), |_| {});
    set_call(&responder, Duration::ZERO);
    assert_eq!(responder.list("documents"), Err(MtpError::Busy));
    assert_eq!(responder.space(), Err(MtpError::Busy));

    set_call(&responder, Limits::default().call);
    assert_eq!(responder.list("documents").unwrap().len(), 1);
    // The listing is known now: only the download starts a request.
    set_call(&responder, Duration::ZERO);
    assert_eq!(responder.read("documents/a.bin", 1000), Err(MtpError::Busy));
    assert_eq!(
        responder.read_range("documents/a.bin", 0, 10),
        Err(MtpError::Busy)
    );

    set_call(&responder, Limits::default().call);
    assert_eq!(responder.read("documents/a.bin", 1000).unwrap(), OLD);
}

/// The listings of a job that writes have the call limit too: with a limit of zero, a write
/// and a delete stop at their first listing with busy, before any change of the device.
#[test]
fn the_listings_of_a_write_job_have_the_call_limit() {
    let folder = tempfile::tempdir().unwrap();
    let mut responder = open(folder.path(), |_| {});
    set_call(&responder, Duration::ZERO);
    assert_eq!(
        responder.write("documents/a.bin", NEW.to_vec(), None),
        Err(MtpError::Busy)
    );
    assert_eq!(
        responder.write("notes/n.bin", NEW.to_vec(), None),
        Err(MtpError::Busy)
    );
    assert_eq!(responder.delete("documents/a.bin"), Err(MtpError::Busy));
    assert_eq!(files(folder.path(), "documents"), only("a.bin", &OLD));
    assert!(!folder.path().join("notes").exists());
}

/// One write job of the tests: what it does, the folder that it changes, and the files of
/// that folder before and after it.
struct Case {
    name: &'static str,
    renames: bool,
    folder: &'static str,
    run: fn(&mut MtpResponder) -> Result<(), MtpError>,
    before: std::collections::BTreeMap<String, Vec<u8>>,
    after: std::collections::BTreeMap<String, Vec<u8>>,
    /// True if the job has a state between `before` and `after`.
    steps: bool,
}

/// A write job that stops at any of its requests that read no file (each listing step of
/// the write, of the new folder, and of the delete): the caller gets busy, or no fault if
/// the new file is in place, and the next list of the folder leaves the files before the
/// job or after it. An upload, a rename, a
/// delete, and a new folder never stop: no request of a write has a timer.
#[test]
fn a_write_job_that_stops_at_any_listing_leaves_the_state_before_or_after_it() {
    let cases = [
        Case {
            name: "write with a rename",
            renames: true,
            folder: "documents",
            run: |r| r.write("documents/a.bin", NEW.to_vec(), None),
            before: only("a.bin", &OLD),
            after: only("a.bin", &NEW),
            steps: true,
        },
        Case {
            name: "write without a rename",
            renames: false,
            folder: "documents",
            run: |r| r.write("documents/a.bin", NEW.to_vec(), None),
            before: only("a.bin", &OLD),
            after: only("a.bin", &NEW),
            steps: true,
        },
        Case {
            name: "write in a new folder",
            renames: true,
            folder: "notes",
            run: |r| r.write("notes/n.bin", NEW.to_vec(), None),
            before: std::collections::BTreeMap::new(),
            after: only("n.bin", &NEW),
            // A rename that stops deletes the upload at once: no file is left between.
            steps: false,
        },
        Case {
            name: "delete",
            renames: true,
            folder: "documents",
            run: |r| r.delete("documents/a.bin"),
            before: only("a.bin", &OLD),
            after: std::collections::BTreeMap::new(),
            steps: false,
        },
    ];
    for case in cases {
        let mut between = false;
        for asks in 0.. {
            assert!(asks < 500, "{}: the job does not end", case.name);
            let folder = tempfile::tempdir().unwrap();
            let renames = case.renames;
            let mut responder = open(folder.path(), |c| c.supports_rename = renames);
            on_thread(&responder, move || {
                crate::worker::tests::drop_ask_after(Some(asks))
            });
            let result = (case.run)(&mut responder);
            let not_dropped = on_thread(&responder, || crate::worker::tests::drop_ask_after(None));
            if not_dropped {
                assert_eq!(result, Ok(()), "{}", case.name);
                assert_eq!(
                    files(folder.path(), case.folder),
                    case.after,
                    "{}",
                    case.name
                );
                assert!(asks > 0, "{}: no listing", case.name);
                break;
            }
            // A write whose new file is in place gives no fault when the delete of the old
            // file stops: the next list deletes it.
            assert!(
                matches!(result, Ok(()) | Err(MtpError::Busy)),
                "{} at ask {asks}: {result:?}",
                case.name
            );
            let stopped = files(folder.path(), case.folder);
            between |= stopped != case.before && stopped != case.after;
            // The next list ends the write that stopped.
            if responder.list(case.folder).is_err() {
                assert_eq!(case.folder, "notes", "{} at ask {asks}", case.name);
            }
            let ended = files(folder.path(), case.folder);
            assert!(
                ended == case.after || (result.is_err() && ended == case.before),
                "{} at ask {asks}: {:?}",
                case.name,
                ended.keys().collect::<Vec<_>>()
            );
        }
        assert_eq!(between, case.steps, "{}", case.name);
    }
}

/// The recovery of a write that stopped (in the list of its folder) stops at any of its
/// requests that read no file: the list gives busy or the files of the device, and a later
/// list ends the write. The two states: the old file
/// under its kept name with the upload of the new file, and the whole copy of the new file
/// beside the old file.
#[test]
fn a_recovery_that_stops_at_any_listing_ends_at_a_later_list() {
    let kept = crate::replace::kept_name("a.bin");
    let temporary = ryn_api::fs_temp::temporary_name("a.bin");
    let copy = crate::replace::new_name("a.bin", &NEW);
    type State<'a> = (Vec<(&'a str, &'a [u8])>, &'a [u8]);
    let states: [State; 2] = [
        (
            vec![(kept.as_str(), &OLD), (temporary.as_str(), &NEW)],
            &OLD,
        ),
        (vec![("a.bin", &OLD), (copy.as_str(), &NEW)], &NEW),
    ];
    for (state, end) in states {
        for asks in 0.. {
            assert!(asks < 500, "the recovery does not end");
            let folder = tempfile::tempdir().unwrap();
            let mut responder = open(folder.path(), |_| {});
            std::fs::remove_file(folder.path().join("documents/a.bin")).unwrap();
            for (name, bytes) in &state {
                std::fs::write(folder.path().join("documents").join(name), bytes).unwrap();
            }
            on_thread(&responder, move || {
                crate::worker::tests::drop_ask_after(Some(asks))
            });
            let result = responder.list("documents");
            let not_dropped = on_thread(&responder, || crate::worker::tests::drop_ask_after(None));
            if not_dropped {
                assert_eq!(result.unwrap().len(), 1);
                assert_eq!(files(folder.path(), "documents"), only("a.bin", end));
                break;
            }
            match result {
                // A list that gives entries gives the files of the device now, without the
                // files of a write: also a file that the recovery put back under its name.
                Ok(entries) => {
                    let names: Vec<String> = entries.into_iter().map(|e| e.name).collect();
                    let on_device: Vec<String> = files(folder.path(), "documents")
                        .into_keys()
                        .filter(|name| !name.starts_with('.'))
                        .collect();
                    assert_eq!(names, on_device, "at ask {asks}");
                }
                Err(e) => assert_eq!(e, MtpError::Busy, "at ask {asks}"),
            }
            responder.list("documents").unwrap();
            assert_eq!(
                files(folder.path(), "documents"),
                only("a.bin", end),
                "at ask {asks}"
            );
        }
    }
}

/// After an upload that failed, the request that ends its edit runs before any other
/// request: `mtp-rs` can hold the end of the edit of that upload for its next request, and a
/// drop in the middle of that end would lose it (`Session::settle`). A write that succeeds
/// has no such request.
#[test]
fn after_an_upload_that_failed_the_end_of_its_edit_runs_first() {
    let folder = tempfile::tempdir().unwrap();
    let mut responder = open(folder.path(), |c| c.storages[0].read_only = true);
    responder.list("documents").unwrap();
    on_thread(&responder, crate::worker::tests::take_events);
    let refused = responder.write("documents/b.bin", NEW.to_vec(), None);
    assert!(matches!(refused, Err(MtpError::Refused(_))), "{refused:?}");
    let events = on_thread(&responder, crate::worker::tests::take_events);
    let upload = events.iter().position(|e| *e == "upload").unwrap();
    assert_eq!(events[upload + 1..].first(), Some(&"settle"), "{events:?}");

    let folder = tempfile::tempdir().unwrap();
    let mut responder = open(folder.path(), |_| {});
    responder
        .write("documents/b.bin", NEW.to_vec(), None)
        .unwrap();
    responder.list("documents").unwrap();
    let events = on_thread(&responder, crate::worker::tests::take_events);
    assert!(events.contains(&"upload"), "{events:?}");
    assert!(!events.contains(&"settle"), "{events:?}");
}
