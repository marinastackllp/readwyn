use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use super::*;

fn endless(taken: Arc<AtomicU64>) -> impl Stream<Item = Result<Bytes, ()>> + Unpin {
    futures::stream::repeat_with(move || {
        taken.fetch_add(1024, Ordering::SeqCst);
        Ok(Bytes::from(vec![7u8; 1024]))
    })
}

#[test]
fn a_whole_read_stops_one_chunk_after_the_size_that_the_device_gave() {
    let taken = Arc::new(AtomicU64::new(0));
    let read = block_on(collect(endless(taken.clone()), 0, 10_000, true)).unwrap();
    assert!(read.past_end);
    assert_eq!(read.bytes.len(), 10_000);
    assert_eq!(taken.load(Ordering::SeqCst), 10_240);
}

#[test]
fn a_range_keeps_its_bytes_and_stops_at_its_end() {
    let taken = Arc::new(AtomicU64::new(0));
    let read = block_on(collect(endless(taken.clone()), 1500, 3000, false)).unwrap();
    assert_eq!(read.bytes, vec![7u8; 3000]);
    assert_eq!(taken.load(Ordering::SeqCst), 5 * 1024);
}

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

const UNTIMED_WRITE: Bound = Bound {
    deadline: None,
    call: Duration::from_secs(20),
};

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

const OLD: [u8; 1000] = [5u8; 1000];
const NEW: [u8; 300] = [6u8; 300];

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

fn on_thread<T: Send + 'static>(
    responder: &MtpResponder,
    f: impl FnOnce() -> T + Send + 'static,
) -> T {
    responder
        .worker
        .run(Duration::from_secs(5), move |_, _| Ok(f()))
        .unwrap()
}

fn set_call(responder: &MtpResponder, call: Duration) {
    responder
        .worker
        .run(Duration::from_secs(5), move |session, _| {
            session.call = call;
            Ok(())
        })
        .unwrap();
}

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

fn only(name: &str, bytes: &[u8]) -> std::collections::BTreeMap<String, Vec<u8>> {
    std::collections::BTreeMap::from([(name.to_owned(), bytes.to_vec())])
}

#[test]
fn each_request_that_reads_no_file_has_the_call_limit() {
    let folder = tempfile::tempdir().unwrap();
    let mut responder = open(folder.path(), |_| {});
    set_call(&responder, Duration::ZERO);
    assert_eq!(responder.list("documents"), Err(MtpError::Busy));
    assert_eq!(responder.space(), Err(MtpError::Busy));

    set_call(&responder, Limits::default().call);
    assert_eq!(responder.list("documents").unwrap().len(), 1);
    set_call(&responder, Duration::ZERO);
    assert_eq!(responder.read("documents/a.bin", 1000), Err(MtpError::Busy));
    assert_eq!(
        responder.read_range("documents/a.bin", 0, 10),
        Err(MtpError::Busy)
    );

    set_call(&responder, Limits::default().call);
    assert_eq!(responder.read("documents/a.bin", 1000).unwrap(), OLD);
}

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

struct Case {
    name: &'static str,
    renames: bool,
    folder: &'static str,
    run: fn(&mut MtpResponder) -> Result<(), MtpError>,
    before: std::collections::BTreeMap<String, Vec<u8>>,
    after: std::collections::BTreeMap<String, Vec<u8>>,
    steps: bool,
}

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
            assert!(
                matches!(result, Ok(()) | Err(MtpError::Busy)),
                "{} at ask {asks}: {result:?}",
                case.name
            );
            let stopped = files(folder.path(), case.folder);
            between |= stopped != case.before && stopped != case.after;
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
